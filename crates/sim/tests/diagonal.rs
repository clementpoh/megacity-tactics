//! Diagonal movement (ADR 0011, provisional): a diagonal step costs 1.5 AP, a straight
//! step 1 AP, in quarter-point units so everything stays exact in integers. A diagonal
//! step between two walls is refused (the corner rule, as ADR 0007 has for sight).

use sim::ap::{AP_CAP, Ap, TURN_AP};
use sim::battle::{
    ATTACK_DAMAGE, Battle, BattleError, Command, DIAGONAL_STEP_UNITS, MOVE_AP, STRAIGHT_STEP_UNITS,
    Side, Unit,
};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::turn::UnitId;

fn floor() -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 1,
        embedded: None,
    }
}

fn wall() -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: None,
        value: 1,
        hp: 5,
        embedded: None,
    }
}

fn grid(w: u16, h: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b.build()
}

/// A floor with walls at `walls`.
fn room_with(w: u16, h: u16, walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            let p = GridPos { x, y, z: 0 };
            b.place(p, if walls.contains(&p) { wall() } else { floor() });
        }
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn battle(pos: GridPos) -> Battle {
    Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, pos, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(11, 11), 10, 5),
    ])
}

#[test]
fn the_pool_is_kept_in_quarter_points() {
    // 1 AP is 4 units. The turn grant and the cap are whole AP, so they are 4x in units.
    assert_eq!(Ap::empty().begin_turn().units(), 4 * u16::from(TURN_AP));
    assert_eq!(
        Ap::empty().begin_turn().get(),
        TURN_AP,
        "get() still reports whole AP"
    );
    assert_eq!(u16::from(AP_CAP) * 4, 24);
}

#[test]
fn a_straight_step_costs_one_ap_and_a_diagonal_one_and_a_half() {
    assert_eq!(STRAIGHT_STEP_UNITS, 4);
    assert_eq!(DIAGONAL_STEP_UNITS, 6);
    assert_eq!(STRAIGHT_STEP_UNITS, MOVE_AP as u16 * 4);
}

#[test]
fn a_diagonal_step_spends_one_and_a_half_ap() {
    let g = grid(5, 5);
    let mut b = battle(at(2, 2));
    let mut g = g;
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(3, 3),
        },
    )
    .unwrap();
    assert_eq!(
        b.ap_units(UnitId(1)),
        4 * 4 - 6,
        "4 AP is 16 units; a diagonal takes 6"
    );
}

#[test]
fn three_diagonal_steps_leave_a_unit_with_an_odd_quarter() {
    // 16 units - 6 - 6 = 4: one whole AP is left after two diagonals, and the third
    // diagonal needs 6 but only 4 remain, so it is refused.
    let mut g = grid(6, 6);
    let mut b = battle(at(1, 1));
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(2, 2),
        },
    )
    .unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(3, 3),
        },
    )
    .unwrap();
    assert_eq!(b.ap_units(UnitId(1)), 4);
    assert_eq!(
        b.apply(
            &mut g,
            Command::Move {
                unit: UnitId(1),
                to: at(4, 4)
            }
        ),
        Err(BattleError::NotEnoughAp)
    );
    assert_eq!(b.ap_units(UnitId(1)), 4, "a refused diagonal costs nothing");
}

#[test]
fn a_diagonal_between_two_walls_is_refused() {
    // The corner rule: stepping from (2,2) to (3,3) passes between (3,2) and (2,3). When
    // both are walls the step is refused, as ADR 0007 refuses the same corner for sight.
    let mut b_grid = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            b_grid.place(at(x, y), floor());
        }
    }
    b_grid.place(at(3, 2), wall());
    b_grid.place(at(2, 3), wall());
    let mut g = b_grid.build();
    let mut b = battle(at(2, 2));
    assert_eq!(
        b.apply(
            &mut g,
            Command::Move {
                unit: UnitId(1),
                to: at(3, 3)
            }
        ),
        Err(BattleError::Blocked)
    );
}

#[test]
fn a_diagonal_past_only_one_wall_is_allowed() {
    let mut b_grid = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            b_grid.place(at(x, y), floor());
        }
    }
    b_grid.place(at(3, 2), wall());
    let mut g = b_grid.build();
    let mut b = battle(at(2, 2));
    assert!(
        b.apply(
            &mut g,
            Command::Move {
                unit: UnitId(1),
                to: at(3, 3)
            }
        )
        .is_ok()
    );
}

#[test]
fn a_diagonal_attack_lands_and_keeps_its_whole_ap_cost() {
    // ADR 0011 review: attacks may be diagonal. An attack is still 2 AP (8 units).
    let mut g = grid(5, 5);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(3, 3), 10, 5),
    ]);
    let attack = Command::Attack {
        unit: UnitId(1),
        target: UnitId(2),
    };
    assert!(b.apply(&mut g, attack).is_ok());
    assert_eq!(b.ap_units(UnitId(1)), 16 - 8, "an attack costs 2 AP");
    assert_eq!(b.unit(UnitId(2)).map(Unit::hp), Some(10 - ATTACK_DAMAGE));
}

#[test]
fn a_diagonal_attack_cannot_cut_a_sealed_corner() {
    // Walls at (3,2) and (2,3) seal the corner between (2,2) and (3,3): the same rule
    // that refuses the diagonal move refuses the attack. One wall alone does not.
    let sealed = room_with(5, 5, &[at(3, 2), at(2, 3)]);
    let half = room_with(5, 5, &[at(3, 2)]);
    for (mut g, expected) in [(sealed, Err(BattleError::OutOfRange)), (half, Ok(()))] {
        let mut b = Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(3, 3), 10, 5),
        ]);
        let result = b
            .apply(
                &mut g,
                Command::Attack {
                    unit: UnitId(1),
                    target: UnitId(2),
                },
            )
            .map(|_| ());
        assert_eq!(result, expected);
    }
}

#[test]
fn a_wall_can_be_attacked_diagonally() {
    let mut g = room_with(5, 5, &[at(3, 3)]);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(0, 4), 10, 5),
    ]);
    let hit = b.apply(
        &mut g,
        Command::AttackPart {
            unit: UnitId(1),
            at: at(3, 3),
        },
    );
    assert!(hit.is_ok(), "{hit:?}");
}

#[test]
fn an_enemy_attacks_diagonally_instead_of_stepping_round() {
    // The enemy stands diagonal to the squad unit with AP for an attack: it attacks from
    // where it is rather than spending a step to get orthogonal.
    let g = grid(5, 5);
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Enemy, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(3, 3), 10, 5),
    ]);
    let plan = sim::enemy_ai::plan_turn(&g, &b);
    assert_eq!(
        plan.first(),
        Some(&Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn reach_uses_the_cheapest_route_to_each_cell() {
    // From (5,5) with 16 units (4 AP). Costs: straight 4, diagonal 6.
    // (6,6): one diagonal leaves 10 units = 2.5 AP, shown as 2.
    // (7,6): two east and one south. Every route is three steps: one diagonal and one
    //        straight (10 units) or three straight (12 units). Both leave 1 AP after
    //        rounding, so the display shows 1 whichever route is cheapest.
    // (7,7): two diagonals (12 units) leave 4 units, shown as 1.
    let g = grid(12, 12);
    let b = battle(at(5, 5));
    let reach = b.reach(&g);
    assert_eq!(
        reach.get(&at(6, 6)),
        Some(&2),
        "one diagonal leaves 2.5 AP, shown as 2"
    );
    assert_eq!(
        reach.get(&at(7, 6)),
        Some(&1),
        "diagonal+straight and three straights both leave 1"
    );
    assert_eq!(
        reach.get(&at(7, 7)),
        Some(&1),
        "two diagonals leave 4 units, shown as 1"
    );
}

#[test]
fn reach_offers_diagonal_routes_not_only_straight_ones() {
    // The search must try diagonal steps, or a diagonal route the rule allows is never
    // found. (7,7) is two diagonals from (5,5): 16 - 6 - 6 = 4 units, 1 AP. Straight routes
    // to (7,7) cost four steps and leave 0, so only a search that tries diagonals gets 1.
    let g = grid(12, 12);
    let b = battle(at(5, 5));
    let reach = b.reach(&g);
    assert_eq!(
        reach.get(&at(7, 7)),
        Some(&1),
        "the diagonal route must be searched"
    );
}

#[test]
fn the_battle_charges_rubble_double() {
    // ADR 0007 review: a step onto rubble costs twice the step, 2 AP straight and 3 AP
    // diagonal, the same as `path::step_cost`.
    for (to, cost) in [(at(3, 2), 8u16), (at(3, 3), 12u16)] {
        let mut g = room_with(5, 5, &[to]);
        let _ = g.damage(to, 99);
        assert_eq!(g.get(to).map(|p| p.kind), Some(PartKind::Rubble));
        let mut b = battle(at(2, 2));
        let before = b.ap_units(UnitId(1));
        assert!(
            b.apply(
                &mut g,
                Command::Move {
                    unit: UnitId(1),
                    to
                }
            )
            .is_ok()
        );
        assert_eq!(
            before - b.ap_units(UnitId(1)),
            cost,
            "onto rubble at {to:?}"
        );
        assert_eq!(
            sim::battle::step_cost(&g, at(2, 2), to).map(u32::from),
            sim::path::step_cost(&g, at(2, 2), to),
            "the battle and pathfinding agree"
        );
    }
}
