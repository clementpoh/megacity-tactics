//! Deterministic replay skeleton (AGENTS.md, "Testing").
//!
//! A mission is a seed plus a command log. `step` is a pure function of the state
//! and one command, so replaying the same log from the same seed must reproduce the
//! same state, and `state_hash` gives a single value to compare.
//!
//! Nothing here reads the clock or an OS random source. The hash uses a fixed
//! algorithm (FNV-1a) with a fixed byte encoding, so it is stable across runs and
//! does not depend on `std`'s randomly-seeded hasher.

use crate::battle::{Battle, Command as BattleCommand, Side};
use std::collections::BTreeMap;

use crate::grid::{DamageOutcome, FactionId, GridPos, MapPart, Surface, TileGrid};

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
    pub grid: TileGrid,
    pub rng: Rng,
    pub tick: u64,
    /// Collateral tallied per owning faction, in a fixed order.
    pub collateral: BTreeMap<FactionId, u32>,
    /// The tactical battle, when one is running. Hashed with everything else.
    pub battle: Option<Battle>,
}

impl SimState {
    pub fn new(grid: TileGrid, seed: u64) -> Self {
        Self {
            grid,
            rng: Rng::new(seed),
            tick: 0,
            collateral: BTreeMap::new(),
            battle: None,
        }
    }
}

/// Apply one command and advance the tick. Pure: the same input always gives the
/// same output.
pub fn step(mut state: SimState, command: &Command) -> SimState {
    match command {
        Command::Damage { at, amount } => {
            let outcome = state.grid.damage(*at, *amount);
            tally(&mut state.collateral, &outcome);
        }
        Command::Battle(battle_command) => {
            if let Some(battle) = state.battle.as_mut() {
                // A refused command changes nothing, and the tick still advances, so a
                // replay log stays aligned with the ticks it was recorded at.
                if let Ok(Some(outcome)) = battle.apply(&mut state.grid, *battle_command) {
                    tally(&mut state.collateral, &outcome);
                }
            }
        }
    }
    state.tick = state.tick.saturating_add(1);
    state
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
        h.write_u64(match state.grid.surface(pos) {
            None => 0,
            Some(Surface::Water) => 1,
        });
    }
    h.write_u64(state.rng.position());
    h.write_u64(state.tick);
    h.write_u64(state.collateral.len() as u64);
    for (faction, total) in &state.collateral {
        h.write_u64(u64::from(faction.0));
        h.write_u64(u64::from(*total));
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
        }
        h.write_u64(u64::from(b.ap(id)));
    }
    let queue: Vec<_> = b.queue_ids().collect();
    h.write_u64(queue.len() as u64);
    for id in queue {
        h.write_u64(u64::from(id.0));
    }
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
