//! Silt scenarios (ADR 0020, provisional): moves only through flood water, dies in
//! electrified water, and one hit kills it.

use sim::battle::{Battle, BattleError, Command, Side, Unit, UnitKind};
use sim::enemy_ai::plan_turn;
use sim::grid::{
    Embedded, EmbeddedSystem, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder,
};
use sim::replay::{SimState, state_hash};
use sim::silt::{SILT_HP, is_live, is_water, silt};
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn floor() -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    }
}

fn wall_with(system: EmbeddedSystem) -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 1,
        embedded: Some(Embedded {
            system,
            owner: None,
            value: 0,
        }),
    }
}

const MAIN: GridPos = GridPos { x: 4, y: 1, z: 0 };
const CONDUIT: GridPos = GridPos { x: 7, y: 1, z: 0 };

/// A 9 x 2 floor with a water main at (4, 1) and a power conduit at (7, 1). With
/// `flooded`, the main is burst: water covers (2..=6, 1) and (3..=5, 0), and the rest of
/// the floor is dry.
fn street(flooded: bool) -> TileGrid {
    let mut b = TileGridBuilder::new(9, 2, 1);
    for y in 0..2 {
        for x in 0..9 {
            b.place(at(x, y), floor());
        }
    }
    b.place(MAIN, wall_with(EmbeddedSystem::WaterMain));
    b.place(CONDUIT, wall_with(EmbeddedSystem::PowerConduit));
    let mut grid = b.build();
    if flooded {
        grid.damage(MAIN, 99);
    }
    for x in 3..=5 {
        assert_eq!(is_water(&grid, at(x, 0)), flooded, "({x}, 0)");
    }
    for x in [0, 1, 2, 6, 7, 8] {
        assert!(!is_water(&grid, at(x, 0)), "({x}, 0) should be dry");
    }
    grid
}

fn trooper(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

#[test]
fn a_silt_steps_into_water_but_not_onto_dry_floor() {
    let mut grid = street(true);
    let mut b = Battle::new(vec![
        silt(UnitId(1), at(4, 0), 9),
        trooper(2, Side::Squad, at(8, 0), 1),
    ]);
    b.apply(
        &mut grid,
        Command::Move {
            unit: UnitId(1),
            to: at(3, 0),
        },
    )
    .unwrap();
    assert_eq!(
        b.apply(
            &mut grid,
            Command::Move {
                unit: UnitId(1),
                to: at(2, 0),
            },
        ),
        Err(BattleError::NeedsWater)
    );
    assert_eq!(b.unit(UnitId(1)).unwrap().pos(), at(3, 0));
}

#[test]
fn a_silt_on_dry_ground_cannot_move_at_all() {
    let mut grid = street(false);
    let mut b = Battle::new(vec![
        silt(UnitId(1), at(1, 0), 9),
        trooper(2, Side::Squad, at(8, 0), 1),
    ]);
    for to in [at(0, 0), at(2, 0), at(1, 1)] {
        assert_eq!(
            b.check(
                &grid,
                Command::Move {
                    unit: UnitId(1),
                    to
                }
            ),
            Err(BattleError::NeedsWater)
        );
    }
    // Ordinary units still walk on dry floor.
    b.apply(&mut grid, Command::EndTurn).unwrap();
    b.apply(
        &mut grid,
        Command::Move {
            unit: UnitId(2),
            to: at(7, 0),
        },
    )
    .unwrap();
}

#[test]
fn cutting_a_conduit_into_the_water_kills_every_silt_in_it() {
    let mut grid = street(true);
    let mut b = Battle::new(vec![
        trooper(1, Side::Squad, at(7, 0), 9),
        silt(UnitId(2), at(4, 0), 5),
        silt(UnitId(3), at(2, 1), 4),
        trooper(4, Side::Enemy, at(0, 0), 1),
    ]);
    b.apply(
        &mut grid,
        Command::AttackPart {
            unit: UnitId(1),
            at: CONDUIT,
        },
    )
    .unwrap();
    assert!(is_live(&grid, at(4, 0)));
    assert!(b.unit(UnitId(2)).is_none());
    assert!(b.unit(UnitId(3)).is_none());
    // An ordinary enemy on dry floor is untouched, so the battle goes on.
    assert!(b.unit(UnitId(4)).is_some());
    assert_eq!(b.outcome(), None);
    assert_eq!(b.active(), Some(UnitId(1)));
}

#[test]
fn a_silt_that_steps_into_live_water_dies_and_the_next_turn_starts() {
    let mut grid = street(true);
    grid.damage(CONDUIT, 99);
    assert!(is_live(&grid, at(3, 0)));
    let mut b = Battle::new(vec![
        silt(UnitId(1), at(2, 0), 9),
        trooper(2, Side::Squad, at(8, 0), 5),
        trooper(3, Side::Enemy, at(0, 0), 1),
    ]);
    b.apply(
        &mut grid,
        Command::Move {
            unit: UnitId(1),
            to: at(3, 0),
        },
    )
    .unwrap();
    assert!(b.unit(UnitId(1)).is_none());
    assert_eq!(b.active(), Some(UnitId(2)));
    assert!(b.ap(UnitId(2)) > 0, "the next unit gets its turn's AP");
}

#[test]
fn one_ordinary_hit_kills_a_silt() {
    let mut grid = street(true);
    let mut b = Battle::new(vec![
        trooper(1, Side::Squad, at(2, 0), 9),
        silt(UnitId(2), at(3, 0), 5),
        trooper(3, Side::Enemy, at(0, 0), 1),
    ]);
    assert_eq!(b.unit(UnitId(2)).unwrap().hp(), SILT_HP);
    b.apply(
        &mut grid,
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .unwrap();
    assert!(b.unit(UnitId(2)).is_none());
}

#[test]
fn the_enemy_ai_keeps_a_silt_in_the_water() {
    let grid = street(true);
    // The squad stands on dry floor beyond the water. The Silt closes in through the water
    // and stops at its edge.
    let b = Battle::new(vec![
        silt(UnitId(1), at(5, 0), 9),
        trooper(2, Side::Squad, at(1, 0), 1),
    ]);
    let plan = plan_turn(&grid, &b);
    let moves: Vec<GridPos> = plan
        .iter()
        .filter_map(|c| match c {
            Command::Move { to, .. } => Some(*to),
            _ => None,
        })
        .collect();
    assert!(!moves.is_empty(), "it approaches: {plan:?}");
    assert!(moves.iter().all(|p| is_water(&grid, *p)), "{moves:?}");
    assert_eq!(plan.last(), Some(&Command::EndTurn));
}

#[test]
fn a_silt_hashes_differently_from_an_ordinary_enemy() {
    let state = |kind: UnitKind| {
        SimState::mission(
            street(true),
            7,
            Battle::new(vec![
                Unit::new(UnitId(1), Side::Enemy, at(4, 0), SILT_HP, 9).with_kind(kind),
                trooper(2, Side::Squad, at(8, 0), 1),
            ]),
            0,
        )
    };
    assert_ne!(
        state_hash(&state(UnitKind::Standard)),
        state_hash(&state(UnitKind::Silt))
    );
}
