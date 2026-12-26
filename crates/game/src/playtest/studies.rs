//! Standalone cases: creature studies, the opening's stages and one dispatch for each kind
//! of place. None of them spends a day or writes a campaign journal.
use super::layout::Layout;
use sim::{
    city::{Changed, MissionPlan},
    orchard::Party,
    replay::SimState,
};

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
    pub(super) fn replay(self, layout: &Layout, party: Party) -> SimState {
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
    pub(super) fn site(self, party: Party) -> &'static str {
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

    pub(super) fn from_site(site: &str, large_stoker: bool) -> Option<(Self, Party)> {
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

    pub(super) fn seed(self) -> u64 {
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
                signature: None,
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
