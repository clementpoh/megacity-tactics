//! Headless tests for the map view wiring: key presses, level visibility and
//! spawning. No window or GPU is needed: the app runs on `MinimalPlugins` with the
//! same systems the game uses.

use bevy::prelude::*;
use megacity_tactics::view::LevelView;
use megacity_tactics::{
    CellLevel, DrawnCells, MapGrid, MapViewPlugin, View, apply_level_visibility, handle_level_keys,
};
use sim::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::prototype_map::{
    CONDUIT_AT, EXITS, PART_HP, SPINE_GAS_AT, STATION_DOORS, SYSTEM_HP, WATER_MAIN_AT,
    prototype_map,
};

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: Some(FactionId(0)),
        value: 1,
        hp: 5,
        embedded: None,
    }
}

/// An app with the input and level systems, and one cell on each of 3 levels.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(View(LevelView::new(3)))
        .add_systems(Update, (handle_level_keys, apply_level_visibility).chain());
    for level in 0..3u8 {
        app.world_mut()
            .spawn((CellLevel(level), Visibility::Inherited));
    }
    app
}

fn visible_levels(app: &mut App) -> Vec<u8> {
    let mut v: Vec<u8> = app
        .world_mut()
        .query::<(&CellLevel, &Visibility)>()
        .iter(app.world())
        .filter(|(_, vis)| **vis != Visibility::Hidden)
        .map(|(l, _)| l.0)
        .collect();
    v.sort_unstable();
    v
}

fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(key);
    // Clear just_pressed so the next press is a new event.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
}

#[test]
fn starts_showing_every_level() {
    let mut app = app();
    app.update();
    assert_eq!(visible_levels(&mut app), vec![0, 1, 2]);
}

#[test]
fn page_down_hides_the_top_level() {
    let mut app = app();
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    assert_eq!(visible_levels(&mut app), vec![0, 1]);
}

#[test]
fn page_up_raises_the_view() {
    let mut app = app();
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.world().resource::<View>().0.level(), 0);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    assert_eq!(visible_levels(&mut app), vec![0, 1]);
}

#[test]
fn page_keys_also_switch_levels() {
    let mut app = app();
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(visible_levels(&mut app), vec![0]);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(visible_levels(&mut app), vec![0, 1]);
}

#[test]
fn comma_and_period_switch_levels_without_page_keys() {
    // Laptop keyboards often have no PageUp or PageDown.
    let mut app = app();
    press(&mut app, KeyCode::Period);
    press(&mut app, KeyCode::Period);
    assert_eq!(app.world().resource::<View>().0.level(), 0);
    press(&mut app, KeyCode::Comma);
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    assert_eq!(visible_levels(&mut app), vec![0, 1]);
}

#[test]
fn page_keys_cannot_move_the_view_past_either_end() {
    let mut app = app();
    for _ in 0..5 {
        press(&mut app, KeyCode::PageUp);
    }
    assert_eq!(app.world().resource::<View>().0.level(), 2);
    for _ in 0..5 {
        press(&mut app, KeyCode::PageDown);
    }
    assert_eq!(app.world().resource::<View>().0.level(), 0);
    assert_eq!(visible_levels(&mut app), vec![0]);
}

#[test]
fn unrelated_keys_do_nothing() {
    let mut app = app();
    press(&mut app, KeyCode::KeyA);
    assert_eq!(app.world().resource::<View>().0.level(), 2);
}

fn map_app(grid: TileGrid) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(MapViewPlugin {
            grid,
            focus: (13.0, 13.0),
        });
    app
}

#[test]
fn plugin_spawns_one_entity_per_map_part() {
    let mut b = TileGridBuilder::new(4, 4, 2);
    b.place(GridPos { x: 0, y: 0, z: 0 }, part(PartKind::Floor));
    b.place(GridPos { x: 1, y: 0, z: 0 }, part(PartKind::Floor));
    b.place(GridPos { x: 2, y: 2, z: 1 }, part(PartKind::Wall));
    let mut app = map_app(b.build());
    app.update();

    let mut levels: Vec<u8> = app
        .world_mut()
        .query::<&CellLevel>()
        .iter(app.world())
        .map(|l| l.0)
        .collect();
    levels.sort_unstable();
    assert_eq!(levels, vec![0, 0, 1]);
}

#[test]
fn destroyed_utilities_select_their_matching_glb_scene() {
    let positions = [WATER_MAIN_AT, CONDUIT_AT, SPINE_GAS_AT];
    let mut app = map_app(prototype_map());
    app.update();
    let models = |app: &App| positions.map(|pos| app.world().resource::<DrawnCells>().model(pos));
    assert_eq!(
        models(&app),
        [Some("water-main"), Some("power-conduit"), Some("gas-line")]
    );
    for pos in positions {
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(pos, SYSTEM_HP);
    }
    app.update();
    assert_eq!(
        models(&app),
        [
            Some("broken-water-main"),
            Some("broken-power-conduit"),
            Some("broken-gas-line")
        ]
    );
}

#[test]
fn plaza_and_station_finishes_follow_floor_destruction() {
    let mut app = map_app(prototype_map());
    app.update();
    let tiles = [
        (3, 3, "paving-flower"),
        (3, 4, "paving-petal"),
        (2, 2, "paving-arc"),
        (5, 3, "paving-stripe"),
        (12, 12, "paving-junction"),
        (6, 5, "paving-drain"),
        (5, 0, "paving-planter"),
        (3, 0, "paving-bench"),
        (0, 6, "paving-border"),
        (0, 4, "paving-poster"),
        (0, 2, "paving-bins"),
        (4, 1, "paving-litter"),
        (8, 2, "paving-inlay"),
        (3, 15, "market-litter"),
        (18, 16, "station-floor"),
    ];
    for (x, y, name) in tiles {
        let pos = GridPos { x, y, z: 0 };
        assert_eq!(app.world().resource::<DrawnCells>().model(pos), Some(name));
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(pos, PART_HP);
    }
    app.update();
    for (x, y, _) in tiles {
        let pos = GridPos { x, y, z: 0 };
        assert_eq!(
            app.world().resource::<DrawnCells>().model(pos),
            Some("rubble")
        );
    }
}

#[test]
fn market_fronts_leave_the_utility_visible_and_collapse_with_their_own_walls() {
    use sim::prototype_map::{KITCHEN_X, KITCHEN_Y};
    let mut app = map_app(prototype_map());
    app.update();
    let row = |app: &App| {
        KITCHEN_X
            .map(|x| {
                app.world().resource::<DrawnCells>().model(GridPos {
                    x,
                    y: KITCHEN_Y,
                    z: 0,
                })
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        row(&app),
        ["shop-tea", "gas-line", "shop-bakery", "shop-florist"].map(Some)
    );
    for x in [1, 3, 4] {
        app.world_mut().resource_mut::<MapGrid>().0.damage(
            GridPos {
                x,
                y: KITCHEN_Y,
                z: 0,
            },
            PART_HP,
        );
    }
    app.update();
    assert_eq!(
        row(&app),
        ["rubble", "gas-line", "rubble", "rubble"].map(Some)
    );
}

#[test]
fn station_entrance_dressing_uses_the_existing_destructible_walls() {
    let (x, y) = STATION_DOORS[0];
    let sign = GridPos { x: x + 1, y, z: 0 };
    let planter = GridPos { x: x - 1, y, z: 0 };
    let mut app = map_app(prototype_map());
    app.update();
    let terrain = app.world().resource::<DrawnCells>();
    assert_eq!(terrain.model(sign), Some("station-sign"));
    assert_eq!(terrain.model(planter), Some("station-planter"));

    for cell in [sign, planter] {
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(cell, PART_HP);
    }
    app.update();
    let terrain = app.world().resource::<DrawnCells>();
    assert_eq!(terrain.model(sign), Some("rubble"));
    assert_eq!(terrain.model(planter), Some("rubble"));
}

#[test]
fn pump_street_marks_all_four_simulation_exits() {
    let mut app = map_app(prototype_map());
    app.update();
    let terrain = app.world().resource::<DrawnCells>();
    for exit in EXITS {
        assert_eq!(terrain.model(exit), Some("paving-exit"));
    }
}

#[test]
fn breaking_utilities_emits_effects_and_reset_clears_them() {
    use megacity_tactics::{Layer, Look, SurfaceShade};

    let mut app = map_app(prototype_map());
    let count = |app: &mut App, label| {
        let world = app.world_mut();
        world
            .query::<&Name>()
            .iter(world)
            .filter(|name| name.as_str() == label)
            .count()
    };
    app.update();
    assert_eq!(count(&mut app, "Water-main spray"), 0);
    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(WATER_MAIN_AT, SYSTEM_HP);
    app.update();
    assert_eq!(count(&mut app, "Water-main spray"), 1);
    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(CONDUIT_AT, SYSTEM_HP);
    app.update();
    assert_eq!(count(&mut app, "Conduit spark"), 1);
    let expected = {
        let world = app.world();
        let grid = &world.resource::<MapGrid>().0;
        let drawn = world.resource::<DrawnCells>();
        grid.iter()
            .filter(|(p, _)| {
                drawn.look(*p, Layer::Surface) == Some(Look::Surface(SurfaceShade::Electrified))
            })
            .count()
    };
    assert!(expected > 1);
    assert_eq!(count(&mut app, "Live-water arc"), expected);

    app.world_mut().resource_mut::<MapGrid>().0 = prototype_map();
    app.update();
    for label in ["Water-main spray", "Conduit spark", "Live-water arc"] {
        assert_eq!(count(&mut app, label), 0);
    }
}

#[test]
fn pump_street_draws_live_water_where_a_burst_extends_the_charged_pool() {
    use megacity_tactics::{CellPos, Layer, Look, SurfaceShade};

    let wet_before = GridPos { x: 12, y: 10, z: 0 };
    let new_water = GridPos { x: 11, y: 12, z: 0 };
    let electrified = Some(Look::Surface(SurfaceShade::Electrified));
    let mut app = map_app(prototype_map());
    app.update();
    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(CONDUIT_AT, SYSTEM_HP);
    app.update();
    let drawn = app.world().resource::<DrawnCells>();
    assert_eq!(drawn.look(wet_before, Layer::Surface), electrified);
    assert_eq!(drawn.look(new_water, Layer::Surface), None);

    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(WATER_MAIN_AT, SYSTEM_HP);
    app.update();
    let world = app.world_mut();
    assert_eq!(
        world
            .resource::<DrawnCells>()
            .look(new_water, Layer::Surface),
        electrified
    );
    assert!(
        world
            .query::<(&Name, &CellPos)>()
            .iter(world)
            .any(|(name, cell)| { cell.0 == new_water && name.as_str() == "Live-water arc" })
    );
}

#[test]
fn glass_and_concrete_shed_distinct_fragments_and_clear_dust_even_on_slow_frames() {
    let mut grid = TileGridBuilder::new(4, 4, 1);
    let glass = GridPos { x: 1, y: 1, z: 0 };
    let wall = GridPos { x: 2, ..glass };
    grid.place(
        glass,
        MapPart {
            material: Material::Glass,
            ..part(PartKind::Wall)
        },
    );
    grid.place(wall, part(PartKind::Wall));
    let mut app = map_app(grid.build());
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(200),
    ));
    app.update();
    let count = |app: &mut App, label: &str| {
        let world = app.world_mut();
        world
            .query::<&Name>()
            .iter(world)
            .filter(|n| n.as_str() == label)
            .count()
    };
    for pos in [glass, wall] {
        app.world_mut().resource_mut::<MapGrid>().0.damage(pos, 100);
    }
    app.update();
    let shards = count(&mut app, "Glass shard");
    let chips = count(&mut app, "Masonry chip");
    assert!(shards > 0 && chips > 0 && count(&mut app, "Settling dust") > 0);
    for _ in 0..8 {
        app.update();
    }
    assert_eq!(count(&mut app, "Settling dust"), 0);
    assert!((1..shards).contains(&count(&mut app, "Glass shard")));
    assert!((1..chips).contains(&count(&mut app, "Masonry chip")));
}

#[test]
fn revealing_a_damaged_floor_shows_wear_without_replaying_the_impact() {
    let mut grid = TileGridBuilder::new(3, 3, 2);
    let pos = GridPos { x: 1, y: 1, z: 1 };
    grid.place(pos, part(PartKind::Floor));
    let original = grid.build();
    let mut app = map_app(original.clone());
    app.update();
    let has = |app: &mut App, label: &str| {
        let world = app.world_mut();
        world
            .query::<&Name>()
            .iter(world)
            .any(|n| n.as_str() == label)
    };
    press(&mut app, KeyCode::PageDown);
    app.world_mut().resource_mut::<MapGrid>().0.damage(pos, 2);
    app.update();
    assert!(!has(&mut app, "Surface wear"));
    assert!(!has(&mut app, "Scenery impact"));
    press(&mut app, KeyCode::PageUp);
    assert!(has(&mut app, "Surface wear"));
    assert!(!has(&mut app, "Scenery impact"));
    app.world_mut().resource_mut::<MapGrid>().0 = original;
    app.update();
    assert!(!has(&mut app, "Surface wear"));
}
