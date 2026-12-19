//! Deterministic replay skeleton (AGENTS.md, "Testing").
//!
//! A mission is a seed plus a command log. `step` is a pure function of the state
//! and one command, so replaying the same log from the same seed must reproduce the
//! same state, and `state_hash` gives a single value to compare.
//!
//! Nothing here reads the clock or an OS random source. The hash uses a fixed
//! algorithm (FNV-1a) with a fixed byte encoding, so it is stable across runs and
//! does not depend on `std`'s randomly-seeded hasher.

use std::collections::BTreeMap;

use crate::battle::{
    ActionEffects, AttackRoll, Battle, BattleError, Command as BattleCommand, Side, UnitKind,
};
use crate::civilians::{Affiliation, Awareness, Civilian, Movement, Nature, Role};
use crate::grid::{Cloud, DamageOutcome, FactionId, GridPos, MapPart, Surface, TileGrid};
use crate::scrutiny;

/// SplitMix64: a small seeded generator. Same seed, same sequence, on every platform.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The generator's internal position, for hashing. Two generators with equal
    /// positions produce identical sequences from then on.
    pub fn position(&self) -> u64 {
        self.state
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// One player or system action. More variants arrive with the prototype mission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Damage {
        at: GridPos,
        amount: u16,
    },
    /// A tactical command for the battle in progress. Ignored if no battle is running.
    Battle(BattleCommand),
}

/// The full simulation state. Everything that affects the future must live here,
/// so that `state_hash` covers it.
#[derive(Clone, Debug)]
pub struct SimState {
    grid: TileGrid,
    rng: Rng,
    tick: u64,
    /// Collateral tallied per owning faction, in a fixed order.
    collateral: BTreeMap<FactionId, u32>,
    /// The tactical battle, when one is running. Hashed with everything else.
    battle: Option<Battle>,
    /// Scrutiny drawn by events so far: bursts and rounds of fire (ADR 0012). The
    /// mission's total adds its length and the district's heat; see `scrutiny::total`.
    scrutiny: u32,
    /// The heat of the mission's district when the mission began (ADR 0012, `heat`).
    /// It counts toward the mission's scrutiny and never changes during the mission.
    district_heat: u32,
    /// The round on which the dispatched news crew reaches the map (ADR 0012). `None`
    /// until scrutiny reaches `scrutiny::PRESS_ARRIVES`. Set by `apply`, never cleared.
    press_due: Option<u32>,
    /// The last round in which gunfire drew scrutiny (ADR 0023, section 6) and the
    /// loudest level already counted for it, so a round counts once, at its loudest.
    /// `None` until the first shot or explosion.
    gunfire: Option<(u32, u32)>,
}

impl SimState {
    pub fn grid(&self) -> &TileGrid {
        &self.grid
    }

    pub fn battle(&self) -> Option<&Battle> {
        self.battle.as_ref()
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn rng_position(&self) -> u64 {
        self.rng.position()
    }

    pub fn collateral(&self) -> &BTreeMap<FactionId, u32> {
        &self.collateral
    }

    /// Scrutiny drawn by events, before adding mission length and starting district heat.
    pub fn event_scrutiny(&self) -> u32 {
        self.scrutiny
    }

    pub fn district_heat(&self) -> u32 {
        self.district_heat
    }

    pub fn press_due(&self) -> Option<u32> {
        self.press_due
    }

    pub fn new(grid: TileGrid, seed: u64) -> Self {
        Self {
            grid,
            rng: Rng::new(seed),
            tick: 0,
            collateral: BTreeMap::new(),
            battle: None,
            scrutiny: 0,
            district_heat: 0,
            press_due: None,
            gunfire: None,
        }
    }

    /// The start of a mission: the map, the seed, the battle, and the heat of the
    /// district it is in. A district already hot enough has the press on site from the
    /// first turn.
    pub fn mission(grid: TileGrid, seed: u64, battle: Battle, district_heat: u32) -> Self {
        let mut state = Self::new(grid, seed);
        state.battle = Some(battle);
        state.district_heat = district_heat;
        // A district already past the threshold has the press waiting: no travel.
        if district_heat >= scrutiny::PRESS_ARRIVES {
            state.press_due = state.battle.as_ref().map(Battle::round_number);
        }
        call_press(&mut state);
        state
    }
}

/// Why a command was refused. A refused command changes nothing but the tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepError {
    /// A battle command arrived when no battle is running.
    NoBattle,
    /// The battle refused the command.
    Battle(BattleError),
}

/// Apply one command and advance the tick. Pure: the same input always gives the
/// same output.
pub fn step(mut state: SimState, command: &Command) -> SimState {
    // A refused command changes nothing, and the tick still advances, so a replay log
    // stays aligned with the ticks it was recorded at.
    let _ = apply(&mut state, command);
    state
}

/// Apply one command in place and advance the tick, reporting whether it was refused.
/// `step` is this with the result dropped; the game uses this one so it can tell the
/// player why a click did nothing. Either way the tick advances.
pub fn apply(state: &mut SimState, command: &Command) -> Result<(), StepError> {
    apply_reporting_roll(state, command).map(|_| ())
}

/// `apply`, also returning the decided hit for an attack (`Some(true)` landed,
/// `Some(false)` missed), or `None` for any other command. The roll is made once, here; the
/// event list reads it rather than inferring a miss from hit points (ADR 0006, 0019).
pub fn apply_reporting_roll(
    state: &mut SimState,
    command: &Command,
) -> Result<Option<bool>, StepError> {
    apply_with_roll(state, command, None)
}

/// The one path a command takes through replay. `roll` is the decided hit for an attack;
/// `None` rolls it on the seeded RNG as usual. Tests use `Some` to force a miss, and the event
/// list reads the decided value, so the state and the events always agree.
pub fn apply_with_roll(
    state: &mut SimState,
    command: &Command,
    roll: Option<bool>,
) -> Result<Option<bool>, StepError> {
    apply_recording_effects(state, command, roll).map(|(decided, _)| decided)
}

pub(crate) fn apply_recording_effects(
    state: &mut SimState,
    command: &Command,
    roll: Option<bool>,
) -> Result<(Option<bool>, ActionEffects), StepError> {
    let mut decided = None;
    let mut recorded = ActionEffects::default();
    let result = match command {
        Command::Damage { at, amount } => {
            // A raw map command: it reports every part a chain broke, but touches no units.
            for (_, outcome) in state.grid.damage_chain(*at, *amount).outcomes {
                tally(&mut state.collateral, &outcome);
                state.scrutiny = state
                    .scrutiny
                    .saturating_add(scrutiny::from_damage(&outcome));
            }
            Ok(())
        }
        Command::Battle(battle_command) => match state.battle.as_mut() {
            Some(battle) => {
                let round_before = battle.round_number();
                let fire_before = has_fire(&state.grid);
                // Draw once for an accepted attack, even at 100%. Carry the preview's
                // cover cell through a miss without a second roll or grid search.
                let resolution = if let Some((chance, cover)) =
                    battle.attack_preview(&state.grid, *battle_command)
                    && battle.check(&state.grid, *battle_command).is_ok()
                {
                    let hits =
                        roll.unwrap_or_else(|| state.rng.next_u64() % 100 < u64::from(chance));
                    decided = Some(hits);
                    if hits {
                        AttackRoll::Hit
                    } else {
                        AttackRoll::Miss { cover }
                    }
                } else {
                    AttackRoll::Hit
                };
                let result =
                    battle.apply_recording_effects(&mut state.grid, *battle_command, resolution);
                // Each round that ended during this command, with fire burning through
                // it, draws scrutiny once (ADR 0012).
                let rounds_ended = battle.round_number().saturating_sub(round_before);
                if rounds_ended > 0 && (fire_before || has_fire(&state.grid)) {
                    state.scrutiny = state
                        .scrutiny
                        .saturating_add(rounds_ended.saturating_mul(scrutiny::FIRE_ROUND));
                }
                // A round with a shot fired or an explosion draws scrutiny once, at the
                // loudest level heard in it (ADR 0023, section 6; ADR 0026). A louder act later
                // in the round adds only the difference. Counted against the round the
                // command started in.
                let level = result.as_ref().map_or(0, |effects| {
                    let shot = matches!(battle_command, BattleCommand::Shoot { .. });
                    if shot || effects.exploded {
                        scrutiny::GUNFIRE_ROUND
                    } else {
                        0
                    }
                });
                let counted = match state.gunfire {
                    Some((round, counted)) if round == round_before => counted,
                    _ => 0,
                };
                if level > counted {
                    state.gunfire = Some((round_before, level));
                    state.scrutiny = state.scrutiny.saturating_add(level - counted);
                }
                result
                    .map(|effects| {
                        for outcome in &effects.damage {
                            tally(&mut state.collateral, outcome);
                            state.scrutiny = state
                                .scrutiny
                                .saturating_add(scrutiny::from_damage(outcome));
                        }
                        recorded = effects;
                    })
                    .map_err(StepError::Battle)
            }
            None => Err(StepError::NoBattle),
        },
    };
    call_press(state);
    state.tick = state.tick.saturating_add(1);
    #[cfg(debug_assertions)]
    {
        if let Some(battle) = state.battle() {
            battle.assert_invariants();
        }
        debug_assert!(
            state.press_due.is_none()
                || (state.battle.is_some() && scrutiny::total(state) >= scrutiny::PRESS_ARRIVES),
            "only a battle past the scrutiny threshold can have a press arrival scheduled"
        );
    }
    result.map(|()| (decided, recorded))
}

/// Once the mission's scrutiny reaches `scrutiny::PRESS_ARRIVES`, a news crew is
/// dispatched, and it arrives `scrutiny::press_travel` rounds later (ADR 0012, review).
/// Checked after every command, refused or not, so the clock starts the moment the
/// threshold is reached and the crew arrives as its round begins; a crew that found
/// every exit taken tries again after the next command.
fn call_press(state: &mut SimState) {
    let Some(round) = state.battle.as_ref().map(Battle::round_number) else {
        return;
    };
    if state.press_due.is_none() && scrutiny::total(state) >= scrutiny::PRESS_ARRIVES {
        let travel = scrutiny::press_travel(state.district_heat);
        state.press_due = Some(round.saturating_add(travel));
    }
    if state.press_due.is_some_and(|due| round >= due)
        && let Some(battle) = state.battle.as_mut()
    {
        battle.admit_press(&state.grid);
    }
}

fn has_fire(grid: &TileGrid) -> bool {
    grid.iter()
        .any(|(p, _)| matches!(grid.surface(p), Some(Surface::Fire { .. })))
}

/// Add a destroyed part to the collateral tally: its value to its owner, and the value
/// of any city system that broke with it to the system's owner. Every path that damages
/// the map goes through here, so a part is counted once, when it is destroyed.
fn tally(collateral: &mut BTreeMap<FactionId, u32>, outcome: &DamageOutcome) {
    let DamageOutcome::Destroyed {
        owner,
        value,
        released,
    } = outcome
    else {
        return;
    };
    let losses = [(*owner, *value)]
        .into_iter()
        .chain(released.map(|e| (e.owner, e.value)));
    for (faction, value) in losses {
        if let Some(faction) = faction {
            let total = collateral.entry(faction).or_insert(0);
            *total = total.saturating_add(value);
        }
    }
}

/// Replay a whole command log from a starting state.
pub fn replay(start: SimState, log: &[Command]) -> SimState {
    log.iter().fold(start, step)
}

/// FNV-1a 64-bit over a fixed byte encoding of the state. Covers map dimensions,
/// every cell with its part and surface, the RNG position, the tick and the collateral tally.
pub fn state_hash(state: &SimState) -> u64 {
    let mut h = Fnv1a::new();
    let (w, d, l) = state.grid.dims();
    h.write_u64(u64::from(w));
    h.write_u64(u64::from(d));
    h.write_u64(u64::from(l));
    // Exits are written only when a map lists some, so maps without them hash as they
    // did before exits existed.
    if !state.grid.exits().is_empty() {
        h.write_u64(state.grid.exits().len() as u64);
        for p in state.grid.exits() {
            h.write_u64(u64::from(p.x));
            h.write_u64(u64::from(p.y));
            h.write_u64(u64::from(p.z));
        }
    }
    if !state.grid.fixtures().is_empty() {
        use crate::grid::Fixture;
        h.write_u64(0x46495854555245);
        h.write_u64(state.grid.fixtures().len() as u64);
        for &(p, fixture) in state.grid.fixtures() {
            h.write_u64(position_code(p));
            h.write_u64(match fixture {
                Fixture::Door => 1,
                Fixture::Lift => 2,
                Fixture::Vent => 3,
                Fixture::Console { .. } => 4,
            });
            if let Fixture::Console { door } = fixture {
                h.write_u64(position_code(door));
            }
        }
    }
    for (pos, part) in state.grid.iter() {
        h.write_u64(u64::from(pos.x));
        h.write_u64(u64::from(pos.y));
        h.write_u64(u64::from(pos.z));
        match part {
            None => h.write_u64(0),
            Some(p) => {
                h.write_u64(1);
                write_part(&mut h, p);
            }
        }
        h.write_u64(surface_code(state.grid.surface(pos), state.grid.cloud(pos)));
    }
    h.write_u64(state.rng.position());
    h.write_u64(state.tick);
    h.write_u64(state.collateral.len() as u64);
    for (faction, total) in &state.collateral {
        h.write_u64(u64::from(faction.0));
        h.write_u64(u64::from(*total));
    }
    // Written only once it is non-zero, so states without chaos hash as they did
    // before scrutiny existed.
    // The tag keeps it apart from the battle's 0 or 1 that follows.
    if state.scrutiny > 0 {
        h.write_u64(SCRUTINY_TAG);
        h.write_u64(u64::from(state.scrutiny));
    }
    // The same for the district's heat.
    if state.district_heat > 0 {
        h.write_u64(HEAT_TAG);
        h.write_u64(u64::from(state.district_heat));
    }
    // And for the press's arrival round, once a crew is dispatched.
    if let Some(due) = state.press_due {
        h.write_u64(PRESS_DUE_TAG);
        h.write_u64(u64::from(due));
    }
    // And for the last round gunfire was counted.
    if let Some((round, level)) = state.gunfire {
        h.write_u64(GUNFIRE_TAG);
        h.write_u64(u64::from(round));
        h.write_u64(u64::from(level));
    }
    match &state.battle {
        None => h.write_u64(0),
        Some(b) => {
            h.write_u64(1);
            write_battle(&mut h, b);
        }
    }
    h.finish()
}

/// Hash a battle in a fixed order: round, active unit, every unit with its AP, and the
/// queue order. Units are written sorted by id so the encoding does not depend on the
/// order they were added.
fn write_battle(h: &mut Fnv1a, b: &Battle) {
    if let Some(team) = b.team() {
        h.write_u64(0x43524557);
        h.write_u64(u64::from(team.faction.0));
        h.write_u64(team.progress as u64);
    }
    let objective = b.objective();
    if objective.task() != crate::objectives::Task::Combat {
        h.write_u64(0x4f424a454354);
        h.write_u64(objective.task() as u64);
        h.write_u64(u64::from(objective.progress));
        h.write_u64(objective.courier.map_or(u64::MAX, |id| u64::from(id.0)));
        for p in objective.points {
            h.write_u64(p.map_or(u64::MAX, |p| {
                u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.z) << 32
            }));
        }
    }
    h.write_u64(u64::from(b.round_number()));
    h.write_u64(b.active().map_or(u64::MAX, |u| u64::from(u.0)));
    let mut ids: Vec<_> = b.unit_ids();
    ids.sort_unstable();
    h.write_u64(ids.len() as u64);
    for id in ids {
        h.write_u64(u64::from(id.0));
        if let Some(u) = b.unit(id) {
            h.write_u64(match u.side() {
                Side::Squad => 0,
                Side::Enemy => 1,
            });
            h.write_u64(u64::from(u.pos().x));
            h.write_u64(u64::from(u.pos().y));
            h.write_u64(u64::from(u.pos().z));
            h.write_u64(u64::from(u.hp()));
            h.write_u64(u64::from(u.initiative()));
            // Only an armed unit writes its weapon, so battles without weapons hash as they did
            // before weapons existed (ADR 0023).
            if let Some(w) = u.weapon() {
                h.write_u64(WEAPON_TAG);
                h.write_u64(u64::from(w.ap));
                h.write_u64(u64::from(w.damage));
                h.write_u64(u64::from(w.accuracy));
                h.write_u64(u64::from(w.optimal_range));
                h.write_u64(u64::from(w.max_range));
            }
            // Only kinds other than standard are written, so battles without them hash
            // as they did before kinds existed. The tag keeps it apart from the AP after.
            if u.kind() != UnitKind::Standard {
                h.write_u64(KIND_TAG);
                h.write_u64(match u.kind() {
                    UnitKind::Standard => 0,
                    UnitKind::Silt => 1,
                    UnitKind::Window => 2,
                });
            }
        }
        h.write_u64(u64::from(b.ap_units(id)));
    }
    let queue: Vec<_> = b.queue_ids().collect();
    h.write_u64(queue.len() as u64);
    for id in queue {
        h.write_u64(u64::from(id.0));
    }
    // Patrols (ADR 0014): each enemy's beat and where it is heading, in unit id order. A
    // battle with no patrols writes nothing here, so its hash is the one it had before.
    let mut patrols: Vec<_> = b.patrols().collect();
    patrols.sort_by_key(|p| p.id());
    for p in patrols {
        h.write_u64(1);
        h.write_u64(u64::from(p.id().0));
        h.write_u64(p.beat().len() as u64);
        for c in p.beat() {
            h.write_u64(u64::from(c.x));
            h.write_u64(u64::from(c.y));
            h.write_u64(u64::from(c.z));
        }
        h.write_u64(p.heading_index() as u64);
        h.write_u64(u64::from(p.is_forward()));
    }
    let crowd = b.crowd();
    h.write_u64(crowd.present().len() as u64);
    for c in crowd.present() {
        write_civilian(h, c);
    }
    h.write_u64(crowd.evacuated().len() as u64);
    for c in crowd.evacuated() {
        write_civilian(h, c);
    }
}

/// Hash one civilian. Civilians on the map are already in id order, and the evacuated
/// list keeps the order they left in, which is itself part of the state.
fn write_civilian(h: &mut Fnv1a, c: &Civilian) {
    h.write_u64(u64::from(c.id().0));
    h.write_u64(u64::from(c.pos().x));
    h.write_u64(u64::from(c.pos().y));
    h.write_u64(u64::from(c.pos().z));
    match c.affiliation() {
        Affiliation::Public => h.write_u64(0),
        Affiliation::Faction(f) => {
            h.write_u64(1);
            h.write_u64(u64::from(f.0));
        }
    }
    h.write_u64(match c.awareness() {
        Awareness::Unaware => 0,
        Awareness::Witness => 1,
    });
    h.write_u64(match c.movement() {
        Movement::Staying => 0,
        Movement::Evacuating => 1,
        Movement::Fleeing => 2,
    });
    // A shopper's routine home (ADR 0014). Passers-by write nothing, so a battle with no
    // shoppers hashes as it did before routines existed.
    if let Some(home) = c.home() {
        h.write_u64(2);
        h.write_u64(u64::from(home.x));
        h.write_u64(u64::from(home.y));
        h.write_u64(u64::from(home.z));
    }
    // Only a hidden Window writes its nature, so crowds without one hash as before.
    if c.nature() == Nature::Window {
        h.write_u64(WINDOW_TAG);
    }
    // Only the press writes its role, so crowds without press hash as before.
    if c.role() == Role::Press {
        h.write_u64(PRESS_TAG);
    }
    // Harm (ADR 0026): only a hurt civilian writes it.
    if c.is_hurt() {
        h.write_u64(HURT_TAG);
    }
    // Fear (ADR 0025): only a frightened civilian writes it, so calm crowds hash as before.
    if let Some(f) = c.fear() {
        h.write_u64(FEAR_TAG);
        h.write_u64(u64::from(f.x));
        h.write_u64(u64::from(f.y));
        h.write_u64(u64::from(f.z));
        h.write_u64(u64::from(c.is_spreading_panic()));
    }
}

/// One word per cell for its surface and cloud: the surface in the low 32 bits, the
/// cloud in the high 32, each a kind plus its rounds left. A cell with neither is 0 and
/// plain water is 1, as before clouds and timed surfaces existed.
fn surface_code(surface: Option<Surface>, cloud: Option<Cloud>) -> u64 {
    let ground = match surface {
        None => 0,
        Some(Surface::Water) => 1,
        Some(Surface::ElectrifiedWater { rounds }) => 2 | u64::from(rounds) << 8,
        Some(Surface::Fire { rounds }) => 3 | u64::from(rounds) << 8,
    };
    let air = match cloud {
        None => 0,
        Some(Cloud::Steam { rounds }) => 1 | u64::from(rounds) << 8,
    };
    ground | air << 32
}

fn write_part(h: &mut Fnv1a, p: &MapPart) {
    h.write_u64(p.kind as u64);
    h.write_u64(p.material as u64);
    match p.owner {
        None => h.write_u64(0),
        Some(f) => {
            h.write_u64(1);
            h.write_u64(u64::from(f.0));
        }
    }
    h.write_u64(u64::from(p.value));
    h.write_u64(u64::from(p.hp));
    match p.embedded {
        None => h.write_u64(0),
        Some(e) => {
            h.write_u64(1);
            h.write_u64(e.system as u64);
            match e.owner {
                None => h.write_u64(0),
                Some(f) => {
                    h.write_u64(1);
                    h.write_u64(u64::from(f.0));
                }
            }
            h.write_u64(u64::from(e.value));
        }
    }
}

/// Marks the scrutiny field in the hash encoding.
const SCRUTINY_TAG: u64 = 0x5C;
/// Marks the district heat field in the hash encoding.
const HEAT_TAG: u64 = 0x4EA7;
/// Marks a press civilian in the hash encoding.
const PRESS_TAG: u64 = 0x9E55;
/// Marks the press's arrival round in the hash.
const PRESS_DUE_TAG: u64 = 0xD0E;
/// Marks the last round gunfire drew scrutiny in the hash.
const GUNFIRE_TAG: u64 = 0x6F1E;
/// Marks a unit kind other than standard in the battle encoding (ADR 0020).
const KIND_TAG: u64 = 0x5117;
/// Marks a unit's weapon in the battle encoding (ADR 0023). Written only for an armed unit,
/// so battles without weapons hash as they did before weapons existed.
const WEAPON_TAG: u64 = 0x9EA0;
/// Marks a civilian hurt in a blast (ADR 0026).
const HURT_TAG: u64 = 0x4A27;
/// Marks a frightened civilian in the crowd encoding (ADR 0025).
const FEAR_TAG: u64 = 0xFEA2;
/// Marks a hidden Window in the crowd encoding (ADR 0021).
const WINDOW_TAG: u64 = 0x3171;

struct Fnv1a(u64);

impl Fnv1a {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    fn new() -> Self {
        Self(Self::OFFSET)
    }

    fn write_u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(Self::PRIME);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

fn position_code(p: crate::grid::GridPos) -> u64 {
    (u64::from(p.z) << 32) | (u64::from(p.y) << 16) | u64::from(p.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_press_arrival_round_is_part_of_the_state_hash() {
        let cold = SimState::mission(TileGrid::new(1, 1, 1), 1, Battle::new(Vec::new()), 0);
        let mut dispatched = cold.clone();
        dispatched.press_due = Some(99);
        assert_ne!(state_hash(&cold), state_hash(&dispatched));
    }
}
