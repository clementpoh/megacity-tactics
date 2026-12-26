//! What the Bureau builds from the Borer, the Husk and the Murmuration (ADR 0016): the cutting
//! rig (H5), Last stand (H8) and the flight harness (H10). The home-made charge (S5) that leads
//! to the first is in `belt.rs`, with the other charges.
use super::*;
use crate::equipment::Backpack;
use crate::grid::neighbours_on_level;
use crate::path::is_standable;

pub const CUT_AP: u16 = 2;
pub const LEAP_AP: u16 = 2;
/// How far one leap goes, in steps, however many levels it crosses.
pub const LEAP_RANGE: u16 = 4;
/// Turns of their own that an agent fights on for with no hit points left.
pub const STAND_TURNS: u8 = 2;

impl Unit {
    /// Turns left before an agent on their last stand goes down.
    pub fn last_stand(&self) -> Option<u8> {
        self.last_stand
    }
}

impl Battle {
    /// Cut straight through an adjacent wall, door or prop, or a raised floor beside or under
    /// the agent. There is no blast, and it is no louder than a suppressed shot unless
    /// something in the part goes off.
    pub(super) fn cut(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(id, CUT_AP * UNITS_PER_AP)?;
        if self
            .unit(id)
            .is_none_or(|u| u.backpack() != Backpack::CuttingRig)
        {
            return Err(BattleError::Unavailable);
        }
        self.fixes_to(grid, from, at)?;
        self.set_ap(id, left);
        face_target(&mut self.units, id, from, at);
        e.events.push(Event::Cut { unit: id, at });
        let first = e.acts.len();
        let damage = grid.cut(at);
        e.record(self.round_number, Some(from), damage);
        for act in &mut e.acts[first..] {
            if act.noise == Noise::Crash {
                act.noise = Noise::Muffled;
            }
        }
        Ok(())
    }

    /// Every tile that the flight harness on `id` could take them to. It flies over props,
    /// people, rails and gaps, up or down one level where there is open air, and never through
    /// a wall, a closed door or a floor. AP is not checked.
    pub fn leap_reach(&self, grid: &TileGrid, id: UnitId) -> Vec<GridPos> {
        let Some(from) = self
            .unit(id)
            .filter(|u| u.backpack() == Backpack::FlightHarness && u.pack_uses > 0)
            .map(Unit::pos)
        else {
            return Vec::new();
        };
        let empty = |p: GridPos| grid.in_bounds(p) && grid.get(p).is_none();
        let mut landings = Vec::new();
        for p in air(grid, from) {
            if grid.get(p).is_some() {
                landings.push(p);
            } else if let Some(z) = p.z.checked_sub(1) {
                landings.push(GridPos { z, ..p });
            }
        }
        let head = GridPos {
            z: from.z.saturating_add(1),
            ..from
        };
        if empty(head) {
            landings.extend(air(grid, head));
        }
        landings.retain(|&p| is_standable(grid, p) && !self.occupied(p));
        landings
    }

    pub(super) fn leap(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(id, LEAP_AP * UNITS_PER_AP)?;
        if self
            .unit(id)
            .is_none_or(|u| u.backpack() != Backpack::FlightHarness || u.pack_uses == 0)
        {
            return Err(BattleError::Unavailable);
        }
        if !grid.in_bounds(to) {
            return Err(BattleError::OffMap);
        }
        if from.z.abs_diff(to.z) > 1 || from.x.abs_diff(to.x) + from.y.abs_diff(to.y) > LEAP_RANGE {
            return Err(BattleError::OutOfRange);
        }
        if to == from || self.occupied(to) {
            return Err(BattleError::Occupied);
        }
        if !self.leap_reach(grid, id).contains(&to) {
            return Err(BattleError::Blocked);
        }
        self.set_ap(id, left);
        let facing = crate::fog::Facing::from_step(
            (i32::from(to.x) - i32::from(from.x)).signum(),
            (i32::from(to.y) - i32::from(from.y)).signum(),
        );
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.pos = to;
            u.facing = facing.unwrap_or(u.facing);
            u.pack_uses -= 1;
        }
        e.events.push(Event::Leapt { unit: id, to });
        e.events.push(Event::Moved { unit: id, to });
        e.acts.push(Act {
            at: from,
            noise: Noise::Crash,
            seen: Vec::new(),
        });
        self.step_onto_surface(grid, e, id);
        Ok(())
    }

    /// Whether an agent who just lost their last hit point is still on their feet. The dose
    /// works by itself, once, and nothing cuts it short.
    pub(super) fn stands(&mut self, id: UnitId, e: &mut ActionEffects) -> bool {
        let item = Belt::LastStand;
        let acting = self.active() == Some(id);
        let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) else {
            return false;
        };
        if u.last_stand.is_some() {
            return true;
        }
        if u.side != Side::Squad || u.soldier.is_none() || u.down.is_some() {
            return false;
        }
        let Some(slot) = u.belt.iter_mut().find(|held| **held == item) else {
            return false;
        };
        *slot = Belt::None;
        u.hp = 0;
        u.wounded = true;
        // The turn it happens in is not one of them.
        u.last_stand = Some(STAND_TURNS + u8::from(acting));
        self.note_used(item);
        e.events.push(Event::Stands { unit: id });
        true
    }

    /// Count one turn off a last stand. At the end the agent goes down like anyone else.
    pub(super) fn end_stand(&mut self, id: UnitId, e: &mut ActionEffects) {
        let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) else {
            return;
        };
        let Some(turns) = u.last_stand else { return };
        u.last_stand = Some(turns - 1).filter(|&t| t > 0);
        if u.last_stand.is_none() {
            self.fall(id, e);
        }
    }
}

/// The cells within a leap's range of `start` on its level, through anything but walls.
fn air(grid: &TileGrid, start: GridPos) -> Vec<GridPos> {
    let mut seen = vec![start];
    let mut frontier = vec![start];
    for _ in 0..LEAP_RANGE {
        let near = frontier.iter().flat_map(|&p| neighbours_on_level(p));
        let open = |p: GridPos| {
            grid.in_bounds(p) && grid.get(p).is_none_or(|part| part.kind != PartKind::Wall)
        };
        let next: Vec<_> = near.filter(|&p| open(p)).collect();
        frontier.clear();
        for p in next {
            if !seen.contains(&p) {
                seen.push(p);
                frontier.push(p);
            }
        }
    }
    seen
}

#[cfg(test)]
#[path = "inventions_tests.rs"]
mod tests;
