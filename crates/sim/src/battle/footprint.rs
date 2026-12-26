//! One identity with a square footprint (ADR 0041). Positions are minimum corners.
use super::*;
use crate::path::{entry_cost, is_standable};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Footprint {
    #[default]
    Single,
    Square,
}

impl Footprint {
    pub fn cells(self, anchor: GridPos) -> impl Iterator<Item = GridPos> {
        let count = if self == Self::Square { 4 } else { 1 };
        (0..count).map(move |i| GridPos {
            x: anchor.x.saturating_add(i % 2),
            y: anchor.y.saturating_add(i / 2),
            ..anchor
        })
    }
}

impl Unit {
    pub fn footprint(&self) -> Footprint {
        self.footprint
    }

    pub fn cells(&self) -> impl Iterator<Item = GridPos> + use<> {
        self.footprint.cells(self.pos)
    }

    pub fn occupies(&self, at: GridPos) -> bool {
        self.cells().any(|p| p == at)
    }

    pub fn sees_unit(&self, grid: &TileGrid, other: &Unit) -> bool {
        // A Watcher's coat works on horrors alone (ADR 0058).
        let radius = if self.kind.is_horror() {
            other.notice_radius()
        } else {
            u16::MAX
        };
        self.can_make_out(other)
            && other.cells().any(|q| {
                self.cells().any(|p| {
                    crate::ranged::distance(p, q) <= radius && self.sees_cell_from(grid, p, q)
                }) || self.feels_heat(grid, q)
            })
    }

    /// A plate and the flank bonus use the same origin, including at a seam.
    pub fn melee_chance(&self, from: GridPos, contact: GridPos) -> u8 {
        // Someone on one knee cannot step back (ADR 0052).
        if self.kneeling() {
            return BASE_HIT_CHANCE.saturating_add(FLANK_HIT_BONUS).min(100);
        }
        if self.kind != UnitKind::Bulwark {
            return hit_chance(from, contact, self.facing, self.helmet().arc());
        }
        if self.plated_from(from) || self.facing == crate::fog::Facing::All {
            BASE_HIT_CHANCE
        } else {
            BASE_HIT_CHANCE.saturating_add(FLANK_HIT_BONUS).min(100)
        }
    }

    pub fn contact(&self, grid: &TileGrid, other: &Unit) -> Option<(GridPos, GridPos)> {
        self.cells().find_map(|p| {
            other
                .cells()
                .find(|&q| in_melee_reach(grid, p, q))
                .map(|q| (p, q))
        })
    }

    pub(super) fn floor_status(&self, grid: &TileGrid) -> Option<Status> {
        self.cells()
            .filter_map(|p| Battle::surface_status(grid, p))
            .filter(|&s| s != Status::KnockedDown || !(self.is_insulated() || self.flies()))
            .max_by_key(|s| *s == Status::KnockedDown)
    }
}

impl Battle {
    pub(crate) fn expand_stoker(&mut self, grid: &TileGrid) {
        let Some(monster) = self.units().find(|u| matches!(u.kind, UnitKind::Stoker(_))) else {
            return;
        };
        let origin = monster.pos;
        let id = monster.id;
        if let Some(at) = self.square_anchor(grid, origin, |_| true)
            && let Some((monster, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
        {
            monster.sighting = None;
            monster.pos = at;
            monster.footprint = Footprint::Square;
        }
    }

    /// A graft takes a patrol slot, so the old single-cell position is free.
    fn square_anchor(
        &self,
        grid: &TileGrid,
        origin: GridPos,
        suitable: impl Fn(GridPos) -> bool,
    ) -> Option<GridPos> {
        grid.iter()
            .map(|(p, _)| p)
            .filter(|p| p.z == origin.z)
            .filter(|&p| {
                Footprint::Square
                    .cells(p)
                    .all(|q| is_standable(grid, q) && (q == origin || self.grid_free(q)))
            })
            .filter(|&p| suitable(p))
            .min_by_key(|p| (manhattan(*p, origin), *p))
    }

    /// Choose the nearest clear square with room for a full step. No squeezing
    /// into a single tile or moving a civilian to make space.
    pub(crate) fn field_bulwark(&mut self, grid: &TileGrid) {
        let placement = self
            .units()
            .filter(|u| u.side == Side::Enemy && u.kind == UnitKind::Standard)
            .find_map(|u| {
                self.square_anchor(grid, u.pos, |at| {
                    Footprint::Square.cells(at).all(|p| !grid.is_exit(p))
                        && crate::grid::neighbours_on_level(at)
                            .any(|to| self.square_step(grid, u.id, at, to).is_ok())
                })
                .map(|at| (u.id, at))
            });
        if let Some((id, at)) = placement
            && let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
        {
            unit.sighting = None;
            unit.pos = at;
            unit.kind = UnitKind::Bulwark;
            unit.footprint = Footprint::Square;
            unit.hp = BULWARK_HP;
        }
    }

    /// Compare against all *other* occupants even when simulating a later route step.
    pub(crate) fn square_step(
        &self,
        grid: &TileGrid,
        id: UnitId,
        from: GridPos,
        to: GridPos,
    ) -> Result<u16, BattleError> {
        if from.z != to.z || manhattan(from, to) != 1 {
            return Err(BattleError::NotAdjacent);
        }
        let mut cost = 0;
        for q in Footprint::Square.cells(to) {
            if !grid.in_bounds(q) {
                return Err(BattleError::OffMap);
            }
            if self.crowd.occupies(q) || self.units().any(|u| u.id != id && u.occupies(q)) {
                return Err(BattleError::Occupied);
            }
            if !is_standable(grid, q) || self.unit(id).is_some_and(|u| self.bars(u, q)) {
                return Err(BattleError::Blocked);
            }
            if !Footprint::Square.cells(from).any(|p| p == q) {
                cost = cost.max(entry_cost(grid, q).ok_or(BattleError::Blocked)?);
            }
        }
        u16::try_from(cost).map_err(|_| BattleError::Blocked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{GAS_TANK_BLAST, MapPart, Material, TileGridBuilder};
    const AGENT: UnitId = UnitId(1);
    const BEAST: UnitId = UnitId(10);
    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    fn scene(agent: GridPos, walls: &[GridPos]) -> (TileGrid, Battle) {
        let mut builder = TileGridBuilder::new(10, 8, 1);
        for x in 0..10 {
            for y in 0..8 {
                let p = at(x, y);
                builder.place(
                    p,
                    MapPart {
                        kind: if walls.contains(&p) {
                            PartKind::Wall
                        } else {
                            PartKind::Floor
                        },
                        material: Material::Concrete,
                        hp: 4,
                        embedded: None,
                        owner: None,
                        value: 0,
                    },
                );
            }
        }
        let grid = builder.build();
        let mut b = Battle::new(vec![
            Unit::new(AGENT, Side::Squad, agent, 10, 10).with_weapon(crate::ranged::CARBINE),
            Unit::new(BEAST, Side::Enemy, at(4, 3), STOKER_HP, 5)
                .with_kind(UnitKind::Stoker(HeatOrgan::Unknown)),
        ]);
        b.expand_stoker(&grid);
        (grid, b)
    }

    #[test]
    fn far_corner_blocks_steps_resists_shoves_and_allows_melee() {
        let (mut g, mut b) = scene(at(6, 4), &[]);
        let corner = at(5, 4);
        assert_eq!(
            b.check(
                &g,
                Command::Move {
                    unit: AGENT,
                    to: corner
                }
            ),
            Err(BattleError::Occupied)
        );
        assert_eq!(
            b.check(
                &g,
                Command::Shove {
                    unit: AGENT,
                    at: corner
                }
            ),
            Err(BattleError::Unavailable)
        );
        b.apply(
            &mut g,
            Command::Attack {
                unit: AGENT,
                target: BEAST,
            },
        )
        .unwrap();
        assert_eq!(b.unit(BEAST).unwrap().hp(), STOKER_HP - ATTACK_DAMAGE);
        b.apply(&mut g, Command::EndTurn).unwrap();
        assert_eq!(
            b.check(
                &g,
                Command::Move {
                    unit: BEAST,
                    to: at(5, 3)
                }
            ),
            Err(BattleError::Occupied)
        );
        assert!(
            b.check(
                &g,
                Command::Move {
                    unit: BEAST,
                    to: at(3, 2)
                }
            )
            .is_err()
        );
        assert!(matches!(
            crate::enemy_ai::plan_turn(&g, &b).first(),
            Some(Command::Attack {
                unit: BEAST,
                target: AGENT
            })
        ));
        b.apply(
            &mut g,
            Command::Move {
                unit: BEAST,
                to: at(3, 3),
            },
        )
        .unwrap();
        assert_eq!(b.ap(BEAST), 3);
        assert!(b.grid_free(corner));
    }

    #[test]
    fn one_step_across_two_visible_cells_triggers_one_reaction() {
        let (mut g, mut b) = scene(at(1, 4), &[]);
        b.apply(&mut g, Command::Watch { unit: AGENT }).unwrap();
        let mut contacts = Vec::new();
        let effects = b
            .apply_recording_effects(
                &mut g,
                Command::Move {
                    unit: BEAST,
                    to: at(3, 3),
                },
                AttackRoll::Hit,
                |_, grid, actor, mover, _| {
                    contacts.push(crate::ranged::target_cell(grid, actor, mover));
                    AttackRoll::Hit
                },
            )
            .unwrap();
        assert_eq!(contacts, [at(3, 4)]);
        assert_eq!(
            effects
                .events
                .iter()
                .filter(|e| matches!(e,Event::Reaction{target:BEAST,at:cell,..} if *cell==at(3,4)))
                .count(),
            1
        );
        assert_eq!(
            b.unit(BEAST).unwrap().hp(),
            STOKER_HP - crate::ranged::CARBINE.damage
        );
    }

    #[test]
    fn one_blast_one_body_and_water_under_any_corner_cools_it() {
        for wet in [false, true] {
            let (mut g, mut b) = scene(at(1, 1), &[]);
            let origin = at(4, 3);
            let mut effects = ActionEffects {
                blasts: g
                    .explode(
                        origin,
                        crate::grid::BlastProfile {
                            fire: false,
                            ..GAS_TANK_BLAST
                        },
                    )
                    .blasts,
                ..Default::default()
            };
            b.resolve_hazards(&mut g, &mut effects);
            let damaged = STOKER_HP - GAS_TANK_BLAST.unit_damage;
            let u = b.unit(BEAST).unwrap();
            assert_eq!((u.hp(), u.pos()), (damaged, origin));
            if wet {
                g.flood(at(5, 4), 0);
            }
            let mut events = Vec::new();
            b.pulse(&mut g, &mut events);
            assert_eq!(events.contains(&Event::Vented { unit: BEAST }), !wet);
            let u = b.unit(BEAST).unwrap();
            assert_eq!(u.hp(), if wet { damaged } else { damaged + STOKER_REGEN });
            assert!(u.cells().all(|p| g.cloud(p).is_none()));
            assert_eq!(g.cloud(at(6, 4)).is_some(), !wet);
        }
    }

    #[test]
    fn a_visible_edge_is_one_contact_even_with_a_hidden_anchor() {
        let (mut g, mut b) = scene(at(1, 3), &[at(3, 3)]);
        let agent = b.unit(AGENT).unwrap();
        let monster = b.unit(BEAST).unwrap();
        let at = crate::ranged::target_cell(&g, agent, monster);
        assert!(crate::ranged::sight(&g, agent, monster.pos()).is_err());
        assert_ne!(at, monster.pos());
        assert!(agent.sees_unit(&g, monster));
        b.observe_organ(&g);
        assert_eq!(
            b.unit(BEAST).unwrap().kind(),
            UnitKind::Stoker(HeatOrgan::Unknown)
        );
        b.apply(
            &mut g,
            Command::Shoot {
                unit: AGENT,
                target: BEAST,
            },
        )
        .unwrap();
        assert_eq!(
            b.unit(BEAST).unwrap().hp(),
            STOKER_HP - crate::ranged::CARBINE.damage
        );
    }

    #[test]
    fn a_wide_detour_preserves_walls_and_charges_for_the_rubble_edge() {
        let (mut g, mut b) = scene(at(0, 3), &[at(3, 4)]);
        b.apply(&mut g, Command::EndTurn).unwrap();
        let plan = crate::enemy_ai::plan_turn(&g, &b);
        assert!(matches!(plan.first(), Some(Command::Move { .. })));
        assert!(!plan.iter().any(|c| matches!(c, Command::AttackPart { .. })));
        g.damage_chain(at(3, 4), 4);
        assert_eq!(b.reach(&g)[&at(3, 3)], 2);
        b.apply(
            &mut g,
            Command::Move {
                unit: BEAST,
                to: at(3, 3),
            },
        )
        .unwrap();
        assert_eq!(b.ap(BEAST), 2);
    }
}
