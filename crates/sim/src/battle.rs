//! A tactical battle: the map, the units, the round and the commands that change them.
//!
//! Every rule here is a prototype choice, recorded as provisional. Numbers live in
//! named constants so tuning them is a one-line change (ADR 0003 leaves them open).
//! Walls, props, edge rails and fitted controls can be targeted. Ordinary
//! floors stay intact. Replay decides hits and stray directions.

mod awareness;
mod belt;
mod pack;
pub use belt::{CANISTER_RADIUS, Charge, PLACE_AP, STIM_AP, STIM_HP, THROW_AP, THROW_RANGE};
pub use gadgets::{
    DECOY_RADIUS, DOSE_AP, DOSE_HP, FLASH_AP, FOAM_CANISTER_RADIUS, GAG_AP, GAS_CANISTER_RADIUS,
    HAIL_AP, HAIL_RADIUS, RELOAD_AP, WATER_CANISTER_RADIUS,
};
pub(crate) use pack::is_jammed;
pub use pack::{HEAL_AP, HEAL_HP, JAM_RADIUS};
mod aid;
mod responders;
pub use responders::{Assignment, ResponseTeam};
mod borer;
mod bulwark;
mod flock;
mod husk;
mod vatborn;
pub use borer::{BORER_HP, BORER_SEED, DIG_DAMAGE, HIDE, borer_study};
pub use bulwark::{BULWARK_HP, BULWARK_SEED, BULWARK_VALUE, bulwark_study};
pub use flock::{
    FIRE_FEAR, FLOCK_BIRDS, MURMURATION_SEED, SWOOP_AP, SWOOP_LEVEL, SWOOP_RANGE, flight,
    murmuration_study, near_fire,
};
pub use husk::{HUSK_HP, HUSK_SEED, HuskState, SHELL_FACTOR, husk_study};
pub use vatborn::{VATBORN_HP, VATBORN_SEED, VATBORN_VALUE, vatborn_study};
mod capture;
mod chalk;
mod drone;
pub use capture::{Captive, SUBDUE_AP, SUBDUE_DAMAGE};
pub use chalk::{CHALK_AP, CHALK_ROUNDS, CHALK_SPREAD};
pub use drone::{DRONE_RANGE, FLY_AP};
mod casualties;
pub(crate) mod charter;
#[cfg(test)]
mod creature_tests;
mod encoding;
mod encounters;
mod footprint;
mod formation;
mod gadgets;
mod gear;
pub mod helmet;
mod insight;
mod inventions;
pub mod rescue;
pub mod withdrawal;
pub use footprint::Footprint;
pub mod goods;
mod knacks;
mod kneeling;
mod lasting;
mod patrol;
pub mod raid;
mod salvage;
mod sapper;
mod secrets;
mod signature;
pub use inventions::{CUT_AP, LEAP_AP, LEAP_RANGE, STAND_TURNS};
pub use kneeling::{KNEEL_AP, RISE_UNITS};
pub use lasting::{
    LAMP_RADIUS, LAMP_ROUNDS, LAMP_SPREAD, LITANY_AP, LITANY_RADIUS, LITANY_SPREAD, PROJECT_AP,
    PROJECT_RANGE, in_litany,
};
pub use salvage::{Dropped, GearReport, TAKE_AP};
pub use secrets::{KEY_AP, SEAL_AP, STUN_AP, STUN_RADIUS};
mod civic_knacks;
mod field_knacks;
mod partners;
mod spotting;
mod stoker;
mod streetcraft;
mod uncanny;
pub use spotting::SPOTTER_BONUS;
pub use stoker::{
    HeatOrgan, ORGAN_OBSERVERS, STOKER_HP, STOKER_REGEN, STUDY_SEED, VENT_INTERVAL,
    large_stoker_study, stoker_study,
};
pub use streetcraft::{BRIEF_PRESS_AP, CLIMB_AP, SHELTER_AP, SWAP_AP};
mod attack;
mod collapse;
mod collector;
mod command;
pub mod early_ward;
mod effects;
mod hazards;
mod orders;
pub mod shift;
mod step;
pub mod taps;
mod terrain;
pub mod trial;
mod turns;
mod unit;
pub mod ward;
mod wrecker;
use attack::PartHit;
pub use attack::hit_chance;
pub(crate) use attack::{AttackRoll, Reaction};
pub use command::{BattleError, Command};
pub(crate) use effects::ActionEffects;
pub use effects::{CoverImpact, noise_of};
use hazards::AreaIntent;
pub use step::{in_melee_reach, step_cost};
use step::{manhattan, orthogonal_neighbour, step_cells};
pub use terrain::{
    GRAFTED_SHOVE_TILES, HAYMAKER_TILES, ImpactRules, Landing, PUNCH_TILES, SHOVE_AP, SHOVE_TILES,
    SLAM_DAMAGE, STAND_AP, beyond, fall_damage,
};
pub use unit::{Condition, Side, Status, Unit, UnitKind};

use crate::ap::{Ap, Endurance, UNITS_PER_AP};
use crate::civilians::{Act, Civilian, CivilianId, Crowd, EVACUATE_AP, EvacuateError, Noise};
use crate::equipment::Belt;
use crate::events::Event;
use crate::grid::{
    Blast, Damage, DamageOutcome, EmbeddedSystem, GridPos, PartKind, Surface, TileGrid,
};
use crate::ranged::{ShotMode, ShotPreview};
use crate::soldiers::Knack;
use crate::turn::{Entry, Round, UnitId};

/// Damage per attack.
pub const ATTACK_DAMAGE: u16 = 4;
/// What one blow from a person on a patrol does. They strike as often as their AP allows, so
/// each blow is lighter than an agent's (ADR 0003, amended 2026-12-26).
pub const PERSON_DAMAGE: u16 = 2;
/// AP per attack.
pub const ATTACK_AP: u8 = 2;
/// AP per tile moved.
pub const MOVE_AP: u8 = 1;
pub const INTERACT_AP: u16 = 1;
/// Cost of a straight step, in quarter-points (ADR 0011): 1 AP.
pub const STRAIGHT_STEP_UNITS: u16 = 4;
/// Cost of a diagonal step, in quarter-points (ADR 0011): 1.5 AP, a rounded √2.
pub const DIAGONAL_STEP_UNITS: u16 = 6;

/// Base melee accuracy out of 100 (ADR 0019).
pub const BASE_HIT_CHANCE: u8 = 80;
/// Extra chance, out of 100, for a melee attack from outside the target's front arc
/// (ADR 0019, option 1). Capped so the total never exceeds 100.
pub const FLANK_HIT_BONUS: u8 = 20;

/// How many people on a section's patrol carry a pistol.
pub const ARMED_PATROL: usize = 1;

/// What a turn costs, in quarter-points (ADR 0019): half an AP. Kept in quarter-points so the
/// pool stays exact and the cost is one number to change. `turn` spends it like every cost.
pub const TURN_UNITS: u16 = 2;
pub const BURN_DAMAGE: u16 = 2;
/// Turns a burn lasts, counted in the affected unit's own turns (ADR 0009, provisional).
pub const BURN_TURNS: u8 = 3;
/// Skipped turns a knockdown lasts before the unit stands up (ADR 0009, provisional).
pub const KNOCKDOWN_TURNS: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    SquadWon,
    EnemyWon,
}

/// A patrolling enemy's beat (ADR 0014): the cells it walks, the index of the cell it is
/// heading for, and which way along the beat it is walking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patrol {
    id: UnitId,
    beat: Vec<GridPos>,
    heading: usize,
    forward: bool,
}

impl Patrol {
    /// The beat cell the enemy is walking toward.
    pub fn target(&self) -> Option<GridPos> {
        self.beat.get(self.heading).copied()
    }

    pub fn id(&self) -> UnitId {
        self.id
    }

    pub fn beat(&self) -> &[GridPos] {
        &self.beat
    }

    pub fn heading_index(&self) -> usize {
        self.heading
    }

    pub fn is_forward(&self) -> bool {
        self.forward
    }

    /// Head for the next cell along the beat, turning round at either end.
    fn advance(&mut self) {
        let last = self.beat.len().saturating_sub(1);
        if self.forward && self.heading >= last {
            self.forward = false;
        } else if !self.forward && self.heading == 0 {
            self.forward = true;
        }
        self.heading = if self.forward {
            self.heading.saturating_add(1).min(last)
        } else {
            self.heading.saturating_sub(1)
        };
    }
}

#[derive(Clone, Debug)]
pub struct Battle {
    pub(crate) charter: u16,
    trace_anchor: Option<GridPos>,
    early_ward: Option<early_ward::Ward>,
    shift: Option<shift::Shift>,
    taps: Option<taps::Encounter>,
    raid: Option<raid::Raid>,
    goods: Option<goods::Goods>,
    withdrawal: Option<withdrawal::Withdrawal>,
    trial: Option<trial::Trial>,
    encounters: crate::catalogue::Encounters,
    // Not hashed: its effects are on the units.
    issue: Option<crate::issue::Issue>,
    // Not hashed: they decide what enemies choose to do, and a recording holds the choices.
    crew: Option<crate::crews::Crew>,
    /// Where each person on the patrol was told to stand.
    posts: std::collections::BTreeMap<UnitId, GridPos>,
    /// Hired hands who went home. Nobody saw them die.
    walked_out: Vec<UnitId>,
    pub(crate) amphibious_silt: bool,
    /// Agents and civilians share the fire and first aid rules, and evacuation orders
    /// reach the eight neighbours (ADR 0028, sections 5 and 11).
    pub(crate) even_rescue: bool,
    /// Whether people on a patrol strike again while their AP lasts, for `PERSON_DAMAGE` a blow
    /// (ADR 0003). Not hashed: the units hold the result.
    pub(crate) lighter_blows: bool,
    /// Confirmed in-sight area harm counts as deliberate (ADR 0028). Earlier attempts
    /// keep accidental scoring.
    pub(crate) deliberate_area: bool,
    /// Who a confirmed squad area attack may mark. Transient, not hashed.
    area_intent: Option<AreaIntent>,
    pub(crate) impact_rules: ImpactRules,
    pub(crate) pressure: Option<crate::pressure::Conditions>,
    leads: std::collections::BTreeMap<UnitId, awareness::Lead>,
    civic: civic_knacks::CivicState,
    field_skills: field_knacks::FieldSkills,
    uncanny: uncanny::UncannyState,
    partners: partners::PartnerState,
    lineup: Option<crate::soldiers::Lineup>,
    // Keep the seats even if a participant is later removed from the map.
    pub(crate) stabilisations: Vec<(UnitId, UnitId)>,
    pub(crate) staff_guide: Option<UnitId>,
    pub(crate) protection: Option<crate::policing::Protection>,
    team: Option<crate::factions::FieldTeam>,
    responders: Vec<ResponseTeam>,
    /// Every hidden Window is named (ADR 0057).
    marked: bool,
    objective: crate::objectives::Objective,
    // Immutable exit markers copied at dispatch for the objective display.
    pub(crate) evacuation_exits: Vec<GridPos>,
    units: Vec<(Unit, Ap)>,
    crowd: Crowd,
    round: Round,
    round_number: u32,
    /// Each patrolling enemy's beat (ADR 0014): the cells it walks, reversing at each end.
    /// Enemies with no beat do not patrol.
    beats: Vec<Patrol>,
    charges: Vec<belt::Charge>,
    chalk: chalk::Chalk,
    lasting: lasting::Lasting,
    /// Where each agent's spotter drone hovers.
    drones: std::collections::BTreeMap<UnitId, GridPos>,
    /// What everyone in a listening headset has heard.
    ears: std::collections::BTreeMap<UnitId, helmet::Ears>,
    salvage: Option<salvage::Salvage>,
    /// The dead, where they fell. Not hashed: they no longer take part.
    fallen: Vec<Unit>,
}

impl Battle {
    #[cfg(debug_assertions)]
    pub(crate) fn assert_invariants(&self) {
        for u in self.units() {
            if let Some(id) = u.carrier {
                debug_assert!(u.down.is_some());
                debug_assert_eq!(self.unit(id).map(Unit::pos), Some(u.pos));
                debug_assert_eq!(self.agent_passenger(id).map(Unit::id), Some(u.id));
                debug_assert!(self.crowd.passenger(id).is_none());
            }
        }
        for c in self.crowd.present() {
            if let Some(id) = c.carrier() {
                debug_assert!(c.down().is_some() || self.held_by(id).is_some());
                debug_assert_eq!(self.unit(id).map(Unit::pos), Some(c.pos()));
                debug_assert_eq!(self.crowd.passenger(id).map(Civilian::id), Some(c.id()));
            }
        }

        debug_assert!(
            self.units
                .iter()
                .all(|(u, ap)| ap.units() <= u16::from(u.endurance().cap()) * UNITS_PER_AP),
            "a unit's action points exceeded the battle cap"
        );
    }

    /// Start a battle. Every unit gets its first turn's AP when its turn begins, not here.
    pub fn new(units: Vec<Unit>) -> Self {
        Self::with_civilians(units, Vec::new())
    }

    /// Start a battle with civilians on the map. A civilian placed on a unit's tile is
    /// left out, so no tile starts with two occupants.
    pub fn with_civilians(units: Vec<Unit>, civilians: Vec<Civilian>) -> Self {
        let crowd = Crowd::new(
            civilians
                .into_iter()
                .filter(|c| !units.iter().any(|u| u.occupies(c.pos()))),
        );
        let round = Round::new(units.iter().map(|u| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
        let units = units.into_iter().map(|u| (u, Ap::empty())).collect();
        let mut battle = Self {
            charter: 0,
            trace_anchor: None,
            early_ward: None,
            shift: None,
            taps: None,
            raid: None,
            goods: None,
            withdrawal: None,
            trial: None,
            encounters: Default::default(),
            issue: None,
            crew: None,
            posts: Default::default(),
            walked_out: Vec::new(),
            amphibious_silt: true,
            even_rescue: true,
            lighter_blows: true,
            deliberate_area: true,
            area_intent: None,
            impact_rules: ImpactRules::Current,
            pressure: None,
            leads: Default::default(),
            civic: Default::default(),
            field_skills: Default::default(),
            uncanny: Default::default(),
            partners: Default::default(),
            lineup: None,
            stabilisations: Vec::new(),
            staff_guide: None,
            protection: None,
            team: None,
            responders: Vec::new(),
            marked: false,
            objective: Default::default(),
            evacuation_exits: Vec::new(),
            units,
            crowd,
            round,
            round_number: 1,
            beats: Vec::new(),
            charges: Vec::new(),
            chalk: Default::default(),
            lasting: Default::default(),
            drones: Default::default(),
            ears: Default::default(),
            salvage: None,
            fallen: Vec::new(),
        };
        // Nobody has a status yet, so the first turn only needs its AP. Surfaces under
        // a unit at the start take effect from its next turn.
        if let Some(id) = battle.active() {
            let ap = battle.ap_of(id).begin_turn();
            battle.set_ap(id, ap);
        }
        battle
    }

    /// Give an enemy a patrol beat (ADR 0014): the cells it walks in order, reversing at
    /// each end. The enemy should stand on the beat's first cell; it heads for the second.
    /// Consecutive cells must be adjacent on one level, so every step is a single move; a
    /// beat that is not is refused, rather than stored as a patrol that can never move.
    /// A beat of fewer than two cells removes the patrol.
    pub fn set_beat(&mut self, id: UnitId, beat: Vec<GridPos>) -> Result<(), BattleError> {
        let adjacent =
            |a: GridPos, b: GridPos| a.z == b.z && a.x.abs_diff(b.x) + a.y.abs_diff(b.y) == 1;
        if beat.windows(2).any(|w| !adjacent(w[0], w[1])) {
            return Err(BattleError::NotAdjacent);
        }
        self.beats.retain(|p| p.id != id);
        if beat.len() >= 2 {
            self.beats.push(Patrol {
                id,
                beat,
                heading: 1,
                forward: true,
            });
        }
        Ok(())
    }

    /// Every patrol, in the order they were set.
    pub fn patrols(&self) -> impl Iterator<Item = &Patrol> {
        self.beats.iter()
    }

    /// The patrol of an enemy, if it patrols.
    pub fn patrol_of(&self, id: UnitId) -> Option<&Patrol> {
        self.beats.iter().find(|p| p.id == id)
    }

    /// Once a patrolling enemy reaches the cell it was heading for, it heads for the next
    /// one along its beat, reversing at each end (ADR 0014).
    fn advance_patrol(&mut self, id: UnitId, now_at: GridPos) {
        if let Some(p) = self.beats.iter_mut().find(|p| p.id == id)
            && p.target() == Some(now_at)
        {
            p.advance();
        }
    }

    pub fn active(&self) -> Option<UnitId> {
        self.round.next_actor()
    }

    pub fn same_turn(&self, round: u32, actor: UnitId) -> bool {
        self.round_number == round && self.active() == Some(actor)
    }

    pub fn round_number(&self) -> u32 {
        self.round_number
    }

    /// Living units in roster order, without allocating or looking up each id.
    pub fn units(&self) -> impl Iterator<Item = &Unit> {
        self.units.iter().map(|(unit, _)| unit)
    }

    /// The standing carrier takes priority for a tile action even if their
    /// passenger has an earlier seat. Area effects still visit both bodies.
    pub fn occupant(&self, at: GridPos) -> Option<&Unit> {
        self.units()
            .filter(|u| u.occupies(at))
            .min_by_key(|u| u.down.is_some())
    }

    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.units().find(|u| u.id == id)
    }

    /// The exact pool in quarter-points (ADR 0011).
    pub fn ap_units(&self, id: UnitId) -> u16 {
        self.ap_of(id).units()
    }

    /// The facing of a unit (ADR 0019); `All` for an unknown id.
    pub fn facing(&self, id: UnitId) -> crate::fog::Facing {
        self.unit(id).map_or(crate::fog::Facing::All, Unit::facing)
    }

    pub fn ap(&self, id: UnitId) -> u8 {
        self.units
            .iter()
            .find(|(u, _)| u.id == id)
            .map_or(0, |(_, ap)| ap.get())
    }

    /// Every unit id in the battle, in the order they were added.
    pub fn unit_ids(&self) -> Vec<UnitId> {
        self.units.iter().map(|(u, _)| u.id).collect()
    }

    /// The units still to act this round, in order.
    pub fn queue_ids(&self) -> impl Iterator<Item = UnitId> + '_ {
        self.round.waiting()
    }

    pub(crate) fn use_legacy_injuries(&mut self) {
        self.crowd.legacy_injuries = true;
        self.even_rescue = false;
        self.deliberate_area = false;
    }
    pub(crate) fn set_persistent_exits(&mut self, enabled: bool) {
        self.crowd.persistent_exits = enabled;
        self.crowd.hides = enabled;
        self.crowd.unrest = enabled;
        self.crowd.queues = enabled;
    }
    /// Whether people use cover on their own (ADR 0025, amended 2026-12-23).
    pub fn uses_cover(&self) -> bool {
        self.crowd.hides
    }
    /// Whether people run out through a hazard and a fleeing crowd draws scrutiny (ADR 0028).
    pub fn counts_unrest(&self) -> bool {
        self.crowd.unrest
    }
    /// Whether people wait behind others leaving by the same exit (ADR 0025).
    pub fn queues_at_exits(&self) -> bool {
        self.crowd.queues
    }
    pub(crate) fn forget_queues(&mut self) {
        self.crowd.queues = false;
    }
    pub(crate) fn forget_exits(&mut self) {
        self.crowd.persistent_exits = false;
    }
    /// Whether a burning agent can be saved like a civilian, and evacuation orders work
    /// diagonally (ADR 0028, sections 5 and 11).
    pub fn even_rescue(&self) -> bool {
        self.even_rescue
    }
    /// Whether people on a patrol strike again while their AP lasts, for `PERSON_DAMAGE` a blow
    /// instead of one of `ATTACK_DAMAGE`.
    pub fn lighter_blows(&self) -> bool {
        self.lighter_blows
    }
    /// Whether confirmed in-sight area harm counts as deliberate (ADR 0028).
    pub fn deliberate_area(&self) -> bool {
        self.deliberate_area
    }

    /// Whether someone at `from` is close enough to order `to` out.
    pub fn in_order_reach(&self, grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
        if self.even_rescue {
            in_melee_reach(grid, from, to)
        } else {
            orthogonal_neighbour(grid, from, to)
        }
    }
    pub(crate) fn forget_unrest(&mut self) {
        self.crowd.unrest = false;
    }
    pub(crate) fn forget_cover(&mut self) {
        self.crowd.hides = false;
        for (unit, _) in &mut self.units {
            if unit.side == Side::Enemy {
                unit.weapon = None;
            }
        }
    }
    /// The civilians, on the map and evacuated, with what they have seen.
    pub fn crowd(&self) -> &Crowd {
        &self.crowd
    }

    /// Bring the news crew onto the map, once (ADR 0012). The replay layer calls this
    /// when a dispatched crew's travel time is up (`SimState::press_due`). Does nothing once
    /// the press is here or the battle is over. The crew looks around as it arrives.
    /// Returns whether any press arrived.
    pub(crate) fn admit_press(&mut self, grid: &TileGrid) -> bool {
        if self.crowd.has_press() || self.outcome().is_some() {
            return false;
        }
        let units: Vec<GridPos> = self.units().flat_map(Unit::cells).collect();
        let arrived = self.crowd.admit_press(grid, &units, self.reserved_exit()) > 0;
        if arrived {
            self.tram_press_arrived();
            self.notice_horrors(grid);
        }
        arrived
    }

    /// Whether no unit or civilian stands on `pos`. Used to find a free cell to move
    /// into; it does not check the map (use `TileGrid::in_bounds` for that).
    pub fn grid_free(&self, pos: GridPos) -> bool {
        !self.occupied(pos)
    }

    /// Whether a living unit has `status`.
    pub fn has_status(&self, id: UnitId, status: Status) -> bool {
        self.status_turns(id, status).is_some()
    }

    /// The turns left on a status, if the unit has it.
    pub fn status_turns(&self, id: UnitId, status: Status) -> Option<u8> {
        self.unit(id)?
            .conditions
            .iter()
            .find(|c| c.status == status)
            .map(|c| c.turns)
    }

    pub fn living(&self, side: Side) -> usize {
        self.units
            .iter()
            .filter(|(u, _)| u.side == side && u.down.is_none() && !u.is_shell())
            .count()
    }

    pub(crate) fn install_protection(&mut self, cover: crate::policing::Protection) {
        self.protection = Some(cover);
        if cover.occupant.is_some()
            && self.objective.task() == crate::objectives::Task::Evacuation
            && let Some(team) = &mut self.team
            && team.faction == crate::sites::PAX
        {
            team.acknowledge_order();
        }
    }
    pub fn team(&self) -> Option<crate::factions::FieldTeam> {
        self.team.or_else(|| {
            self.responders
                .iter()
                .find(|t| t.assignment == Assignment::Protection)
                .map(ResponseTeam::status)
        })
    }
    pub(crate) fn welcome_team(&mut self, faction: crate::grid::FactionId) {
        use crate::civilians::Affiliation;
        let mut people = self.crowd.present().to_vec();
        self.team = Some(crate::factions::FieldTeam {
            faction,
            progress: crate::factions::Progress::Assigned,
        });
        for (id, p) in crate::factions::CREW
            .into_iter()
            .zip(crate::factions::ARRIVAL)
        {
            people.push(
                if faction == crate::sites::PANORAMA && id == crate::factions::CREW[0] {
                    Civilian::press(id, p)
                } else {
                    Civilian::new(id, p, Affiliation::Faction(faction))
                },
            );
        }
        self.crowd = Crowd::new(people);
        if matches!(
            faction,
            crate::sites::CAISSON | crate::prototype_map::BIOTECH_HOUSE
        ) {
            let _ = self.crowd.order_evacuation(CivilianId(1));
        }
    }
    fn reserved_exit(&self) -> Option<GridPos> {
        (self.objective.task() == crate::objectives::Task::Infiltration)
            .then_some(crate::objectives::EXIT)
    }

    pub fn objective(&self) -> crate::objectives::Objective {
        self.objective
    }
    pub(crate) fn begin_search(&mut self, search: crate::orchard::Search) {
        self.objective.search = Some(search);
    }

    fn observe_search(&mut self, grid: &TileGrid) {
        if let Some(mut search) = self.objective.search {
            search.observe(grid, self);
            self.objective.search = Some(search);
        }
    }

    pub(crate) fn set_objective(
        &mut self,
        grid: &TileGrid,
        task: crate::objectives::Task,
        site: Option<crate::sites::Location>,
    ) {
        self.objective = crate::objectives::Objective::new(task, grid, self, site);
        if task == crate::objectives::Task::Evacuation {
            self.evacuation_exits = grid.exits().to_vec();
        }
    }
    pub fn outcome(&self) -> Option<Outcome> {
        if let Some(raid) = self.raid {
            return raid.result(self);
        }
        match &self.withdrawal {
            Some(w) => self.withdrawal_result(w),
            None => self.objective.result(self),
        }
    }

    /// Show the crowd the violence and noise recorded so far (ADR 0025), once.
    fn alarm(&mut self, grid: &TileGrid, effects: &mut ActionEffects) {
        self.ring(effects);
        effects.acts_rung = 0;
        let acts = std::mem::take(&mut effects.acts);
        self.hear(&acts);
        self.crowd.alarm(grid, &acts);
    }

    pub(crate) fn notice_horrors(&mut self, grid: &TileGrid) {
        self.observe_search(grid);
        let horrors: Vec<GridPos> = self
            .units
            .iter()
            .filter(|(u, _)| u.kind.is_horror())
            .flat_map(|(u, _)| u.cells())
            .collect();
        self.crowd.notice(grid, &horrors, &self.jammers());
        self.remember_witnesses(grid);
        self.notice_responders(grid, &horrors);
    }

    fn interact(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.operate_for(grid, effects, id, at)
    }
    fn operate_for(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        use crate::grid::Fixture;
        self.require_up(id)?;
        let actor = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if actor.side() != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        let from = actor.pos();
        let diagonal = from.x != at.x && from.y != at.y;
        if from.z != at.z
            || (grid.uses_legacy_terrain() && diagonal)
            || (from != at && !in_melee_reach(grid, from, at))
        {
            return Err(BattleError::OutOfRange);
        }
        let fixture = grid.fixture(at).ok_or(BattleError::Unavailable)?;
        let ap = self.price(id, self.interaction_cost(id, fixture))?;
        match fixture {
            Fixture::Door | Fixture::Console { .. } => {
                let door = if let Fixture::Console { door } = fixture {
                    door
                } else {
                    at
                };
                if !grid.open_door(door) {
                    return Err(BattleError::Unavailable);
                }
            }
            Fixture::Device(d) => {
                let swimmers = self.swimmers(grid, d);
                let credit = self.control_deed(grid, id, at, d);
                self.operate(grid, effects, at, d)?;
                self.credit_stranded(grid, id, swimmers);
                self.credit_control(grid, id, at, credit);
            }
            Fixture::Vent => grid.vent(at),
            Fixture::Lift => {
                let to = GridPos { z: at.z ^ 1, ..at };
                if grid.fixture(to) != Some(Fixture::Lift) {
                    return Err(BattleError::Unavailable);
                }
                if (from != at && self.occupied(at)) || self.occupied(to) {
                    return Err(BattleError::Occupied);
                }
                let actor = self.unit_mut(id).ok_or(BattleError::UnknownUnit)?;
                actor.pos = to;
                self.follow_passengers(id, to);
                effects.events.push(Event::Moved { unit: id, to });
            }
        }
        self.set_ap(id, ap);
        effects.events.push(Event::Operated { unit: id, fixture });
        if fixture == Fixture::Lift {
            self.step_onto_surface(grid, effects, id);
        }
        Ok(())
    }

    fn evacuate(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        let unit = self.unit(id).ok_or(BattleError::UnknownUnit)?.clone();
        if unit.side != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        let target = self
            .crowd
            .get(civilian)
            .ok_or(BattleError::UnknownCivilian)?;
        let target_pos = target.pos();
        let panicked = target.movement() == crate::civilians::Movement::Fleeing;
        if !self.in_order_reach(grid, unit.pos, target_pos) {
            return Err(BattleError::OutOfRange);
        }
        let ap = self.price(id, u16::from(EVACUATE_AP) * UNITS_PER_AP)?;
        self.crowd.order_evacuation(civilian).map_err(|e| match e {
            EvacuateError::NotPresent => BattleError::UnknownCivilian,
            EvacuateError::AlreadyEvacuating => BattleError::AlreadyEvacuating,
            EvacuateError::Down => BattleError::Unavailable,
            EvacuateError::Press => BattleError::Press,
        })?;
        self.set_ap(id, ap);
        // Only the primary recipient of an accepted order has a known guide.
        // This also applies to an experienced Usher with no further deed credit.
        if self.lineup.is_some()
            && self.objective.task() == crate::objectives::Task::Rescue
            && civilian == crate::objectives::STAFF
        {
            self.staff_guide = Some(id);
        }
        let group = self.usher_group(grid, id, civilian);
        self.guide(id, civilian, panicked);
        for &other in &group {
            let frightened = self
                .crowd
                .get(other)
                .is_some_and(|c| c.movement() == crate::civilians::Movement::Fleeing);
            if self.crowd.order_evacuation(other).is_ok() {
                self.guide(id, other, frightened);
            }
        }
        if let Some(agent) = self.unit_mut(id)
            && agent.deeds.is_some()
            && !agent.has_knack(Knack::Usher)
        {
            agent.evacuation_orders.push(civilian);
        }
        let told: Vec<_> = group.into_iter().chain([civilian]).collect();
        self.orders_given(&told, effects);
        // The order faces the civilian (ADR 0019), once it is accepted.
        self.face(id, unit.pos, target_pos);
        Ok(())
    }

    /// Visiting crews help once the Bureau has started moving the public out.
    fn orders_given(&mut self, told: &[CivilianId], effects: &mut ActionEffects) {
        if told.iter().all(|c| crate::factions::CREW.contains(c)) {
            return;
        }
        if let Some(team) = &mut self.team {
            let before = *team;
            team.acknowledge_order();
            if *team != before {
                effects.events.push(Event::Visitors(*team));
            }
        }
        self.request_support(effects);
    }

    fn require_active(&self, unit: UnitId) -> Result<(), BattleError> {
        if self.active() == Some(unit) {
            Ok(())
        } else {
            Err(BattleError::NotActive)
        }
    }

    fn set_watch(&mut self, id: UnitId, reactions: u8) {
        if let Some(unit) = self.unit_mut(id) {
            unit.reactions = reactions;
        }
    }

    fn require_up(&self, id: UnitId) -> Result<(), BattleError> {
        if self.is_knocked_down(id) {
            Err(BattleError::KnockedDown)
        } else if self.has_status(id, Status::Prone) {
            // Automatic standing already spent its cost if affordable.
            Err(BattleError::NotEnoughAp)
        } else {
            Ok(())
        }
    }

    fn unit_mut(&mut self, id: UnitId) -> Option<&mut Unit> {
        self.units
            .iter_mut()
            .find(|(u, _)| u.id == id)
            .map(|(u, _)| u)
    }

    /// What `id` has left after spending `units`, which it has not done yet.
    fn price(&self, id: UnitId, units: u16) -> Result<Ap, BattleError> {
        self.ap_of(id).spend(units).ok_or(BattleError::NotEnoughAp)
    }

    fn pay(&mut self, id: UnitId, units: u16) -> Result<(), BattleError> {
        let left = self.price(id, units)?;
        self.set_ap(id, left);
        Ok(())
    }

    fn ap_of(&self, id: UnitId) -> Ap {
        self.units
            .iter()
            .find(|(u, _)| u.id == id)
            .map_or(Ap::empty(), |(_, ap)| *ap)
    }

    fn endurance(&self, id: UnitId) -> Endurance {
        self.unit(id)
            .map_or_else(Endurance::default, Unit::endurance)
    }

    fn set_ap(&mut self, id: UnitId, ap: Ap) {
        let own_turn = self.active() == Some(id);
        let training = self.lineup.is_some_and(|l| l.tracks_veterans());
        if let Some((unit, slot)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            // Only accepted payments count. AP grants, partner reactions and
            // clearing a casualty's pool do not train the agent.
            if own_turn
                && training
                && !unit.trained_endurance
                && let Some(s) = unit.soldier
                && s.knacks.veteran
                && s.endurance.training().is_some()
            {
                unit.turn_spending += slot.units().saturating_sub(ap.units());
                unit.trained_endurance = unit.turn_spending >= s.endurance.required_units();
            }
            *slot = ap;
        }
    }

    fn occupied(&self, pos: GridPos) -> bool {
        self.units.iter().any(|(u, _)| u.occupies(pos)) || self.crowd.occupies(pos)
    }

    fn remove(&mut self, id: UnitId, effects: &mut ActionEffects) {
        if let Some(pos) = self.unit(id).map(Unit::pos) {
            let held = self.held_by(id).map(Civilian::id);
            self.crowd.unload(id, pos, false);
            if let Some(person) = held {
                self.crowd.frighten(person, pos);
                effects.events.push(Event::Freed { at: pos });
            }
        }
        self.drop_agent(id);
        self.drop_register(id);
        let kind = self.unit(id).map(Unit::kind);
        // A shell was counted when the Husk died.
        // The one on loan was no enemy, and its owner is paid in goodwill.
        let kind = kind.filter(|_| !self.is_lent(id));
        if let Some(kind) = kind.filter(|&k| k != UnitKind::Husk(HuskState::Shell)) {
            self.encounters.defeat(kind);
        }
        let loss = match kind {
            Some(UnitKind::Bulwark) => BULWARK_VALUE,
            Some(UnitKind::Vatborn) => VATBORN_VALUE,
            _ => 0,
        };
        effects.amarant_loss = effects.amarant_loss.saturating_add(loss);
        effects.events.push(Event::Killed { unit: id });
        self.drop_gear(id, effects);
        if let Some(unit) = self.unit(id).cloned() {
            self.fallen.push(Unit {
                carrier: None,
                ..unit
            });
        }
        self.units.retain(|(u, _)| u.id != id);
        self.round.remove(id);
    }
}
