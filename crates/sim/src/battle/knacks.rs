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

    /// A knife in trained hands goes between the plates of a suit.
    pub fn finds_gaps(&self) -> bool {
        self.has_knack(Knack::Knifework) && self.has_blade()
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
    /// Credit a deed from the second set of knacks, unless this attempt began before them.
    /// An agent who has already left the field still gets it.
    pub(super) fn practise(&mut self, id: UnitId, k: Knack) {
        debug_assert!(Knack::FIELDCRAFT.contains(&k));
        if !self.lineup.is_some_and(|l| l.tracks_fieldcraft()) {
            return;
        }
        if let Some((agent, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            agent.record_deed(k);
        } else if let Some(agent) = self.withdrawal.as_mut().and_then(|w| w.safe.get_mut(&id)) {
            agent.record_deed(k);
        }
    }

    pub(super) fn trained(&self, id: UnitId, k: Knack) -> bool {
        self.unit(id).is_some_and(|u| u.has_knack(k))
    }

    /// Whether one baton hit from `id` puts `target` out: with Quiet hands, against a
    /// single-tile enemy who neither sees the squad nor has a lead on it.
    pub fn takedown(&self, grid: &TileGrid, id: UnitId, target: UnitId) -> bool {
        self.trained(id, Knack::QuietHands)
            && self.lead(target).is_none()
            && self.unit(target).is_some_and(|u| {
                u.side == Side::Enemy
                    && u.down.is_none()
                    && u.footprint == Footprint::Single
                    && crate::enemy_ai::nearest_enemy(grid, self, target, u.side).is_none()
            })
    }

    /// Whether a load leaves `id` a hand free for this order. A Bearer keeps their
    /// secondary: the sidearm, the knife, the hammer or the baton.
    pub(super) fn one_handed(&self, id: UnitId, command: Command) -> bool {
        self.trained(id, Knack::Bearer)
            && match command {
                Command::SidearmShot { .. } | Command::Subdue { .. } => true,
                Command::Attack { .. } => self.unit(id).is_some_and(|u| !u.unarmed()),
                _ => false,
            }
    }

    /// Knock someone over. A Breakfall agent only goes prone, so they keep their turn.
    pub(super) fn topple(&mut self, e: &mut ActionEffects, id: UnitId) {
        if self.trained(id, Knack::Breakfall) {
            self.lay_prone(e, id);
        } else {
            let _ = self.record_knockdown(e, id);
        }
    }

    /// Leave someone prone. A Breakfall agent keeps their feet.
    pub(super) fn trip(&mut self, e: &mut ActionEffects, id: UnitId) {
        if !self.trained(id, Knack::Breakfall) {
            self.lay_prone(e, id);
        }
    }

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
