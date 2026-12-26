//! A lead is a place, never a handle to a hidden actor (ADR 0038).
use super::*;
use crate::{
    civilians::noise_distance,
    pressure::{self, Conditions},
    replay::Fnv1a,
};

const MEMORY_ROUNDS: u32 = 3;
const CALL_RADIUS: u16 = 6;

#[derive(Clone, Copy, Debug)]
pub(super) struct Lead {
    at: GridPos,
    round: u32,
    turn_to_sound: bool,
}

impl Battle {
    pub(crate) fn prepare(&mut self, grid: &mut TileGrid, c: Conditions) {
        self.pressure = Some(c);
        if c.spread >= pressure::INFILTRATED {
            self.crowd.infiltrate()
        }
        if c.spread >= pressure::FLOODED && !grid.mains_off() {
            self.flood(grid)
        }
        self.notice_horrors(grid);
        self.observe(grid);
    }

    fn flood(&mut self, grid: &mut TileGrid) {
        let protected = self.objective.markers(self);
        let eligible = |p: GridPos| {
            self.grid_free(p)
                && !protected.contains(&p)
                && !grid.is_exit(p)
                && grid.surface(p).is_none()
                && grid.fixture(p).is_none()
                && grid.get(p).is_some_and(|part| part.kind == PartKind::Floor)
                && (p.z == 0 || !crate::path::stairs_link(grid, p, GridPos { z: p.z - 1, ..p }))
        };
        let Some(at) = self
            .units()
            .filter(|u| u.side == Side::Enemy)
            .flat_map(|u| crate::grid::neighbours_on_level(u.pos))
            .find(|&p| eligible(p))
        else {
            return;
        };
        let water: Vec<_> = crate::grid::neighbours_on_level(at)
            .filter(|&p| eligible(p))
            .collect();
        let Some(id) = (1000..crate::windows::WINDOW_UNIT_BASE)
            .map(UnitId)
            .find(|id| self.unit(*id).is_none())
        else {
            return;
        };
        for p in water.into_iter().chain([at]) {
            grid.hit(p, crate::grid::Element::Water)
        }
        self.units.push((crate::silt::silt(id, at, 0), Ap::empty()));
        self.round = Round::new(self.units().map(|u| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
    }

    pub(crate) fn lead(&self, id: UnitId) -> Option<GridPos> {
        self.leads
            .get(&id)
            .filter(|l| self.round_number.saturating_sub(l.round) < MEMORY_ROUNDS)
            .filter(|_| !self.unit(id).is_some_and(|u| self.is_lulled(u)))
            .map(|l| l.at)
    }

    pub(super) fn hear(&mut self, acts: &[Act]) {
        if self.pressure.is_none() || acts.is_empty() {
            return;
        }
        for (u, _) in &self.units {
            if u.side != Side::Enemy || u.down.is_some() {
                continue;
            }
            if let Some(act) = acts.iter().rev().find(|a| {
                a.noise
                    .radius()
                    .is_some_and(|r| u.cells().any(|p| noise_distance(a.at, p) <= r))
            }) {
                self.leads.insert(
                    u.id,
                    Lead {
                        at: act.at,
                        round: self.round_number,
                        turn_to_sound: true,
                    },
                );
            }
        }
    }

    /// Someone knocked out wakes with no idea where the squad went.
    pub(super) fn forget(&mut self, id: UnitId) {
        self.leads.remove(&id);
    }

    pub(super) fn listen(&mut self, id: UnitId) {
        let Some(at) = self.lead(id) else { return };
        if self
            .leads
            .get_mut(&id)
            .is_some_and(|l| std::mem::take(&mut l.turn_to_sound))
            && let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
            && !u.flies()
            && let Some(direction) = crate::fog::Facing::from_step(
                (i32::from(at.x) - i32::from(u.pos.x)).signum(),
                (i32::from(at.y) - i32::from(u.pos.y)).signum(),
            )
        {
            u.facing = direction;
        }
    }

    pub(super) fn observe(&mut self, grid: &TileGrid) {
        if self.pressure.is_none() {
            return;
        }
        self.leads.retain(|&id, l| {
            self.round_number.saturating_sub(l.round) < MEMORY_ROUNDS
                && self.units.iter().any(|(u, _)| u.id == id)
        });
        // Only first-hand, current sightings propagate. Never relay a relay.
        let sightings: Vec<_> = self
            .units()
            .filter(|u| u.side == Side::Enemy && u.down.is_none())
            .filter_map(|u| {
                let belief = self.as_believed_by(u.id);
                let battle = belief.as_ref().unwrap_or(self);
                crate::enemy_ai::nearest_enemy(grid, battle, u.id, u.side).map(|at| (u, at))
            })
            .collect();
        let mut updates = Vec::new();
        for (u, _) in &self.units {
            if u.side != Side::Enemy || u.down.is_some() {
                continue;
            }
            if let Some((_, at)) = sightings
                .iter()
                .filter(|(other, _)| {
                    u.id == other.id
                        || (u.kind == UnitKind::Standard
                            && other.kind == UnitKind::Standard
                            && noise_distance(u.pos, other.pos) <= CALL_RADIUS)
                })
                .min_by_key(|(other, _)| {
                    (other.id != u.id, noise_distance(u.pos, other.pos), other.id)
                })
            {
                updates.push((
                    u.id,
                    Lead {
                        at: *at,
                        round: self.round_number,
                        turn_to_sound: false,
                    },
                ));
            }
        }
        self.leads.extend(updates);
    }

    pub(super) fn encode_awareness(&self, h: &mut Fnv1a) {
        let Some(c) = self.pressure else { return };
        h.write_u64(0x50524553);
        h.write_u64(u64::from(c.secrecy));
        h.write_u64(u64::from(c.spread));
        h.write_u64(self.leads.len() as u64);
        for (id, l) in &self.leads {
            for v in [
                u64::from(id.0),
                u64::from(l.at.x),
                u64::from(l.at.y),
                u64::from(l.at.z),
                u64::from(l.round),
                u64::from(l.turn_to_sound),
            ] {
                h.write_u64(v)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        civilians::{Affiliation, Movement, Nature},
        enemy_ai::plan_turn,
        fog::Facing,
        grid::{Material, TileGridBuilder},
        prototype_map::part,
        replay::{self, SimState, state_hash},
    };
    const SCOUT: UnitId = UnitId(1);
    const GUARD: UnitId = UnitId(2);
    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }
    fn street() -> TileGridBuilder {
        let mut g = TileGridBuilder::new(16, 4, 1);
        for x in 0..16 {
            for y in 0..4 {
                g.place(at(x, y), part(PartKind::Floor, Material::Concrete, None, 0));
            }
        }
        g.exit(at(0, 0));
        g
    }
    fn guard(x: u16) -> Unit {
        Unit::with_facing(GUARD, Side::Enemy, at(x, 1), 20, 7, Facing::East)
    }
    fn scout(x: u16) -> Unit {
        Unit::new(SCOUT, Side::Squad, at(x, 1), 10, 9).with_weapon(crate::ranged::CARBINE)
    }

    #[test]
    fn noise_is_a_place_and_turns_the_listener_once() {
        let mut g = street();
        let mut wall = part(PartKind::Wall, Material::Concrete, None, 0);
        wall.hp = 100;
        g.place(at(4, 1), wall);
        let mut start = SimState::mission(g.build(), 1, Battle::new(vec![scout(1), guard(7)]), 0);
        start.prepare(Some(Conditions::default()), None);
        let shot = replay::Command::Battle(Command::ShootPart {
            unit: SCOUT,
            at: at(4, 1),
        });
        let end = replay::Command::Battle(Command::EndTurn);
        let heard = replay::replay(start.clone(), std::slice::from_ref(&shot));
        let b = heard.battle().unwrap();
        assert_eq!(b.lead(GUARD), Some(at(1, 1)));
        assert_eq!(b.facing(GUARD), Facing::East);
        let next = replay::replay(heard, std::slice::from_ref(&end));
        assert_eq!(
            state_hash(&next),
            state_hash(&replay::replay(start, &[shot, end]))
        );
        let b = next.battle().unwrap();
        assert_eq!(b.facing(GUARD), Facing::West);
        assert!(!b.leads[&GUARD].turn_to_sound);
        assert_eq!(b.ap(GUARD), crate::ap::TURN_AP);
        assert!(matches!(
            plan_turn(next.grid(), b).first(),
            Some(Command::Move { .. })
        ));
        let mut other = b.clone();
        other.leads.clear();
        assert_ne!(
            state_hash(&SimState::mission(next.grid().clone(), 1, b.clone(), 0)),
            state_hash(&SimState::mission(next.grid().clone(), 1, other, 0))
        );
    }

    #[test]
    fn a_shared_sighting_expires_without_tracking_the_hidden_scout() {
        let mut grid = street().build();
        let ally = UnitId(3);
        let far = UnitId(4);
        let mut b = Battle::new(vec![
            scout(10),
            guard(2),
            Unit::with_facing(ally, Side::Enemy, at(1, 1), 10, 6, Facing::West),
            Unit::with_facing(far, Side::Enemy, at(14, 1), 10, 5, Facing::East),
        ]);
        b.prepare(&mut grid, Conditions::default());
        assert_eq!(b.lead(ally), Some(at(10, 1)));
        assert_eq!(b.lead(far), None);
        b.apply(
            &mut grid,
            Command::Move {
                unit: SCOUT,
                to: at(11, 1),
            },
        )
        .unwrap();
        for id in [GUARD, ally] {
            assert_eq!(b.lead(id), Some(at(10, 1)));
        }
        for _ in 0..4 * MEMORY_ROUNDS {
            b.apply(&mut grid, Command::EndTurn).unwrap();
        }
        assert!(b.leads.is_empty());
    }

    #[test]
    fn investigation_searches_without_attacking_an_unseen_target() {
        let mut grid = street().build();
        let mut b = Battle::new(vec![scout(1), guard(2)]);
        b.prepare(&mut grid, Conditions::default());
        b.apply(&mut grid, Command::EndTurn).unwrap();
        b.hear(&[Act {
            at: at(1, 1),
            noise: Noise::Quiet,
            seen: vec![],
        }]);
        assert!(b.leads.is_empty());
        b.hear(&[Act {
            at: at(1, 1),
            noise: Noise::Crash,
            seen: vec![],
        }]);
        let plan = plan_turn(&grid, &b);
        assert!(matches!(plan.first(), Some(Command::Turn { .. })));
        // It may strike only once the turn has brought the scout into its own sight.
        for (i, order) in plan.iter().enumerate() {
            if matches!(order, Command::Attack { .. }) {
                let mut seen = b.clone();
                for &earlier in &plan[..i] {
                    seen.apply(&mut grid, earlier).unwrap();
                }
                let guard = seen.unit(GUARD).unwrap();
                assert!(guard.sees_unit(&grid, seen.unit(SCOUT).unwrap()));
            }
        }
    }

    #[test]
    fn public_alarm_spreads_fear_farther_without_creating_witnesses() {
        for (secrecy, expected) in [(41, Movement::Staying), (40, Movement::Fleeing)] {
            let mut grid = street().build();
            let mut b = Battle::with_civilians(
                vec![scout(1), guard(14)],
                vec![
                    Civilian::new(CivilianId(1), at(2, 2), Affiliation::Public),
                    Civilian::new(CivilianId(2), at(7, 2), Affiliation::Public),
                ],
            );
            b.prepare(&mut grid, Conditions { secrecy, spread: 0 });
            b.crowd.alarm(
                &grid,
                &[Act {
                    at: at(0, 2),
                    noise: Noise::Crash,
                    seen: vec![],
                }],
            );
            for _ in 0..2 {
                b.apply(&mut grid, Command::EndTurn).unwrap();
            }
            assert_eq!(b.crowd.get(CivilianId(2)).unwrap().movement(), expected);
            assert_eq!(b.crowd.witnesses().count(), 0);
        }
    }

    #[test]
    fn spread_protects_the_staff_and_adds_a_flooded_encounter() {
        let mut grid = street().build();
        let mut b = Battle::with_civilians(
            vec![scout(1), guard(9)],
            vec![
                Civilian::new(crate::objectives::STAFF, at(12, 2), Affiliation::Public),
                Civilian::new(CivilianId(25), at(10, 2), Affiliation::Public),
            ],
        );
        b.prepare(
            &mut grid,
            Conditions {
                secrecy: 100,
                spread: 20,
            },
        );
        assert_eq!(
            b.crowd.get(crate::objectives::STAFF).unwrap().nature(),
            Nature::Human
        );
        assert_eq!(
            b.crowd.get(CivilianId(25)).unwrap().nature(),
            Nature::Window
        );
        let silt = b.units().find(|u| u.kind() == UnitKind::Silt).unwrap();
        assert!(crate::silt::is_water(&grid, silt.pos()));
        assert!(b.queue_ids().any(|id| id == silt.id()));
        assert_eq!(b.active(), Some(SCOUT));
    }
}
