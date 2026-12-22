//! Field effects use only the deployment snapshot. Pending deeds become
//! usable on the next deployment after the campaign accepts the report.
use super::*;
use crate::civilians::{Movement, Role};
use crate::soldiers::Knacks;

const USHER_RADIUS: u16 = 2;
const SENTINEL_REACTIONS: u8 = 2;

impl Unit {
    pub fn has_knack(&self, k: Knack) -> bool {
        self.soldier.is_some_and(|s| s.knacks.has(k))
    }

    pub fn quickdraw_ready(&self) -> bool {
        self.has_knack(Knack::Quickdraw) && !self.quickdraw_used
    }

    pub fn guard_capacity(&self) -> u8 {
        if self.has_knack(Knack::Sentinel) {
            SENTINEL_REACTIONS
        } else {
            1
        }
    }

    pub fn reactions_left(&self) -> u8 {
        self.reactions
    }

    pub(crate) fn pending_knacks(&self) -> Knacks {
        self.deeds.unwrap_or_default()
    }

    pub(super) fn record_deed(&mut self, k: Knack) {
        if let Some(deeds) = &mut self.deeds {
            deeds.record(k);
        }
    }
}

impl Battle {
    /// Additional recipients of a valid adjacent order. Keep the group
    /// within the agent's current view, before the order changes facing.
    pub fn usher_group(&self, grid: &TileGrid, id: UnitId, primary: CivilianId) -> Vec<CivilianId> {
        let Some(agent) = self.unit(id).filter(|u| u.has_knack(Knack::Usher)) else {
            return Vec::new();
        };
        let from = agent.pos;
        self.crowd
            .present()
            .iter()
            .filter(|c| {
                let to = c.pos();
                c.id() != primary
                    && c.down().is_none()
                    && c.role() != Role::Press
                    && c.movement() != Movement::Evacuating
                    && from.z == to.z
                    && from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) <= USHER_RADIUS
                    && crate::fog::sees_from_facing(grid, from, to, agent.facing)
            })
            .map(Civilian::id)
            .collect()
    }

    pub(super) fn credit_evacuations(&mut self, previous: usize) {
        for civilian in &self.crowd.evacuated()[previous..] {
            for agent in self
                .units
                .iter_mut()
                .map(|(u, _)| u)
                .chain(self.withdrawal.iter_mut().flat_map(|w| w.safe.values_mut()))
            {
                if let Some(i) = agent
                    .evacuation_orders
                    .iter()
                    .position(|&c| c == civilian.id())
                {
                    agent.evacuation_orders.remove(i);
                    agent.record_deed(Knack::Usher);
                    break;
                }
            }
        }
    }
}
