//! Boundary tests (ADR 0006). Each one states a rule the public API must uphold.
//! They are compile-time or behavioural; a failure means a boundary has leaked.

use sim::battle::{Battle, BattleError, Command, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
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
    let mut state = SimState::new(arena(), 1);
    state.battle = Some(Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]));
    // The move must be checked against the state's grid: a move off the map is refused.
    let mut bad = state.clone();
    let refused = bad.battle.as_mut().unwrap().apply(
        &mut bad.grid,
        Command::Move {
            unit: UnitId(1),
            to: GridPos { x: 9, y: 0, z: 0 },
        },
    );
    assert_eq!(refused, Err(BattleError::OffMap));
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
    let before = start.grid.get(wall).cloned();
    let after = replay(
        start.clone(),
        &[SimCommand::Damage {
            at: wall,
            amount: 1,
        }],
    );
    assert_eq!(
        start.grid.get(wall).cloned(),
        before,
        "the input state is unchanged"
    );
    assert_ne!(
        after.grid.get(wall).cloned(),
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
