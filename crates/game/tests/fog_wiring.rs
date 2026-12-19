//! The fog layer on the live battle (ADR 0013), headless: an enemy the squad cannot see is
//! hidden, one it can see is shown, and a squad unit is always shown.

use bevy::prelude::*;
use megacity_tactics::battle_view::{BattleSim, UnitMarker, sync_units};
use megacity_tactics::fog::{FogMemory, apply_fog};
use sim::battle::{Battle, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::replay::SimState;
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

fn arena(w: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, 1, 1);
    for x in 0..w {
        b.place(GridPos { x, y: 0, z: 0 }, floor());
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn app(units: Vec<Unit>, w: u16) -> App {
    let s = SimState::mission(arena(w), 1, Battle::new(units), 0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(BattleSim::new(s))
        .init_resource::<FogMemory>()
        .add_systems(Update, (sync_units, apply_fog).chain());
    app
}

fn visibility_of(app: &mut App, id: u16) -> Visibility {
    let mut q = app.world_mut().query::<(&UnitMarker, &Visibility)>();
    q.iter(app.world())
        .find(|(m, _)| m.0 == UnitId(id))
        .map(|(_, v)| *v)
        .expect("marker exists")
}

#[test]
fn an_enemy_out_of_the_squad_view_is_hidden() {
    // The squad at x=0 sees to x=6. The enemy at x=15 is beyond that: hidden.
    let mut app = app(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(15, 0), 10, 5),
        ],
        20,
    );
    app.update();
    assert_eq!(visibility_of(&mut app, 2), Visibility::Hidden);
}

#[test]
fn an_enemy_in_the_squad_view_is_shown() {
    let mut app = app(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(4, 0), 10, 5),
        ],
        20,
    );
    app.update();
    assert_ne!(visibility_of(&mut app, 2), Visibility::Hidden);
}

#[test]
fn a_squad_unit_is_always_shown() {
    let mut app = app(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(15, 0), 10, 5),
        ],
        20,
    );
    app.update();
    assert_ne!(visibility_of(&mut app, 1), Visibility::Hidden);
}

#[test]
fn the_memory_records_what_the_squad_has_seen() {
    let mut app = app(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(15, 0), 10, 5),
        ],
        20,
    );
    app.update();
    let mem = app.world().resource::<FogMemory>();
    assert!(
        mem.knows(at(3, 0)),
        "a cell in the squad's view is remembered"
    );
    assert!(!mem.knows(at(15, 0)), "a cell out of view is not");
}

#[test]
fn the_battle_plugin_applies_fog_by_itself() {
    // The wiring above adds `apply_fog` by hand. The game uses BattlePlugin, so the plugin
    // itself must register the fog: an enemy out of view is hidden after one update.
    use megacity_tactics::battle_view::BattlePlugin;
    let s = SimState::mission(
        arena(20),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(15, 0), 10, 5),
        ]),
        0,
    );
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(BattlePlugin {
            state: s,
            enemy_delay: std::time::Duration::ZERO,
        });
    app.update();
    assert_eq!(visibility_of(&mut app, 2), Visibility::Hidden);
    assert_ne!(visibility_of(&mut app, 1), Visibility::Hidden);
}

#[test]
fn the_level_system_and_the_fog_system_agree_on_a_marker() {
    // Both systems write a marker's Visibility. A squad unit on level 1 must be hidden when
    // the viewer drops to level 0 (the level rule), and a squad unit on the viewed level
    // must stay shown (fog never hides a squad unit). Neither system may undo the other.
    use megacity_tactics::view::LevelView;
    use megacity_tactics::{View, apply_level_visibility};
    let mut b = TileGridBuilder::new(8, 1, 2);
    for x in 0..8 {
        b.place(GridPos { x, y: 0, z: 0 }, floor());
        b.place(GridPos { x, y: 0, z: 1 }, floor());
    }
    let s = SimState::mission(
        b.build(),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, GridPos { x: 0, y: 0, z: 0 }, 10, 9),
            Unit::new(UnitId(2), Side::Squad, GridPos { x: 1, y: 0, z: 1 }, 10, 8),
            Unit::new(UnitId(3), Side::Enemy, GridPos { x: 7, y: 0, z: 0 }, 10, 1),
        ]),
        0,
    );
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(BattleSim::new(s))
        .init_resource::<FogMemory>()
        .insert_resource(View(LevelView::new(2)))
        .add_systems(
            Update,
            (sync_units, apply_level_visibility, apply_fog).chain(),
        );
    app.update();
    assert_ne!(
        visibility_of(&mut app, 1),
        Visibility::Hidden,
        "level 0 unit, level 1 viewed"
    );
    assert_ne!(
        visibility_of(&mut app, 2),
        Visibility::Hidden,
        "level 1 unit, level 1 viewed"
    );
    // Drop the view to level 0: the level-1 squad unit must hide, the level-0 one must stay.
    app.world_mut().resource_mut::<View>().0 = LevelView::new(2).down();
    app.update();
    assert_eq!(
        visibility_of(&mut app, 2),
        Visibility::Hidden,
        "level 1 is above the view"
    );
    assert_ne!(
        visibility_of(&mut app, 1),
        Visibility::Hidden,
        "level 0 is in view"
    );
}

#[test]
fn map_cells_the_squad_has_never_seen_are_hidden_and_seen_ones_stay_drawn() {
    // ADR 0013: terrain stays drawn once seen. A cell in view or remembered is shown; a cell
    // never seen is hidden. Cells are map entities carrying CellPos and Visibility.
    use megacity_tactics::CellPos;
    use megacity_tactics::fog::apply_terrain_fog;
    let s = SimState::mission(
        arena(20),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(15, 0), 10, 5),
        ]),
        0,
    );
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(BattleSim::new(s))
        .init_resource::<FogMemory>()
        .add_systems(Update, (apply_fog, apply_terrain_fog).chain());
    app.world_mut()
        .spawn((CellPos(at(3, 0)), Visibility::Inherited));
    app.world_mut()
        .spawn((CellPos(at(15, 0)), Visibility::Inherited));
    app.update();
    let cell_vis = |app: &mut App, p: GridPos| {
        let mut q = app.world_mut().query::<(&CellPos, &Visibility)>();
        q.iter(app.world())
            .find(|(c, _)| c.0 == p)
            .map(|(_, v)| *v)
            .unwrap()
    };
    assert_ne!(
        cell_vis(&mut app, at(3, 0)),
        Visibility::Hidden,
        "in view: drawn"
    );
    assert_eq!(
        cell_vis(&mut app, at(15, 0)),
        Visibility::Hidden,
        "never seen: hidden"
    );
}

#[test]
fn with_both_real_plugins_an_out_of_view_enemy_stays_hidden_frame_after_frame() {
    // The map plugin's level system and the battle plugin's fog system both write marker
    // visibility. Without an order between them, either could run last, so a hidden enemy
    // could flicker visible. Run the real plugins together for many frames: it stays hidden.
    use megacity_tactics::MapViewPlugin;
    use megacity_tactics::battle_view::BattlePlugin;
    let grid = arena(20);
    let s = SimState::mission(
        grid.clone(),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(15, 0), 10, 5),
        ]),
        0,
    );
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(MapViewPlugin {
            grid,
            focus: (13.0, 13.0),
        })
        .add_plugins(BattlePlugin {
            state: s,
            enemy_delay: std::time::Duration::ZERO,
        });
    for frame in 0..30 {
        app.update();
        assert_eq!(
            visibility_of(&mut app, 2),
            Visibility::Hidden,
            "the unseen enemy showed on frame {frame}"
        );
        assert_ne!(
            visibility_of(&mut app, 1),
            Visibility::Hidden,
            "frame {frame}"
        );
    }
}

#[test]
fn unseen_destruction_keeps_the_last_observed_wall_until_rediscovery() {
    use megacity_tactics::battle_view::BattlePlugin;
    use megacity_tactics::{DrawnCells, Layer, Look, MapViewPlugin, Shade, Shape};
    use sim::{battle::Command, fog::Facing};
    let wall = at(2, 0);
    let mut builder = TileGridBuilder::new(4, 1, 1);
    for x in 0..4 {
        builder.place(at(x, 0), floor());
    }
    builder.place(
        wall,
        MapPart {
            kind: PartKind::Wall,
            ..floor()
        },
    );
    let grid = builder.build();
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(3, 0), 10, 1),
    ]);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(MapViewPlugin {
            grid: grid.clone(),
            focus: (1., 0.),
        })
        .add_plugins(BattlePlugin {
            state: SimState::mission(grid, 1, b, 0),
            enemy_delay: std::time::Duration::ZERO,
        });
    app.update();
    let drawn = |app: &App| app.world().resource::<DrawnCells>().look(wall, Layer::Part);
    let intact = Some(Look::Part(Shape::Block, Shade::Wall));
    assert_eq!(drawn(&app), intact);
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    sim.send(Command::Turn {
        unit: UnitId(1),
        facing: Facing::West,
    });
    sim.send(Command::EndTurn);
    sim.send(Command::AttackPart {
        unit: UnitId(2),
        at: wall,
    });
    assert_eq!(sim.state().grid().get(wall).unwrap().kind, PartKind::Rubble);
    sim.send(Command::EndTurn);
    app.update();
    assert_eq!(drawn(&app), intact);
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Turn {
            unit: UnitId(1),
            facing: Facing::East,
        });
    app.update();
    assert_eq!(drawn(&app), Some(Look::Part(Shape::Heap, Shade::Rubble)));
}
