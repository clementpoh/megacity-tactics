//! The map and the rules an attempt started from, kept so that a later build either plays
//! the same battle or refuses it.
use serde::{Deserialize, Serialize};
use sim::{
    battle::ImpactRules,
    city::{Changed, MissionPlan},
    replay::SimState,
};

/// Tactical rules that changed after there were recordings. An attempt keeps the ones it
/// started with. A new one needs a field in `Layout` too, which older files leave out.
#[derive(Clone, Copy)]
pub(crate) struct Rules {
    impact: ImpactRules,
    amphibious_silt: bool,
    /// Civilians hide with no way out, and armed patrols use cover (ADR 0003, 0025).
    uses_cover: bool,
    /// People run out through a hazard, and who fled draws scrutiny (ADR 0028).
    counts_unrest: bool,
    /// Raised floors fall, and furniture and glass break easily (ADR 0055).
    collapses: bool,
    /// Oil slows and burns, damaged gas lines leak, and sprinklers work (ADR 0010, 0026).
    spills: bool,
    /// People wait behind others leaving by the same exit (ADR 0025).
    queues_at_exits: bool,
    /// Agents burn like civilians, and evacuation orders work diagonally (ADR 0028).
    even_rescue: bool,
    /// People on a patrol strike as often as their AP allows, and more lightly (ADR 0003).
    lighter_blows: bool,
    /// Confirmed in-sight area harm counts as deliberate (ADR 0028).
    deliberate_area: bool,
}

impl Rules {
    pub(super) const CURRENT: Self = Self {
        impact: ImpactRules::Current,
        amphibious_silt: true,
        uses_cover: true,
        counts_unrest: true,
        collapses: true,
        spills: true,
        queues_at_exits: true,
        even_rescue: true,
        lighter_blows: true,
        deliberate_area: true,
    };

    pub(super) fn of(state: &SimState) -> Self {
        let battle = state.battle();
        Self {
            impact: battle.map_or(ImpactRules::Current, |b| b.impact_rules()),
            amphibious_silt: state.amphibious_silt(),
            uses_cover: battle.is_some_and(|b| b.uses_cover()),
            counts_unrest: battle.is_some_and(|b| b.counts_unrest()),
            collapses: state.grid().collapses(),
            spills: state.grid().spills(),
            queues_at_exits: battle.is_some_and(|b| b.queues_at_exits()),
            even_rescue: battle.is_some_and(|b| b.even_rescue()),
            lighter_blows: battle.is_some_and(|b| b.lighter_blows()),
            deliberate_area: battle.is_some_and(|b| b.deliberate_area()),
        }
    }

    /// Play a battle that has not started yet by these rules.
    pub(crate) fn select(self, state: SimState) -> SimState {
        type Without = fn(SimState) -> SimState;
        let older: [(bool, Without); 8] = [
            (self.uses_cover, SimState::without_cover_seeking),
            (self.counts_unrest, SimState::without_unrest),
            (self.collapses, SimState::without_collapse),
            (self.spills, SimState::without_spills),
            (self.queues_at_exits, SimState::without_exit_queues),
            (self.even_rescue, SimState::without_even_rescue),
            (self.lighter_blows, SimState::without_lighter_blows),
            (self.deliberate_area, SimState::without_deliberate_area),
        ];
        let state = state
            .with_impact_rules(self.impact)
            .with_amphibious_silt(self.amphibious_silt);
        older
            .into_iter()
            .filter(|&(current, _)| !current)
            .fold(state, |state, (_, without)| without(state))
    }
}

/// Slot order and room sockets are defined by the piece version. Preserve
/// installed controls separately so a wiring change cannot silently replay.
#[derive(Serialize, Deserialize, PartialEq)]
pub(crate) struct Layout {
    /// The Continuity Charter rules in force, and the walls earlier missions left broken (ADR 0062).
    #[serde(default)]
    charter: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    breaches: Vec<(u16, u16, u8)>,
    /// The Morning Shift search closes the dead lift with solid shutters.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) lift_shutters: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) ward_patient: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) shift_brief: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) okoro_lead: Option<bool>,
    /// Who walks the gallery in Two Taps and The Third Shift. None for Tomas. Since v37.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) changed: Option<u8>,
    // Keep the rule set per attempt when an older journal is saved again.
    #[serde(default)]
    prone_landings: bool,
    #[serde(default)]
    haymakers: bool,
    #[serde(default)]
    pub(crate) amphibious_silt: bool,
    #[serde(default)]
    pub(super) persistent_exits: bool,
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
    pub(super) civilian_health: bool,
    #[serde(default)]
    pub(crate) extraction: bool,
    #[serde(default)]
    pub(crate) survivor: Option<u64>,
    pub(super) version: u8,
    #[serde(default = "legacy_levels")]
    levels: u8,
    pub(super) city_seed: u64,
    rooms: Option<[String; 4]>,
    pub(super) fixtures: Vec<((u16, u16, u8), String)>,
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

    /// The tactical rules this attempt was played by.
    fn rules(&self) -> Rules {
        Rules {
            impact: if self.haymakers {
                ImpactRules::Current
            } else if self.prone_landings {
                ImpactRules::TwoTileFling
            } else {
                ImpactRules::Original
            },
            amphibious_silt: self.amphibious_silt,
            uses_cover: self.uses_cover,
            counts_unrest: self.counts_unrest,
            collapses: self.collapses,
            spills: self.spills,
            queues_at_exits: self.queues_at_exits,
            even_rescue: self.even_rescue,
            lighter_blows: self.lighter_blows,
            deliberate_area: self.deliberate_area,
        }
    }

    pub(super) fn apply_rules(&self, state: SimState) -> SimState {
        let holes: Vec<_> = self
            .breaches
            .iter()
            .map(|&(x, y, z)| sim::grid::GridPos { x, y, z })
            .collect();
        let state = state.with_charter(self.charter, &holes);
        // Orchard Row used the first exit rule until its crowd joined the later missions.
        let state = if self.persistent_exits {
            state
        } else {
            state.without_persistent_exits()
        };
        let state = self.rules().select(state);
        if self.extraction {
            state.with_extraction(self.survivor.map(sim::soldiers::SoldierId))
        } else if self.civilian_health {
            state
        } else {
            state.with_legacy_injuries()
        }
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
        let rules = Rules::of(start);
        let battle = start.battle();
        let search = battle.and_then(|b| b.objective().search());
        let charter = start.charter_rules();
        let breaches = if charter == 0 {
            vec![]
        } else {
            start.breaches().iter().map(|p| (p.x, p.y, p.z)).collect()
        };
        Self {
            charter,
            breaches,
            lift_shutters: search.is_some() && sim::orchard::shuttered(grid),
            prone_landings: rules.impact != ImpactRules::Original,
            haymakers: rules.impact == ImpactRules::Current,
            amphibious_silt: rules.amphibious_silt,
            ward_patient: battle
                .and_then(|b| b.early_ward())
                .map(|w| w.returnee.code()),
            shift_brief: battle.and_then(|b| b.third_shift()).map(|s| s.brief.code()),
            okoro_lead: battle
                .and_then(|b| b.two_taps())
                .map(|t| t.lead == sim::battle::taps::Lead::Okoro),
            changed: battle
                .and_then(|b| {
                    let below = b.third_shift().map(|s| s.who);
                    b.two_taps().map(|t| t.who).or(below)
                })
                .and_then(Changed::code),
            persistent_exits: start.persistent_exits(),
            uses_cover: rules.uses_cover,
            counts_unrest: rules.counts_unrest,
            collapses: rules.collapses,
            spills: rules.spills,
            queues_at_exits: rules.queues_at_exits,
            even_rescue: rules.even_rescue,
            lighter_blows: rules.lighter_blows,
            deliberate_area: rules.deliberate_area,
            civilian_health: start.civilian_health(),
            extraction: battle.is_some_and(|b| b.extraction_enabled()),
            survivor: battle.and_then(|b| b.survivor()).map(|id| id.0),
            version: grid.layout_version(),
            levels: grid.dims().2,
            city_seed,
            rooms: grid.rooms(),
            fixtures,
        }
    }
}
