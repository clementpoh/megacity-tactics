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
fn a_broken_sofa_leaves_timber_and_no_market_stall_debris() {
    use megacity_tactics::{battle_view::BattleSim, playtest};
    let plan = playtest::sections()
        .find(|(n, _)| *n == "residence")
        .unwrap()
        .1;
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    let mut app = map_app(sim.start().grid().clone());
    app.insert_resource(sim);
    app.update();
    let drawn = app.world().resource::<DrawnCells>();
    let sofa = app
        .world()
        .resource::<MapGrid>()
        .0
        .iter()
        .find_map(|(p, part)| {
            (drawn.model(p) == Some("Sofa") && part?.material == Material::Wood).then_some(p)
        })
        .expect("wooden sofa in an apartment");
    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(sofa, 100);
    app.update();
    assert_eq!(
        app.world().resource::<DrawnCells>().model(sofa),
        Some("rubble")
    );
    let mut names = app.world_mut().query::<&Name>();
    assert!(names.iter(app.world()).any(|n| n.as_str() == "Timber"));
    assert!(!names.iter(app.world()).any(|n| n.as_str() == "Loose fruit"));
}

#[test]
fn an_aqueduct_flood_stays_on_the_paving_beside_the_recessed_channel() {
    use megacity_tactics::{CellPos, battle_view::BattleSim, playtest};
    let plan = playtest::areas()
        .find(|plan| plan.location.area() == sim::sites::Area::Aqueduct)
        .unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    let mut app = map_app(sim.start().grid().clone());
    app.insert_resource(sim);
    app.update();
    let channel = GridPos { x: 7, y: 3, z: 0 };
    let spill = GridPos { x: 7, y: 5, z: 0 };
    let main = GridPos { x: 7, y: 4, z: 0 };
    assert!(app.world().resource::<MapGrid>().0.surface(spill).is_none());
    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(main, 100);
    app.update();
    let drawn = app.world().resource::<DrawnCells>();
    assert_eq!(drawn.model(channel), Some("basin"));
    assert_eq!(drawn.model(spill), Some("floor"));
    let heights = |app: &mut App, p| {
        let mut q = app.world_mut().query::<(&CellPos, &Transform, &Mesh3d)>();
        q.iter(app.world())
            .filter(|(pos, _, _)| pos.0 == p)
            .map(|(_, t, _)| t.translation.y)
            .max_by(f32::total_cmp)
            .unwrap()
    };
    let surface = heights(&mut app, channel);
    assert!(surface > 0. && surface < 0.16);
    assert_eq!(heights(&mut app, spill), 0.22);
    let world = app.world_mut();
    let streaks = world
        .query::<(&Name, &ChildOf)>()
        .iter(world)
        .filter(|(name, _)| name.as_str() == "Channel glint")
        .map(|(_, parent)| world.get::<CellPos>(parent.parent()).unwrap().0)
        .collect::<Vec<_>>();
    assert!(streaks.contains(&channel));
    assert!(!streaks.contains(&spill));
}

#[test]
fn nursery_drippers_disappear_with_their_planter() {
    use megacity_tactics::{CellPos, battle_view::BattleSim, playtest};
    let (_, plan) = playtest::sections()
        .find(|(name, _)| *name == "amarant")
        .unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    let mut app = map_app(sim.start().grid().clone());
    app.insert_resource(sim);
    app.update();
    let drippers = |world: &mut World| {
        world
            .query::<(&Name, &ChildOf)>()
            .iter(world)
            .filter(|(name, _)| name.as_str() == "Nursery drippers")
            .map(|(_, parent)| world.get::<CellPos>(parent.parent()).unwrap().0)
            .collect::<std::collections::BTreeSet<_>>()
    };
    let mut intact = drippers(app.world_mut());
    let pos = intact.pop_first().unwrap();
    assert_eq!(
        app.world().resource::<DrawnCells>().model(pos),
        Some("Planter")
    );
    app.world_mut().resource_mut::<MapGrid>().0.damage(pos, 100);
    app.update();
    assert_eq!(drippers(app.world_mut()), intact);
}

#[test]
fn wreckage_matches_the_original_fitting_and_clears_with_repairs() {
    use megacity_tactics::{battle_view::BattleSim, playtest};
    use sim::sites::Area::*;
    for (area, model, mark, fragment) in [
        (Residence, "Sofa", "Broken seat", "Timber"),
        (Glasshouse, "Window", "Jagged glass", "Glass shard"),
        (Treatment, "Machine", "Bent casing", "Metal offcut"),
    ] {
        let plan = playtest::areas()
            .find(|p| p.location.area() == area)
            .unwrap();
        let mut sim = BattleSim::new(plan.start());
        sim.launch(plan);
        let grid = sim.start().grid().clone();
        let mut app = map_app(grid.clone());
        app.insert_resource(sim);
        app.update();
        let drawn = app.world().resource::<DrawnCells>();
        let pos = grid
            .iter()
            .find_map(|(p, _)| (drawn.model(p) == Some(model)).then_some(p))
            .unwrap();
        let count = |app: &mut App, label: &str| {
            let world = app.world_mut();
            world
                .query::<&Name>()
                .iter(world)
                .filter(|n| n.as_str() == label)
                .count()
        };
        app.world_mut().resource_mut::<MapGrid>().0.damage(pos, 100);
        app.update();
        assert_eq!(count(&mut app, mark), 1);
        assert!(count(&mut app, fragment) > 0);
        // A new generation can load an already destroyed cell. No repeated impact.
        app.world_mut().resource_mut::<BattleSim>().restart();
        app.world_mut().resource_mut::<MapGrid>().set_changed();
        app.update();
        assert_eq!(count(&mut app, mark), 1);
        assert_eq!(count(&mut app, fragment), 0);
        app.world_mut().resource_mut::<MapGrid>().0 = grid;
        app.update();
        assert_eq!(count(&mut app, mark), 0);
    }
}

#[test]
fn only_broken_power_and_gas_hardware_leave_scorch_marks() {
    let mut app = map_app(prototype_map());
    app.update();
    for (at, expected) in [(WATER_MAIN_AT, 0), (CONDUIT_AT, 1), (SPINE_GAS_AT, 2)] {
        app.world_mut().resource_mut::<MapGrid>().0.damage(at, 100);
        app.update();
        let world = app.world_mut();
        assert_eq!(
            world
                .query::<&Name>()
                .iter(world)
                .filter(|n| n.as_str() == "Scorch mark")
                .count(),
            expected
        );
    }
}

#[test]
fn senate_voting_lights_are_dark_and_follow_their_seats() {
    use megacity_tactics::{CellPos, battle_view::BattleSim, playtest};
    use std::collections::BTreeSet;
    let (_, plan) = playtest::sections()
        .find(|(name, _)| *name == "senate")
        .unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    let grid = sim.start().grid().clone();
    let mut app = map_app(grid.clone());
    app.insert_resource(sim);
    app.update();
    let lights = |world: &mut World| {
        let mut lenses = world.query_filtered::<(
            &ChildOf,
            &MeshMaterial3d<StandardMaterial>,
            Option<&Children>,
        ), With<playtest::VotingLight>>();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let mut positions = BTreeSet::new();
        for (parent, paint, children) in lenses.iter(world) {
            assert!(children.is_none());
            assert_eq!(materials.get(&paint.0).unwrap().emissive, LinearRgba::BLACK);
            assert!(positions.insert(world.get::<CellPos>(parent.parent()).unwrap().0));
        }
        positions
    };
    let drawn = app.world().resource::<DrawnCells>();
    let seats = grid
        .iter()
        .filter_map(|(pos, _)| (drawn.model(pos) == Some("Seat")).then_some(pos))
        .collect::<BTreeSet<_>>();
    assert_eq!(lights(app.world_mut()), seats);
    let selected = GridPos { x: 13, y: 14, z: 0 };
    let mut remaining = seats.clone();
    assert!(remaining.remove(&selected));
    assert!(!remaining.is_empty());
    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(selected, 100);
    app.update();
    assert_eq!(lights(app.world_mut()), remaining);
    app.world_mut().resource_mut::<MapGrid>().0 = grid;
    app.update();
    assert_eq!(lights(app.world_mut()), seats);
}

#[test]
fn caisson_clock_and_lamps_follow_their_cells_in_both_wings() {
    use megacity_tactics::{CellPos, battle_view::BattleSim, playtest};
    use sim::sites::{Area, Building};
    let (_, mut plan) = playtest::sections()
        .find(|(name, _)| *name == "caisson")
        .unwrap();
    let mut wings = 0;
    for site in Building::Caisson
        .locations()
        .filter(|s| s.area() == Area::Tunnels)
    {
        wings += 1;
        plan.location = site;
        let mut sim = BattleSim::new(plan.start());
        sim.launch(plan);
        let grid = sim.start().grid().clone();
        let mut app = map_app(grid.clone());
        // MinimalPlugins omits the camera plugin that registers visibility
        // for Mesh3d in the running game.
        app.register_required_components::<Mesh3d, Visibility>();
        app.insert_resource(sim);
        app.update();
        let clock = |world: &mut World| {
            let mut parts = [0; 3];
            for (part, parent, pose, vis) in world
                .query::<(&playtest::ClockPart, &ChildOf, &Transform, &Visibility)>()
                .iter(world)
            {
                assert_eq!(
                    world.get::<CellPos>(parent.parent()).unwrap().0,
                    site.reception()
                );
                assert_eq!(pose.rotation, Quat::IDENTITY);
                assert_eq!(*vis, Visibility::Inherited);
                let index = match part {
                    playtest::ClockPart::Lever => 0,
                    playtest::ClockPart::FirstStamp => 1,
                    playtest::ClockPart::SecondStamp => 2,
                };
                parts[index] += 1;
            }
            parts
        };
        let lamps = |world: &mut World| {
            world
                .query::<(&Name, &ChildOf)>()
                .iter(world)
                .filter(|(n, _)| n.as_str() == "Meter booth lamps")
                .map(|(_, parent)| world.get::<CellPos>(parent.parent()).unwrap().0)
                .collect::<Vec<_>>()
        };
        let wall = GridPos {
            x: if site.wing() == sim::sites::Wing::Front {
                11
            } else {
                12
            },
            y: 9,
            z: 1,
        };
        assert_eq!(lamps(app.world_mut()), [wall]);
        assert_eq!(clock(app.world_mut()), [1; 3]);
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(wall, 100);
        app.update();
        assert!(lamps(app.world_mut()).is_empty());
        assert_eq!(clock(app.world_mut()), [1; 3]);
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(site.reception(), 100);
        app.update();
        assert_eq!(clock(app.world_mut()), [0; 3]);
        app.world_mut().resource_mut::<MapGrid>().0 = grid;
        app.update();
        assert_eq!(clock(app.world_mut()), [1; 3]);
        assert_eq!(lamps(app.world_mut()), [wall]);
    }
    assert_eq!(wings, 2);
}

#[test]
fn residence_key_stays_on_the_tray_and_leaves_with_the_shelf_in_both_wings() {
    use megacity_tactics::{
        CellPos,
        battle_view::BattleSim,
        playtest::{self, FlatKey},
    };
    let (_, mut plan) = playtest::sections()
        .find(|(name, _)| *name == "residence")
        .unwrap();
    let mut wings = 0;
    for site in plan
        .location
        .building()
        .locations()
        .filter(|s| s.area() == sim::sites::Area::Residence)
    {
        wings += 1;
        plan.location = site;
        let mut sim = BattleSim::new(plan.start());
        sim.launch(plan);
        let grid = sim.start().grid().clone();
        let mut app = map_app(grid.clone());
        app.register_required_components::<Mesh3d, Visibility>();
        app.insert_resource(sim);
        let keys = |world: &mut World| {
            world
                .query_filtered::<(&ChildOf, &Transform), With<FlatKey>>()
                .iter(world)
                .map(|(parent, pose)| {
                    assert_eq!(*pose, FlatKey::rest());
                    world.get::<CellPos>(parent.parent()).unwrap().0
                })
                .collect::<Vec<_>>()
        };
        app.update();
        assert_eq!(keys(app.world_mut()), [site.reception()]);
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(site.reception(), 100);
        app.update();
        assert!(keys(app.world_mut()).is_empty());
        app.world_mut().resource_mut::<MapGrid>().0 = grid;
        app.update();
        assert_eq!(keys(app.world_mut()), [site.reception()]);
    }
    assert_eq!(wings, 2);
}

#[test]
fn pump_junction_apron_follows_its_floor_and_keeps_the_roundel_and_exit() {
    use megacity_tactics::{battle_view::BattleSim, playtest};
    let plan = playtest::areas()
        .find(|plan| plan.location.area() == sim::sites::Area::Market)
        .unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    let mut app = map_app(sim.start().grid().clone());
    app.insert_resource(sim);
    app.update();
    let tiles = [(3, 0), (0, 7), (5, 3), (11, 3)].map(|(x, y)| GridPos { x, y, z: 0 });
    let model = |app: &App, p| app.world().resource::<DrawnCells>().model(p);
    for p in tiles {
        assert_eq!(model(&app, p), Some("floor"));
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(p, PART_HP);
    }
    app.update();
    for p in tiles {
        assert_eq!(model(&app, p), Some("rubble"));
    }
    assert_eq!(
        model(&app, GridPos { x: 3, y: 3, z: 0 }),
        Some("paving-flower")
    );
    assert_eq!(
        model(&app, GridPos { x: 12, y: 0, z: 0 }),
        Some("paving-exit")
    );
}

#[test]
fn pump_street_scale_loses_and_recovers_both_moving_parts_with_the_counter() {
    use megacity_tactics::{
        CellPos,
        battle_view::BattleSim,
        playtest::{self, ScalePart},
    };
    let (_, mut plan) = playtest::sections()
        .find(|(name, _)| *name == "market")
        .unwrap();
    let mut wings = 0;
    for site in sim::sites::Building::Market.locations() {
        wings += 1;
        plan.location = site;
        let mut sim = BattleSim::new(plan.start());
        sim.launch(plan);
        let grid = sim.start().grid().clone();
        let mut app = map_app(grid.clone());
        app.register_required_components::<Mesh3d, Visibility>();
        app.insert_resource(sim);
        let parts = |world: &mut World| {
            let mut found = [0; 2];
            for (part, parent) in world.query::<(&ScalePart, &ChildOf)>().iter(world) {
                assert_eq!(
                    world.get::<CellPos>(parent.parent()).unwrap().0,
                    site.reception()
                );
                found[match part {
                    ScalePart::Needle => 0,
                    ScalePart::Receipt => 1,
                }] += 1;
            }
            found
        };
        app.update();
        assert_eq!(parts(app.world_mut()), [1, 1]);
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(site.reception(), 100);
        app.update();
        assert_eq!(parts(app.world_mut()), [0, 0]);
        app.world_mut().resource_mut::<MapGrid>().0 = grid;
        app.update();
        assert_eq!(parts(app.world_mut()), [1, 1]);
    }
    assert_eq!(wings, 2);
}

#[test]
fn hospital_prescriptions_stay_at_reception_and_break_with_the_counter() {
    use megacity_tactics::{battle_view::BattleSim, playtest};
    use sim::sites::Area::Hospital;
    let mut plan = playtest::areas()
        .find(|p| p.location.area() == Hospital)
        .unwrap();
    let mut wings = 0;
    for site in plan
        .location
        .building()
        .locations()
        .filter(|s| s.area() == Hospital)
    {
        wings += 1;
        plan.location = site;
        let mut sim = BattleSim::new(plan.start());
        sim.launch(plan);
        let grid = sim.start().grid().clone();
        let mut app = map_app(grid.clone());
        app.insert_resource(sim);
        app.update();
        let model = |app: &App| app.world().resource::<DrawnCells>().model(site.reception());
        let drawn = app.world().resource::<DrawnCells>();
        assert_eq!(model(&app), Some("PrescriptionDesk"));
        assert!(
            grid.iter()
                .any(|(p, _)| drawn.model(p) == Some("WardGlass"))
        );
        assert!(
            grid.iter()
                .any(|(p, _)| drawn.model(p) == Some("Dispensary"))
        );
        app.world_mut()
            .resource_mut::<MapGrid>()
            .0
            .damage(site.reception(), 100);
        app.update();
        assert_eq!(model(&app), Some("rubble"));
        app.world_mut().resource_mut::<MapGrid>().0 = grid;
        app.update();
        assert_eq!(model(&app), Some("PrescriptionDesk"));
    }
    assert_eq!(wings, 2);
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
