//! Panorama's spotter drone (ADR 0058). It flies out from its owner, hovers, and shows the
//! squad everything around it until the owner's next turn. Nobody can shoot from what it
//! sees: it is information, not a line of fire. Armed people who see it and no agent shoot at
//! it, and a drone that is hit is broken for the rest of the mission.
use super::*;
use crate::equipment::Backpack;
use crate::ranged::ShotMode;

pub const FLY_AP: u16 = 2;
/// Steps it can fly from its owner, through open cells on one level.
pub const DRONE_RANGE: u16 = 8;

impl Battle {
    /// Where each drone hovers, by owner.
    pub fn drones(&self) -> impl Iterator<Item = (UnitId, GridPos)> + '_ {
        self.drones.iter().map(|(&id, &at)| (id, at))
    }

    /// Every cell that `id` could send a drone to. AP is not checked.
    pub fn drone_reach(&self, grid: &TileGrid, id: UnitId) -> Vec<GridPos> {
        self.unit(id)
            .filter(|u| u.backpack() == Backpack::SpotterDrone && u.pack_uses > 0)
            .map_or_else(Vec::new, |u| grid.foam_reach(u.pos, DRONE_RANGE))
    }

    pub(super) fn fly(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(id, FLY_AP * UNITS_PER_AP)?;
        if !self
            .unit(id)
            .is_some_and(|u| u.backpack() == Backpack::SpotterDrone && u.pack_uses > 0)
        {
            return Err(BattleError::Unavailable);
        }
        if !grid.in_bounds(to) {
            return Err(BattleError::OffMap);
        }
        if from.z != to.z || manhattan(from, to) > DRONE_RANGE {
            return Err(BattleError::OutOfRange);
        }
        if !self.drone_reach(grid, id).contains(&to) {
            return Err(BattleError::Blocked);
        }
        if self.drones.get(&id) == Some(&to) {
            return Err(BattleError::Unavailable);
        }
        self.set_ap(id, left);
        self.drones.insert(id, to);
        e.events.push(Event::Flew { unit: id, to });
        Ok(())
    }

    /// A standard shot at `owner`'s drone. Any hit breaks it, whatever the gun does. The pack
    /// keeps the damage, so it is still broken if someone else picks it up.
    pub(super) fn shoot_drone(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        owner: UnitId,
        roll: AttackRoll,
    ) -> Result<(), BattleError> {
        self.require_up(id)?;
        self.require_active(id)?;
        if self.unit(id).is_none_or(|u| u.side != Side::Enemy) {
            return Err(BattleError::FriendlyFire);
        }
        let at = *self.drones.get(&owner).ok_or(BattleError::Unavailable)?;
        self.fire(grid, e, id, at, Some(ShotMode::Standard), None)?;
        let down = roll == AttackRoll::Hit;
        if down {
            self.drones.remove(&owner);
            if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == owner) {
                u.pack_uses = 0;
            }
        }
        e.events.push(Event::ShotDrone {
            attacker: id,
            owner,
            at,
            down,
        });
        Ok(())
    }

    /// A drone comes down with its owner, or when they put its pack on the floor.
    pub(super) fn land_drones(&mut self) {
        let mut drones = std::mem::take(&mut self.drones);
        drones.retain(|&id, _| {
            self.unit(id)
                .is_some_and(|u| u.down.is_none() && u.backpack() == Backpack::SpotterDrone)
        });
        self.drones = drones;
    }

    pub(super) fn encode_drones(&self, h: &mut crate::replay::Fnv1a) {
        if self.drones.is_empty() {
            return;
        }
        h.write_u64(0x0044_524F_4E45);
        h.write_u64(self.drones.len() as u64);
        for (id, at) in &self.drones {
            h.write_u64(id.0.into());
            for v in [at.x, at.y, at.z.into()] {
                h.write_u64(v.into());
            }
        }
    }
}
