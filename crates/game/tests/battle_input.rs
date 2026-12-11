//! The pure part of battle input: which command a click on a cell means for the active
//! unit. No window is involved; the cursor-to-cell step is drawn and checked visually.

use megacity_tactics::battle_input::command_for_click;
use sim::battle::{Battle, Command, Side, Unit};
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

fn arena() -> TileGrid {
    let mut b = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            b.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn battle() -> Battle {
    Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(2, 3), 10, 5),
        Unit::new(UnitId(3), Side::Squad, at(1, 2), 10, 4),
    ])
}

#[test]
fn clicking_an_adjacent_empty_cell_moves_there() {
    assert_eq!(
        command_for_click(&arena(), &battle(), at(3, 2)),
        Some(Command::Move {
            unit: UnitId(1),
            to: at(3, 2)
        })
    );
}

#[test]
fn clicking_an_adjacent_enemy_attacks_it() {
    assert_eq!(
        command_for_click(&arena(), &battle(), at(2, 3)),
        Some(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn clicking_a_friendly_unit_does_nothing() {
    assert_eq!(command_for_click(&arena(), &battle(), at(1, 2)), None);
}

#[test]
fn clicking_a_far_cell_does_nothing() {
    // One tile per move command (battle rule), so a far click is not a move.
    assert_eq!(command_for_click(&arena(), &battle(), at(4, 4)), None);
}

#[test]
fn clicking_off_the_map_does_nothing() {
    assert_eq!(
        command_for_click(&arena(), &battle(), GridPos { x: 9, y: 9, z: 0 }),
        None
    );
}

#[test]
fn clicks_are_ignored_on_an_enemy_turn() {
    // The player only commands squad units; enemies act through the AI.
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Enemy, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(2, 3), 10, 5),
    ]);
    assert_eq!(command_for_click(&arena(), &b, at(3, 2)), None);
}

#[test]
fn every_command_a_click_produces_is_accepted_by_the_battle() {
    let mut grid = arena();
    for y in 0..6 {
        for x in 0..6 {
            let mut b = battle();
            if let Some(c) = command_for_click(&grid, &b, at(x, y)) {
                b.apply(&mut grid, c)
                    .unwrap_or_else(|e| panic!("click ({x},{y}) -> {c:?} refused: {e:?}"));
            }
        }
    }
}

#[test]
fn a_unit_on_the_edge_cannot_be_moved_off_the_map() {
    // The cell past the edge is only one tile away, so the distance rule alone would
    // allow it. The map bounds must reject it.
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(0, 0), 10, 5),
    ]);
    assert_eq!(command_for_click(&arena(), &b, at(5, 2)), None);
}
