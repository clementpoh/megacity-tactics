//! Facing and sight arcs (ADR 0019, provisional): a unit with a facing sees the front arc
//! only, turning costs AP, and a unit with no facing keeps all-round sight.

use sim::battle::{Battle, BattleError, Command, Side, Unit};
use sim::fog::{Facing, sees_from_facing};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn floor(w: u16, h: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(
                at(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 10,
                    hp: 5,
                    embedded: None,
                },
            );
        }
    }
    b.build()
}

#[test]
fn a_unit_with_no_facing_sees_all_round() {
    // The default keeps every existing unit as it was: all-round sight.
    let g = floor(17, 17);
    for target in [at(12, 8), at(4, 8), at(8, 4), at(8, 12)] {
        assert!(
            sees_from_facing(&g, at(8, 8), target, Facing::All),
            "{target:?}"
        );
    }
}

#[test]
fn a_facing_unit_sees_its_front_and_not_its_back() {
    // Facing east: the cell three east is in front; the cell three west is behind.
    let g = floor(17, 17);
    assert!(sees_from_facing(&g, at(8, 8), at(11, 8), Facing::East));
    assert!(!sees_from_facing(&g, at(8, 8), at(5, 8), Facing::East));
}

#[test]
fn the_front_arc_is_five_directions_and_symmetric() {
    // From east: E, NE, SE, N and S are in the arc; W, NW and SW are not. The arc has no
    // lopsided gap: north and south are both visible, as the diagonals beside them are.
    let g = floor(17, 17);
    for (dx, dy) in [(3, 0), (3, -3), (3, 3), (0, -3), (0, 3)] {
        let to = at((8i32 + dx) as u16, (8i32 + dy) as u16);
        assert!(
            sees_from_facing(&g, at(8, 8), to, Facing::East),
            "front {dx},{dy}"
        );
    }
    for (dx, dy) in [(-3, 0), (-3, -3), (-3, 3)] {
        let to = at((8i32 + dx) as u16, (8i32 + dy) as u16);
        assert!(
            !sees_from_facing(&g, at(8, 8), to, Facing::East),
            "back {dx},{dy}"
        );
    }
}

#[test]
fn turning_costs_one_ap_and_changes_the_facing() {
    let mut g = floor(9, 9);
    // An enemy is needed or the battle is already over and every command is refused.
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    let before = b.ap(UnitId(1));
    let ok = b.apply(
        &mut g,
        Command::Turn {
            unit: UnitId(1),
            facing: Facing::West,
        },
    );
    assert_eq!(ok, Ok(vec![]));
    assert_eq!(b.facing(UnitId(1)), Facing::West);
    assert_eq!(b.ap(UnitId(1)), before - 1, "a turn costs one AP");
}

#[test]
fn turning_with_no_ap_is_refused_and_changes_nothing() {
    let mut g = floor(9, 9);
    // An enemy is needed or the battle is already over and every command is refused.
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    // Spend the whole pool, then try to turn.
    while b.ap(UnitId(1)) > 0 {
        assert!(
            b.apply(
                &mut g,
                Command::Turn {
                    unit: UnitId(1),
                    facing: Facing::North
                }
            )
            .is_ok()
        );
    }
    let before = b.facing(UnitId(1));
    let refused = b.apply(
        &mut g,
        Command::Turn {
            unit: UnitId(1),
            facing: Facing::South,
        },
    );
    assert_eq!(refused, Err(BattleError::NotEnoughAp));
    assert_eq!(
        b.facing(UnitId(1)),
        before,
        "a refused turn leaves the facing alone"
    );
}

#[test]
fn turning_does_not_move_the_unit() {
    let mut g = floor(9, 9);
    // An enemy is needed or the battle is already over and every command is refused.
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    b.apply(
        &mut g,
        Command::Turn {
            unit: UnitId(1),
            facing: Facing::North,
        },
    )
    .expect("turns");
    assert_eq!(b.unit(UnitId(1)).map(Unit::pos), Some(at(4, 4)));
}
