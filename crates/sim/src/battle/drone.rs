//! Panorama's spotter drone (ADR 0058). It flies out from its owner, hovers, and shows the
//! squad everything around it until the owner's next turn. Nobody can shoot from what it
//! sees: it is information, not a line of fire.
use super::*;
use crate::equipment::Backpack;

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
            .filter(|u| u.backpack() == Backpack::SpotterDrone)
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
        if self.unit(id).map(Unit::backpack) != Some(Backpack::SpotterDrone) {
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
