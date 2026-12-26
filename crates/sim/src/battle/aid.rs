//! What an ally arranged before the squad arrived (ADR 0057): officers at an exit, a building
//! sent home over a gas leak, dry mains, and a mark on every hidden Window.
use super::*;
use crate::city::Aid;
use crate::objectives::{STAFF, Task};
use crate::ranged::CARBINE;

/// Independent field teams use 91 to 94.
pub(super) const EXIT_OFFICERS: [UnitId; 2] = [UnitId(95), UnitId(96)];
/// How far from the exit an officer can stand.
const EXIT_REACH: u16 = 4;

impl Battle {
    /// Send everybody home whom the mission is not about. Call it before anyone hidden is
    /// chosen from among them.
    pub(crate) fn send_home(&mut self) {
        if self.objective.task() == Task::Evacuation {
            return;
        }
        let listed = self.protection.and_then(|p| p.occupant);
        self.crowd.keep_only(|c| {
            c.id() == STAFF
                || Some(c.id()) == listed
                || crate::factions::CREW.contains(&c.id())
                || c.role() == crate::civilians::Role::Press
        });
    }

    /// Silt live in the water, and there is none coming.
    pub(crate) fn drive_out_silt(&mut self) {
        self.units.retain(|(u, _)| u.kind != UnitKind::Silt);
        self.round = Round::new(self.units().map(|u| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
    }

    pub(crate) fn mark_windows(&mut self) {
        self.marked = true;
    }

    /// Whether Skyward has named everyone hidden here.
    pub fn windows_marked(&self) -> bool {
        self.marked
    }

    /// Put two armed officers beside the way out nearest the squad. Without room for both,
    /// nobody comes.
    pub(crate) fn post_officers(&mut self, grid: &TileGrid) {
        let agents = self.units().filter(|u| u.side == Side::Squad);
        let Some(lead) = agents.min_by_key(|u| u.id).map(Unit::pos) else {
            return;
        };
        let walk = crate::path::reachable(grid, lead, u32::MAX, |_| false);
        let Some(exit) = grid
            .exits()
            .iter()
            .copied()
            .filter(|p| walk.contains_key(p))
            .min_by_key(|p| (walk.get(p), *p))
        else {
            return;
        };
        let away = |p: GridPos| crate::civilians::noise_distance(p, exit);
        let mut posts: Vec<_> = walk
            .keys()
            .copied()
            .filter(|&p| p.z == exit.z && away(p) <= EXIT_REACH && self.available_post(grid, p))
            .collect();
        posts.sort_by_key(|&p| (away(p), p));
        if let [first, second, ..] = posts[..] {
            self.hold_exit(first, second);
            self.notice_horrors(grid);
            self.round = Round::new(self.units().map(|u| Entry {
                unit: u.id,
                initiative: u.initiative,
            }));
        }
    }

    /// Face the nearest enemy in sight and keep a shot ready for whoever moves.
    pub(super) fn keep_watch(&mut self, grid: &TileGrid, id: UnitId, effects: &mut ActionEffects) {
        let Some(me) = self.unit(id) else {
            return;
        };
        let seen = self
            .units()
            .filter(|u| u.side.hostile_to(me.side) && u.down.is_none())
            .filter(|u| crate::fog::sees(grid, me.pos, u.pos))
            .min_by_key(|u| (crate::civilians::noise_distance(u.pos, me.pos), u.id));
        let facing = seen.and_then(|u| crate::enemy_ai::heading(me.pos, u.pos));
        let reactions = me.guard_capacity();
        if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            unit.facing = facing.unwrap_or(unit.facing);
        }
        self.set_watch(id, reactions);
        effects.events.push(Event::Watching { unit: id });
    }

    pub(super) fn officer(id: UnitId, side: Side, post: GridPos) -> Unit {
        Unit::new(id, side, post, OFFICER_HEALTH, OFFICER_INITIATIVE).with_weapon(CARBINE)
    }
}

const OFFICER_HEALTH: u16 = 8;
const OFFICER_INITIATIVE: u8 = 4;

impl crate::replay::SimState {
    /// The part of `aid` that changes who and what is on the map before the enemy settles in.
    pub(crate) fn arrange(&mut self, aid: Aid) {
        if aid.dry {
            self.shut_mains();
        }
        if aid.emptied {
            self.send_home();
        }
    }
}
