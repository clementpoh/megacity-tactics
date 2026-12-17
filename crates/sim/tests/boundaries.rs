//! Boundary tests (ADR 0006). Each one states a rule the public API must uphold.
//! They are compile-time or behavioural; a failure means a boundary has leaked.

use proptest::prelude::*;
use sim::battle::{ATTACK_DAMAGE, Battle, BattleError, Command, Side, Unit};
use sim::grid::{
    Cloud, Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, Surface,
    TileGrid, TileGridBuilder,
};
use sim::replay::{Command as SimCommand, SimState, replay};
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
    let mut g = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            g.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    g.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn unit(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

#[test]
fn a_battle_takes_its_map_from_the_state_that_owns_it() {
    // One map, one owner: the battle is given the grid by the state, not its own copy.
    let mut state = SimState::mission(
        arena(),
        1,
        Battle::new(vec![
            unit(1, Side::Squad, at(0, 0), 9),
            unit(2, Side::Enemy, at(4, 4), 5),
        ]),
        0,
    );
    // The move must be checked against the state's grid: a move off the map is refused.
    let refused = sim::replay::apply(
        &mut state,
        &SimCommand::Battle(Command::Move {
            unit: UnitId(1),
            to: GridPos { x: 9, y: 0, z: 0 },
        }),
    );
    assert_eq!(
        refused,
        Err(sim::replay::StepError::Battle(BattleError::OffMap))
    );
}

#[test]
fn a_unit_cannot_be_given_hit_points_from_outside() {
    // `Unit` has private fields: the only way to build one is `Unit::new`, and the only
    // way to change hp is through a battle command. This test uses only the public API.
    let u = unit(1, Side::Squad, at(0, 0), 9);
    assert_eq!(u.hp(), 10);
    assert_eq!(u.pos(), at(0, 0));
}

#[test]
fn a_damage_command_is_the_only_way_a_replay_changes_a_wall() {
    // Replay returns a new state built from commands. The input state is not mutated,
    // so the only way the map changes is a command in the log.
    let start = SimState::new(arena(), 1);
    let wall = GridPos { x: 0, y: 0, z: 0 };
    let before = start.grid().get(wall).cloned();
    let after = replay(
        start.clone(),
        &[SimCommand::Damage {
            at: wall,
            amount: 1,
        }],
    );
    assert_eq!(
        start.grid().get(wall).cloned(),
        before,
        "the input state is unchanged"
    );
    assert_ne!(
        after.grid().get(wall).cloned(),
        before,
        "the command changed the map"
    );
}

#[test]
fn a_map_is_built_with_a_builder_and_finished_maps_have_no_free_write() {
    use sim::grid::TileGridBuilder;
    let mut b = TileGridBuilder::new(3, 3, 1);
    b.place(at(1, 1), floor());
    b.place(GridPos { x: 9, y: 9, z: 0 }, floor()); // off the map: ignored, like before
    let g = b.build();
    assert_eq!(g.dims(), (3, 3, 1));
    assert!(g.get(at(1, 1)).is_some());
    assert!(g.get(at(0, 0)).is_none());
}

#[test]
fn the_builder_will_not_place_a_destroyed_part() {
    // A rubble cell or a part with 0 hp is a state only `damage` produces. Placing one
    // directly would let a map start in a state the rules can't reach.
    use sim::grid::TileGridBuilder;
    let mut b = TileGridBuilder::new(3, 3, 1);
    let mut dead = floor();
    dead.hp = 0;
    b.place(at(0, 0), dead);
    let mut rubble = floor();
    rubble.kind = PartKind::Rubble;
    b.place(at(1, 0), rubble);
    let g = b.build();
    assert!(g.get(at(0, 0)).is_none(), "a zero-hp part is not placed");
    assert!(g.get(at(1, 0)).is_none(), "rubble is not placed");
}

/// One cell: its position, part, surface and cloud.
type CellState = (GridPos, Option<MapPart>, Option<Surface>, Option<Cloud>);

/// Every cell's state, for comparing two grids.
fn snapshot(g: &TileGrid) -> Vec<CellState> {
    g.iter()
        .map(|(p, part)| (p, part.cloned(), g.surface(p), g.cloud(p)))
        .collect()
}

/// A street with walls, one of them carrying a water main, for the property below.
fn street() -> TileGrid {
    let mut g = TileGridBuilder::new(6, 6, 1);
    for y in 0..6 {
        for x in 0..6 {
            g.place(at(x, y), floor());
        }
    }
    let wall = |embedded| MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: Some(FactionId(1)),
        value: 10,
        hp: ATTACK_DAMAGE * 2,
        embedded,
    };
    g.place(at(2, 1), wall(None));
    g.place(at(3, 2), wall(None));
    g.place(
        at(2, 3),
        wall(Some(Embedded {
            system: EmbeddedSystem::WaterMain,
            owner: Some(FactionId(2)),
            value: 20,
        })),
    );
    g.build()
}

fn battle_command() -> impl Strategy<Value = Command> {
    let unit = (1u16..=2).prop_map(UnitId);
    let pos = (0u16..7, 0u16..7).prop_map(|(x, y)| at(x, y));
    prop_oneof![
        (unit.clone(), pos.clone()).prop_map(|(unit, to)| Command::Move { unit, to }),
        (unit.clone(), pos).prop_map(|(unit, at)| Command::AttackPart { unit, at }),
        (unit.clone(), (1u16..=2).prop_map(UnitId))
            .prop_map(|(unit, target)| Command::Attack { unit, target }),
        unit.prop_map(|unit| Command::Delay { unit }),
        Just(Command::EndTurn),
    ]
}

proptest! {
    /// A battle changes the map only through `TileGrid`'s rule-checked methods (ADR 0006,
    /// amended): after any command, the grid is exactly what one `damage` call at the
    /// attacked cell and one `tick_surfaces` per finished round would make of it. So the
    /// battle has no write of its own, and every change is one the grid's rules allow.
    #[test]
    fn a_battle_changes_the_map_only_through_damage(
        log in prop::collection::vec(battle_command(), 0..60),
    ) {
        let mut grid = street();
        let mut b = Battle::new(vec![
            unit(1, Side::Squad, at(2, 2), 9),
            unit(2, Side::Enemy, at(5, 5), 5),
        ]);
        for c in log {
            let mut expected = grid.clone();
            let round = b.round_number();
            let result = b.apply(&mut grid, c);
            // Rebuild the change from the grid's own methods: one `damage` at the
            // attacked cell, then one surface tick per round that ended.
            let mut outcomes = Vec::new();
            if let (Ok(_), Command::AttackPart { at, .. }) = (&result, c) {
                outcomes.push(expected.damage(at, ATTACK_DAMAGE));
            }
            for _ in round..b.round_number() {
                outcomes.extend(expected.tick_surfaces().outcomes.into_iter().map(|(_, o)| o));
            }
            if let Ok(reported) = &result {
                prop_assert_eq!(reported, &outcomes);
            }
            prop_assert_eq!(snapshot(&grid), snapshot(&expected), "after {:?} -> {:?}", c, result);
        }
    }
}
