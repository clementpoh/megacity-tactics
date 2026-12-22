//! First contact is permanent for this encounter. Only a marked cell is
//! remembered in fog. The target's live coordinates still require sight.
use super::*;
use crate::fog::sees_from_facing;

pub const SPOTTER_BONUS: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sighting {
    pub scout: UnitId,
    pub round: u32,
    pub assisted: bool,
    pub mark: Option<GridPos>,
}

impl Unit {
    /// Last observed cell. This is never a substitute for current sight.
    pub fn mark(&self) -> Option<GridPos> {
        self.sighting?.mark
    }

    pub fn marked_for(&self, ally: &Unit) -> bool {
        ally.side == Side::Squad
            && self
                .sighting
                .is_some_and(|s| s.mark.is_some() && s.scout != ally.id)
    }
}

impl Battle {
    pub(crate) fn scout(&mut self, grid: &TileGrid, actor: Option<UnitId>) {
        if !self.lineup.is_some_and(|l| l.tracks_spotting()) {
            return;
        }
        // Prefer the discovering actor. For simultaneous passive discoveries
        // (deployment, doors or a moving enemy), break ties by seat.
        for i in 0..self.units.len() {
            let enemy = &self.units[i].0;
            if enemy.side != Side::Enemy || enemy.sighting.is_some_and(|s| s.mark.is_none()) {
                continue;
            }

            let observer = self
                .units()
                .filter(|u| u.side == Side::Squad && u.down.is_none())
                .filter_map(|u| {
                    enemy
                        .cells()
                        .find(|&at| sees_from_facing(grid, u.pos, at, u.facing))
                        .map(|at| (u, at))
                })
                .min_by_key(|(u, _)| (Some(u.id) != actor, u.id))
                .map(|(u, at)| (u.id, u.has_knack(Knack::Spotter), at));
            let Some((scout, trained, at)) = observer else {
                continue;
            };
            let sighting = self.units[i].0.sighting.get_or_insert(Sighting {
                scout,
                round: self.round_number,
                assisted: false,
                mark: trained.then_some(at),
            });
            if sighting.mark.is_some() {
                sighting.mark = Some(at);
            }
        }
    }

    pub(super) fn expire_marks(&mut self, next: UnitId) {
        for (enemy, _) in &mut self.units {
            if let Some(s) = &mut enemy.sighting
                && s.mark.is_some()
                && self.round_number > s.round
                && (s.scout == next || self.round_number - s.round > 1)
            {
                s.mark = None;
            }
        }
    }

    pub(super) fn assist(&mut self, attacker: UnitId, target: UnitId) {
        let Some(s) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == target)
            .and_then(|(u, _)| u.sighting.as_mut())
        else {
            return;
        };
        if s.assisted || s.scout == attacker || self.round_number.saturating_sub(s.round) > 1 {
            return;
        }
        s.assisted = true;
        let scout = s.scout;
        if let Some((agent, _)) = self.units.iter_mut().find(|(u, _)| u.id == scout) {
            agent.record_deed(Knack::Spotter);
        } else if let Some(agent) = self
            .withdrawal
            .as_mut()
            .and_then(|w| w.safe.get_mut(&scout))
        {
            agent.record_deed(Knack::Spotter);
        }
    }
}
