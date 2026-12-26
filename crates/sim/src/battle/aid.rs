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
/// The Vatborn that House Amarant lends.
const LENT: UnitId = UnitId(97);
const LENT_INITIATIVE: u8 = 5;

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

    /// Put Amarant's Vatborn beside the squad. It acts for itself: `enemy_ai::plan_turn` plays it.
    pub(crate) fn field_lent_vatborn(&mut self, grid: &TileGrid) {
        let agents = self.units().filter(|u| u.side == Side::Squad);
        let Some(lead) = agents.min_by_key(|u| u.id).map(Unit::pos) else {
            return;
        };
        let walk = crate::path::reachable(grid, lead, u32::MAX, |_| false);
        let post = walk
            .iter()
            .filter(|&(&p, _)| self.available_post(grid, p))
            .min_by_key(|&(&p, steps)| (p.z != lead.z, steps, p))
            .map(|(&p, _)| p);
        let Some(post) = post else {
            return;
        };
        let side = Side::Faction(crate::prototype_map::BIOTECH_HOUSE);
        let vatborn = Unit::new(LENT, side, post, VATBORN_HP, LENT_INITIATIVE);
        self.units
            .push((vatborn.with_kind(UnitKind::Vatborn), Ap::empty()));
        self.notice_horrors(grid);
        self.record_sightings(grid);
        self.round = Round::new(self.units().map(|u| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
    }

    /// Whether `id` is the Vatborn on loan, which fights on the squad's side.
    pub fn is_lent(&self, id: UnitId) -> bool {
        id == LENT
    }

    /// Whether the Vatborn on loan was killed.
    pub fn lost_loan(&self) -> bool {
        self.fallen.iter().any(|u| u.id == LENT)
    }

    /// Whether `enemy_ai::plan_turn` decides what `id` does: enemies, and the Vatborn on loan.
    pub fn plays_itself(&self, id: UnitId) -> bool {
        self.is_lent(id) || self.unit(id).is_some_and(|u| u.side == Side::Enemy)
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::civilians::Affiliation;
    use crate::enemy_ai::plan_turn;
    use crate::fog::Facing;
    use crate::grid::{Material, TileGridBuilder};
    use crate::prototype_map::part;

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    /// Two agents at the west wall, an enemy and a bystander further east, and the loan.
    fn hall(enemy: Unit) -> (TileGrid, Battle) {
        let mut floor = TileGridBuilder::new(16, 5, 1);
        for x in 0..16 {
            for y in 0..5 {
                // Whoever is east of the wall is out of the fight.
                let kind = if x == 13 {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                floor.place(at(x, y), part(kind, Material::Concrete, None, 0));
            }
        }
        let grid = floor.build();
        let agent = |id, y| {
            Unit::with_facing(UnitId(id), Side::Squad, at(0, y), 10, 9, Facing::East)
                .with_weapon(CARBINE)
        };
        let person = Civilian::new(CivilianId(1), at(9, 4), Affiliation::Public);
        let mut b = Battle::with_civilians(vec![agent(1, 1), agent(2, 3), enemy], vec![person]);
        b.field_lent_vatborn(&grid);
        (grid, b)
    }

    /// End every turn until it is `id`'s, playing whoever plays itself.
    fn until(grid: &mut TileGrid, b: &mut Battle, id: UnitId) {
        for _ in 0..12 {
            let active = b.active().unwrap();
            if active == id {
                return;
            }
            let orders = if b.plays_itself(active) {
                plan_turn(grid, b)
            } else {
                vec![Command::EndTurn]
            };
            for order in orders {
                b.apply(grid, order).unwrap();
            }
        }
        unreachable!("its turn never came");
    }

    fn enemy(x: u16) -> Unit {
        Unit::with_facing(UnitId(10), Side::Enemy, at(x, 2), 30, 1, Facing::West)
    }

    #[test]
    fn a_vatborn_on_loan_goes_for_the_enemy_and_whoever_sees_it_is_a_witness() {
        let (mut grid, mut b) = hall(enemy(6));
        assert_eq!(b.crowd().witnesses().count(), 1);
        for _ in 0..2 {
            until(&mut grid, &mut b, LENT);
            for order in plan_turn(&grid, &b) {
                b.apply(&mut grid, order).unwrap();
            }
        }
        assert!(b.unit(UnitId(10)).unwrap().hp() < 30);
        assert!(
            b.units()
                .filter(|u| u.side == Side::Squad)
                .all(|u| u.hp == 10)
        );
    }

    #[test]
    fn a_vatborn_on_loan_keeps_up_with_the_squad_and_stays_out_of_its_way() {
        let (mut grid, mut b) = hall(enemy(15));
        if let Some((u, _)) = b.units.iter_mut().find(|(u, _)| u.id == LENT) {
            u.pos = at(12, 2);
        }
        for _ in 0..5 {
            until(&mut grid, &mut b, LENT);
            for order in plan_turn(&grid, &b) {
                b.apply(&mut grid, order).unwrap();
            }
        }
        assert_eq!(b.unit(LENT).unwrap().pos().x, 1);
    }

    #[test]
    fn enemies_fight_a_vatborn_on_loan_and_its_death_is_no_kill_of_ours() {
        let (mut grid, mut b) = hall(enemy(6));
        if let Some((u, _)) = b.units.iter_mut().find(|(u, _)| u.id == LENT) {
            u.pos = at(5, 2);
            u.hp = 1;
        }
        until(&mut grid, &mut b, UnitId(10));
        let blow = Command::Attack {
            unit: UnitId(10),
            target: LENT,
        };
        let orders = plan_turn(&grid, &b);
        assert!(orders.contains(&blow), "{orders:?}");
        assert!(!b.lost_loan());
        let mut effects = ActionEffects::default();
        b.lethal(LENT, &mut effects);
        assert!(b.lost_loan() && b.unit(LENT).is_none());
        assert_eq!(effects.amarant_loss, 0);
        assert_eq!(b.reported_encounters().defeated(UnitKind::Vatborn), 0);
    }
}
