//! Long-campaign rules. Zero preserves earlier recordings. High byte selects the anomaly.
use super::*;
pub(crate) const SUPPLIED: u16 = 1;
pub(crate) const INFESTED: u16 = 2;
pub(crate) const SHIELD: u16 = 4;
pub(crate) const REGROW: u16 = 8;
pub(crate) const BLACKOUT: u16 = 16;
pub(crate) const LOYAL: u16 = 32;
pub(crate) const HOSTILE: u16 = 64;
pub(crate) const PIN: u16 = 128;
// Bits 8..10 select a trace. Other high bits describe deployment.
pub(crate) const PAIR: u16 = 1 << 11;
pub(crate) const RELIEF: u16 = 1 << 12;
pub(crate) const LINKED: u16 = 1 << 13;
pub(crate) const LOWER_POSTS: u16 = 1 << 14;
pub(crate) const MIDDLE_POSTS: u16 = 1 << 15;
// Raids never have traces or field reserves. Bits 8..10 count hospital beds.
pub(crate) const SPECIMEN: u16 = 1 << 11;
const ISSUE: u8 = 6;
const FIRST_AUXILIARY: u16 = 91;
impl Unit {
    pub fn sidearm_shots(&self) -> Option<u8> {
        (self.charter_kit && self.loadout?.secondary.sidearm().is_some())
            .then_some(self.reserve_shots)
    }
    pub fn auxiliary(&self) -> bool {
        self.side == Side::Squad && (FIRST_AUXILIARY..FIRST_AUXILIARY + 6).contains(&self.id.0)
    }
}
impl Battle {
    pub(crate) fn start_charter(&mut self, rules: u16, grid: &TileGrid) {
        self.charter = rules;
        if self.raid().is_some() {
            let offset = if rules & LOWER_POSTS != 0 {
                4
            } else if rules & MIDDLE_POSTS != 0 {
                2
            } else {
                0
            };
            for (u, _) in &mut self.units {
                if u.side == Side::Squad && (1..=6).contains(&u.id.0) {
                    u.pos = crate::office::POSTS[(usize::from(u.id.0) - 1 + offset) % 6];
                }
            }
            self.populate_house(grid, rules);
            return;
        }
        if matches!(self.trace(), 4 | 6) {
            self.trace_anchor = grid
                .iter()
                .filter(|(_, part)| part.is_some_and(|m| m.kind == PartKind::Prop))
                .min_by_key(|(p, _)| {
                    (
                        p.z,
                        p.x.abs_diff(grid.dims().0 / 2) + p.y.abs_diff(grid.dims().1 / 2),
                    )
                })
                .map(|(p, _)| p);
        }
        if rules & (PAIR | RELIEF) != 0 {
            self.deploy_relief(grid, if rules & RELIEF != 0 { 6 } else { 2 });
        }
        for (u, _) in &mut self.units {
            if u.side != Side::Squad || u.loadout.is_none() {
                continue;
            }
            u.charter_kit = true;
            u.reserve_shots = 4;
            if u.weapon.is_some_and(|w| !w.electric) {
                u.charge = Some(ISSUE);
            }
            if rules & SHIELD != 0 {
                u.armour = u.armour.saturating_add(2);
            }
        }
    }
    fn trace(&self) -> u16 {
        if self.raid().is_some() {
            0
        } else {
            (self.charter >> 8) & 7
        }
    }
    fn anchored(&self, grid: &TileGrid) -> bool {
        self.trace_anchor
            .is_some_and(|p| grid.get(p).is_some_and(|m| m.kind == PartKind::Prop))
    }
    pub fn trace_hint(&self, grid: &TileGrid) -> Option<String> {
        let name = match self.trace() {
            1 => "Afterimage · evacuate witnesses",
            2 => "Seep · watch the service walls",
            3 => "Keelworm · leave upper levels",
            4 => "Fold · linked doors",
            5 => "Regard · rotating gaze",
            6 => "Shepherd · renewing armour",
            _ => return None,
        };
        if let Some(p) = self.trace_anchor {
            return Some(if self.anchored(grid) {
                format!("{name} · anchor ({}, {}, {})", p.x, p.y, p.z)
            } else {
                "Anchor broken".into()
            });
        }
        Some(name.into())
    }
    // A Fold only links regular doors. Seals, occupants and locked doors still block it.
    pub(super) fn folded_exit(&self, grid: &TileGrid, at: GridPos) -> Option<GridPos> {
        use crate::grid::Device;
        if self.trace() != 4 || !self.anchored(grid) || grid.device(at) != Some(Device::Door) {
            return None;
        }
        grid.fixtures()
            .iter()
            .map(|(p, _)| *p)
            .filter(|&p| {
                p != at
                    && grid.device(p) == Some(Device::Door)
                    && !grid.sealed(p)
                    && self.grid_free(p)
                    && (grid.walk_door(p) || crate::path::is_standable(grid, p))
            })
            .max_by_key(|p| p.x.abs_diff(at.x) + p.y.abs_diff(at.y))
    }

    fn populate_house(&mut self, grid: &TileGrid, rules: u16) {
        use crate::{
            civilians::Affiliation,
            office::{Bay, FIRST_STAFF, HOUSE_STAFF},
        };
        let beds: Vec<_> = grid
            .iter()
            .map(|(p, _)| p)
            .filter(|&p| {
                Bay::of(p) == Some(Bay::Infirmary)
                    && self.grid_free(p)
                    && crate::path::is_standable(grid, p)
            })
            .take(usize::from((rules >> 8) & 7))
            .collect();
        for (p, id) in beds.into_iter().zip((FIRST_STAFF + HOUSE_STAFF as u16)..) {
            self.crowd
                .return_civilian(Civilian::new(CivilianId(id), p, Affiliation::Public));
        }
        if rules & SPECIMEN != 0 {
            for (n, x) in [8, 15].into_iter().enumerate() {
                let pos = GridPos { x, y: 0, z: 2 };
                if self.grid_free(pos) && crate::path::is_standable(grid, pos) {
                    let watch = Unit::new(UnitId(81 + n as u16), Side::Enemy, pos, 5, 1)
                        .with_kind(UnitKind::Window);
                    self.units.push((watch, Ap::empty()));
                }
            }
            self.refresh_initiative();
        }
    }
    // Temporary civic rescuers take tactical turns, with no permanent badges or stores.
    fn deploy_relief(&mut self, grid: &TileGrid, count: usize) {
        let Some(entry) = self.units().find(|u| u.side == Side::Squad).map(|u| u.pos) else {
            return;
        };
        let mut places: Vec<_> = crate::path::reachable(grid, entry, 10000, |_| false)
            .into_iter()
            .filter(|&(p, _)| {
                self.grid_free(p)
                    && !grid.is_exit(p)
                    && grid.fixture(p).is_none()
                    && grid.surface(p).is_none()
                    && !self.objective.points.contains(&Some(p))
            })
            .collect();
        places.sort_by_key(|&(p, cost)| (cost, p));
        for ((pos, _), n) in places.into_iter().take(count).zip(FIRST_AUXILIARY..) {
            if self.unit(UnitId(n)).is_none() {
                self.units
                    .push((Unit::new(UnitId(n), Side::Squad, pos, 8, 1), Ap::empty()));
            }
        }
        self.refresh_initiative();
    }
    fn refresh_initiative(&mut self) {
        self.round = Round::new(self.units.iter().map(|(u, _)| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
    }

    // Before a fresh activation the agent can refill an empty magazine at the cost of 1 AP.
    pub(super) fn service_kit(&mut self, id: UnitId, ap: Ap) -> Ap {
        if self.charter == 0 {
            return ap;
        }
        let Some((u, _)) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id && u.charter_kit)
        else {
            return ap;
        };
        let empty = u.charge == Some(0) && u.weapon.is_some_and(|w| !w.electric);
        if !empty && u.reserve_shots > 0 {
            return ap;
        }
        let Some(left) = ap.spend(UNITS_PER_AP) else {
            return ap;
        };
        if empty {
            u.charge = Some(ISSUE);
        }
        if u.reserve_shots == 0 {
            u.reserve_shots = 4;
        }
        left
    }
    fn spawn_silt(&mut self, grid: &TileGrid) {
        if self.round_number > 3 || self.units().filter(|u| u.kind == UnitKind::Silt).count() >= 5 {
            return;
        }
        let id = UnitId(61000 + self.round_number as u16);
        if self.unit(id).is_some() || self.body(id).is_some() {
            return;
        }
        if let Some((p, _)) = grid.iter().find(|(p, _)| {
            grid.surface(*p) == Some(Surface::Water) && self.grid_free(*p) && !grid.is_exit(*p)
        }) {
            self.units.push((crate::silt::silt(id, p, 1), Ap::empty()));
        }
    }
    pub(super) fn charter_round(&mut self, grid: &mut TileGrid) {
        if self.charter & SUPPLIED == 0 {
            return;
        }
        if self.charter & REGROW != 0 {
            for (u, _) in &mut self.units {
                if u.side == Side::Squad && u.down.is_none() && u.hp > 0 {
                    u.hp = u.hp.saturating_add(1).min(u.full_hp);
                }
            }
        }
        if self.charter & INFESTED != 0 {
            self.spawn_silt(grid);
        }
        let round = self.round_number;
        let first = self
            .units()
            .find(|u| u.side == Side::Squad && u.down.is_none())
            .map(|u| (u.id, u.pos));
        if self.charter & BLACKOUT != 0
            && round == 1
            && let Some((_, p)) = first
        {
            grid.release_steam(p, 1);
        }
        if self.charter & PIN != 0
            && round == 1
            && let Some(id) = self
                .units
                .iter()
                .find(|(u, _)| u.side == Side::Enemy)
                .map(|(u, _)| u.id)
        {
            let _ = self.add_condition(id, Status::Dazzled, 1);
        }
        if round == 1 && self.crowd.present().iter().any(|c| c.weapon().is_some()) {
            let target = if self.charter & LOYAL != 0 {
                Some(Side::Enemy)
            } else if self.charter & HOSTILE != 0 {
                Some(Side::Squad)
            } else {
                None
            };
            if let Some(id) = self
                .units
                .iter()
                .find(|(u, _)| Some(u.side) == target)
                .map(|(u, _)| u.id)
            {
                let _ = self.add_condition(id, Status::Dazzled, 1);
            }
        }
        match self.trace() {
            // A witness sustains the apparition. Get them off the map to break it.
            1 => {
                let witness = self
                    .crowd
                    .witnesses()
                    .find(|w| self.crowd.present().iter().any(|c| c.id() == w.id()))
                    .map(|w| w.pos());
                if let Some(p) = witness {
                    grid.release_steam(p, 1);
                }
            }
            2 => {
                let leak = grid.iter().find(|(p, m)| {
                    m.is_some_and(|part| part.embedded.is_some())
                        && grid.surface(*p) != Some(Surface::Water)
                });
                if let Some((p, _)) = leak {
                    for q in crate::path::neighbours(grid, p) {
                        if q.z == p.z && crate::path::is_standable(grid, q) {
                            grid.flood(q, round.min(4) as u16);
                        }
                    }
                }
            }
            3 => {
                if let Some((id, p)) = first
                    && p.z > 0
                {
                    let _ = self.add_condition(id, Status::Prone, 1);
                }
            }
            4 if self.anchored(grid) => {
                if let Some((_, p)) = first {
                    grid.release_steam(p, 1);
                }
            }
            5 => {
                let (width, depth, _) = grid.dims();
                let source = GridPos {
                    x: width / 2,
                    y: depth / 2,
                    z: 0,
                };
                let direction = (0..(round - 1) % 8)
                    .fold(crate::fog::Facing::North, |face, _| face.turned_right());
                let ids: Vec<_> = self
                    .units()
                    .filter(|u| {
                        u.side == Side::Squad
                            && u.down.is_none()
                            && crate::fog::in_arc(source, u.pos, direction, crate::fog::Arc::Ahead)
                            && crate::los::has_line_of_sight(grid, source, u.pos)
                    })
                    .map(|u| u.id)
                    .collect();
                for id in ids {
                    if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
                        u.regarded = true;
                    }
                    let _ = self.add_condition(id, Status::Dazzled, 1);
                }
            }
            6 if self.anchored(grid) => {
                if let Some((u, _)) = self
                    .units
                    .iter_mut()
                    .find(|(u, _)| u.side == Side::Enemy && u.down.is_none())
                {
                    u.armour = u.armour.max(2);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        equipment::{Armour, Loadout, Secondary},
        grid::{MapPart, Material, TileGridBuilder},
        replay::{self, SimState, state_hash},
        soldiers::{Soldier, SoldierId},
    };

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }
    fn block() -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(9, 6, 1);
        for x in 0..9 {
            for y in 0..6 {
                map.place(
                    at(x, y),
                    MapPart {
                        kind: PartKind::Floor,
                        material: Material::Concrete,
                        owner: None,
                        value: 0,
                        hp: 20,
                        embedded: None,
                    },
                );
            }
        }
        map.exit(at(8, 4));
        let mut agent = Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 10).with_loadout(Loadout {
            secondary: Secondary::Pistol,
            armour: Armour::Plate,
            ..Default::default()
        });
        let mut s = Soldier::green(1);
        s.toughness = 4;
        agent.soldier = Some(s);
        (
            Battle::new(vec![
                agent,
                Unit::new(UnitId(10), Side::Enemy, at(8, 2), 10, 3),
            ]),
            map.build(),
        )
    }

    #[test]
    fn breaking_the_anchor_disables_the_fold_and_the_shepherd() {
        let mut map = TileGridBuilder::new(6, 3, 1);
        for x in 0..6 {
            for y in 0..3 {
                let pos = at(x, y);
                let kind = match (x, y) {
                    (2 | 4, 1) => PartKind::Wall,
                    (3, 2) => PartKind::Prop,
                    _ => PartKind::Floor,
                };
                map.place(
                    pos,
                    MapPart {
                        kind,
                        material: Material::Wood,
                        hp: 2,
                        embedded: None,
                        value: 0,
                        owner: None,
                    },
                );
                if kind == PartKind::Wall {
                    map.device(pos, crate::grid::Device::Door);
                }
            }
        }
        let mut g = map.build();
        let mut b = Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 1), 10, 9),
            Unit::new(UnitId(10), Side::Enemy, at(5, 1), 8, 1),
        ]);
        let mut other = b.clone();
        other.start_charter(SUPPLIED | (6 << 8), &g);
        b.start_charter(SUPPLIED | (4 << 8), &g);
        assert_eq!(b.folded_exit(&g, at(2, 1)), Some(at(4, 1)));
        let mut state = SimState::mission(g.clone(), 9, b.clone(), 0);
        replay::apply(
            &mut state,
            &replay::Command::Battle(Command::Move {
                unit: UnitId(1),
                to: at(2, 1),
            }),
        )
        .unwrap();
        assert_eq!(
            state.battle().unwrap().unit(UnitId(1)).unwrap().pos(),
            at(4, 1)
        );
        let mut protected = other.clone();
        protected.charter_round(&mut g);
        assert_eq!(protected.unit(UnitId(10)).unwrap().armour(), 2);
        g.damage(at(3, 2), 99);
        assert_eq!(b.folded_exit(&g, at(2, 1)), None);
        other.charter_round(&mut g);
        assert_eq!(other.unit(UnitId(10)).unwrap().armour(), 0);
    }

    #[test]
    fn a_calm_passer_moves_towards_the_exit_and_an_armed_resident_checks_hostility() {
        use crate::civilians::Affiliation;
        let (mut b, mut g) = block();
        let origin = at(1, 4);
        b.crowd =
            Crowd::new([Civilian::new(CivilianId(9), origin, Affiliation::Public).with_pistol()]);
        b.start_charter(SUPPLIED | HOSTILE, &g);
        b.crowd.cross_street(&mut g, &[], 1);
        assert!(b.crowd.present()[0].pos().x > origin.x);
        b.charter_round(&mut g);
        let fresh = Ap::empty().begin_turn();
        assert!(b.dazzled(UnitId(1), fresh).units() < fresh.units());
        assert_eq!(b.dazzled(UnitId(10), fresh), fresh);
    }
    #[test]
    fn a_specimen_draws_windows_and_patients_have_separate_beds() {
        let state = crate::office::mission(9).with_charter(SPECIMEN | (3 << 8), &[]);
        let b = state.battle().unwrap();
        assert_eq!(b.units().filter(|u| u.kind == UnitKind::Window).count(), 2);
        let beds: Vec<_> = b
            .crowd
            .present()
            .iter()
            .filter(|c| c.id().0 >= 26)
            .map(Civilian::pos)
            .collect();
        assert_eq!(beds.len(), 3);
        for pos in beds {
            assert_eq!(
                crate::office::Bay::of(pos),
                Some(crate::office::Bay::Infirmary)
            );
            assert!(b.occupant(pos).is_none());
        }
    }

    #[test]
    fn both_empty_magazines_cost_exactly_one_ap_and_strength_offsets_bulk() {
        let (mut b, g) = block();
        let id = UnitId(1);
        let old = b.unit(id).unwrap().bulk();
        b.start_charter(SUPPLIED, &g);
        let u = b.unit(id).unwrap();
        assert_eq!(u.bulk() + 1, old);
        assert_eq!((u.charge(), u.sidearm_shots()), (Some(6), Some(4)));
        let (u, _) = b.units.iter_mut().find(|(u, _)| u.id == id).unwrap();
        u.charge = Some(0);
        u.reserve_shots = 0;
        assert!(u.gun(ShotMode::Sidearm).is_none());
        let fresh = Ap::empty().begin_turn();
        let left = b.service_kit(id, fresh);
        assert_eq!(left.units() + UNITS_PER_AP, fresh.units());
        assert_eq!(b.service_kit(id, left), left);
        let u = b.unit(id).unwrap();
        assert_eq!((u.charge(), u.sidearm_shots()), (Some(6), Some(4)));
    }

    #[test]
    fn water_spawns_one_silt_on_the_next_round_and_replays_identically() {
        let (b, mut g) = block();
        g.flood(at(6, 2), 1);
        let start = SimState::mission(g, 11, b, 0).with_charter(SUPPLIED | INFESTED, &[]);
        let run = || {
            let mut state = start.clone();
            for _ in 0..2 {
                replay::apply(&mut state, &replay::Command::Battle(Command::EndTurn)).unwrap();
            }
            state
        };
        let end = run();
        assert_eq!(state_hash(&end), state_hash(&run()));
        let b = end.battle().unwrap();
        assert_eq!(b.round_number(), 2);
        let silt: Vec<_> = b.units().filter(|u| u.kind == UnitKind::Silt).collect();
        assert_eq!(silt.len(), 1);
        assert_eq!(end.grid().surface(silt[0].pos), Some(Surface::Water));
        assert!(b.round.waiting().any(|id| id == silt[0].id));
    }

    #[test]
    fn rescuers_get_turns_without_claiming_badges_and_a_linked_patient_can_return() {
        use withdrawal::{Fate, SURVIVOR};
        for (flags, n) in [(PAIR, 2), (RELIEF, 6)] {
            let (mut b, g) = block();
            b.start_charter(SUPPLIED | flags | LINKED, &g);
            b.enable_extraction(&g, Some(SoldierId(3)));
            assert_eq!(b.units().filter(|u| u.auxiliary()).count(), n);
            assert_eq!(b.round.waiting().count(), 2 + n);
            assert_eq!(b.unit(SURVIVOR).unwrap().side, Side::Enemy);
            assert_eq!(b.fate(SURVIVOR), Fate::Missing);
            b.units.retain(|(u, _)| u.id != UnitId(10));
            b.knock_out(SURVIVOR, &mut ActionEffects::default());
            b.close_operation(UnitId(1), true).unwrap();
            let f = b.field_report().unwrap();
            assert_eq!(f.agents.len(), 1);
            assert_eq!(f.survivor, Some((SoldierId(3), Fate::Recovered)));
            assert!(b.captives().is_empty());
        }
    }
    #[test]
    fn watch_orders_rotate_the_first_pair_without_moving_the_prize() {
        let state = crate::office::mission(2);
        for (flags, z) in [(0, 2), (MIDDLE_POSTS, 1), (LOWER_POSTS, 0)] {
            let start = state.clone().with_charter(flags, &[]);
            let b = start.battle().unwrap();
            assert_eq!(b.raid(), state.battle().unwrap().raid());
            assert_eq!(b.unit(UnitId(1)).unwrap().pos.z, z);
        }
    }
}
