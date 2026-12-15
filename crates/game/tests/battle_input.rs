//! The pure part of battle input: which command a click on a cell means for the active
//! unit. No window is involved; the cursor-to-cell step is drawn and checked visually.

use megacity_tactics::battle_input::{command_for_click, commands_for_click};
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
    // One tile per move command (battle rule), so a far click is not one command;
    // `commands_for_click` turns it into a walk.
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

fn wall() -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        hp: 8,
        ..floor()
    }
}

#[test]
fn clicking_an_adjacent_wall_attacks_it() {
    let mut b = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            let part = if (x, y) == (2, 1) { wall() } else { floor() };
            b.place(GridPos { x, y, z: 0 }, part);
        }
    }
    assert_eq!(
        command_for_click(&b.build(), &battle(), at(2, 1)),
        Some(Command::AttackPart {
            unit: UnitId(1),
            at: at(2, 1)
        })
    );
}

#[test]
fn clicking_an_adjacent_civilian_evacuates_them() {
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    let b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(4, 4), 10, 5),
        ],
        vec![Civilian::new(CivilianId(7), at(3, 2), Affiliation::Public)],
    );
    let c = command_for_click(&arena(), &b, at(3, 2));
    assert_eq!(
        c,
        Some(Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(7)
        })
    );
    let mut grid = arena();
    let mut b = b;
    assert!(c.is_some_and(|c| b.apply(&mut grid, c).is_ok()));
}

#[test]
fn clicking_a_far_cell_in_reach_walks_there_step_by_step() {
    let mut grid = arena();
    let mut b = battle();
    let cmds = commands_for_click(&grid, &b, at(4, 1));
    assert!(cmds.len() > 1, "{cmds:?}");
    for c in cmds {
        b.apply(&mut grid, c).expect("each step is accepted");
    }
    assert_eq!(b.unit(UnitId(1)).map(|u| u.pos()), Some(at(4, 1)));
}

/// A walk (more than one command) is built from `Battle::route`, so every step of it is
/// accepted. A single command can still be refused, and the HUD says why.
#[test]
fn every_walk_on_the_prototype_map_is_accepted_in_full() {
    let start = sim::prototype_map::prototype_state();
    let (w, d, l) = start.grid().dims();
    for z in 0..l {
        for y in 0..d {
            for x in 0..w {
                let mut s = start.clone();
                let Some(b) = s.battle() else { return };
                let cell = GridPos { x, y, z };
                let cmds = commands_for_click(s.grid(), b, cell);
                if cmds.len() < 2 {
                    continue;
                }
                for c in cmds {
                    sim::replay::apply(&mut s, &sim::replay::Command::Battle(c))
                        .unwrap_or_else(|e| panic!("click {cell:?} -> {c:?} refused: {e:?}"));
                }
            }
        }
    }
}

#[test]
fn clicking_a_diagonal_enemy_attacks_it() {
    // ADR 0011 review: attacks may be diagonal.
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(3, 3), 10, 5),
    ]);
    assert_eq!(
        command_for_click(&arena(), &b, at(3, 3)),
        Some(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn clicking_a_diagonal_civilian_does_not_evacuate_them() {
    // Evacuation orders still need an orthogonal neighbour.
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    let b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(0, 4), 10, 5),
        ],
        vec![Civilian::new(CivilianId(10), at(3, 3), Affiliation::Public)],
    );
    assert_eq!(command_for_click(&arena(), &b, at(3, 3)), None);
}
