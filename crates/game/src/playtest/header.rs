//! The first line of a recording: which battle this is and the rules it was played by.
use super::{layout::Layout, squad::RecordedSoldier, studies::Study, versions::VERSION};
use serde::{Deserialize, Serialize};
use sim::{
    battle::trial::TrialKind,
    city::{Graft, MissionPlan, ResponseRules, StokerIntel},
    factions::Cooperation,
    grid::FactionId,
    orchard::Party,
    replay::{SimState, state_hash},
};

#[derive(Serialize, Deserialize)]
#[serde(remote = "TrialKind", rename_all = "snake_case")]
enum TrialKindDef {
    EastWard,
    LastTram,
    DryLedger,
}

#[derive(Serialize, Deserialize)]
pub(super) struct RecordedTrial(#[serde(with = "TrialKindDef")] pub(super) TrialKind);

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct RecordedRaid {
    /// They came for papers, not for a captive.
    papers: bool,
    /// Which of `Room::ALL` were restored.
    rooms: [bool; 4],
    /// Staff in the building, by file number and by place in `Profession::ALL`.
    staff: Vec<(u64, u8)>,
}

impl From<sim::office::Defence> for RecordedRaid {
    fn from(defence: sim::office::Defence) -> Self {
        use sim::battle::raid::Prize;
        Self {
            papers: defence.prize == Prize::Papers,
            rooms: defence.rooms,
            staff: defence
                .staff
                .into_iter()
                .flatten()
                .map(|e| (e.id.0, e.profession as u8))
                .collect(),
        }
    }
}

impl RecordedRaid {
    pub(super) fn defence(&self) -> Option<sim::office::Defence> {
        use sim::{battle::raid::Prize, soldiers::SoldierId, staff::*};
        let mut staff = [None; sim::office::HOUSE_STAFF];
        for (i, &(id, job)) in self.staff.iter().enumerate() {
            *staff.get_mut(i)? = Some(Employee {
                id: SoldierId(id),
                profession: *Profession::ALL.get(usize::from(job))?,
            });
        }
        Some(sim::office::Defence {
            prize: if self.papers {
                Prize::Papers
            } else {
                Prize::Captive
            },
            rooms: self.rooms,
            staff,
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct RecordedIssue {
    pub(super) employer: u8,
    grade: RecordedGrade,
    /// Project numbers the employer got from the Bureau. Since v36.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) gifts: Vec<String>,
    /// The employer's own item, from day 14. Since v66.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) signature: Option<String>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RecordedGrade {
    Street,
    House,
    Full,
}

impl From<sim::issue::Issue> for RecordedIssue {
    fn from(issue: sim::issue::Issue) -> Self {
        use sim::issue::Grade;
        Self {
            employer: issue.employer.0,
            grade: match issue.grade {
                Grade::Street => RecordedGrade::Street,
                Grade::House => RecordedGrade::House,
                Grade::Full => RecordedGrade::Full,
            },
            gifts: (issue.gifts.projects()).map(|p| p.code().into()).collect(),
            signature: issue.signature.map(|s| s.key().into()),
        }
    }
}

impl From<RecordedIssue> for sim::issue::Issue {
    fn from(issue: RecordedIssue) -> Self {
        use sim::issue::Grade;
        Self {
            employer: FactionId(issue.employer),
            grade: match issue.grade {
                RecordedGrade::Street => Grade::Street,
                RecordedGrade::House => Grade::House,
                RecordedGrade::Full => Grade::Full,
            },
            gifts: sim::issue::Gifts::of(
                (issue.gifts.iter()).filter_map(|code| sim::projects::Project::from_code(code)),
            ),
            signature: (issue.signature.as_deref()).and_then(sim::issue::Signature::from_key),
        }
    }
}

/// One thing that an ally arranged for a mission.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Arranged {
    Officers,
    Emptied,
    Marked,
    Dry,
    Vatborn,
}

impl Arranged {
    fn list(aid: sim::city::Aid) -> Vec<Self> {
        [
            (aid.officers, Self::Officers),
            (aid.emptied, Self::Emptied),
            (aid.marked, Self::Marked),
            (aid.dry, Self::Dry),
            (aid.vatborn, Self::Vatborn),
        ]
        .into_iter()
        .filter_map(|(given, what)| given.then_some(what))
        .collect()
    }

    pub(super) fn aid(list: &[Self]) -> sim::city::Aid {
        sim::city::Aid {
            officers: list.contains(&Self::Officers),
            emptied: list.contains(&Self::Emptied),
            marked: list.contains(&Self::Marked),
            dry: list.contains(&Self::Dry),
            vatborn: list.contains(&Self::Vatborn),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Header {
    /// Who equipped the patrol (ADR 0022). Since v32.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) issue: Option<RecordedIssue>,
    /// The gang or private force on the patrol (ADR 0053), by its fixed name. Since v36.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) crew: Option<String>,
    /// The Bureau's own office as raiders found it (ADR 0017). Since v38.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) raid: Option<RecordedRaid>,
    /// Whether the dead drop their gear (ADR 0024). Since v35.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) salvage: bool,
    /// Whether the squad starts in pairs by turn order (ADR 0037). Since v40.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) spread: bool,
    /// Whether the Ferrymen come for a crate (ADR 0053). Since v48.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) goods: bool,
    /// Whether the Old Garrison brings a breaching charge (ADR 0053). Since v50.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) breach: bool,
    /// Whether a Borer takes the place of one of the patrol (ADR 0059). Since v55.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) borer: bool,
    /// The same for a Husk (ADR 0060). Since v57.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) husk: bool,
    /// The same for a Murmuration (ADR 0061). Since v63.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) murmuration: bool,
    /// What allies arranged (ADR 0057), by name. Since v53.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) aid: Vec<Arranged>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) reserved: Option<[bool; 2]>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) large_stoker: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) vatborn_escape: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) bulwark_breach: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) stoker_known: Option<bool>,
    #[serde(default)]
    pub(super) east_ward: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) trial: Option<RecordedTrial>,
    #[serde(default)]
    pub(super) conditions: Option<(u8, u8)>,
    #[serde(default)]
    pub(super) squad: Option<Vec<RecordedSoldier>>,
    /// Finished research the squad was briefed on, by project number. Since v30.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) research: Vec<String>,
    /// Agents with muscle grafts, by number. Since v38.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) grafted: Vec<u64>,
    /// Fielded agents with a second uncanny slot, since v57.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) veterans: Vec<u64>,
    /// Qualifying missions by Veteran ID, omitting zero counts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) endurance: Vec<(u64, u8)>,
    /// Counts towards the second set of knacks, in squad order. Since v45.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) fieldcraft: Option<Vec<[u8; 7]>>,
    /// The same for the third set. Since v47.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) streetcraft: Option<Vec<[u8; 8]>>,
    /// Individual counts and flags for each pair of seats, since v51.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) talents: Option<(Vec<[u8; 28]>, [u8; 15])>,
    /// Credit towards the next point of Reflex, in squad order. Since v56.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) reflexes: Option<Vec<u8>>,
    /// Keep fixed AP and team-wide press credit on resumed Reflex-era attempts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) legacy_growth: bool,
    /// Keep the original uncanny deeds on resumed Veteran-era attempts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) legacy_uncanny: bool,
    pub(super) layout: Option<Layout>,
    pub(super) version: u8,
    #[serde(default)]
    pub(super) site: Option<String>,
    #[serde(default)]
    pub(super) task: Option<String>,
    #[serde(default)]
    pub(super) team: Option<u8>,
    pub(super) owner: u8,
    pub(super) heat: u32,
    pub(super) seed: u64,
    pub(super) start_hash: u64,
}

impl Header {
    pub(super) fn study(study: Study, party: Party, start: &SimState) -> Self {
        Self {
            large_stoker: study == Study::LargeStoker,
            layout: Some(Layout::capture(0, start)),
            version: VERSION,
            site: Some(study.site(party).into()),
            seed: study.seed(),
            start_hash: state_hash(start),
            ..Self::default()
        }
    }

    pub(super) fn mission(mission: MissionPlan, start: &SimState) -> Self {
        if let Some(party) = mission.opening {
            return Self::study(Study::Founders, party, start);
        }
        let trial = start.battle().and_then(|b| b.trial()).map(|t| t.kind());
        let mut header = Self {
            issue: mission.issue.map(Into::into),
            crew: mission.crew.map(|c| c.key().into()),
            raid: mission.raid.map(Into::into),
            salvage: mission.salvage,
            spread: mission.spread,
            goods: mission.goods,
            breach: mission.breach,
            borer: mission.borer,
            husk: mission.husk,
            murmuration: mission.murmuration,
            aid: Arranged::list(mission.aid),
            vatborn_escape: mission.graft == Some(Graft::Vatborn),
            bulwark_breach: mission.graft == Some(Graft::Bulwark),
            large_stoker: mission.large_stoker,
            stoker_known: mission.stoker.map(|s| s == StokerIntel::Catalogued),
            conditions: mission.conditions.map(|c| (c.secrecy, c.spread)),
            layout: Some(Layout::capture(mission.city_seed, start)),
            reserved: match mission.response {
                ResponseRules::Teams { visitor, host } if trial.is_none() => {
                    Some([visitor, host].map(|c| c == Cooperation::Reserved))
                }
                _ => None,
            },
            version: match mission.response {
                _ if trial.is_some() => VERSION,
                ResponseRules::Original => 19,
                ResponseRules::Coverage => 20,
                ResponseRules::Teams { .. } => VERSION,
            },
            trial: trial.map(RecordedTrial),
            site: Some(mission.location.key()),
            task: Some(mission.task.name().into()),
            team: mission.team.map(|f| f.0),
            owner: mission.context.district_owner.0,
            seed: mission.seed,
            heat: mission.heat,
            start_hash: state_hash(start),
            ..Self::default()
        };
        if let Some(lineup) = mission.lineup {
            header.record_squad(lineup);
        }
        header
    }
}
