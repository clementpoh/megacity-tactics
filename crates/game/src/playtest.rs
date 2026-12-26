//! Disk recording for the prototype battle. I/O and the file format live outside `sim`.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sim::battle::{Command, ImpactRules};
use sim::city::{Changed, MissionPlan};
use sim::civilians::CivilianId;
use sim::fog::Facing;
use sim::grid::{FactionId, GridPos};
use sim::orchard::Party;
use sim::prototype_map::prototype_mission;
use sim::replay::{Command as SimCommand, SimState, apply, state_hash};
use sim::turn::UnitId;

use sim::{
    battle::trial::{TrialKind, TrialOrder},
    results::Disclosure,
};

mod visitors;
pub use crate::city::fittings::{
    caisson::ClockPart, market::ScalePart, residence::FlatKey, senate::VotingLight,
};
pub use visitors::Visitors;

pub(crate) mod checkpoints;

const VERSION: u8 = 66;
/// First recording version whose hashes include historical witness prices.
const PRICE_HASH: u8 = 66;
/// The first version that can field a Murmuration (ADR 0061).
const MURMURATION: u8 = 63;
/// First version with additional ways to earn uncanny Knacks.
const UNCANNY_DEEDS: u8 = 60;
/// The first version with the secret technology that allies lend (ADR 0057).
const SECRETS: u8 = 59;
/// First version with the seal, the lamp, the stand-in projector and the litany.
const MORE_SECRETS: u8 = 61;
/// First version with the Garrison rifle and the Vatborn on loan.
const LAST_SECRETS: u8 = 64;
/// The first version that can field a Husk (ADR 0060).
const HUSK: u8 = 58;
/// Personal press contact, Veteran slots and AP training.
const VETERANS: u8 = 57;
/// The first version whose Reflex grows in the field.
const REFLEXES: u8 = 56;
/// The first version that can field a Borer (ADR 0059).
const BORER: u8 = 55;
/// The first version with helmets (ADR 0024).
const HELMETS: u8 = 54;
/// The first version with help from allies (ADR 0057).
const ALLIANCES: u8 = 53;
/// The first version whose Old Garrison brings a breaching charge.
const BREACH: u8 = 50;
const TALENTS: u8 = 51;
/// The first version with an item from every faction that anyone can buy (ADR 0058).
const OPEN_RANGE: u8 = 49;
/// The first version with the items for friends (ADR 0058).
const FRIENDS_RANGE: u8 = 52;
/// The first version whose Ferrymen come for a crate.
const GOODS: u8 = 48;
/// The first version that counts deeds towards the third set of knacks.
const STREETCRAFT: u8 = 47;
/// The first version that counts deeds towards the second set of knacks.
const FIELDCRAFT: u8 = 45;
/// The first version whose squad starts in pairs by turn order.
const SPREAD: u8 = 40;
/// The first version that names who works below, and whose opening takes nobody (ADR 0054).
const CHANGED: u8 = 37;
/// The first recording whose patrols can use what the Bureau shared (ADR 0016).
const GIFTS: u8 = 39;
/// The raid on the office joined the standalone cases.
const OFFICE_RAID: u8 = 42;
/// The first version to record what is on the belt.
const BELTS: u8 = 33;
/// The first version to record what is on the back.
const BACKPACKS: u8 = 44;
/// The first version whose patrols have a name.
const NAMED: u8 = 36;
/// The first version whose dead drop their gear.
const SALVAGE: u8 = 35;
/// The first version that can field an agent with muscle grafts.
const GRAFTS: u8 = 38;
#[derive(Serialize, Deserialize)]
#[serde(remote = "TrialKind", rename_all = "snake_case")]
enum TrialKindDef {
    EastWard,
    LastTram,
    DryLedger,
}
#[derive(Serialize, Deserialize)]
struct RecordedTrial(#[serde(with = "TrialKindDef")] TrialKind);

#[derive(Serialize, Deserialize)]
#[serde(remote = "TrialOrder", rename_all = "snake_case")]
enum TrialOrderDef {
    Collect,
    Return,
    Transmit,
    Extract,
    SendList,
}
#[derive(Serialize, Deserialize)]
#[serde(remote = "Disclosure", rename_all = "snake_case")]
enum DisclosureDef {
    Suppress,
    Selective,
    Publish,
}

/// Standalone studies share the battle UI and replay log, outside campaign saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Study {
    Stoker,
    LargeStoker,
    Bulwark,
    Vatborn,
    Borer,
    Husk,
    Murmuration,
    Orchard,
    OrchardSearch,
    Founders,
    Office,
}

impl Study {
    pub const ALL: [Self; 11] = [
        Self::Stoker,
        Self::LargeStoker,
        Self::Bulwark,
        Self::Vatborn,
        Self::Borer,
        Self::Husk,
        Self::Murmuration,
        Self::Orchard,
        Self::OrchardSearch,
        Self::Founders,
        Self::Office,
    ];
    pub(crate) fn start(self) -> SimState {
        match self {
            Self::Orchard => sim::orchard::mission(Party::Four),
            Self::OrchardSearch => sim::orchard::search(Party::Four),
            Self::Founders => sim::orchard::campaign_search(Party::Four),
            Self::Office => sim::office::mission(sim::office::SEED),
            Self::Bulwark => sim::battle::bulwark_study(),
            Self::Vatborn => sim::battle::vatborn_study(),
            Self::Borer => sim::battle::borer_study(),
            Self::Husk => sim::battle::husk_study(),
            Self::Murmuration => sim::battle::murmuration_study(),
            Self::Stoker => sim::battle::stoker_study(),
            Self::LargeStoker => sim::battle::large_stoker_study(),
        }
    }
    /// Recordings from before ADR 0054 keep the party that lost Tomas, and searches recorded
    /// before the lift shutters were solid keep their open cell.
    fn replay(self, layout: &Layout, party: Party) -> SimState {
        let open = party == Party::Six && !layout.lift_shutters;
        let state = match self {
            Self::OrchardSearch if open => sim::orchard::unguarded_search(),
            Self::Founders if open => sim::orchard::unguarded_campaign_search(),
            Self::Orchard => sim::orchard::mission(party),
            Self::OrchardSearch => sim::orchard::search(party),
            Self::Founders => sim::orchard::campaign_search(party),
            _ => self.start(),
        };
        layout.apply_rules(state)
    }
    /// The name in a recording. The unmarked names belong to the party of six.
    fn site(self, party: Party) -> &'static str {
        match (self, party) {
            (Self::Orchard, Party::Six) => "orchard",
            (Self::OrchardSearch, Party::Six) => "orchard-search",
            (Self::Founders, Party::Six) => "orchard-founders",
            (Self::Orchard, Party::Four) => "orchard-four",
            (Self::OrchardSearch, Party::Four) => "orchard-four-search",
            (Self::Founders, Party::Four) => "orchard-four-founders",
            (Self::Bulwark, _) => "bulwark",
            (Self::Office, _) => "office",
            (Self::Vatborn, _) => "vatborn",
            (Self::Borer, _) => "borer",
            (Self::Husk, _) => "husk",
            (Self::Murmuration, _) => "murmuration",
            (Self::Stoker | Self::LargeStoker, _) => "stoker",
        }
    }
    fn from_site(site: &str, large_stoker: bool) -> Option<(Self, Party)> {
        Some(match site {
            "orchard" => (Self::Orchard, Party::Six),
            "orchard-search" => (Self::OrchardSearch, Party::Six),
            "orchard-founders" => (Self::Founders, Party::Six),
            "orchard-four" => (Self::Orchard, Party::Four),
            "orchard-four-search" => (Self::OrchardSearch, Party::Four),
            "orchard-four-founders" => (Self::Founders, Party::Four),
            "bulwark" => (Self::Bulwark, Party::Four),
            "office" => (Self::Office, Party::Four),
            "vatborn" => (Self::Vatborn, Party::Four),
            "borer" => (Self::Borer, Party::Four),
            "husk" => (Self::Husk, Party::Four),
            "murmuration" => (Self::Murmuration, Party::Four),
            "stoker" if large_stoker => (Self::LargeStoker, Party::Four),
            "stoker" => (Self::Stoker, Party::Four),
            _ => return None,
        })
    }
    /// The `--section` name for a standalone study, if the command line can launch it.
    pub fn from_section(name: &str) -> Option<Self> {
        Some(match name {
            "stoker" => Self::Stoker,
            "stoker-large" => Self::LargeStoker,
            "vatborn" => Self::Vatborn,
            "borer" => Self::Borer,
            "husk" => Self::Husk,
            "murmuration" => Self::Murmuration,
            "office" => Self::Office,
            "bulwark" => Self::Bulwark,
            "orchard" => Self::Orchard,
            _ => return None,
        })
    }
    fn seed(self) -> u64 {
        match self {
            Self::Orchard | Self::OrchardSearch | Self::Founders => sim::orchard::SEED,
            Self::Office => sim::office::SEED,
            Self::Bulwark => sim::battle::BULWARK_SEED,
            Self::Vatborn => sim::battle::VATBORN_SEED,
            Self::Borer => sim::battle::BORER_SEED,
            Self::Husk => sim::battle::HUSK_SEED,
            Self::Murmuration => sim::battle::MURMURATION_SEED,
            _ => sim::battle::STUDY_SEED,
        }
    }
}

/// Slot order and room sockets are defined by the piece version. Preserve
/// installed controls separately so a wiring change cannot silently replay.
#[derive(Serialize, Deserialize, PartialEq)]
pub(crate) struct Layout {
    #[serde(default)]
    charter: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    breaches: Vec<(u16, u16, u8)>,
    /// The Morning Shift search closes the dead lift with solid shutters.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    lift_shutters: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ward_patient: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shift_brief: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    okoro_lead: Option<bool>,
    /// Who walks the gallery in Two Taps and The Third Shift. None for Tomas. Since v37.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    changed: Option<u8>,
    // Keep the rule set per attempt when an older journal is saved again.
    #[serde(default)]
    prone_landings: bool,
    #[serde(default)]
    haymakers: bool,
    #[serde(default)]
    pub(crate) amphibious_silt: bool,
    #[serde(default)]
    persistent_exits: bool,
    /// People hide, and armed enemies pick covered positions (ADR 0003, 0025).
    #[serde(default)]
    uses_cover: bool,
    /// People run out through a hazard, and a fleeing crowd draws scrutiny (ADR 0028).
    #[serde(default)]
    counts_unrest: bool,
    /// Furniture and glass break easily, and raised floors fall (ADR 0055). Since version 41.
    #[serde(default)]
    collapses: bool,
    /// Oil, gas leaks and sprinklers (ADR 0010, 0026). Since version 46.
    #[serde(default)]
    spills: bool,
    /// People wait behind others leaving by the same exit (ADR 0025).
    #[serde(default)]
    queues_at_exits: bool,
    /// Agents burn like civilians, and evacuation orders work diagonally (ADR 0028).
    #[serde(default)]
    even_rescue: bool,
    /// People on a patrol strike as often as their AP allows, and more lightly (ADR 0003).
    #[serde(default)]
    lighter_blows: bool,
    /// Confirmed in-sight area harm counts as deliberate (ADR 0028).
    #[serde(default)]
    deliberate_area: bool,
    #[serde(default)]
    civilian_health: bool,
    #[serde(default)]
    pub(crate) extraction: bool,
    #[serde(default)]
    pub(crate) survivor: Option<u64>,
    version: u8,
    #[serde(default = "legacy_levels")]
    levels: u8,
    city_seed: u64,
    rooms: Option<[String; 4]>,
    fixtures: Vec<((u16, u16, u8), String)>,
}
fn legacy_levels() -> u8 {
    2
}

impl Layout {
    pub(crate) fn charter_rules_enabled(&self) -> bool {
        self.charter != 0
    }
    pub(crate) fn legacy(&self) -> bool {
        self.version == 1
    }
    pub(crate) fn start(&self, plan: MissionPlan) -> SimState {
        let state = if plan.is_opening() && !self.lift_shutters {
            plan.start_unguarded_opening()
        } else if plan.is_opening()
            || plan.raid.is_some()
            || plan.early_ward.is_some()
            || plan.two_taps.is_some()
            || plan.third_shift.is_some()
        {
            plan.start()
        } else if self.legacy() {
            plan.start_legacy()
        } else if self.version == 2 {
            plan.start_layout_two()
        } else if !self.persistent_exits {
            plan.start_with_legacy_exits()
        } else {
            plan.start()
        };
        self.apply_rules(state)
    }
    pub(crate) fn impact_rules(&self) -> ImpactRules {
        if self.haymakers {
            ImpactRules::Current
        } else if self.prone_landings {
            ImpactRules::TwoTileFling
        } else {
            ImpactRules::Original
        }
    }
    pub(crate) fn apply_rules(&self, state: SimState) -> SimState {
        let holes: Vec<_> = self
            .breaches
            .iter()
            .map(|&(x, y, z)| sim::grid::GridPos { x, y, z })
            .collect();
        let state = state.with_charter(self.charter, &holes);
        RuleFlags {
            impact_rules: self.impact_rules(),
            amphibious_silt: self.amphibious_silt,
            persistent_exits: self.persistent_exits,
            uses_cover: self.uses_cover,
            counts_unrest: self.counts_unrest,
            collapses: self.collapses,
            spills: self.spills,
            queues_at_exits: self.queues_at_exits,
            even_rescue: self.even_rescue,
            lighter_blows: self.lighter_blows,
            deliberate_area: self.deliberate_area,
            health: self.civilian_health,
            extraction: self.extraction,
            survivor: self.survivor.map(sim::soldiers::SoldierId),
        }
        .apply(state)
    }
    pub(crate) fn capture(city_seed: u64, start: &SimState) -> Self {
        use sim::grid::Fixture;
        let grid = start.grid();
        let fixtures = grid
            .fixtures()
            .iter()
            .map(|&(p, f)| {
                let name = match f {
                    Fixture::Device(d) => format!("device-{d:?}"),
                    Fixture::Door => "shutter".into(),
                    Fixture::Console { door } => {
                        format!("console-{}-{}-{}", door.x, door.y, door.z)
                    }
                    Fixture::Lift => "lift".into(),
                    Fixture::Vent => "vent".into(),
                };
                ((p.x, p.y, p.z), name)
            })
            .collect();
        let rules = start
            .battle()
            .map_or(ImpactRules::Current, |b| b.impact_rules());
        let search = start.battle().and_then(|b| b.objective().search());
        Self {
            charter: start.charter_rules(),
            breaches: if start.charter_rules() == 0 {
                vec![]
            } else {
                start.breaches().iter().map(|p| (p.x, p.y, p.z)).collect()
            },
            lift_shutters: search.is_some() && sim::orchard::shuttered(grid),
            prone_landings: rules != ImpactRules::Original,
            haymakers: rules == ImpactRules::Current,
            amphibious_silt: start.amphibious_silt(),
            ward_patient: start
                .battle()
                .and_then(|b| b.early_ward())
                .map(|w| w.returnee.code()),
            shift_brief: start
                .battle()
                .and_then(|b| b.third_shift())
                .map(|s| s.brief.code()),
            okoro_lead: start
                .battle()
                .and_then(|b| b.two_taps())
                .map(|t| t.lead == sim::battle::taps::Lead::Okoro),
            changed: start
                .battle()
                .and_then(|b| {
                    let below = b.third_shift().map(|s| s.who);
                    b.two_taps().map(|t| t.who).or(below)
                })
                .and_then(Changed::code),
            persistent_exits: start.persistent_exits(),
            uses_cover: start.battle().is_some_and(|b| b.uses_cover()),
            counts_unrest: start.battle().is_some_and(|b| b.counts_unrest()),
            collapses: grid.collapses(),
            spills: grid.spills(),
            queues_at_exits: start.battle().is_some_and(|b| b.queues_at_exits()),
            even_rescue: start.battle().is_some_and(|b| b.even_rescue()),
            lighter_blows: start.battle().is_some_and(|b| b.lighter_blows()),
            deliberate_area: start.battle().is_some_and(|b| b.deliberate_area()),
            civilian_health: start.civilian_health(),
            extraction: start.battle().is_some_and(|b| b.extraction_enabled()),
            survivor: start.battle().and_then(|b| b.survivor()).map(|id| id.0),
            version: grid.layout_version(),
            levels: grid.dims().2,
            city_seed,
            rooms: grid.rooms(),
            fixtures,
        }
    }
}

/// The camera studies and standalone playtests use identical dispatches.
/// These never spend a day or write a campaign journal.
pub fn sections() -> impl Iterator<Item = (&'static str, MissionPlan)> {
    use sim::{
        objectives::Task,
        sites::{Area::*, Building, Wing},
    };
    [
        ("senate", Assembly, Wing::Front, Task::Evacuation),
        ("amarant", Glasshouse, Wing::Front, Task::Investigation),
        ("caisson", Tunnels, Wing::Front, Task::Rescue),
        ("residence", Residence, Wing::Front, Task::Infiltration),
        ("market", Market, Wing::Service, Task::Containment),
        ("excavation", Excavation, Wing::Front, Task::Investigation),
        ("pax", Glasshouse, Wing::Front, Task::Evacuation),
        ("patrol", Plaza, Wing::Front, Task::Investigation),
    ]
    .into_iter()
    .map(|(name, area, wing, task)| {
        let location = Building::all()
            .flat_map(Building::locations)
            .find(|s| s.area() == area && s.wing() == wing)
            .expect("playtest site");
        let mut plan = preview(location, task);
        if name == "pax" {
            plan.team = Some(sim::sites::PAX);
        }
        if name == "patrol" {
            // Late in a campaign, in a district the sleeper has reached (ADR 0021, 0022).
            plan.issue = Some(sim::issue::Issue {
                employer: sim::sites::PAX,
                grade: sim::issue::Grade::Full,
                gifts: sim::issue::Gifts::default(),
            });
            plan.crew = Some(sim::crews::Crew::OldGarrison);
            plan.breach = true;
            plan.conditions = Some(sim::pressure::Conditions {
                spread: sim::pressure::INFILTRATED,
                ..Default::default()
            });
        }
        (name, plan)
    })
}

/// One dispatch per functional area, in registry order for the capture tour.
pub fn areas() -> impl Iterator<Item = MissionPlan> {
    use sim::{
        objectives::Task::*,
        sites::{Building, Wing},
    };
    let mut seen = std::collections::BTreeSet::new();
    Building::all()
        .flat_map(Building::locations)
        .filter(move |s| s.wing() == Wing::Front && seen.insert(s.area()))
        .enumerate()
        .map(|(i, site)| {
            preview(
                site,
                [
                    Evacuation,
                    Investigation,
                    Rescue,
                    Containment,
                    Combat,
                    Infiltration,
                ][i % 6],
            )
        })
}

/// A new squad with the old issue, which these trials keep (ADR 0024): a carbine, a knife and
/// a baton, with no armour.
fn trial_squad() -> Option<sim::soldiers::Lineup> {
    let (campaign, _) = sim::city::Campaign::prototype();
    let lineup = campaign.roster().lineup(campaign.day());
    lineup.map(sim::soldiers::Lineup::pre_loadouts)
}

/// Standalone service concourse with a replacement squad and the manifest lead.
pub fn two_taps() -> MissionPlan {
    let mut mission = preview(
        sim::sites::Location::CONCOURSE,
        sim::objectives::Task::Evacuation,
    );
    mission.two_taps = Some(sim::battle::taps::Lead::Manifest);
    mission.lineup = trial_squad();
    mission
}

/// Try the pursuit without the ledger or the shortcut.
pub fn third_shift() -> MissionPlan {
    let mut mission = preview(sim::sites::Location::B42, sim::objectives::Task::Rescue);
    mission.third_shift = Some(sim::battle::shift::Brief::PURSUIT);
    mission.lineup = trial_squad();
    mission
}

pub fn early_ward() -> MissionPlan {
    let mut mission = preview(
        sim::sites::Location::EAST_WARD,
        sim::objectives::Task::Evacuation,
    );
    mission.early_ward = Some(sim::battle::early_ward::Returnee::Das);
    mission.lineup = trial_squad();
    mission
}

fn preview(location: sim::sites::Location, task: sim::objectives::Task) -> MissionPlan {
    use sim::results::{MissionContext, Stance};
    let host = location.building();
    let ward = sim::city::prototype_districts()
        .into_iter()
        .find(|d| d.id == host.district())
        .expect("site district");
    MissionPlan {
        opening: None,
        changed: Changed::cast(sim::city::PROTOTYPE_SEED),
        response: sim::city::ResponseRules::CURRENT,
        early_ward: None,
        third_shift: None,
        two_taps: None,
        contact: None,
        graft: None,
        raid: None,
        stoker: None,
        large_stoker: false,
        conditions: Some(Default::default()),
        issue: None,
        crew: None,
        salvage: false,
        spread: false,
        goods: false,
        breach: false,
        borer: false,
        husk: false,
        murmuration: false,
        aid: Default::default(),
        lineup: None,
        city_seed: sim::city::PROTOTYPE_SEED,
        location,
        task,
        team: None,
        district: ward.id,
        context: MissionContext {
            district_owner: host.owner(ward.owner),
            stance: Stance::Requested,
        },
        heat: 0,
        seed: 17,
    }
}

// Keep the v6 prefix intact. Later versions append fields in recording order.
#[derive(Serialize, Deserialize)]
struct RecordedSoldier(
    u64,
    u8,
    u8,
    u8,
    #[serde(default)] Option<[u8; 3]>, // Quick, Aimed, Guard since v7
    #[serde(default)] Option<[u8; 4]>, // Quickdraw, Sentinel, Medic, Usher since v9
    #[serde(default)] Option<u8>,      // Spotter since v10
    #[serde(default)] Option<[u8; 2]>, // Deadeye, Anatomist since v12
    #[serde(default)] Option<u8>,      // Reflex since v17
    // Main, secondary and armour since v29, and two belt items since v33 and a
    // backpack since v43. None for the standard issue.
    #[serde(default, skip_serializing_if = "Option::is_none")] Option<Vec<String>>,
);

#[derive(Clone, Serialize, Deserialize)]
struct RecordedRaid {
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
    fn defence(&self) -> Option<sim::office::Defence> {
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
struct RecordedIssue {
    employer: u8,
    grade: RecordedGrade,
    /// Project numbers the employer got from the Bureau. Since v36.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    gifts: Vec<String>,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RecordedGrade {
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
        }
    }
}

/// One thing that an ally arranged for a mission.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Arranged {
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

    fn aid(list: &[Self]) -> sim::city::Aid {
        sim::city::Aid {
            officers: list.contains(&Self::Officers),
            emptied: list.contains(&Self::Emptied),
            marked: list.contains(&Self::Marked),
            dry: list.contains(&Self::Dry),
            vatborn: list.contains(&Self::Vatborn),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Header {
    /// Who equipped the patrol (ADR 0022). Since v32.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    issue: Option<RecordedIssue>,
    /// The gang or private force on the patrol (ADR 0053), by its fixed name. Since v36.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    crew: Option<String>,
    /// The Bureau's own office as raiders found it (ADR 0017). Since v38.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raid: Option<RecordedRaid>,
    /// Whether the dead drop their gear (ADR 0024). Since v35.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    salvage: bool,
    /// Whether the squad starts in pairs by turn order (ADR 0037). Since v40.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    spread: bool,
    /// Whether the Ferrymen come for a crate (ADR 0053). Since v48.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    goods: bool,
    /// Whether the Old Garrison brings a breaching charge (ADR 0053). Since v50.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    breach: bool,
    /// Whether a Borer takes the place of one of the patrol (ADR 0059). Since v55.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    borer: bool,
    /// The same for a Husk (ADR 0060). Since v57.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    husk: bool,
    /// The same for a Murmuration (ADR 0061). Since v63.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    murmuration: bool,
    /// What allies arranged (ADR 0057), by name. Since v53.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    aid: Vec<Arranged>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reserved: Option<[bool; 2]>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    large_stoker: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    vatborn_escape: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    bulwark_breach: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stoker_known: Option<bool>,
    #[serde(default)]
    east_ward: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trial: Option<RecordedTrial>,
    #[serde(default)]
    conditions: Option<(u8, u8)>,
    #[serde(default)]
    squad: Option<Vec<RecordedSoldier>>,
    /// Finished research the squad was briefed on, by project number. Since v30.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    research: Vec<String>,
    /// Agents with muscle grafts, by number. Since v38.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    grafted: Vec<u64>,
    /// Fielded agents with a second uncanny slot, since v57.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    veterans: Vec<u64>,
    /// Qualifying missions by Veteran ID, omitting zero counts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    endurance: Vec<(u64, u8)>,
    /// Counts towards the second set of knacks, in squad order. Since v45.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fieldcraft: Option<Vec<[u8; 7]>>,
    /// The same for the third set. Since v47.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    streetcraft: Option<Vec<[u8; 8]>>,
    /// Individual counts and flags for each pair of seats, since v51.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    talents: Option<(Vec<[u8; 28]>, [u8; 15])>,
    /// Credit towards the next point of Reflex, in squad order. Since v56.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reflexes: Option<Vec<u8>>,
    /// Keep fixed AP and team-wide press credit on resumed Reflex-era attempts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    legacy_growth: bool,
    /// Keep the original uncanny deeds on resumed Veteran-era attempts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    legacy_uncanny: bool,
    layout: Option<Layout>,
    version: u8,
    #[serde(default)]
    site: Option<String>,
    #[serde(default)]
    task: Option<String>,
    #[serde(default)]
    team: Option<u8>,
    owner: u8,
    heat: u32,
    seed: u64,
    start_hash: u64,
}

// Remote derives keep serialization out of sim and check the command schema against
// the real Rust types, including exhaustiveness when a command variant is added.
#[derive(Serialize, Deserialize)]
#[serde(remote = "UnitId")]
struct UnitIdDef(u16);

#[derive(Serialize, Deserialize)]
#[serde(remote = "CivilianId")]
struct CivilianIdDef(u16);

#[derive(Serialize, Deserialize)]
#[serde(remote = "GridPos")]
struct GridPosDef {
    x: u16,
    y: u16,
    z: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Facing", rename_all = "snake_case")]
enum FacingDef {
    All,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

use sim::battle::taps::Order as PassageOrder;
#[derive(Serialize, Deserialize)]
#[serde(remote = "PassageOrder", rename_all = "snake_case")]
enum PassageOrderDef {
    Follow,
    Copy,
    Hold,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Command", rename_all = "snake_case")]
enum CommandDef {
    Talent {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "knack_key")]
        knack: sim::soldiers::Knack,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        choice: u8,
    },
    Passage {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "PassageOrderDef")]
        order: PassageOrder,
    },
    CarryAgent {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    SetDownAgent {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Extract {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Secure {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Abandon {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    #[serde(alias = "ward")]
    Trial {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "TrialOrderDef")]
        order: TrialOrder,
    },
    #[serde(alias = "file_ward")]
    FileTrial(#[serde(with = "DisclosureDef")] Disclosure),
    Shove {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    ShootRail {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        deck: GridPos,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    BreakRail {
        #[serde(with = "GridPosDef")]
        deck: GridPos,
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Drop {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    TerrainShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },

    PullCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    CarryCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    SetDownCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    SubdueCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    RestrainCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    StabiliseCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    Stabilise {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Interact {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Move {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Attack {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Subdue {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Restrain {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    QuickShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    AimedShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    SidearmShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Watch {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Kneel {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Stand {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    // Keep old journals reproducible, including mixed sessions resumed today.
    #[serde(rename = "shoot")]
    LegacyShoot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    ShootPart {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    #[serde(rename = "shoot_exposure")]
    Shoot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    AttackPart {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Delay {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Turn {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "FacingDef")]
        facing: Facing,
    },
    Evacuate {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    Ignite {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    KnockDown {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    EndTurn,
    Throw {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    PlaceCharge {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Stim {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    LiftGoods {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    LowerGoods {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Take {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "item_key")]
        item: sim::equipment::Item,
    },
    Heal {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    HealCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    DelayAfter {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        after: UnitId,
    },
    Swap {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Judo {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Climb {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Swoop {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Shelter {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    LeadPress {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    Toss {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "belt_key")]
        item: sim::equipment::Belt,
    },
    Hail {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Reload {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Dose {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Gag {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    PlaceShaped {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Fly {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    ShootDrone {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        owner: UnitId,
    },
    Chalk {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Stun {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    TurnKey {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "FlowDef")]
        flow: sim::grid::Flow,
    },
    PlaceKeystone {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "StoreyDef")]
        storey: sim::grid::Storey,
    },
    Seal {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Project {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    PlayLitany {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    PlaceHomeCharge {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Cut {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Leap {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "sim::grid::Flow", rename_all = "snake_case")]
enum FlowDef {
    Flood,
    Drain,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "sim::grid::Storey", rename_all = "snake_case")]
enum StoreyDef {
    Above,
    Below,
}

/// A belt item is recorded by the fixed name it has in the first slot.
mod belt_key {
    use serde::{Deserializer, Serializer, de::Error};
    use sim::equipment::{Belt, Item, Pouch};

    pub fn serialize<S: Serializer>(item: &Belt, to: S) -> Result<S::Ok, S::Error> {
        super::item_key::serialize(&Item::Belt(Pouch::First, *item), to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Belt, D::Error> {
        match super::item_key::deserialize(from)? {
            Item::Belt(_, item) => Ok(item),
            _ => Err(D::Error::custom("not a belt item")),
        }
    }
}

mod knack_key {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use sim::soldiers::Knack;
    pub fn serialize<S: Serializer>(k: &Knack, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(*k as u8)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Knack, D::Error> {
        let i = u8::deserialize(d)?;
        Knack::ALL
            .get(usize::from(i))
            .copied()
            .ok_or_else(|| D::Error::custom("unknown knack"))
    }
}
/// Gear is recorded by its fixed name.
mod item_key {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use sim::equipment::Item;

    pub fn serialize<S: Serializer>(item: &Item, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(item.key())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Item, D::Error> {
        let key = String::deserialize(from)?;
        Item::from_key(&key).ok_or_else(|| D::Error::custom("unknown equipment"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Entry(#[serde(with = "CommandDef")] pub Command);

pub(crate) struct Recorder {
    directory: PathBuf,
    header: Option<Header>,
    file: Option<File>,
    last_hash: Option<u64>,
}

impl Recorder {
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            header: None,
            file: None,
            last_hash: None,
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.finish();
    }
}

impl Recorder {
    pub(crate) fn set_study(&mut self, study: Study, party: Party, start: &SimState) {
        self.header = Some(Header {
            issue: None,
            crew: None,
            raid: None,
            salvage: false,
            spread: false,
            goods: false,
            breach: false,
            borer: false,
            husk: false,
            murmuration: false,
            aid: Vec::new(),
            east_ward: false,
            trial: None,
            vatborn_escape: false,
            bulwark_breach: false,
            large_stoker: study == Study::LargeStoker,
            stoker_known: None,
            conditions: None,
            squad: None,
            research: Vec::new(),
            grafted: Vec::new(),
            veterans: Vec::new(),
            endurance: Vec::new(),
            fieldcraft: None,
            streetcraft: None,
            talents: None,
            legacy_growth: false,
            legacy_uncanny: false,
            reflexes: None,
            layout: Some(Layout::capture(0, start)),
            reserved: None,
            version: VERSION,
            site: Some(study.site(party).into()),
            task: None,
            team: None,
            owner: 0,
            heat: 0,
            seed: study.seed(),
            start_hash: state_hash(start),
        });
    }

    pub(crate) fn set_mission(&mut self, mission: MissionPlan, start: &SimState) {
        if let Some(party) = mission.opening {
            self.set_study(Study::Founders, party, start);
            return;
        }
        let trial = start
            .battle()
            .and_then(|b| b.trial())
            .map(|t| RecordedTrial(t.kind()));
        self.header = Some(Header {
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
            east_ward: false,
            vatborn_escape: mission.graft == Some(sim::city::Graft::Vatborn),
            bulwark_breach: mission.graft == Some(sim::city::Graft::Bulwark),
            large_stoker: mission.large_stoker,
            stoker_known: mission
                .stoker
                .map(|s| s == sim::city::StokerIntel::Catalogued),
            conditions: mission.conditions.map(|c| (c.secrecy, c.spread)),
            squad: mission.lineup.map(|l| {
                l.members()
                    .enumerate()
                    .map(|(i, s)| {
                        let p = s.proficiency;
                        RecordedSoldier(
                            s.id.0,
                            s.aim,
                            s.toughness,
                            s.credit,
                            l.tracks_proficiency()
                                .then_some([p.quick, p.aimed, p.guard]),
                            l.tracks_knacks().then(|| {
                                std::array::from_fn(|i| {
                                    s.knacks.count(sim::soldiers::Knack::ALL[i])
                                })
                            }),
                            l.tracks_spotting()
                                .then(|| s.knacks.count(sim::soldiers::Knack::Spotter)),
                            l.tracks_specialists().then(|| {
                                use sim::soldiers::Knack::{Anatomist, Deadeye};
                                [s.knacks.count(Deadeye), s.knacks.count(Anatomist)]
                            }),
                            Some(s.reflex),
                            l.loadout(UnitId(i as u16 + 1))
                                .map(|kit| kit.items().map(|item| item.key().into()).into()),
                        )
                    })
                    .collect()
            }),
            research: mission.lineup.map_or_else(Vec::new, |l| {
                let taught = l.briefing().projects();
                taught.map(|p| p.code().into()).collect()
            }),
            endurance: mission
                .lineup
                .into_iter()
                .flat_map(sim::soldiers::Lineup::members)
                .filter(|s| s.endurance.returns() != 0)
                .map(|s| (s.id.0, s.endurance.returns()))
                .collect(),
            veterans: mission
                .lineup
                .filter(|l| l.tracks_veterans())
                .into_iter()
                .flat_map(sim::soldiers::Lineup::members)
                .filter(|s| s.knacks.uncanny_cap() > sim::soldiers::UNCANNY_CAP)
                .map(|s| s.id.0)
                .collect(),
            grafted: (mission.lineup.into_iter())
                .flat_map(sim::soldiers::Lineup::members)
                .filter(|s| s.grafted)
                .map(|s| s.id.0)
                .collect(),
            fieldcraft: (mission.lineup).filter(|l| l.tracks_fieldcraft()).map(|l| {
                let counts = |s: sim::soldiers::Soldier| {
                    sim::soldiers::Knack::FIELDCRAFT.map(|k| s.knacks.count(k))
                };
                l.members().map(counts).collect()
            }),
            legacy_uncanny: mission
                .lineup
                .is_some_and(|l| l.tracks_veterans() && !l.tracks_uncanny_deeds()),
            legacy_growth: mission
                .lineup
                .is_some_and(|l| l.tracks_reflexes() && !l.tracks_veterans()),
            talents: mission.lineup.filter(|l| l.tracks_talents()).map(|l| {
                let counts = l
                    .members()
                    .map(|s| sim::soldiers::Knack::TALENTS.map(|k| s.knacks.count(k)))
                    .collect();
                (counts, l.pairs())
            }),
            reflexes: (mission.lineup)
                .filter(|l| l.tracks_reflexes())
                .map(|l| l.members().map(|s| s.reflex_credit).collect()),
            streetcraft: (mission.lineup)
                .filter(|l| l.tracks_streetcraft())
                .map(|l| {
                    let counts = |s: sim::soldiers::Soldier| {
                        sim::soldiers::Knack::STREETCRAFT.map(|k| s.knacks.count(k))
                    };
                    l.members().map(counts).collect()
                }),
            layout: Some(Layout::capture(mission.city_seed, start)),
            reserved: match mission.response {
                sim::city::ResponseRules::Teams { visitor, host } if trial.is_none() => {
                    Some([visitor, host].map(|c| c == sim::factions::Cooperation::Reserved))
                }
                _ => None,
            },
            version: match mission.response {
                _ if trial.is_some() => VERSION,
                sim::city::ResponseRules::Original => 19,
                sim::city::ResponseRules::Coverage => 20,
                sim::city::ResponseRules::Teams { .. } => VERSION,
            },
            trial,
            site: Some(mission.location.key()),
            task: Some(mission.task.name().into()),
            team: mission.team.map(|f| f.0),
            owner: mission.context.district_owner.0,
            seed: mission.seed,
            heat: mission.heat,
            start_hash: state_hash(start),
        });
    }

    pub(crate) fn note_hash(&mut self, hash: u64) {
        self.last_hash = Some(hash);
    }

    fn finish(&mut self) {
        if let (Some(file), Some(hash)) = (self.file.as_mut(), self.last_hash)
            && let Err(error) = write_line(file, &serde_json::json!({ "end_hash": hash }))
        {
            bevy::log::warn!("Playtest recording trailer stopped: {error}");
        }
        self.file = None;
        self.last_hash = None;
    }

    pub(crate) fn restart(&mut self) {
        self.finish();
        if let Some(header) = &self.header {
            match create_recording(&self.directory, header) {
                Ok((path, file)) => {
                    bevy::log::info!("Recording playtest to {}", path.display());
                    self.file = Some(file);
                }
                Err(error) => bevy::log::warn!("Could not start playtest recording: {error}"),
            }
        }
    }

    /// Write before applying the command so a simulation panic still leaves its input.
    pub(crate) fn append(&mut self, command: Command) {
        if let Some(file) = self.file.as_mut()
            && let Err(error) = write_line(file, &Entry(command))
        {
            self.file = None;
            bevy::log::warn!("Playtest recording stopped: {error}");
        }
    }
}

fn create_recording(directory: &Path, header: &Header) -> io::Result<(PathBuf, File)> {
    fs::create_dir_all(directory)?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut suffix = 0u64;
    loop {
        let path = directory.join(format!("{timestamp}-{suffix}.jsonl"));
        match File::create_new(&path) {
            Ok(mut file) => {
                write_line(&mut file, header)?;
                return Ok((path, file));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => suffix += 1,
            Err(error) => return Err(error),
        }
    }
}

fn write_line(file: &mut File, value: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    file.write_all(&line)
}

/// Replay a battle recording using its site and the current rules.
pub fn replay_file(path: &Path) -> io::Result<SimState> {
    read_recording(BufReader::new(File::open(path)?), |_| {})
}

pub(crate) struct TrialStart {
    pub amphibious_silt: bool,
    pub impact_rules: ImpactRules,
    pub commands: Vec<Command>,
    /// Civilians hide with no way out, and armed patrols use cover (ADR 0003, 0025).
    pub uses_cover: bool,
    /// People run out through a hazard, and who fled draws scrutiny (ADR 0028).
    pub counts_unrest: bool,
    /// Raised floors fall, and furniture and glass break easily (ADR 0055).
    pub collapses: bool,
    /// Oil slows and burns, damaged gas lines leak, and sprinklers work (ADR 0010, 0026).
    pub spills: bool,
    /// People wait behind others leaving by the same exit (ADR 0025).
    pub queues_at_exits: bool,
    /// Agents burn like civilians, and evacuation orders work diagonally (ADR 0028).
    pub even_rescue: bool,
    /// People on a patrol strike as often as their AP allows, and more lightly (ADR 0003).
    pub lighter_blows: bool,
    /// Confirmed in-sight area harm counts as deliberate (ADR 0028).
    pub deliberate_area: bool,
    pub health: bool,
    pub extraction: bool,
    /// People commit to one exit (ADR 0025).
    pub persistent_exits: bool,
}
impl TrialStart {
    pub fn fresh(kind: TrialKind) -> Self {
        Self {
            impact_rules: ImpactRules::Current,
            amphibious_silt: true,
            commands: vec![],
            uses_cover: true,
            counts_unrest: true,
            collapses: true,
            spills: true,
            queues_at_exits: true,
            even_rescue: true,
            lighter_blows: true,
            deliberate_area: true,
            health: true,
            extraction: kind == TrialKind::LastTram,
            persistent_exits: true,
        }
    }
    pub(crate) fn apply_rules(&self, state: SimState) -> SimState {
        RuleFlags {
            impact_rules: self.impact_rules,
            amphibious_silt: self.amphibious_silt,
            persistent_exits: self.persistent_exits,
            uses_cover: self.uses_cover,
            counts_unrest: self.counts_unrest,
            collapses: self.collapses,
            spills: self.spills,
            queues_at_exits: self.queues_at_exits,
            even_rescue: self.even_rescue,
            lighter_blows: self.lighter_blows,
            deliberate_area: self.deliberate_area,
            health: self.health,
            extraction: self.extraction,
            survivor: None,
        }
        .apply(state)
    }
}

struct RuleFlags {
    impact_rules: ImpactRules,
    amphibious_silt: bool,
    persistent_exits: bool,
    uses_cover: bool,
    counts_unrest: bool,
    collapses: bool,
    spills: bool,
    queues_at_exits: bool,
    even_rescue: bool,
    lighter_blows: bool,
    deliberate_area: bool,
    health: bool,
    extraction: bool,
    survivor: Option<sim::soldiers::SoldierId>,
}
impl RuleFlags {
    fn apply(self, state: SimState) -> SimState {
        let state = state
            .with_impact_rules(self.impact_rules)
            .with_amphibious_silt(self.amphibious_silt);
        // Orchard Row used the first exit rule until its crowd joined the later missions.
        let state = if self.persistent_exits {
            state
        } else {
            state.without_persistent_exits()
        };
        let state = if self.uses_cover {
            state
        } else {
            state.without_cover_seeking()
        };
        let state = if self.counts_unrest {
            state
        } else {
            state.without_unrest()
        };
        let state = if self.collapses {
            state
        } else {
            state.without_collapse()
        };
        let state = if self.spills {
            state
        } else {
            state.without_spills()
        };
        let state = if self.queues_at_exits {
            state
        } else {
            state.without_exit_queues()
        };
        let state = if self.even_rescue {
            state
        } else {
            state.without_even_rescue()
        };
        let state = if self.lighter_blows {
            state
        } else {
            state.without_lighter_blows()
        };
        let state = if self.deliberate_area {
            state
        } else {
            state.without_deliberate_area()
        };
        if self.extraction {
            state.with_extraction(self.survivor)
        } else if self.health {
            state
        } else {
            state.with_legacy_injuries()
        }
    }
}
pub(crate) fn trial_commands(
    reader: impl BufRead,
    kind: TrialKind,
    expected: Option<u64>,
) -> io::Result<TrialStart> {
    let mut commands = Vec::new();
    let state = read_recording(reader, |cmd| commands.push(cmd))?;
    if state.battle().and_then(|b| b.trial()).map(|t| t.kind()) != Some(kind) {
        return Err(io::Error::other("recording belongs to another mission"));
    }
    if expected.is_some_and(|hash| {
        state_hash(&state) != hash && sim::replay::pre_price_state_hash(&state) != hash
    }) {
        return Err(io::Error::other(
            "checkpoint no longer reaches its decision",
        ));
    }
    Ok(TrialStart {
        amphibious_silt: state.amphibious_silt(),
        impact_rules: state
            .battle()
            .map_or(ImpactRules::Current, |b| b.impact_rules()),
        commands,
        uses_cover: state.battle().is_some_and(|b| b.uses_cover()),
        counts_unrest: state.battle().is_some_and(|b| b.counts_unrest()),
        collapses: state.grid().collapses(),
        spills: state.grid().spills(),
        queues_at_exits: state.battle().is_some_and(|b| b.queues_at_exits()),
        even_rescue: state.battle().is_some_and(|b| b.even_rescue()),
        lighter_blows: state.battle().is_some_and(|b| b.lighter_blows()),
        deliberate_area: state.battle().is_some_and(|b| b.deliberate_area()),
        health: state.civilian_health(),
        extraction: state.battle().is_some_and(|b| b.extraction_enabled()),
        persistent_exits: state.persistent_exits(),
    })
}

/// Replay lines and command counts above these are refused before they are applied.
const MAX_REPLAY_LINE: usize = 1024 * 1024;
const MAX_REPLAY_COMMANDS: usize = 100_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EndHash {
    end_hash: u64,
}

fn read_capped(reader: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<()> {
    line.clear();
    reader
        .take((MAX_REPLAY_LINE as u64) + 1)
        .read_until(b'\n', line)?;
    if line.len() > MAX_REPLAY_LINE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "replay line is too long",
        ));
    }
    Ok(())
}

fn read_recording(
    mut reader: impl BufRead,
    mut observe: impl FnMut(Command),
) -> io::Result<SimState> {
    let mut line = Vec::new();
    read_capped(&mut reader, &mut line)?;
    if line.len() > MAX_REPLAY_LINE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "replay header is too long",
        ));
    }
    if !line.ends_with(b"\n") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing replay header",
        ));
    }
    let Header {
        issue,
        crew,
        raid,
        salvage,
        spread,
        goods,
        breach,
        borer,
        husk,
        murmuration,
        aid,
        east_ward,
        trial,
        reserved,
        vatborn_escape,
        bulwark_breach,
        large_stoker,
        stoker_known,
        conditions,
        squad,
        research,
        grafted,
        veterans,
        endurance,
        fieldcraft,
        streetcraft,
        talents,
        legacy_growth,
        legacy_uncanny,
        reflexes,
        layout,
        version,
        site,
        task,
        team,
        owner,
        heat,
        seed,
        start_hash,
    } = serde_json::from_slice(&line)?;
    let briefing = research
        .iter()
        .map(|code| sim::projects::Project::from_code(code))
        .collect::<Option<Vec<_>>>()
        .filter(|taught| taught.is_empty() || (version >= 30 && squad.is_some()))
        .map(sim::projects::Briefing::of)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid research"))?;
    let fielded = |id: &u64| squad.iter().flatten().any(|s| s.0 == *id);
    if !grafted.is_empty() && (version < GRAFTS || !grafted.iter().all(fielded)) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid grafts"));
    }
    let members = squad.as_ref().map(Vec::len);
    if fieldcraft
        .as_ref()
        .is_some_and(|all| version < FIELDCRAFT || Some(all.len()) != members)
        || (!endurance.is_empty()
            && endurance.iter().enumerate().any(|(i, &(id, n))| {
                n == 0
                    || !veterans.contains(&id)
                    || endurance[..i].iter().any(|&(other, _)| other == id)
            }))
        || (!veterans.is_empty()
            && (version < VETERANS
                || legacy_growth
                || reflexes.is_none()
                || veterans
                    .iter()
                    .enumerate()
                    .any(|(i, id)| !fielded(id) || veterans[..i].contains(id))))
        || (legacy_growth && reflexes.is_none())
        || (legacy_uncanny && (version < UNCANNY_DEEDS || legacy_growth || reflexes.is_none()))
        || talents.as_ref().is_some_and(|(all, _)| {
            version < TALENTS || streetcraft.is_none() || Some(all.len()) != members
        })
        || reflexes.as_ref().is_some_and(|all| {
            version < REFLEXES || talents.is_none() || Some(all.len()) != members
        })
        || streetcraft.as_ref().is_some_and(|all| {
            version < STREETCRAFT || fieldcraft.is_none() || Some(all.len()) != members
        })
    {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid knacks"));
    }
    let crew = crew
        .map(|key| {
            sim::crews::Crew::from_key(&key)
                .filter(|_| version >= NAMED)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid patrol"))
        })
        .transpose()?;
    let house = site.as_ref() == Some(&sim::sites::Location::OFFICE.key());
    let raid = raid
        .map(|raid| {
            raid.defence()
                .filter(|_| version >= OFFICE_RAID && house && squad.is_some() && trial.is_none())
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid raid"))
        })
        .transpose()?;
    if house && raid.is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing raid on the office",
        ));
    }
    let standalone = site
        .as_deref()
        .and_then(|site| Study::from_site(site, large_stoker));
    let search = matches!(
        standalone,
        Some((Study::OrchardSearch | Study::Founders, _))
    );
    let who = layout.as_ref().and_then(|l| l.changed);
    let changed = Changed::decode(who)
        .filter(|_| {
            who.is_none()
                || version >= CHANGED
                    && layout
                        .as_ref()
                        .is_some_and(|l| l.okoro_lead.is_some() || l.shift_brief.is_some())
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid worker"))?;
    let graft = match (vatborn_escape, bulwark_breach) {
        (false, false) => None,
        (true, false) if version >= 24 => Some(sim::city::Graft::Vatborn),
        (false, true) if version >= 25 && squad.is_some() => Some(sim::city::Graft::Bulwark),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid Amarant incident",
            ));
        }
    };
    if !(1..=VERSION).contains(&version)
        || graft.is_some_and(|kind| {
            trial.is_some()
                || stoker_known.is_some()
                || site.as_deref() != Some(kind.location().key().as_str())
                || task.as_deref() != Some(sim::objectives::Task::Combat.name())
                || owner != sim::prototype_map::BIOTECH_HOUSE.0
                || conditions.is_none()
        })
        || layout.as_ref().is_some_and(|l| {
            l.ward_patient.is_some_and(|code| {
                version < 27
                    || sim::battle::early_ward::Returnee::decode(code).is_none()
                    || graft.is_some()
                    || l.shift_brief.is_some()
                    || l.okoro_lead.is_some()
                    || !l.extraction
                    || squad.is_none()
                    || trial.is_some()
                    || site.as_ref() != Some(&sim::sites::Location::EAST_WARD.key())
                    || task.as_deref() != Some(sim::objectives::Task::Evacuation.name())
                    || team.is_some()
                    || stoker_known.is_some()
                    || owner != sim::prototype_map::BIOTECH_HOUSE.0
            }) || l.shift_brief.is_some_and(|code| {
                version < 26
                    || graft.is_some()
                    || sim::battle::shift::Brief::decode(code).is_none()
                    || l.okoro_lead.is_some()
                    || !l.extraction
                    || squad.is_none()
                    || trial.is_some()
                    || site.as_ref() != Some(&sim::sites::Location::B42.key())
                    || task.as_deref() != Some(sim::objectives::Task::Rescue.name())
                    || team.is_some()
                    || stoker_known.is_some()
                    || owner != sim::sites::CAISSON.0
            }) || (l.okoro_lead.is_some()
                && (version < 23
                    || !l.extraction
                    || squad.is_none()
                    || trial.is_some()
                    || site.as_ref() != Some(&sim::sites::Location::CONCOURSE.key())
                    || task.as_deref() != Some(sim::objectives::Task::Evacuation.name())
                    || team.is_some()
                    || stoker_known.is_some()))
                || l.extraction
                    && (version < 18
                        || !l.civilian_health
                        || (!l.persistent_exits && !search)
                        || !(squad.is_some()
                            || matches!(trial, Some(RecordedTrial(TrialKind::LastTram)))
                            || search))
                || l.survivor.is_some() && (!l.extraction || squad.is_none())
        })
        || (east_ward && version != 9)
        || (trial.is_some() && version < 10)
        || (matches!(trial, Some(RecordedTrial(TrialKind::DryLedger))) && version < 11)
        || (large_stoker
            && (version < 14 || (site.as_deref() != Some("stoker") && stoker_known.is_none())))
        || (stoker_known.is_some() && (version < 11 || squad.is_none()))
        || conditions.is_some_and(|(a, b)| {
            version < 8 || a > sim::pressure::MAX_LEVEL || b > sim::pressure::MAX_LEVEL
        })
        || issue.as_ref().is_some_and(|i| {
            version < 32
                || (version < GIFTS && !i.gifts.is_empty())
                || (i.gifts.iter()).any(|code| sim::projects::Project::from_code(code).is_none())
                || conditions.is_none()
                || !sim::factions::TEAMS.contains(&FactionId(i.employer))
        })
        || (salvage && (version < SALVAGE || squad.is_none()))
        || (spread && (version < SPREAD || squad.is_none()))
        || (goods && (version < GOODS || crew != Some(sim::crews::Crew::Ferrymen)))
        || (breach && (version < BREACH || crew != Some(sim::crews::Crew::OldGarrison)))
        || (borer && (version < BORER || crew.is_none()))
        || (husk && (version < HUSK || crew.is_none() || borer))
        || (murmuration && (version < MURMURATION || crew.is_none() || borer || husk))
        || (!aid.is_empty() && (version < ALLIANCES || squad.is_none()))
        || (aid.contains(&Arranged::Vatborn) && version < LAST_SECRETS)
        || (version < 6 && squad.is_some())
        || (version < 3 && (task.is_some() || team.is_some()))
        || (version >= 4) != layout.is_some()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unsupported replay version {version}"),
        ));
    }
    let mut state = if let Some((kind, party)) = standalone {
        let study = kind.replay(
            layout
                .as_ref()
                .ok_or_else(|| io::Error::other("missing study layout"))?,
            party,
        );
        if east_ward
            || trial.is_some()
            || version < 9
            || (site.as_deref() == Some(kind.site(Party::Four))
                && kind.site(Party::Four) != kind.site(Party::Six)
                && version < CHANGED)
            || (kind != Study::Orchard && version < 10)
            || (kind == Study::OrchardSearch && version < 17)
            || (kind == Study::Founders && !layout.as_ref().is_some_and(|l| l.extraction))
            || (kind == Study::Bulwark && version < 15)
            || (kind == Study::Vatborn && version < 16)
            || (kind == Study::Office && version < OFFICE_RAID)
            || (kind == Study::Borer && version < BORER)
            || (kind == Study::Husk && version < HUSK)
            || (kind == Study::Murmuration && version < MURMURATION)
            || squad.is_some()
            || conditions.is_some()
            || issue.is_some()
            || crew.is_some()
            || raid.is_some()
            || salvage
            || spread
            || goods
            || breach
            || borer
            || husk
            || murmuration
            || !aid.is_empty()
            || task.is_some()
            || team.is_some()
            || owner != 0
            || heat != 0
            || seed != kind.seed()
            || layout != Some(Layout::capture(0, &study))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid standalone study",
            ));
        }
        study
    } else if version == 1 && site.is_none() {
        prototype_mission(FactionId(owner), heat, seed)
            .with_legacy_injuries()
            .with_impact_rules(ImpactRules::Original)
            .with_amphibious_silt(false)
            .without_collapse()
    } else {
        let location = site
            .as_deref()
            .filter(|_| version >= 2)
            .and_then(sim::sites::Location::from_key)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing or unknown mission location",
                )
            })?;
        let kind = if version == 2 {
            sim::objectives::Task::Combat
        } else {
            sim::objectives::Task::ALL
                .into_iter()
                .find(|k| Some(k.name()) == task.as_deref())
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "unknown objective"))?
        };
        if stoker_known.is_some()
            && !conditions.is_some_and(|(_, spread)| sim::city::StokerIntel::eligible(kind, spread))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected Stoker",
            ));
        }
        let faction = team.map(FactionId);
        if faction.is_some_and(|f| !sim::factions::TEAMS.contains(&f)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unknown responder",
            ));
        }
        let city_seed = layout
            .as_ref()
            .map_or(sim::city::PROTOTYPE_SEED, |l| l.city_seed);
        let lineup = squad
            .map(|entries| {
                use sim::soldiers::{FIELD_SIZE, Lineup, Soldier, SoldierId};
                let mut slots = [None; FIELD_SIZE];
                let count = entries.len();
                let mut kits = Vec::new();
                let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid squad");
                if version < 17 && entries.len() > sim::soldiers::LEGACY_FIELD_SIZE {
                    return Err(invalid());
                }
                let trained = entries.first().is_some_and(|s| s.4.is_some());
                let has_deeds = entries.first().is_some_and(|s| s.5.is_some());
                let spotting = entries.first().is_some_and(|s| s.6.is_some());
                let specialists = entries.first().is_some_and(|s| s.7.is_some());
                if specialists && (!spotting || version < 12) {
                    return Err(invalid());
                }
                if spotting && (!has_deeds || version < 10) {
                    return Err(invalid());
                }
                if has_deeds && (!trained || version < 9) {
                    return Err(invalid());
                }
                for (
                    i,
                    RecordedSoldier(
                        id,
                        aim,
                        toughness,
                        credit,
                        points,
                        deeds,
                        assists,
                        extra,
                        reflex,
                        kit,
                    ),
                ) in entries.into_iter().enumerate()
                {
                    if reflex.is_some() != (version >= 17)
                        || extra.is_some() != specialists
                        || assists.is_some() != spotting
                        || points.is_some() != trained
                        || deeds.is_some() != has_deeds
                        || (version < 7 && trained)
                    {
                        return Err(invalid());
                    }
                    if let Some(keys) = kit {
                        use sim::equipment::{Item, Loadout, Slot};
                        let slots = match version {
                            ..BELTS => 3,
                            BELTS..BACKPACKS => 5,
                            BACKPACKS..HELMETS => 6,
                            _ => Slot::ALL.len(),
                        };
                        let items = keys.iter().map(|k| Item::from_key(k));
                        let items = items.collect::<Option<Vec<_>>>().ok_or_else(invalid)?;
                        if version < OPEN_RANGE && items.iter().any(|i| i.is_open_range())
                            || version < FRIENDS_RANGE && items.iter().any(|i| i.is_for_friends())
                            || version < SECRETS && items.iter().any(|i| i.is_secret())
                            || version < LAST_SECRETS
                                && items
                                    .iter()
                                    .any(|i| i.is_secret() && matches!(i, Item::Main(_)))
                            || version < MORE_SECRETS
                                && items
                                    .iter()
                                    .any(|&i| i.is_secret() && !crate::saves::is_first_secret(i))
                        {
                            return Err(invalid());
                        }
                        let kit = Loadout::from_items(&items).filter(|_| items.len() == slots);
                        kits.push(kit.ok_or_else(invalid)?);
                    }
                    let [a, b, c, d] = deeds.unwrap_or_default();
                    let [deadeye, anatomist] = extra.unwrap_or_default();
                    let practised = fieldcraft.as_ref().and_then(|all| all.get(i));
                    let second = practised.copied().unwrap_or_default();
                    let practised = streetcraft.as_ref().and_then(|all| all.get(i));
                    let third = practised.copied().unwrap_or_default();
                    let first = [a, b, c, d, assists.unwrap_or_default(), deadeye, anatomist];
                    let mut counts = [0; sim::soldiers::Knack::ALL.len()];
                    let fourth = talents
                        .as_ref()
                        .and_then(|(all, _)| all.get(i))
                        .copied()
                        .unwrap_or_default();
                    let all = first.into_iter().chain(second).chain(third).chain(fourth);
                    for (slot, count) in counts.iter_mut().zip(all) {
                        *slot = count;
                    }
                    let [quick, aimed, guard] = points.unwrap_or_default();
                    *slots.get_mut(i).ok_or_else(invalid)? = Some(Soldier {
                        id: SoldierId(id),
                        reflex: reflex.unwrap_or_default(),
                        aim,
                        toughness,
                        credit,
                        reflex_credit: (reflexes.as_ref())
                            .and_then(|all| all.get(i))
                            .copied()
                            .unwrap_or_default(),
                        grafted: grafted.contains(&id),
                        endurance: sim::ap::Endurance::checked(
                            endurance
                                .iter()
                                .find(|&&(who, _)| who == id)
                                .map_or(0, |&(_, n)| n),
                        )
                        .ok_or_else(invalid)?,
                        knacks: sim::soldiers::Knacks::checked_for_service(
                            counts,
                            veterans.contains(&id),
                        )
                        .ok_or_else(invalid)?,
                        proficiency: sim::soldiers::Proficiency {
                            quick,
                            aimed,
                            guard,
                        },
                    });
                }
                let lineup = Lineup::checked(slots).ok_or_else(invalid)?;
                let lineup = if kits.is_empty() {
                    lineup
                } else if version < 29 || !specialists || kits.len() != count {
                    return Err(invalid());
                } else {
                    kits.resize(FIELD_SIZE, Default::default());
                    lineup.with_loadouts(std::array::from_fn(|i| kits[i]))
                };
                let lineup = lineup.briefed(briefing);
                if fieldcraft.is_some() {
                    if !specialists {
                        Err(invalid())
                    } else if let Some((_, flags)) = &talents {
                        let lineup = lineup.with_pairs(*flags).ok_or_else(invalid)?;
                        if reflexes.is_none() {
                            lineup.pre_reflexes().ok_or_else(invalid)
                        } else if version < VETERANS || legacy_growth {
                            lineup.pre_veterans().ok_or_else(invalid)
                        } else if version < UNCANNY_DEEDS || legacy_uncanny {
                            Ok(lineup.pre_uncanny_deeds())
                        } else {
                            Ok(lineup)
                        }
                    } else if streetcraft.is_some() {
                        lineup.pre_talents().ok_or_else(invalid)
                    } else {
                        lineup.pre_streetcraft().ok_or_else(invalid)
                    }
                } else if specialists {
                    lineup.pre_fieldcraft().ok_or_else(invalid)
                } else if spotting {
                    lineup.pre_specialists().ok_or_else(invalid)
                } else if has_deeds {
                    lineup.pre_spotting().ok_or_else(invalid)
                } else if trained {
                    lineup.pre_knacks().ok_or_else(invalid)
                } else {
                    lineup.pre_proficiency().ok_or_else(invalid)
                }
            })
            .transpose()?;
        let plan = MissionPlan {
            opening: None,
            changed,
            response: if trial.is_some() || version < 20 {
                sim::city::ResponseRules::Original
            } else if version == 20 {
                sim::city::ResponseRules::Coverage
            } else {
                use sim::factions::Cooperation::*;
                let [visitor, host] = reserved
                    .unwrap_or_default()
                    .map(|r| if r { Reserved } else { Open });
                sim::city::ResponseRules::Teams { visitor, host }
            },
            early_ward: layout
                .as_ref()
                .and_then(|l| l.ward_patient)
                .and_then(sim::battle::early_ward::Returnee::decode),
            third_shift: layout
                .as_ref()
                .and_then(|l| l.shift_brief)
                .and_then(sim::battle::shift::Brief::decode),
            two_taps: layout.as_ref().and_then(|l| l.okoro_lead).map(|okoro| {
                if okoro {
                    sim::battle::taps::Lead::Okoro
                } else {
                    sim::battle::taps::Lead::Manifest
                }
            }),
            contact: None,
            graft,
            raid,
            large_stoker,
            stoker: stoker_known.map(|known| {
                if known {
                    sim::city::StokerIntel::Catalogued
                } else {
                    sim::city::StokerIntel::Unstudied
                }
            }),
            issue: issue.map(Into::into),
            crew,
            salvage,
            spread,
            goods,
            breach,
            borer,
            husk,
            murmuration,
            aid: Arranged::aid(&aid),
            conditions: conditions
                .map(|(secrecy, spread)| sim::pressure::Conditions { secrecy, spread }),
            lineup,
            city_seed,
            location,
            heat,
            seed,
            task: kind,
            team: faction,
            context: sim::results::MissionContext {
                district_owner: FactionId(owner),
                stance: sim::results::Stance::Requested,
            },
            district: location.building().district(),
        };
        let kind = trial
            .map(|t| t.0)
            .or(east_ward.then_some(TrialKind::EastWard));
        let state = if let Some(kind) = kind {
            let initial = SimState::trial(kind)
                .filter(|(expected, _)| plan == *expected)
                .ok_or_else(|| io::Error::other("standalone dispatch changed"))?
                .1;
            layout
                .as_ref()
                .ok_or_else(|| io::Error::other("missing trial layout"))?
                .apply_rules(initial)
        } else {
            layout.as_ref().map_or_else(
                || {
                    plan.start_legacy()
                        .with_legacy_injuries()
                        .with_impact_rules(ImpactRules::Original)
                        .with_amphibious_silt(false)
                        .without_collapse()
                },
                |l| l.start(plan),
            )
        };
        if layout.is_some_and(|l| l != Layout::capture(city_seed, &state)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "section layout or piece version changed",
            ));
        }
        state
    };
    let fingerprint = if version < 5 {
        sim::replay::legacy_state_hash
    } else if version < PRICE_HASH {
        sim::replay::pre_price_state_hash
    } else {
        state_hash
    };
    if fingerprint(&state) != start_hash {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "replay starting state differs from this build",
        ));
    }
    let mut commands = 0usize;
    loop {
        read_capped(&mut reader, &mut line)?;
        // A crash or write error can leave an incomplete final line.
        if !line.ends_with(b"\n") {
            return Ok(state);
        }
        if let Ok(EndHash { end_hash }) = serde_json::from_slice(&line) {
            if fingerprint(&state) != end_hash && state_hash(&state) != end_hash {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "replay end hash differs from this build",
                ));
            }
            return Ok(state);
        }
        let Entry(command) = serde_json::from_slice(&line)?;
        commands += 1;
        if commands > MAX_REPLAY_COMMANDS {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "replay has too many commands",
            ));
        }
        observe(command);
        let _ = apply(&mut state, &SimCommand::Battle(command));
    }
}

#[cfg(test)]
mod targeting_recordings {
    use super::*;
    use crate::battle_view::BattleSim;
    #[test]
    fn coverage_and_independent_recordings_preserve_their_own_teams() {
        use sim::{city::ResponseRules, factions::Cooperation::*};
        let mut plan = sections().find(|(name, _)| *name == "pax").unwrap().1;
        for (version, response) in [
            (20, ResponseRules::Coverage),
            (
                VERSION,
                ResponseRules::Teams {
                    visitor: Reserved,
                    host: Open,
                },
            ),
            (
                VERSION,
                ResponseRules::Teams {
                    visitor: Open,
                    host: Reserved,
                },
            ),
        ] {
            plan.response = response;
            let start = plan.start();
            let dir = tempfile::tempdir().unwrap();
            let mut recorder = Recorder::new(dir.path().to_path_buf());
            recorder.set_mission(plan, &start);
            assert_eq!(recorder.header.as_ref().unwrap().version, version);
            recorder.restart();
            let mut expected = start.clone();
            for _ in 0..12 {
                let order = Command::EndTurn;
                recorder.append(order);
                sim::replay::apply(&mut expected, &sim::replay::Command::Battle(order)).unwrap();
            }
            drop(recorder);
            let path = fs::read_dir(dir.path())
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            let actual = replay_file(&path).unwrap();
            assert_eq!(state_hash(&actual), state_hash(&expected));
            assert_eq!(
                actual.battle().unwrap().responders().len(),
                if version == 20 { 0 } else { 2 }
            );
        }
    }

    #[test]
    fn a_recording_keeps_what_was_dropped_and_taken() {
        use sim::equipment::Item;
        for item in Item::all() {
            let take = Command::Take {
                unit: UnitId(1),
                at: GridPos { x: 1, y: 2, z: 0 },
                item,
            };
            let line = serde_json::to_string(&Entry(take)).unwrap();
            assert!(line.contains(item.key()), "{line}");
            let Entry(read) = serde_json::from_str(&line).unwrap();
            assert_eq!(read, take);
        }

        let (mut city, _) = sim::city::Campaign::prototype();
        let mut districts = city.districts().iter().map(|d| d.id);
        let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
        let plan = city.launch(district).unwrap();
        assert!(plan.salvage);
        let start = city.start_operation(plan);
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        // Leaving everyone behind costs their gear, which only this rule records.
        let mut expected = start;
        while expected.battle().unwrap().outcome().is_none() {
            let b = expected.battle().unwrap();
            let active = b.active().unwrap();
            let order = if b.unit(active).unwrap().side() == sim::battle::Side::Squad {
                Command::Abandon { unit: active }
            } else {
                Command::EndTurn
            };
            recorder.append(order);
            sim::replay::apply(&mut expected, &sim::replay::Command::Battle(order)).unwrap();
        }
        drop(recorder);
        let path = fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let gear = |s: &SimState| s.battle().unwrap().gear_report();
        assert!(gear(&expected).is_some());
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&expected));
        assert_eq!(gear(&actual), gear(&expected));

        // An older file never had the rule.
        let text = fs::read_to_string(&path).unwrap();
        let (header, log) = text.split_once('\n').unwrap();
        let mut header: serde_json::Value = serde_json::from_str(header).unwrap();
        assert_eq!(header["salvage"], true);
        assert_eq!(header["spread"], true);
        header["version"] = 34.into();
        // Nor could it name a backpack or a helmet.
        for agent in header["squad"].as_array_mut().unwrap() {
            let kit = agent.as_array_mut().unwrap().last_mut().unwrap();
            let kit = kit.as_array_mut().unwrap();
            assert_eq!(kit.pop().unwrap(), "standard-helmet");
            assert_eq!(kit.pop().unwrap(), "no-backpack");
        }
        fs::write(&path, format!("{header}\n{log}")).unwrap();
        assert!(replay_file(&path).is_err());
        header.as_object_mut().unwrap().remove("salvage");
        header.as_object_mut().unwrap().remove("spread");
        header.as_object_mut().unwrap().remove("talents");
        header.as_object_mut().unwrap().remove("reflexes");
        header.as_object_mut().unwrap().remove("streetcraft");
        header.as_object_mut().unwrap().remove("goods");
        header.as_object_mut().unwrap().remove("breach");
        header.as_object_mut().unwrap().remove("borer");
        header.as_object_mut().unwrap().remove("husk");
        header.as_object_mut().unwrap().remove("murmuration");
        header.as_object_mut().unwrap().remove("fieldcraft");
        let packed = MissionPlan {
            spread: false,
            goods: false,
            breach: false,
            borer: false,
            husk: false,
            murmuration: false,
            lineup: plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft),
            ..plan
        };
        header["start_hash"] = state_hash(&city.start_operation(packed)).into();
        header.as_object_mut().unwrap().remove("crew");
        fs::write(&path, format!("{header}\n{log}")).unwrap();
        assert_eq!(gear(&replay_file(&path).unwrap()), None);
    }

    #[test]
    fn a_recording_keeps_who_has_grafts() {
        use sim::soldiers::{FIELD_SIZE, Lineup, Soldier};
        let (mut city, _) = sim::city::Campaign::prototype();
        let mut districts = city.districts().iter().map(|d| d.id);
        let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
        let mut plan = city.launch(district).unwrap();
        let squad = plan.lineup.unwrap();
        let mut slots = [None; FIELD_SIZE];
        for (i, soldier) in squad.members().enumerate() {
            slots[i] = Some(Soldier {
                grafted: i == 1,
                ..soldier
            });
        }
        let kits = std::array::from_fn(|i| {
            let kit = squad.loadout(UnitId(i as u16 + 1));
            kit.unwrap_or_default()
        });
        plan.lineup = Some(Lineup::checked(slots).unwrap().with_loadouts(kits));
        let start = city.start_operation(plan);
        let grafted = |s: &SimState| {
            let units = s.battle().unwrap().units().filter(|u| u.grafted());
            units.map(|u| u.id()).collect::<Vec<_>>()
        };
        assert_eq!(grafted(&start), [UnitId(2)]);
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        drop(recorder);
        let mut files = fs::read_dir(dir.path()).unwrap();
        let path = files.next().unwrap().unwrap().path();
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&start));
        assert_eq!(grafted(&actual), [UnitId(2)]);

        let text = fs::read_to_string(&path).unwrap();
        let mut header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
        header["version"] = 36.into();
        fs::write(&path, format!("{header}\n")).unwrap();
        assert!(replay_file(&path).is_err(), "older games had no grafts");
    }

    #[test]
    fn a_recording_keeps_what_allies_arranged() {
        let (mut city, _) = sim::city::Campaign::prototype();
        let mut districts = city.districts().iter().map(|d| d.id);
        let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
        let mut plan = city.launch(district).unwrap();
        let plain = state_hash(&city.start_operation(plan));
        plan.aid = sim::city::Aid {
            officers: true,
            emptied: true,
            marked: true,
            dry: true,
            vatborn: true,
        };
        let start = city.start_operation(plan);
        assert_ne!(state_hash(&start), plain);
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        drop(recorder);
        let mut files = fs::read_dir(dir.path()).unwrap();
        let path = files.next().unwrap().unwrap().path();
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&start));

        let text = fs::read_to_string(&path).unwrap();
        let mut header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
        // Alliances came first, and the Vatborn on loan long after.
        for older in [52, LAST_SECRETS - 1] {
            header["version"] = older.into();
            fs::write(&path, format!("{header}\n")).unwrap();
            assert!(replay_file(&path).is_err(), "{older}");
        }
    }

    #[test]
    fn a_recording_keeps_credit_towards_reflex() {
        use sim::soldiers::{FIELD_SIZE, Lineup, Soldier};
        let (mut city, _) = sim::city::Campaign::prototype();
        let mut districts = city.districts().iter().map(|d| d.id);
        let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
        let mut plan = city.launch(district).unwrap();
        let squad = plan.lineup.unwrap();
        let mut slots = [None; FIELD_SIZE];
        for (i, soldier) in squad.members().enumerate() {
            slots[i] = Some(Soldier {
                reflex_credit: i as u8 % 3,
                ..soldier
            });
        }
        let kits = std::array::from_fn(|i| squad.loadout(UnitId(i as u16 + 1)).unwrap_or_default());
        plan.lineup = Some(Lineup::checked(slots).unwrap().with_loadouts(kits));
        let start = city.start_operation(plan);
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        drop(recorder);
        let mut files = fs::read_dir(dir.path()).unwrap();
        let path = files.next().unwrap().unwrap().path();
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&start));
        let credit = |id| actual.battle()?.unit(UnitId(id))?.soldier();
        assert_eq!(credit(3).unwrap().reflex_credit, 2);

        let text = fs::read_to_string(&path).unwrap();
        let header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
        let mut old = header.clone();
        old["version"] = 55.into();
        fs::write(&path, format!("{old}\n")).unwrap();
        assert!(replay_file(&path).is_err(), "older games had no credit");
        let mut wrong = header;
        wrong["reflexes"][0] = 3.into();
        fs::write(&path, format!("{wrong}\n")).unwrap();
        assert!(replay_file(&path).is_err(), "three deeds make a point");
    }

    /// Version 44 counted deeds towards the first seven knacks only, and 45 and 46 towards fourteen.
    #[test]
    fn a_recording_keeps_the_later_sets_of_knacks() {
        use sim::soldiers::{FIELD_SIZE, Knack, Knacks, Lineup, Soldier};
        let (mut city, _) = sim::city::Campaign::prototype();
        let mut districts = city.districts().iter().map(|d| d.id);
        let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
        let mut plan = city.launch(district).unwrap();
        let squad = plan.lineup.unwrap();
        let mut counts = [0; Knack::ALL.len()];
        counts[..14].copy_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 2, 5, 0, 0]);
        counts[Knack::BorrowedEyes as usize] = 3;
        counts[Knack::Judo as usize] = 1;
        counts[Knack::Plumber as usize] = 3;
        let steady = Knacks::checked(counts).unwrap();
        let mut slots = [None; FIELD_SIZE];
        for (i, soldier) in squad.members().enumerate() {
            let knacks = if i == 1 { steady } else { soldier.knacks };
            slots[i] = Some(Soldier { knacks, ..soldier });
        }
        let kits = std::array::from_fn(|i| {
            let kit = squad.loadout(UnitId(i as u16 + 1));
            kit.unwrap_or_default()
        });
        let mut pairs = [0; 15];
        pairs[0] = 1;
        plan.lineup = Some(
            Lineup::checked(slots)
                .unwrap()
                .with_loadouts(kits)
                .with_pairs(pairs)
                .unwrap(),
        );
        let start = city.start_operation(plan);
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        drop(recorder);
        let mut files = fs::read_dir(dir.path()).unwrap();
        let path = files.next().unwrap().unwrap().path();
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&start));
        let agent = actual.battle().unwrap().unit(UnitId(2)).unwrap();
        assert_eq!(agent.soldier().unwrap().knacks, steady);
        assert!(steady.has(Knack::Steady) && steady.has(Knack::BorrowedEyes));
        assert!(steady.has(Knack::Plumber));
        assert!(
            actual
                .battle()
                .unwrap()
                .paired(UnitId(2), UnitId(1), Knack::Leapfrog)
        );

        let text = fs::read_to_string(&path).unwrap();
        let header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
        let mut veteran_slots = slots;
        let mut two = counts;
        two[Knack::HeatSense as usize] = Knack::HeatSense.threshold();
        veteran_slots[1].as_mut().unwrap().knacks = Knacks::checked_for_service(two, true).unwrap();
        veteran_slots[1].as_mut().unwrap().endurance = sim::ap::Endurance::checked(11).unwrap();
        let mut veteran_plan = plan;
        veteran_plan.lineup = Lineup::checked(veteran_slots)
            .unwrap()
            .with_loadouts(kits)
            .with_pairs(pairs);
        let veteran_start = city.start_operation(veteran_plan);
        let veteran_dir = tempfile::tempdir().unwrap();
        let mut capture = Recorder::new(veteran_dir.path().to_path_buf());
        capture.set_mission(veteran_plan, &veteran_start);
        capture.restart();
        drop(capture);
        let file = fs::read_dir(veteran_dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let restored = replay_file(&file).unwrap();
        assert_eq!(state_hash(&restored), state_hash(&veteran_start));
        assert_eq!(
            restored
                .battle()
                .unwrap()
                .unit(UnitId(2))
                .unwrap()
                .soldier()
                .unwrap()
                .knacks
                .uncanny(),
            2
        );
        let mut bad: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        let mut old = bad.clone();
        assert_eq!(
            restored
                .battle()
                .unwrap()
                .unit(UnitId(2))
                .unwrap()
                .endurance()
                .recovery(),
            5
        );
        for entries in [vec![(2, 12)], vec![(1, 3)], vec![(2, 11), (2, 11)]] {
            let mut invalid = bad.clone();
            invalid["endurance"] = serde_json::json!(entries);
            fs::write(&file, format!("{invalid}\n")).unwrap();
            assert!(replay_file(&file).is_err());
        }
        for ids in [vec![], vec![2, 2], vec![2, 99]] {
            bad["veterans"] = serde_json::json!(ids);
            fs::write(&file, format!("{bad}\n")).unwrap();
            assert!(replay_file(&file).is_err());
        }

        let mut previous = veteran_plan;
        previous.lineup = previous.lineup.map(Lineup::pre_uncanny_deeds);
        let before = city.start_operation(previous);
        for version in VETERANS..UNCANNY_DEEDS {
            old["version"] = version.into();
            old["start_hash"] = state_hash(&before).into();
            fs::write(&path, format!("{old}\n")).unwrap();
            assert_eq!(
                state_hash(&replay_file(&path).unwrap()),
                state_hash(&before)
            );
        }
        old["version"] = VERSION.into();
        old["legacy_uncanny"] = true.into();
        fs::write(&path, format!("{old}\n")).unwrap();
        assert_eq!(
            state_hash(&replay_file(&path).unwrap()),
            state_hash(&before)
        );

        let mut fixed = header.clone();
        fixed["version"] = 56.into();
        let mut previous_plan = plan;
        previous_plan.lineup = plan.lineup.and_then(Lineup::pre_veterans);
        let original = city.start_operation(previous_plan);
        fixed["start_hash"] = state_hash(&original).into();
        fs::write(&path, format!("{fixed}\n")).unwrap();
        assert_eq!(
            state_hash(&replay_file(&path).unwrap()),
            state_hash(&original)
        );

        // Helmets came later than each of these older versions.
        let mut bare = header.clone();
        for agent in bare["squad"].as_array_mut().unwrap() {
            let kit = agent.as_array_mut().unwrap().last_mut().unwrap();
            let helmet = kit.as_array_mut().unwrap().pop();
            assert_eq!(helmet.unwrap(), "standard-helmet");
        }
        let mut legacy = bare.clone();
        legacy["version"] = 50.into();
        fs::write(&path, format!("{legacy}\n")).unwrap();
        assert!(replay_file(&path).is_err());
        legacy.as_object_mut().unwrap().remove("talents");
        legacy.as_object_mut().unwrap().remove("reflexes");
        counts[Knack::Plumber as usize] = 0;
        slots[1].as_mut().unwrap().knacks = Knacks::checked(counts).unwrap();
        plan.lineup = Lineup::checked(slots)
            .unwrap()
            .with_loadouts(kits)
            .pre_talents();
        legacy["start_hash"] = state_hash(&city.start_operation(plan)).into();
        fs::write(&path, format!("{legacy}\n")).unwrap();
        let previous = replay_file(&path).unwrap();
        let battle = previous.battle().unwrap();
        assert!(!battle.paired(UnitId(1), UnitId(2), Knack::Leapfrog));
        let legacy_knacks = battle.unit(UnitId(2)).unwrap().soldier().unwrap().knacks;
        assert!(legacy_knacks.has(Knack::BorrowedEyes));
        assert!(!legacy_knacks.has(Knack::Plumber));

        let mut old = bare.clone();
        old["version"] = 44.into();
        let mut prior = bare;
        prior["version"] = 46.into();
        let mut third = header.clone();
        third.as_object_mut().unwrap().remove("talents");
        third.as_object_mut().unwrap().remove("reflexes");
        third.as_object_mut().unwrap().remove("streetcraft");
        third.as_object_mut().unwrap().remove("goods");
        third.as_object_mut().unwrap().remove("breach");
        third.as_object_mut().unwrap().remove("borer");
        third.as_object_mut().unwrap().remove("husk");
        third.as_object_mut().unwrap().remove("murmuration");
        let mut short = header.clone();
        short["fieldcraft"].as_array_mut().unwrap().pop();
        let mut lost = header;
        lost.as_object_mut().unwrap().remove("talents");
        lost.as_object_mut().unwrap().remove("reflexes");
        lost.as_object_mut().unwrap().remove("streetcraft");
        lost.as_object_mut().unwrap().remove("goods");
        lost.as_object_mut().unwrap().remove("breach");
        lost.as_object_mut().unwrap().remove("borer");
        lost.as_object_mut().unwrap().remove("husk");
        lost.as_object_mut().unwrap().remove("murmuration");
        lost.as_object_mut().unwrap().remove("fieldcraft");
        for altered in [old, prior, third, short, lost] {
            fs::write(&path, format!("{altered}\n")).unwrap();
            assert!(replay_file(&path).is_err());
        }
    }

    #[test]
    fn a_recording_keeps_the_employers_kit() {
        let mut plan = sections().find(|(name, _)| *name == "patrol").unwrap().1;
        let shared = [sim::projects::Project::BulwarkPlate];
        let plain = state_hash(&plan.start());
        plan.issue.as_mut().unwrap().gifts = sim::issue::Gifts::of(shared);
        assert_ne!(state_hash(&plan.start()), plain);
        let start = plan.start();
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        recorder.append(Command::EndTurn);
        drop(recorder);
        let path = fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut expected = start;
        sim::replay::apply(
            &mut expected,
            &sim::replay::Command::Battle(Command::EndTurn),
        )
        .unwrap();
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&expected));
        assert_eq!(actual.battle().unwrap().issue(), plan.issue);
        assert_eq!(actual.battle().unwrap().crew(), plan.crew);
        assert!(plan.crew.is_some());

        // An older file cannot name a kit, and nobody else can hand one out.
        let text = fs::read_to_string(&path).unwrap();
        let (header, log) = text.split_once('\n').unwrap();
        let header: serde_json::Value = serde_json::from_str(header).unwrap();
        for (field, value) in [
            ("version", serde_json::json!(31)),
            ("version", serde_json::json!(35)),
            // Nothing could be shared before this version.
            ("version", serde_json::json!(38)),
            (
                "issue",
                serde_json::json!({"employer": 7, "grade": "full", "gifts": ["S99"]}),
            ),
            ("crew", serde_json::json!("pax")),
            (
                "issue",
                serde_json::json!({"employer": 200, "grade": "full"}),
            ),
        ] {
            let mut altered = header.clone();
            altered[field] = value;
            fs::write(&path, format!("{altered}\n{log}")).unwrap();
            assert!(replay_file(&path).is_err(), "{field}");
        }
    }

    #[test]
    fn old_attempts_keep_water_bound_silt_after_a_resave() {
        let plan = sections().next().unwrap().1;
        let current = Layout::capture(plan.city_seed, &plan.start());
        let mut json = serde_json::to_value(&current).unwrap();
        assert!(current.start(plan).amphibious_silt());
        json.as_object_mut().unwrap().remove("amphibious_silt");
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        assert!(!restored.amphibious_silt());
        assert!(
            !Layout::capture(plan.city_seed, &restored)
                .start(plan)
                .amphibious_silt()
        );
    }
    #[test]
    fn attempts_from_before_cover_keep_unarmed_patrols() {
        let plan = sections().next().unwrap().1;
        let armed = |s: &SimState| {
            s.battle()
                .unwrap()
                .units()
                .any(|u| u.side() == sim::battle::Side::Enemy && u.weapon().is_some())
        };
        let current = Layout::capture(plan.city_seed, &plan.start());
        assert!(armed(&current.start(plan)));
        let mut json = serde_json::to_value(&current).unwrap();
        json.as_object_mut().unwrap().remove("uses_cover");
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        assert!(!armed(&restored));
        assert!(!restored.battle().unwrap().uses_cover());
        // Saving the attempt again keeps the rules it started with.
        assert!(old == Layout::capture(plan.city_seed, &restored));
    }
    #[test]
    fn attempts_from_before_unrest_keep_their_crowd_rules() {
        let plan = sections().next().unwrap().1;
        let current = Layout::capture(plan.city_seed, &plan.start());
        assert!(current.start(plan).battle().unwrap().counts_unrest());
        let mut json = serde_json::to_value(&current).unwrap();
        json.as_object_mut().unwrap().remove("counts_unrest");
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        let battle = restored.battle().unwrap();
        assert!(!battle.counts_unrest());
        // The rules from the day before still apply to it.
        assert!(battle.uses_cover());
        assert!(old == Layout::capture(plan.city_seed, &restored));
        assert_ne!(state_hash(&restored), state_hash(&plan.start()));
    }
    /// What an attempt recorded before the sprinkler controls and oil shut-offs were fitted.
    fn without_spills(mut json: serde_json::Value, plan: MissionPlan) -> serde_json::Value {
        let dry = Layout::capture(plan.city_seed, &plan.start().without_spills());
        let layout = json.as_object_mut().unwrap();
        layout.remove("spills");
        layout["fixtures"] = serde_json::to_value(dry.fixtures).unwrap();
        json
    }
    #[test]
    fn attempts_from_before_collapse_keep_their_sturdy_map() {
        use sim::grid::{Material, PartKind};
        for plan in areas() {
            let start = plan.start();
            let current = Layout::capture(plan.city_seed, &start);
            assert_eq!(state_hash(&current.start(plan)), state_hash(&start));
            let mut json = serde_json::to_value(&current).unwrap();
            json.as_object_mut().unwrap().remove("collapses");
            let json = without_spills(json, plan);
            let old: Layout = serde_json::from_value(json).unwrap();
            let restored = old.start(plan);
            assert!(!restored.grid().collapses());
            assert!(restored.grid().iter().all(|(_, part)| {
                part.is_none_or(|p| {
                    p.kind != PartKind::Wall || p.material != Material::Glass || p.hp == 20
                })
            }));
            assert!(old == Layout::capture(plan.city_seed, &restored));
            assert_ne!(state_hash(&restored), state_hash(&start));
        }
    }
    #[test]
    fn attempts_from_before_spills_keep_their_dry_map() {
        let mut fitted = 0;
        for plan in areas() {
            let start = plan.start();
            let current = Layout::capture(plan.city_seed, &start);
            assert_eq!(state_hash(&current.start(plan)), state_hash(&start));
            let json = serde_json::to_value(&current).unwrap();
            let json = without_spills(json, plan);
            let old: Layout = serde_json::from_value(json).unwrap();
            let restored = old.start(plan);
            assert!(!restored.grid().spills() && restored.grid().collapses());
            assert!(old == Layout::capture(plan.city_seed, &restored));
            assert_ne!(state_hash(&restored), state_hash(&start));
            let parts = |s: &SimState| s.grid().fixtures().len();
            fitted += usize::from(parts(&start) > parts(&restored));
        }
        assert!(fitted > 10, "{fitted}");
    }
    #[test]
    fn attempts_from_before_lighter_blows_keep_the_old_damage() {
        let plan = sections().next().unwrap().1;
        let current = Layout::capture(plan.city_seed, &plan.start());
        assert!(current.start(plan).battle().unwrap().lighter_blows());
        let mut json = serde_json::to_value(&current).unwrap();
        json.as_object_mut().unwrap().remove("lighter_blows");
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        assert!(!restored.battle().unwrap().lighter_blows());
        assert!(old == Layout::capture(plan.city_seed, &restored));
    }

    #[test]
    fn attempts_from_before_exit_queues_keep_their_crowd_rules() {
        let plan = sections().next().unwrap().1;
        let current = Layout::capture(plan.city_seed, &plan.start());
        assert!(current.start(plan).battle().unwrap().queues_at_exits());
        let mut json = serde_json::to_value(&current).unwrap();
        json.as_object_mut().unwrap().remove("queues_at_exits");
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        let battle = restored.battle().unwrap();
        assert!(!battle.queues_at_exits());
        // The rules from the day before still apply to it.
        assert!(battle.counts_unrest());
        assert!(old == Layout::capture(plan.city_seed, &restored));
        assert_ne!(state_hash(&restored), state_hash(&plan.start()));
    }
    #[test]
    fn orchard_attempts_from_before_the_shared_crowd_rules_keep_theirs() {
        for study in [Study::Orchard, Study::OrchardSearch, Study::Founders] {
            let start = study.start();
            let battle = start.battle().unwrap();
            assert!(start.persistent_exits() && battle.uses_cover() && battle.counts_unrest());
            let mut json = serde_json::to_value(Layout::capture(0, &start)).unwrap();
            for key in [
                "persistent_exits",
                "uses_cover",
                "counts_unrest",
                "queues_at_exits",
            ] {
                json.as_object_mut().unwrap().remove(key);
            }
            let old: Layout = serde_json::from_value(json).unwrap();
            let restored = study.replay(&old, Party::Four);
            let battle = restored.battle().unwrap();
            assert!(!restored.persistent_exits());
            assert!(!battle.uses_cover() && !battle.counts_unrest());
            assert!(!battle.queues_at_exits());
            assert!(old == Layout::capture(0, &restored));
        }
    }
    #[test]
    fn attempts_from_before_even_rescue_keep_their_fire_and_reach_rules() {
        let plan = sections().next().unwrap().1;
        let current = Layout::capture(plan.city_seed, &plan.start());
        assert!(current.start(plan).battle().unwrap().even_rescue());
        let mut json = serde_json::to_value(&current).unwrap();
        json.as_object_mut().unwrap().remove("even_rescue");
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        let battle = restored.battle().unwrap();
        assert!(!battle.even_rescue());
        // The rules from the day before still apply to it.
        assert!(battle.counts_unrest());
        assert!(old == Layout::capture(plan.city_seed, &restored));
        assert_ne!(state_hash(&restored), state_hash(&plan.start()));
    }
    #[test]
    fn attempts_from_before_deliberate_area_keep_accidental_blast_harm() {
        let plan = sections().next().unwrap().1;
        let current = Layout::capture(plan.city_seed, &plan.start());
        assert!(current.start(plan).battle().unwrap().deliberate_area());
        let mut json = serde_json::to_value(&current).unwrap();
        json.as_object_mut().unwrap().remove("deliberate_area");
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        let battle = restored.battle().unwrap();
        assert!(!battle.deliberate_area());
        assert!(battle.even_rescue());
        assert!(old == Layout::capture(plan.city_seed, &restored));
        assert_ne!(state_hash(&restored), state_hash(&plan.start()));
    }
    #[test]
    fn searches_recorded_with_an_open_lift_keep_it() {
        let hash = |l: &Layout, study: Study| state_hash(&study.replay(l, Party::Six));
        use sim::orchard::{campaign_search, search, unguarded_campaign_search, unguarded_search};
        for (study, bare, current) in [
            (Study::OrchardSearch, unguarded_search(), search(Party::Six)),
            (
                Study::Founders,
                unguarded_campaign_search(),
                campaign_search(Party::Six),
            ),
        ] {
            let bare = bare.with_extraction(None);
            let old = Layout::capture(0, &bare);
            // Files from before the fix have no such field.
            let json = serde_json::to_value(&old).unwrap();
            assert!(json.get("lift_shutters").is_none());
            assert_eq!(hash(&old, study), state_hash(&bare));
            let current = current.with_extraction(None);
            let new = Layout::capture(0, &current);
            assert!(new.lift_shutters);
            assert_eq!(hash(&new, study), state_hash(&current));
            assert_ne!(state_hash(&bare), state_hash(&current));
        }
        // The working lift in the introduction was never closed.
        assert!(!Layout::capture(0, &sim::orchard::mission(Party::Four)).lift_shutters);
    }
    #[test]
    fn recordings_from_before_the_changed_worker_keep_tomas() {
        let replayed = |record: &dyn Fn(&mut Recorder), old: bool| {
            let dir = tempfile::tempdir().unwrap();
            let mut recorder = Recorder::new(dir.path().into());
            record(&mut recorder);
            let header = recorder.header.as_mut().unwrap();
            if old {
                header.version = CHANGED - 1;
            }
            let text = serde_json::to_string(header).unwrap();
            recorder.restart();
            let file = fs::read_dir(dir.path()).unwrap().next().unwrap().unwrap();
            (text, replay_file(&file.path()).map(|s| state_hash(&s)))
        };
        // The search has five agents in old files and four in new ones.
        for (party, site) in [
            (Party::Six, "\"orchard-founders\""),
            (Party::Four, "\"orchard-four-founders\""),
        ] {
            let start = sim::orchard::campaign_search(party).with_extraction(None);
            let record = |r: &mut Recorder| r.set_study(Study::Founders, party, &start);
            let (text, hash) = replayed(&record, party == Party::Six);
            assert!(text.contains(site));
            assert_eq!(hash.unwrap(), state_hash(&start));
            // A file that claims the new party under the old version is refused.
            assert_eq!(replayed(&record, true).1.is_ok(), party == Party::Six);
        }
        for mut plan in [two_taps(), third_shift()] {
            // Neither file version counted the second set of knacks.
            plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft);
            for who in [Changed::Tomas, Changed::Silva, Changed::Yip, Changed::Bell] {
                plan.changed = who;
                let start = plan.start().with_extraction(None);
                let record = |r: &mut Recorder| r.set_mission(plan, &start);
                let old = who == Changed::Tomas;
                let (text, hash) = replayed(&record, old);
                assert_eq!(text.contains("\"changed\""), !old);
                assert_eq!(hash.unwrap(), state_hash(&start));
                assert_eq!(replayed(&record, true).1.is_ok(), old);
            }
        }
    }
    #[test]
    fn layout_version_selects_the_original_grid_for_replay() {
        let plan = sections().next().unwrap().1;
        let legacy = plan.start_legacy();
        let new = plan.start();
        assert_ne!(state_hash(&legacy), state_hash(&new));
        for (version, initial) in [(1, legacy), (2, plan.start_layout_two()), (3, new)] {
            let layout = Layout::capture(plan.city_seed, &initial);
            assert_eq!(layout.version, version);
            let bytes = serde_json::to_vec(&layout).unwrap();
            let restored: Layout = serde_json::from_slice(&bytes).unwrap();
            let rebuilt = restored.start(plan);
            assert_eq!(state_hash(&rebuilt), state_hash(&initial));
            assert_eq!(rebuilt.grid().fitted(), version >= 2);
        }
    }
    /// The Bureau's current issue would give these a vest and no baton (ADR 0024).
    #[test]
    fn standalone_trials_keep_the_old_issue_and_older_recordings_replay() {
        use sim::battle::{ATTACK_DAMAGE, Side};
        let current = sim::city::Campaign::prototype().0.roster().lineup(1);
        for plan in [two_taps(), third_shift(), early_ward()] {
            let start = plan.start();
            let site = plan.location.key();
            let squad = || {
                let units = start.battle().unwrap().units();
                units.filter(|u| u.side() == Side::Squad)
            };
            assert!(squad().count() > 0, "{site}");
            for u in squad() {
                assert_eq!((u.loadout(), u.armour()), (None, 0), "{site}");
                assert_eq!(u.weapon(), Some(sim::ranged::CARBINE), "{site}");
                assert_eq!(u.melee_damage(), ATTACK_DAMAGE, "{site}");
                assert!(!u.unarmed() && u.has_baton(), "{site}");
            }
            // For a while these started with the current issue, and wrote it down.
            let vested = MissionPlan {
                lineup: current,
                ..plan
            };
            assert_ne!(state_hash(&vested.start()), state_hash(&start), "{site}");
            for plan in [plan, vested] {
                let dir = tempfile::tempdir().unwrap();
                let mut game = BattleSim::new(prototype_mission(FactionId(2), 0, 1));
                game.record_to(dir.path().to_path_buf());
                game.launch(plan);
                for _ in 0..12 {
                    game.send(Command::EndTurn);
                }
                let expected = game.state().clone();
                drop(game);
                let mut files = fs::read_dir(dir.path()).unwrap();
                let actual = replay_file(&files.next().unwrap().unwrap().path()).unwrap();
                assert_eq!(state_hash(&actual), state_hash(&expected), "{site}");
            }
        }
    }

    #[test]
    fn original_and_new_shots_round_trip_in_one_journal() {
        let old: Entry = serde_json::from_str(r#"{"shoot":{"unit":1,"target":13}}"#).unwrap();
        let unit = UnitId(1);
        let target = UnitId(13);
        assert_eq!(old.0, Command::LegacyShoot { unit, target });
        for command in [
            old.0,
            Command::PullCivilian {
                unit,
                civilian: CivilianId(1),
            },
            Command::CarryCivilian {
                unit,
                civilian: CivilianId(1),
            },
            Command::SetDownCivilian {
                unit,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::StabiliseCivilian {
                unit,
                civilian: CivilianId(1),
            },
            Command::Shove {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Drop {
                unit,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::ShootRail {
                unit,
                deck: sim::prototype_map::WATER_MAIN_AT,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::BreakRail {
                unit,
                deck: sim::prototype_map::WATER_MAIN_AT,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::TerrainShot {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Subdue { unit, target },
            Command::Stim { unit, target },
            Command::Heal { unit, target },
            Command::HealCivilian {
                unit,
                civilian: CivilianId(1),
            },
            Command::Restrain { unit, target },
            Command::DelayAfter {
                unit,
                after: target,
            },
            Command::Swap { unit, target },
            Command::Judo {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Climb {
                unit,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Swoop {
                unit,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Shelter {
                unit,
                civilian: CivilianId(1),
            },
            Command::LeadPress {
                unit,
                civilian: CivilianId(1),
            },
            Command::Talent {
                unit,
                knack: sim::soldiers::Knack::TrafficWarden,
                at: sim::prototype_map::WATER_MAIN_AT,
                choice: 2,
            },
            Command::Toss {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
                item: sim::equipment::Belt::FlashCanister,
            },
            Command::Hail { unit },
            Command::Reload { unit },
            Command::Dose { unit },
            Command::Gag {
                unit,
                civilian: CivilianId(1),
            },
            Command::PlaceShaped {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Fly {
                unit,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::ShootDrone {
                unit: target,
                owner: unit,
            },
            Command::Chalk {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Stun { unit },
            Command::TurnKey {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
                flow: sim::grid::Flow::Drain,
            },
            Command::PlaceKeystone {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
                storey: sim::grid::Storey::Below,
            },
            Command::Seal {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Project {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::PlayLitany { unit },
            Command::PlaceHomeCharge {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Cut {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::Leap {
                unit,
                to: sim::prototype_map::WATER_MAIN_AT,
            },
            Command::SubdueCivilian {
                unit,
                civilian: CivilianId(1),
            },
            Command::RestrainCivilian {
                unit,
                civilian: CivilianId(1),
            },
            Command::QuickShot { unit, target },
            Command::AimedShot { unit, target },
            Command::SidearmShot { unit, target },
            Command::Watch { unit },
            Command::Kneel { unit },
            Command::Stand { unit },
            Command::Shoot { unit, target },
            Command::ShootPart {
                unit,
                at: sim::prototype_map::WATER_MAIN_AT,
            },
        ] {
            let bytes = serde_json::to_vec(&Entry(command)).unwrap();
            assert_eq!(serde_json::from_slice::<Entry>(&bytes).unwrap().0, command);
        }
    }

    #[test]
    fn a_recording_trailer_must_match_the_replayed_end_hash() {
        let (plan, start) = SimState::trial(TrialKind::EastWard).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        recorder.append(Command::EndTurn);
        let mut expected = start.clone();
        apply(&mut expected, &SimCommand::Battle(Command::EndTurn)).unwrap();
        recorder.note_hash(state_hash(&expected));
        drop(recorder);
        let path = fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            state_hash(&replay_file(&path).unwrap()),
            state_hash(&expected)
        );
        let text = fs::read_to_string(&path).unwrap();
        let bad = text.replace(
            &format!("\"end_hash\":{}", state_hash(&expected)),
            "\"end_hash\":1",
        );
        fs::write(&path, bad).unwrap();
        assert!(replay_file(&path).is_err());
    }

    #[test]
    fn a_replay_refuses_an_oversized_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("huge.jsonl");
        let mut body = vec![b'x'; MAX_REPLAY_LINE + 2];
        body.push(b'\n');
        fs::write(&path, body).unwrap();
        assert!(replay_file(&path).is_err());
    }

    #[test]
    fn resuming_a_trial_keeps_whether_people_commit_to_one_exit() {
        use crate::battle_view::BattleSim;
        let (plan, start) = SimState::trial(TrialKind::EastWard).unwrap();
        let start = start.without_persistent_exits();
        assert!(!start.persistent_exits());
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        drop(recorder);
        let path = fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let resumed = trial_commands(
            BufReader::new(File::open(&path).unwrap()),
            TrialKind::EastWard,
            None,
        )
        .unwrap();
        assert!(!resumed.persistent_exits);
        let mut sim = BattleSim::new(sim::prototype_map::prototype_state());
        sim.start_trial(TrialKind::EastWard, resumed).unwrap();
        assert!(!sim.state().persistent_exits());
    }
}
