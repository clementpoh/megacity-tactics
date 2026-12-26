//! What allies lend that nobody else knows about (ADR 0057): Pax's crowd stunner, the
//! Conservancy's mains key and the Senate's master seal. Caisson's keystone charge is in
//! `belt.rs`, with the other charges, and what lasts longer than a moment is in `lasting.rs`.
use super::*;
use crate::grid::{Flow, Latch};

pub const STUN_AP: u16 = 2;
/// Steps that a crowd stunner reaches on its own level. Walls stop it.
pub const STUN_RADIUS: u16 = 2;
pub const KEY_AP: u16 = 1;
pub const SEAL_AP: u16 = 1;

impl Battle {
    /// Everyone a crowd stunner set off by `bearer` would put on the floor, on any side.
    /// Its bearer knows to brace, and it does nothing to horrors.
    pub fn stunned(&self, grid: &TileGrid, bearer: UnitId) -> Vec<UnitId> {
        let Some(at) = self.unit(bearer).map(Unit::pos) else {
            return Vec::new();
        };
        let area = grid.foam_reach(at, STUN_RADIUS);
        self.units()
            .filter(|u| u.id != bearer && u.down.is_none() && !u.kind.is_horror())
            .filter(|u| u.cells().any(|p| area.contains(&p)))
            .map(Unit::id)
            .collect()
    }

    pub(super) fn stun(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        let item = Belt::CrowdStunner;
        let (unit, left) = self.belt_actor(id, item, STUN_AP)?;
        let at = unit.pos;
        let struck = self.stunned(grid, id);
        self.use_up(id, item, left);
        let people = self.crowd.daze(&grid.foam_reach(at, STUN_RADIUS));
        e.events.push(Event::Stunned {
            unit: id,
            at,
            people,
        });
        for unit in struck {
            self.record_knockdown(e, unit)?;
        }
        e.acts.push(Act {
            at,
            noise: Noise::Crash,
            seen: Vec::new(),
        });
        Ok(())
    }

    /// Flood or drain the room that the agent stands in, from a water main within reach.
    /// The main is not broken, so nobody is billed for it.
    pub(super) fn turn_key(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
        flow: Flow,
    ) -> Result<(), BattleError> {
        let item = Belt::MainsKey;
        let (unit, left) = self.belt_actor(id, item, KEY_AP)?;
        let from = unit.pos;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        if at != from && !in_melee_reach(grid, from, at) {
            return Err(BattleError::NotAdjacent);
        }
        if !grid.has_main(at) {
            return Err(BattleError::NotTargetable);
        }
        // A main that has been shut off has nothing to give.
        if (flow == Flow::Flood && grid.mains_off()) || grid.key_reach(from, flow).is_empty() {
            return Err(BattleError::Unavailable);
        }
        self.use_up(id, item, left);
        face_target(&mut self.units, id, from, at);
        let changed = grid.turn_key(from, flow);
        if flow == Flow::Flood {
            self.douse(&changed);
        }
        e.events.push(Event::TurnedKey { unit: id, at, flow });
        Ok(())
    }

    /// Lock an open or ordinary door, or open a locked one, from as far off as the agent can see
    /// it. A door is never locked on a civilian who then has no way out.
    pub(super) fn seal(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let item = Belt::MasterSeal;
        let (unit, left) = self.belt_actor(id, item, SEAL_AP)?;
        let from = unit.pos;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        let latch = grid.latch(at).ok_or(BattleError::NotTargetable)?;
        if at != from && !unit.sees_cell(grid, at) {
            return Err(BattleError::Blocked);
        }
        if latch == Latch::Lock {
            if self.occupied(at) {
                return Err(BattleError::Occupied);
            }
            if self.locks_in(grid, at) {
                return Err(BattleError::LocksIn);
            }
        }
        if !grid.turn_latch(at) {
            return Err(BattleError::Unavailable);
        }
        self.use_up(id, item, left);
        face_target(&mut self.units, id, from, at);
        e.events.push(Event::Sealed {
            unit: id,
            at,
            latch,
        });
        Ok(())
    }

    /// Whether locking the door at `at` would cut a civilian off from every exit.
    fn locks_in(&self, grid: &TileGrid, at: GridPos) -> bool {
        let mut locked = grid.clone();
        locked.turn_latch(at);
        let (before, after) = (grid.ways_out(), locked.ways_out());
        self.crowd
            .present()
            .iter()
            .map(Civilian::pos)
            .any(|p| before.contains(&p) && !after.contains(&p))
    }
}
