//! Deterministic replay skeleton (AGENTS.md, "Testing").
//!
//! A mission is a seed plus a command log. `step` is a pure function of the state
//! and one command, so replaying the same log from the same seed must reproduce the
//! same state, and `state_hash` gives a single value to compare.
//!
//! Nothing here reads the clock or an OS random source. The hash uses a fixed
//! algorithm (FNV-1a) with a fixed byte encoding, so it is stable across runs and
//! does not depend on `std`'s randomly-seeded hasher.

use crate::grid::{DamageOutcome, FactionId, GridPos, MapPart, TileGrid};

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
    Damage { at: GridPos, amount: u16 },
}

/// The full simulation state. Everything that affects the future must live here,
/// so that `state_hash` covers it.
#[derive(Clone, Debug)]
pub struct SimState {
    pub grid: TileGrid,
    pub rng: Rng,
    pub tick: u64,
    /// Collateral tallied per owning faction, in a fixed order.
    pub collateral: std::collections::BTreeMap<FactionId, u32>,
}

impl SimState {
    pub fn new(grid: TileGrid, seed: u64) -> Self {
        Self {
            grid,
            rng: Rng::new(seed),
            tick: 0,
            collateral: std::collections::BTreeMap::new(),
        }
    }
}

/// Apply one command and advance the tick. Pure: the same input always gives the
/// same output.
pub fn step(mut state: SimState, command: &Command) -> SimState {
    match command {
        Command::Damage { at, amount } => {
            if let DamageOutcome::Destroyed {
                owner: Some(owner),
                value,
                ..
            } = state.grid.damage(*at, *amount)
            {
                let total = state.collateral.entry(owner).or_insert(0);
                *total = total.saturating_add(value);
            }
        }
    }
    state.tick = state.tick.saturating_add(1);
    state
}

/// Replay a whole command log from a starting state.
pub fn replay(start: SimState, log: &[Command]) -> SimState {
    log.iter().fold(start, step)
}

/// FNV-1a 64-bit over a fixed byte encoding of the state. Covers map dimensions,
/// every cell, the RNG position, the tick and the collateral tally.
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
    }
    h.write_u64(state.rng.position());
    h.write_u64(state.tick);
    h.write_u64(state.collateral.len() as u64);
    for (faction, total) in &state.collateral {
        h.write_u64(u64::from(faction.0));
        h.write_u64(u64::from(*total));
    }
    h.finish()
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
            h.write_u64(e as u64);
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
