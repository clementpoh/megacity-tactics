//! Headless tests for the battle wiring. The app runs on `MinimalPlugins` with the same
//! systems the game uses; no window or GPU.

use std::time::{Duration, Instant};

use bevy::animation::AnimationPlugin;
use bevy::animation::graph::{AnimationGraphHandle, AnimationNodeType};
use bevy::gltf::{GltfMaterialName, GltfPlugin};
use bevy::image::{CompressedImageFormatSupport, CompressedImageFormats, ImagePlugin};
use bevy::mesh::MeshPlugin;
use bevy::pbr::PbrPlugin;
use bevy::prelude::*;
use bevy::shader::{Shader, ShaderLoader};
use bevy::time::TimeUpdateStrategy;
use bevy::world_serialization::WorldSerializationPlugin;
use megacity_tactics::battle_view::{
    BattlePlugin, BattleSim, CivilianMarker, Hud, UnitMarker, cell_centre, click_cell,
    end_turn_and_delay_keys, hud_text, run_enemy_turns, sync_units,
};
use sim::battle::{Battle, Command, Side, Unit, UnitKind};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::fog::Facing;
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

fn arena() -> TileGrid {
    let mut b = TileGridBuilder::new(6, 6, 1);
    for y in 0..6 {
        for x in 0..6 {
            b.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn state(units: Vec<Unit>) -> SimState {
    SimState::mission(arena(), 1, Battle::new(units), 0)
}

fn app(units: Vec<Unit>) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(BattleSim::new(state(units)))
        .add_systems(
            Update,
            (
                end_turn_and_delay_keys,
                run_enemy_turns,
                sync_units,
                hud_text,
            )
                .chain(),
        );
    app.world_mut().spawn((Text::new(""), Hud));
    app
}

fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}

fn battle(app: &App) -> &Battle {
    app.world()
        .resource::<BattleSim>()
        .state()
        .battle()
        .unwrap()
}

fn app_with_models(state: SimState) -> App {
    model_app(state, false)
}

fn model_app(state: SimState, draw_map: bool) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: megacity_tactics::asset_root()
                .to_string_lossy()
                .into_owned(),
            ..default()
        },
        TransformPlugin,
        WorldSerializationPlugin,
        MeshPlugin,
        ImagePlugin::default(),
        AnimationPlugin,
        GltfPlugin::default(),
    ))
    .init_asset::<Shader>()
    .init_asset_loader::<ShaderLoader>()
    .add_plugins(PbrPlugin::default())
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<ButtonInput<MouseButton>>()
    .insert_resource(CompressedImageFormatSupport(CompressedImageFormats::NONE))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        20,
    )));
    if draw_map {
        app.add_plugins(megacity_tactics::MapViewPlugin {
            grid: state.grid().clone(),
            focus: (4., 17.),
        });
    }
    app.add_plugins(BattlePlugin {
        state,
        // Leave enough time for these tests to issue enemy commands by hand. Each frame spent
        // waiting for a model to load counts 20 ms, so a slow load must not run this out.
        enemy_delay: Duration::from_secs(600),
    });
    app.finish();
    app.cleanup();
    app
}

fn marker(app: &mut App, id: UnitId) -> Entity {
    let world = app.world_mut();
    world
        .query::<(Entity, &UnitMarker)>()
        .iter(world)
        .find(|(_, marker)| marker.0 == id)
        .unwrap()
        .0
}

fn named_descendant(app: &mut App, root: Entity, name: &str) -> Option<Entity> {
    let world = app.world_mut();
    let mut children = world.query::<&Children>();
    children
        .query(world)
        .iter_descendants(root)
        .find(|&entity| {
            world
                .get::<Name>(entity)
                .is_some_and(|entity_name| entity_name.as_str() == name)
        })
}

fn wait_for_descendant(app: &mut App, root: Entity, name: &str) -> Entity {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(entity) = named_descendant(app, root, name) {
            return entity;
        }
        assert!(Instant::now() < deadline, "figure part {name} did not load");
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
}

fn assert_accent(app: &mut App, root: Entity, name: &str, expected: Color) {
    let world = app.world_mut();
    let parts = world
        .query::<&Children>()
        .query(world)
        .iter_descendants(root)
        .filter(|&entity| {
            world
                .get::<GltfMaterialName>(entity)
                .is_some_and(|mat| mat.0 == name)
        })
        .collect::<Vec<_>>();
    assert!(!parts.is_empty(), "missing accent material {name}");
    let assets = world.resource::<Assets<StandardMaterial>>();
    for part in parts {
        let handle = world.get::<MeshMaterial3d<StandardMaterial>>(part).unwrap();
        let material = assets.get(&handle.0).unwrap();
        assert!(
            material.base_color_texture.is_some(),
            "{name} lost its color map"
        );
        assert!(
            material.metallic_roughness_texture.is_some(),
            "{name} lost its roughness map"
        );
        let actual = material.base_color.to_linear();
        let expected = expected.to_linear();
        let delta = Vec3::new(
            actual.red - expected.red,
            actual.green - expected.green,
            actual.blue - expected.blue,
        );
        assert!(
            delta.length() < 1e-5,
            "{name}: expected {expected:?}, got {actual:?}"
        );
    }
}

fn thigh_rotation(app: &mut App, marker: Entity) -> Option<Quat> {
    let thigh = named_descendant(app, marker, "thigh_L")?;
    let world = app.world();
    Some(world.get::<Transform>(thigh)?.rotation)
}

fn combat_clip(app: &mut App, marker: Entity, label: &str) -> Option<f32> {
    let root = named_descendant(app, marker, "Facing")?;
    let world = app.world();
    let handle = world.get::<AnimationGraphHandle>(root)?;
    let graph = world.resource::<Assets<AnimationGraph>>().get(&handle.0)?;
    world
        .get::<AnimationPlayer>(root)?
        .playing_animations()
        .find_map(|(index, playing)| {
            let AnimationNodeType::Clip(clip) = &graph[*index].node_type else {
                return None;
            };
            (playing.weight() > 0. && clip.path().and_then(|path| path.label()) == Some(label))
                .then_some(playing.seek_time())
        })
}

#[test]
fn silt_crawl_in_two_beats_lose_gloss_and_recover_in_water() {
    let id = UnitId(2);
    let (wet, dry) = (at(2, 2), at(3, 2));
    let mut grid = TileGridBuilder::new(5, 5, 1);
    for cell in [at(1, 2), wet, dry] {
        grid.place(cell, floor());
    }
    grid.water(wet);
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 1),
        sim::silt::silt(id, wet, 9),
    ];
    let mut app = app_with_models(SimState::mission(grid.build(), 1, Battle::new(units), 0));
    app.update();
    let entity = marker(&mut app, id);
    let joint = wait_for_descendant(&mut app, entity, "silt_midbody");
    let skin = {
        let w = app.world_mut();
        w.query::<&Children>()
            .query(w)
            .iter_descendants(entity)
            .find(|&e| {
                w.get::<GltfMaterialName>(e)
                    .is_some_and(|n| n.0 == "silt-stained hide")
            })
            .unwrap()
    };
    let gloss = |app: &App| {
        let m = app
            .world()
            .get::<MeshMaterial3d<StandardMaterial>>(skin)
            .unwrap();
        app.world()
            .resource::<Assets<StandardMaterial>>()
            .get(&m.0)
            .unwrap()
            .reflectance
    };
    let original = gloss(&app);
    let drawn = |app: &App| app.world().get::<Transform>(entity).unwrap().translation;
    let send = |app: &mut App, cmd| {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(cmd);
        assert!(sim.refusal().is_none());
    };
    send(&mut app, Command::Move { unit: id, to: dry });
    let mut arches = 0;
    let mut raised = false;
    for frame in 1..=24 {
        app.update();
        let arch = (app.world().get::<Transform>(joint).unwrap().rotation * Vec3::Z)
            .y
            .abs()
            > 0.13;
        if !raised && arch {
            arches += 1;
        }
        raised = arch;
        if frame == 11 {
            assert!(drawn(&app).distance(cell_centre(wet).lerp(cell_centre(dry), 0.5)) < 0.01);
        }
    }
    assert_eq!(arches, 2);
    assert_eq!(drawn(&app), cell_centre(dry));
    let drying = gloss(&app);
    assert!(drying < original);
    send(&mut app, Command::EndTurn);
    app.update();
    assert!(gloss(&app) < drying);
    send(&mut app, Command::EndTurn);
    send(&mut app, Command::Move { unit: id, to: wet });
    for _ in 0..13 {
        app.update();
    }
    assert_eq!(drawn(&app), cell_centre(wet));
    assert_eq!(gloss(&app), original);
}

#[test]
fn a_silt_darts_between_accepted_water_cells() {
    let id = UnitId(2);
    let origin = at(2, 2);
    let destination = at(3, 2);
    let mut grid = TileGridBuilder::new(5, 5, 1);
    for cell in [at(1, 2), origin, destination] {
        grid.place(cell, floor());
    }
    for cell in [origin, destination] {
        grid.water(cell);
    }
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 1),
        sim::silt::silt(id, origin, 9),
    ];
    let mut app = app_with_models(SimState::mission(grid.build(), 1, Battle::new(units), 0));
    app.update();
    let entity = marker(&mut app, id);
    let midbody = wait_for_descendant(&mut app, entity, "silt_midbody");
    let tail = wait_for_descendant(&mut app, entity, "silt_tail");
    let tip = wait_for_descendant(&mut app, entity, "silt_tip");
    let throat = wait_for_descendant(&mut app, entity, "silt_gullet");
    let drawn = |app: &App| app.world().get::<Transform>(entity).unwrap().translation;
    let pose = |app: &App, joint| *app.world().get::<Transform>(joint).unwrap();
    assert_eq!(pose(&app, midbody), Transform::IDENTITY);
    assert_eq!(pose(&app, tail), Transform::IDENTITY);
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    sim.send(Command::Move {
        unit: id,
        to: destination,
    });
    assert!(sim.refusal().is_none());
    assert_eq!(sim.battle().unwrap().unit(id).unwrap().pos(), destination);

    app.update();
    assert_eq!(drawn(&app), cell_centre(origin));
    for _ in 0..4 {
        app.update();
    }
    assert!(drawn(&app).x > cell_centre(origin).x);
    assert!(drawn(&app).x < cell_centre(destination).x);
    assert!(pose(&app, midbody).rotation.angle_between(Quat::IDENTITY) > 0.1);
    assert!(pose(&app, tail).rotation.angle_between(Quat::IDENTITY) > 0.1);
    for _ in 0..7 {
        app.update();
    }
    assert_eq!(drawn(&app), cell_centre(destination));
    assert_eq!(pose(&app, midbody), Transform::IDENTITY);
    assert_eq!(pose(&app, tail), Transform::IDENTITY);
    let (flick, gape) = (pose(&app, tip), pose(&app, throat));
    for _ in 0..12 {
        app.update();
    }
    assert_ne!(pose(&app, tip).rotation, flick.rotation);
    assert_ne!(pose(&app, throat).scale, gape.scale);
    assert_eq!(drawn(&app), cell_centre(destination));
}

#[test]
fn orchard_founders_wear_their_own_enamel_in_the_study_and_campaign() {
    use megacity_tactics::playtest::Study;
    use sim::orchard::{Party, campaign_search};
    for standalone in [true, false] {
        let mut app = app_with_models(campaign_search(Party::Four));
        if standalone {
            app.world_mut()
                .resource_mut::<BattleSim>()
                .launch_study(Study::Orchard);
        }
        app.update();
        for (id, part, rgb) in [
            (1, "left_plate", [33, 101, 139]),
            (2, "right_plate", [185, 85, 40]),
            (3, "left_plate", [133, 73, 103]),
            (4, "left_bracer", [85, 123, 172]),
        ] {
            let agent = marker(&mut app, UnitId(id));
            let plate = wait_for_descendant(&mut app, agent, part);
            app.update();
            let [r, g, b] = rgb;
            assert_accent(&mut app, plate, "cream armor", Color::srgb_u8(r, g, b));
        }
    }
}

#[test]
fn a_window_changes_from_the_same_commuter_to_one_moving_eye() {
    for (seed, expected) in [(0, "witness"), (1, "aperture"), (2, "hollow")] {
        check_window_turn(seed, expected);
    }
}

#[test]
fn a_figure_without_an_identity_wears_no_extras() {
    let mut app = app_with_models(state(vec![Unit::new(
        UnitId(1),
        Side::Squad,
        at(2, 2),
        10,
        9,
    )]));
    let model = app
        .world()
        .resource::<AssetServer>()
        .load(GltfAssetLabel::Scene(0).from_asset("models/public.glb"));
    let visitor = app.world_mut().spawn(WorldAssetRoot(model)).id();
    assert_eq!(wardrobe(&mut app, visitor), ["forelock"]);
}

/// The optional hair, glasses and scarf parts that this body shows.
fn wardrobe(app: &mut App, body: Entity) -> Vec<&'static str> {
    let mut parts = vec![
        "forelock", "bob", "curls", "knot", "beard", "glasses", "scarf",
    ];
    parts.retain(|part| {
        let node = wait_for_descendant(app, body, part);
        *app.world().get::<Visibility>(node).unwrap() != Visibility::Hidden
    });
    parts
}

fn check_window_turn(seed: u64, expected: &str) {
    use sim::prototype_map::{WATER_MAIN_AT, prototype_civilians, prototype_map, prototype_units};
    use sim::windows::WINDOW_UNIT_BASE;

    let scout = UnitId(1);
    let silt = prototype_units()
        .into_iter()
        .find(|unit| unit.kind() == sim::battle::UnitKind::Silt)
        .unwrap();
    let mut app = app_with_models(SimState::mission(
        prototype_map(),
        seed,
        Battle::with_civilians(
            vec![Unit::new(scout, Side::Squad, at(11, 12), 10, 9), silt],
            prototype_civilians(),
        ),
        0,
    ));
    app.update();
    let world = app.world_mut();
    let civilian = world
        .query::<(Entity, &CivilianMarker)>()
        .iter(world)
        .find(|(_, marker)| marker.0 == CivilianId(5))
        .unwrap()
        .0;
    let civilian_head = wait_for_descendant(&mut app, civilian, "head");
    assert!(named_descendant(&mut app, civilian, "window_eye").is_none());
    let look = wardrobe(&mut app, civilian);
    assert_eq!(look, ["forelock", "bob", "scarf"]);
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    for _ in 0..2 {
        sim.send(Command::AttackPart {
            unit: scout,
            at: WATER_MAIN_AT,
        });
        assert!(sim.refusal().is_none());
    }
    app.update();
    assert_eq!(
        named_descendant(&mut app, civilian, "head"),
        Some(civilian_head)
    );
    assert_accent(
        &mut app,
        civilian,
        "role and status",
        Color::srgb(0.71, 0.40, 0.91),
    );
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    for _ in 0..2 {
        sim.send(Command::EndTurn);
        assert!(sim.refusal().is_none());
    }
    app.update();
    let window = marker(&mut app, UnitId(WINDOW_UNIT_BASE + 5));
    let head = wait_for_descendant(&mut app, window, "window_head");
    let eye = wait_for_descendant(&mut app, window, "window_eye");
    let face = wait_for_descendant(&mut app, window, "human_face");
    // The Aperture keeps its hair, but nothing worn on the lost face.
    for part in ["glasses", "beard"] {
        assert!(named_descendant(&mut app, face, part).is_some(), "{part}");
    }
    let forms =
        ["witness", "aperture", "hollow"].map(|name| wait_for_descendant(&mut app, window, name));
    let pose = |app: &App, part| *app.world().get::<Transform>(part).unwrap();
    let visible =
        |app: &App, part| *app.world().get::<Visibility>(part).unwrap() != Visibility::Hidden;
    assert_eq!(
        wardrobe(&mut app, window),
        look,
        "a turn changed their look"
    );
    let elbow = wait_for_descendant(&mut app, window, "window_elbow");
    assert!(pose(&app, elbow).rotation.angle_between(Quat::IDENTITY) > 1.);
    let held = pose(&app, head).rotation;
    assert!(visible(&app, face));
    assert!(!visible(&app, eye));
    assert!(forms.iter().all(|&part| !visible(&app, part)));
    for _ in 0..10 {
        app.update();
    }
    assert!(held.angle_between(pose(&app, head).rotation) > 1.);
    assert!(!visible(&app, face));
    let chosen = forms.map(|part| visible(&app, part));
    assert_eq!(chosen.iter().filter(|&&v| v).count(), 1);
    let shell = wait_for_descendant(&mut app, window, expected);
    assert!(visible(&app, shell));
    let opening = pose(&app, eye).scale.x;
    for _ in 0..30 {
        app.update();
    }
    assert!(visible(&app, eye));
    assert!(pose(&app, eye).scale.x > opening);
    assert_eq!(pose(&app, elbow), Transform::IDENTITY);
    let gaze = pose(&app, eye);
    for _ in 0..12 {
        app.update();
    }
    assert_ne!(gaze.rotation, pose(&app, eye).rotation);
    assert_eq!(chosen, forms.map(|part| visible(&app, part)));
    assert!(!visible(&app, face));

    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    let log = sim.log().to_vec();
    let replayed = sim::replay::replay(sim.start().clone(), &log);
    assert_eq!(
        sim::replay::state_hash(&replayed),
        sim::replay::state_hash(sim.state())
    );
    sim.restart();
    for entry in log {
        if let sim::replay::Command::Battle(command) = entry {
            sim.send(command);
            assert!(sim.refusal().is_none());
        }
    }
    app.update();
    let rebound = marker(&mut app, UnitId(WINDOW_UNIT_BASE + 5));
    assert_ne!(window, rebound);
    let same = wait_for_descendant(&mut app, rebound, expected);
    for _ in 0..35 {
        app.update();
    }
    assert!(visible(&app, same));
}

#[test]
fn melee_waits_for_the_walk_and_the_target_reacts_at_contact() {
    let attacker = UnitId(1);
    let target = UnitId(2);
    let far = UnitId(3);
    let mut app = app_with_models(state(vec![
        Unit::new(attacker, Side::Squad, at(1, 1), 10, 9),
        Unit::new(target, Side::Enemy, at(3, 1), 10, 8),
        Unit::new(far, Side::Enemy, at(5, 5), 10, 1),
    ]));
    app.update();
    let attacker_model = marker(&mut app, attacker);
    let target_model = marker(&mut app, target);
    let deadline = Instant::now() + Duration::from_secs(5);
    while thigh_rotation(&mut app, attacker_model).is_none()
        || thigh_rotation(&mut app, target_model).is_none()
    {
        assert!(Instant::now() < deadline, "the melee rigs did not load");
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
    // BoneDry exports the attack and hit clips after idle and walk.
    let attack_clip = "Animation2";
    let hit_clip = "Animation3";
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Attack {
            unit: attacker,
            target: far,
        });
    assert!(app.world().resource::<BattleSim>().refusal().is_some());
    for _ in 0..4 {
        app.update();
    }
    assert!(combat_clip(&mut app, attacker_model, attack_clip).is_none());

    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    click_cell(&mut sim, at(2, 1));
    sim.send(Command::Attack {
        unit: attacker,
        target,
    });
    assert!(sim.refusal().is_none());
    assert!(sim.battle().unwrap().unit(target).unwrap().hp() < 10);
    for _ in 0..5 {
        app.update();
    }
    assert!(combat_clip(&mut app, attacker_model, attack_clip).is_none());
    assert!(combat_clip(&mut app, target_model, hit_clip).is_none());

    let windup = (0..30)
        .find_map(|_| {
            app.update();
            combat_clip(&mut app, attacker_model, attack_clip)
        })
        .expect("the model swings after walking into reach");
    assert!(windup < 0.1);
    assert_eq!(
        app.world()
            .get::<Transform>(attacker_model)
            .unwrap()
            .translation,
        cell_centre(at(2, 1))
    );
    assert!(combat_clip(&mut app, target_model, hit_clip).is_none());

    let recoil = (0..14)
        .find_map(|_| {
            app.update();
            combat_clip(&mut app, target_model, hit_clip)
        })
        .expect("the target recoils at contact");
    let strike = combat_clip(&mut app, attacker_model, attack_clip).unwrap();
    assert!((strike - recoil - 0.46 * 0.38).abs() < 0.001);
    for _ in 0..23 {
        app.update();
    }
    assert!(combat_clip(&mut app, attacker_model, attack_clip).is_none());
    assert!(combat_clip(&mut app, target_model, hit_clip).is_none());
}

#[test]
fn ranged_clicks_play_the_carbine_and_recoil_only_on_a_hit() {
    use sim::events::{Event, apply_with_events};
    use sim::ranged::CARBINE;
    use sim::replay::Command as ReplayCommand;

    let shooter = UnitId(1);
    let target = UnitId(2);
    let units = || {
        vec![
            Unit::with_facing(shooter, Side::Squad, at(1, 1), 10, 9, Facing::East)
                .with_weapon(CARBINE),
            Unit::new(target, Side::Enemy, at(4, 1), 3, 5),
        ]
    };
    let shot = Command::Shoot {
        unit: shooter,
        target,
    };
    for hit in [true, false] {
        let start = (1..256)
            .find_map(|seed| {
                let start = SimState::mission(arena(), seed, Battle::new(units()), 0);
                let events =
                    apply_with_events(&mut start.clone(), &ReplayCommand::Battle(shot)).ok()?;
                let did_hit = events.iter().any(|event| {
                    matches!(
                        event, Event::Hit { attacker, target: victim, damage: 3 }
                        if *attacker == shooter && *victim == target
                    )
                });
                (did_hit == hit).then_some(start)
            })
            .expect("a seed for this outcome");
        let mut app = app_with_models(start);
        app.update();
        let shooter_model = marker(&mut app, shooter);
        let target_model = marker(&mut app, target);
        wait_for_descendant(&mut app, shooter_model, "carbine_socket");
        wait_for_descendant(&mut app, target_model, "shin_L");
        app.update();
        assert!(combat_clip(&mut app, shooter_model, "Animation5").is_some());

        {
            let mut sim = app.world_mut().resource_mut::<BattleSim>();
            click_cell(&mut sim, at(4, 1));
            assert_eq!(sim.log().last(), Some(&ReplayCommand::Battle(shot)));
            assert!(sim.refusal().is_none());
            assert_eq!(sim.battle().unwrap().unit(target).is_none(), hit);
            assert_eq!(
                sim.combat_log()
                    .all()
                    .iter()
                    .any(|line| line.contains("hits")),
                hit
            );
            assert_eq!(
                sim.combat_log()
                    .all()
                    .iter()
                    .any(|line| line.contains("misses")),
                !hit
            );
        }
        let mut fired = false;
        let mut recoiled = false;
        for _ in 0..38 {
            app.update();
            assert!(combat_clip(&mut app, shooter_model, "Animation2").is_none());
            fired |= combat_clip(&mut app, shooter_model, "Animation4").is_some();
            if app.world().get_entity(target_model).is_ok() {
                recoiled |= combat_clip(&mut app, target_model, "Animation3").is_some();
            }
        }
        assert!(fired, "an accepted shot plays the ranged clip");
        assert_eq!(recoiled, hit);
        let mut collapsed = false;
        for _ in 0..30 {
            app.update();
            if app.world().get_entity(target_model).is_ok() {
                collapsed |= combat_clip(&mut app, target_model, "Animation5").is_some();
            }
        }
        assert_eq!(collapsed, hit);
        // Dead or alive, the target is still there, and a body stays down.
        assert!(app.world().get_entity(target_model).is_ok());
        assert_eq!(
            combat_clip(&mut app, target_model, "Animation5").is_some(),
            hit
        );
        assert!(combat_clip(&mut app, shooter_model, "Animation5").is_some());
    }
}

#[test]
fn a_live_tile_animates_the_fall_even_when_the_skipped_turn_clears_the_status() {
    use sim::battle::Status;
    use sim::grid::{Embedded, EmbeddedSystem};
    use sim::replay::{Command as ReplayCommand, replay};

    let agent = UnitId(1);
    let wet = at(2, 1);
    let conduit = at(2, 2);
    let mut grid = TileGridBuilder::new(6, 6, 1);
    for y in 0..6 {
        for x in 0..6 {
            grid.place(at(x, y), floor());
        }
    }
    grid.water(wet);
    grid.place(
        conduit,
        MapPart {
            kind: PartKind::Wall,
            embedded: Some(Embedded {
                system: EmbeddedSystem::PowerConduit,
                owner: None,
                value: 0,
            }),
            ..floor()
        },
    );
    let start = SimState::mission(
        grid.build(),
        1,
        Battle::new(vec![
            Unit::new(agent, Side::Squad, at(1, 1), 10, 9),
            Unit::new(UnitId(2), Side::Squad, at(2, 4), 10, 8),
            Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
        ]),
        0,
    );
    let start = replay(
        start,
        &[ReplayCommand::Damage {
            at: conduit,
            amount: 1,
        }],
    );
    let mut app = app_with_models(start);
    app.update();
    let model = marker(&mut app, agent);
    wait_for_descendant(&mut app, model, "shin_L");
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(Command::Move {
            unit: agent,
            to: wet,
        });
        assert!(sim.refusal().is_none());
        assert_ne!(sim.battle().unwrap().active(), Some(agent));
        assert!(!sim.battle().unwrap().has_status(agent, Status::KnockedDown));
    }
    let read = |app: &App| *app.world().get::<Transform>(model).unwrap();
    app.update();
    assert!(read(&app).translation.x < cell_centre(wet).x);
    let mut grounded = false;
    let mut rose = false;
    for _ in 0..95 {
        app.update();
        let pose = read(&app);
        let up = (pose.rotation * Vec3::Y).y;
        if up < 0.32 {
            assert!((pose.translation.y - 0.34).abs() < 0.13);
            grounded = true;
        } else if grounded && up > 0.98 {
            rose = true;
        }
    }
    assert!(grounded && rose);
    assert_eq!(read(&app).translation, cell_centre(wet));
}

#[test]
fn a_window_finishes_its_displayed_step_before_lunging() {
    let target = UnitId(1);
    let window = UnitId(2);
    let origin = at(3, 2);
    let destination = at(2, 2);
    let mut app = app_with_models(state(vec![
        Unit::new(target, Side::Squad, at(1, 2), 10, 1),
        Unit::new(window, Side::Enemy, origin, 10, 9).with_kind(UnitKind::Window),
    ]));
    app.update();
    let model = marker(&mut app, window);
    let torso = wait_for_descendant(&mut app, model, "window_body");
    // A Window present at deployment never replays the civilian reveal.
    let eye = wait_for_descendant(&mut app, model, "window_eye");
    assert_eq!(
        app.world().get::<Visibility>(eye),
        Some(&Visibility::Inherited)
    );
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(Command::Move {
            unit: window,
            to: destination,
        });
        assert!(sim.refusal().is_none());
        sim.send(Command::Attack {
            unit: window,
            target,
        });
        assert!(sim.refusal().is_none());
    }
    let mut saw_stride = false;
    let mut saw_lunge = false;
    for _ in 0..43 {
        app.update();
        let x = app.world().get::<Transform>(model).unwrap().translation.x;
        let lunge = (app.world().get::<Transform>(torso).unwrap().rotation * Vec3::Y).z > 0.5;
        saw_stride |= x < cell_centre(origin).x && x > cell_centre(destination).x;
        if lunge {
            assert_eq!(x, cell_centre(destination).x);
            saw_lunge = true;
        }
    }
    assert!(saw_stride && saw_lunge);
}

#[test]
fn a_witness_recoils_before_fleeing_and_the_press_raises_its_camera() {
    let bystander = CivilianId(1);
    let press = CivilianId(2);
    let from = at(3, 2);
    let mut grid = TileGridBuilder::new(13, 6, 1);
    for y in 0..6 {
        for x in 0..13 {
            grid.place(at(x, y), floor());
        }
    }
    grid.exit(at(3, 5));
    let mut app = app_with_models(SimState::mission(
        grid.build(),
        1,
        Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
                Unit::new(UnitId(2), Side::Enemy, at(12, 2), 10, 1)
                    .with_kind(sim::battle::UnitKind::Window),
            ],
            vec![
                Civilian::new(bystander, from, Affiliation::Public),
                Civilian::press(press, at(2, 3)),
            ],
        ),
        0,
    ));
    app.update();
    let civilian = |app: &mut App, id| {
        let world = app.world_mut();
        world
            .query::<(Entity, &CivilianMarker)>()
            .iter(world)
            .find(|(_, marker)| marker.0 == id)
            .unwrap()
            .0
    };
    let bystander = civilian(&mut app, bystander);
    let press = civilian(&mut app, press);
    let camera = wait_for_descendant(&mut app, press, "camera_socket");
    wait_for_descendant(&mut app, bystander, "shin_L");
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(Command::EndTurn);
        // Move the horror into sight after both actors have loaded.
        for x in [11, 10] {
            sim.send(Command::Move {
                unit: UnitId(2),
                to: at(x, 2),
            });
            assert!(sim.refusal().is_none());
        }
        sim.send(Command::EndTurn);
    }
    let location = |app: &App| app.world().get::<Transform>(bystander).unwrap().translation;
    for _ in 0..10 {
        app.update();
        assert_eq!(location(&app), cell_centre(from));
    }
    assert!(combat_clip(&mut app, bystander, "Animation3").unwrap() > 0.);
    for _ in 0..20 {
        app.update();
    }
    let raised = app.world().get::<Transform>(camera).unwrap().translation.y;
    let press_clip = combat_clip(&mut app, press, "Animation2");
    assert!(
        raised > 0.29,
        "camera height {raised}, press clip time {press_clip:?}"
    );
    assert!(location(&app).distance(cell_centre(from)) > 0.);
    assert!(combat_clip(&mut app, bystander, "Animation2").is_some());
}

#[test]
fn a_multi_cell_walk_animates_the_shipped_rig_and_returns_to_idle() {
    let mut app = app_with_models(state(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 1), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 1),
    ]));
    app.update();
    let marker = marker(&mut app, UnitId(1));
    let deadline = Instant::now() + Duration::from_secs(5);
    let idle_rotation = loop {
        app.update();
        if let Some(rotation) = thigh_rotation(&mut app, marker) {
            break rotation;
        }
        assert!(
            Instant::now() < deadline,
            "the active squad model did not load"
        );
        std::thread::sleep(Duration::from_millis(1));
    };
    let target = at(3, 1);
    click_cell(&mut app.world_mut().resource_mut::<BattleSim>(), target);
    app.update();
    assert_eq!(app.world().get::<UnitMarker>(marker).unwrap().1, target);
    let mid_walk = app.world().get::<Transform>(marker).unwrap().translation;
    assert!(mid_walk.x > cell_centre(at(1, 1)).x);
    assert!(mid_walk.x < cell_centre(at(2, 1)).x);
    let animation_root = named_descendant(&mut app, marker, "Facing").unwrap();
    let player = app.world().get::<AnimationPlayer>(animation_root).unwrap();
    let (_, gait) = player
        .playing_animations()
        .find(|(_, clip)| clip.speed() == 0.)
        .expect("the walk clip is driven by distance travelled");
    let travelled = mid_walk.x - cell_centre(at(1, 1)).x;
    assert!((gait.seek_time() - travelled / 2.).abs() < 0.0001);
    let mut animated = false;
    for _ in 0..16 {
        app.update();
        animated |= thigh_rotation(&mut app, marker)
            .is_some_and(|rotation| rotation.angle_between(idle_rotation) > 0.05);
    }
    assert!(animated, "the rig bends its leg during the first step");

    // Let the rest of the route finish, including the slowdown at the destination.
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(
        app.world().get::<Transform>(marker).unwrap().translation,
        cell_centre(target)
    );
    assert!(
        thigh_rotation(&mut app, marker)
            .expect("the squad rig is present after the walk")
            .angle_between(idle_rotation)
            < 0.001
    );
}

#[test]
fn a_squad_turn_steps_one_boot_at_a_time_and_plants_both_at_the_new_heading() {
    for id in 1..=4 {
        check_turn(UnitId(id));
    }
}

fn check_turn(id: UnitId) {
    let mut app = app_with_models(state(vec![
        Unit::with_facing(id, Side::Squad, at(1, 1), 10, 9, Facing::East),
        Unit::new(UnitId(5), Side::Enemy, at(5, 5), 10, 1),
    ]));
    app.update();
    let agent = marker(&mut app, id);
    let feet = ["foot_L", "foot_R"].map(|n| wait_for_descendant(&mut app, agent, n));
    let position = |app: &App, part| {
        app.world()
            .get::<GlobalTransform>(part)
            .unwrap()
            .translation()
    };
    for _ in 0..60 {
        app.update();
    }
    let mut prior = None;
    for key in [KeyCode::KeyQ, KeyCode::KeyE] {
        let start = feet.map(|foot| position(&app, foot));
        press(&mut app, key);
        for _ in 0..3 {
            app.update();
        }
        let lift = |app: &App, i: usize| position(app, feet[i]).y - start[i].y;
        let first = usize::from(lift(&app, 1) > lift(&app, 0));
        assert_ne!(prior, Some(first), "reversing the turn switches lead feet");
        prior = Some(first);
        assert!(lift(&app, first) > 0.012);
        assert!(position(&app, feet[1 - first]).distance(start[1 - first]) < 0.001);
        for _ in 0..7 {
            app.update();
        }
        assert!(lift(&app, 1 - first) > 0.012);
        assert!(lift(&app, first).abs() < 0.001);
        for _ in 0..36 {
            app.update();
        }
        for i in 0..2 {
            assert!(lift(&app, i).abs() < 0.001);
            assert!(position(&app, feet[i]).distance(start[i]) > 0.03);
        }
        assert_eq!(position(&app, agent), cell_centre(at(1, 1)));
    }
}

#[test]
fn the_same_patient_rises_onto_the_shoulder_and_returns_to_the_floor() {
    check_shoulder(at(2, 3), UnitId(1));
    check_shoulder(at(3, 3), UnitId(5));
}

fn check_shoulder(to: GridPos, unit: UnitId) {
    let (target, other) = (UnitId(2), UnitId(11));
    let mut start = state(vec![
        Unit::new(unit, Side::Squad, at(2, 2), 10, 20),
        Unit::new(target, Side::Squad, to, 1, 10),
        Unit::new(other, Side::Enemy, at(to.x - 1, 3), 10, 30),
    ])
    .with_extraction(None);
    for order in [
        Command::Attack {
            unit: other,
            target,
        },
        Command::EndTurn,
    ] {
        sim::replay::apply(&mut start, &sim::replay::Command::Battle(order)).unwrap();
    }
    let mut app = app_with_models(start);
    app.update();
    let patient = marker(&mut app, target);
    let medic = marker(&mut app, unit);
    wait_for_descendant(&mut app, patient, "service_number");
    wait_for_descendant(&mut app, medic, "forearm_L");
    let position = |app: &App, e| app.world().get::<Transform>(e).unwrap().translation;
    let play = |app: &mut App, order, grip: Option<&RescueGrip>| {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(order);
        assert_eq!(sim.refusal(), None);
        for _ in 0..50 {
            app.update();
            if let Some(grip) = grip {
                grip.check(app);
            }
        }
        assert_eq!(marker(app, target), patient);
    };
    play(&mut app, Command::Stabilise { unit, target }, None);
    let grip = RescueGrip::bind(&mut app, medic, patient);
    let ground = position(&app, patient);
    play(&mut app, Command::CarryAgent { unit, target }, Some(&grip));
    let held = position(&app, patient);
    assert!(held.y > ground.y + 0.4);
    assert_on_shoulder(&mut app, medic, patient);
    play(&mut app, Command::SetDownAgent { unit, to }, Some(&grip));
    let back = position(&app, patient);
    assert!((back.y - ground.y).abs() < 0.05 && back.xz().distance(ground.xz()) < 0.1);
}

// Use the actual glove and leg transforms after animation and propagation.
struct RescueGrip {
    palms: [Entity; 2],
    legs: [Entity; 4],
    patient: Entity,
    resting_y: f32,
}

impl RescueGrip {
    fn bind(app: &mut App, medic: Entity, patient: Entity) -> Self {
        Self {
            palms: ["left_palm", "right_palm"].map(|name| wait_for_descendant(app, medic, name)),
            legs: ["thigh_L", "thigh_R", "shin_L", "shin_R"]
                .map(|name| wait_for_descendant(app, patient, name)),
            patient,
            resting_y: app
                .world()
                .get::<GlobalTransform>(patient)
                .unwrap()
                .translation()
                .y,
        }
    }

    fn check(&self, app: &App) {
        let pose = |e| app.world().get::<GlobalTransform>(e).unwrap();
        let height = pose(self.patient).translation().y - self.resting_y;
        // Ignore the approach and departure while the casualty is resting.
        if height < 0.0001 {
            return;
        }
        // Mesh centres in squad.glb. Test the rendered gloves, independent
        // of the hand solver's bind rotations or target coordinates.
        let left = pose(self.palms[0]).transform_point(Vec3::new(-0.1495, -0.072, 0.036));
        let right = pose(self.palms[1]).transform_point(Vec3::new(0.1495, -0.072, 0.036));
        let [a, b, c, d] = self.legs.map(|e| pose(e).translation());
        let hip = a.midpoint(b);
        let knees = c.midpoint(d);
        let line = knees - hip;
        let along = ((left - hip).dot(line) / line.length_squared()).clamp(0., 1.);
        let thigh = hip.lerp(knees, along);
        assert!(
            left.distance(thigh) < 0.055,
            "lost the legs at {height}: {left:?} vs {thigh:?}"
        );
        if height < 0.14 {
            assert!(
                right.distance(hip) < 0.10,
                "lost the waist near the floor at {height}"
            );
        }
        if height > 0.50 {
            assert!(
                along > 0.55 && left.y < thigh.y,
                "lost the shoulder grip at {height}"
            );
        }
    }
}

// Check the rendered skeleton in the carrier's local axes, including
// after a turn. A rigid figure balanced horizontally would fail this.
fn assert_on_shoulder(app: &mut App, medic: Entity, patient: Entity) {
    let [hip, foot, head] =
        ["thigh_L", "foot_L", "head"].map(|name| wait_for_descendant(app, patient, name));
    let local = |e| {
        app.world()
            .get::<GlobalTransform>(e)
            .unwrap()
            .reparented_to(app.world().get::<GlobalTransform>(medic).unwrap())
            .translation
    };
    let (hip, foot, head) = (local(hip), local(foot), local(head));
    assert!(hip.x < -0.09 && hip.y > 0.23, "hip {hip:?}");
    assert!(
        foot.y < hip.y - 0.18 && foot.z > hip.z,
        "foot {foot:?}, hip {hip:?}"
    );
    assert!(head.y < hip.y && head.z < 0., "head {head:?}, hip {hip:?}");
}

#[test]
fn civilian_stays_on_the_shoulder_through_a_turn_and_a_step() {
    let id = CivilianId(1);
    let origin = at(2, 3);
    for person in [
        Civilian::new(id, origin, Affiliation::Public),
        Civilian::new(id, origin, Affiliation::Faction(sim::sites::CAISSON)),
        Civilian::press(id, origin),
    ] {
        check_civilian_rescue(person);
    }
}

fn check_civilian_rescue(person: Civilian) {
    use sim::equipment::{Loadout, Secondary};
    let (unit, civilian) = (UnitId(1), person.id());
    let mut start = SimState::mission(
        arena(),
        1,
        Battle::with_civilians(
            vec![
                Unit::new(unit, Side::Squad, at(2, 2), 10, 20),
                Unit::new(UnitId(2), Side::Squad, at(1, 3), 10, 30).with_loadout(Loadout {
                    secondary: Secondary::Baton,
                    ..default()
                }),
                Unit::new(UnitId(11), Side::Enemy, at(5, 5), 10, 1),
            ],
            vec![person],
        ),
        0,
    );
    let setup = Command::SubdueCivilian {
        unit: UnitId(2),
        civilian,
    };
    sim::replay::apply_with_roll(&mut start, &sim::replay::Command::Battle(setup), Some(true))
        .unwrap();
    sim::replay::apply(&mut start, &sim::replay::Command::Battle(Command::EndTurn)).unwrap();
    let mut app = app_with_models(start);
    app.update();
    let medic = marker(&mut app, unit);
    let patient = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<CivilianMarker>>()
            .single(world)
            .unwrap()
    };
    wait_for_descendant(&mut app, patient, "foot_L");
    for _ in 0..30 {
        app.update();
    }
    let send = |app: &mut App, command| {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(command);
        assert_eq!(sim.refusal(), None);
    };
    assert_curled_on_floor(&mut app, patient);
    let grip = RescueGrip::bind(&mut app, medic, patient);
    send(&mut app, Command::CarryCivilian { unit, civilian });
    for _ in 0..50 {
        app.update();
        grip.check(&app);
    }
    assert_on_shoulder(&mut app, medic, patient);
    send(&mut app, Command::Move { unit, to: at(3, 2) });
    for _ in 0..25 {
        app.update();
        grip.check(&app);
        assert_on_shoulder(&mut app, medic, patient);
    }
    let to = at(3, 3);
    send(&mut app, Command::SetDownCivilian { unit, to });
    for _ in 0..50 {
        app.update();
        grip.check(&app);
    }
    assert_curled_on_floor(&mut app, patient);
    let body = app.world().get::<Transform>(patient).unwrap();
    assert!(body.translation.xz().distance(cell_centre(to).xz()) < 0.15);
    assert!(body.translation.y < cell_centre(to).y);
}

// Tipping a standing figure onto its side also lowers the root. Check
// the rendered joints, including after the shoulder pose has blended out.
fn assert_curled_on_floor(app: &mut App, patient: Entity) {
    let joints = [
        "thigh_L",
        "shin_L",
        "foot_L",
        "thigh_R",
        "shin_R",
        "foot_R",
        "pelvis",
        "chest",
        "head",
        "forearm_L",
        "forearm_R",
    ]
    .map(|name| wait_for_descendant(app, patient, name));
    let [lh, lk, lf, rh, rk, rf, hip, chest, head, left, right] =
        joints.map(|e| app.world().get::<GlobalTransform>(e).unwrap().translation());
    let lower = (lk - lh).angle_between(lf - lk);
    let upper = (rk - rh).angle_between(rf - rk);
    assert!(
        lower > 0.5 && upper > lower + 0.25,
        "knee flexion {lower}, {upper}"
    );
    assert!(lf.distance(rf) > 0.18, "shoes overlap");
    assert!(left.distance(right) > 0.13, "elbows tucked together");
    assert!(
        head.y < hip.y && left.y < chest.y,
        "head and lower arm should settle"
    );
}

#[test]
fn standard_issue_and_individual_movement_survive_turns_and_restarts() {
    let mut app = app_with_models(state(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 1), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(1, 2), 10, 8),
        Unit::new(UnitId(3), Side::Squad, at(1, 3), 10, 7),
        Unit::new(UnitId(4), Side::Squad, at(1, 4), 10, 6),
        Unit::new(UnitId(5), Side::Enemy, at(5, 5), 10, 1),
    ]));
    app.update();
    let first = marker(&mut app, UnitId(1));
    let second = marker(&mut app, UnitId(2));
    let third = marker(&mut app, UnitId(3));
    let fourth = marker(&mut app, UnitId(4));
    let agents = [first, second, third, fourth];
    let sockets = agents.map(|agent| {
        let socket = wait_for_descendant(&mut app, agent, "helmet_socket");
        wait_for_descendant(&mut app, socket, "stripe");
        socket
    });
    let [first_socket, second_socket, ..] = sockets;
    let attachments = agents.map(|agent| {
        let backpack = wait_for_descendant(&mut app, agent, "backpack");
        let pack = wait_for_descendant(&mut app, backpack, "patrol_spine");
        let vest = wait_for_descendant(&mut app, agent, "vest");
        let number = wait_for_descendant(&mut app, vest, "service_number");
        assert_accent(&mut app, agent, "uniform", Color::srgb(0.21, 0.27, 0.34));
        assert_accent(&mut app, agent, "trousers", Color::srgb(0.19, 0.25, 0.31));
        assert_accent(
            &mut app,
            agent,
            "patrol stripe",
            Color::srgb(0.25, 0.37, 0.46),
        );
        (pack, number)
    });
    let tempos = agents.map(|agent| {
        let player = named_descendant(&mut app, agent, "Facing").unwrap();
        app.world()
            .get::<AnimationPlayer>(player)
            .unwrap()
            .playing_animations()
            .find(|(_, clip)| clip.speed() > 0.)
            .unwrap()
            .1
            .speed()
    });
    assert_eq!(tempos, [1., 1.14, 0.82, 0.93]);
    let global = |app: &App, entity| *app.world().get::<GlobalTransform>(entity).unwrap();
    let first_player = named_descendant(&mut app, first, "Facing").unwrap();
    assert_accent(
        &mut app,
        first,
        "armor enamel",
        Color::srgb(0.98, 0.78, 0.28),
    );
    assert_accent(
        &mut app,
        second,
        "armor enamel",
        Color::srgb(0.29, 0.57, 0.72),
    );
    // The four-second idle glances around and returns to the exact bind
    // frame. The helmet must move with the head while both boots stay put.
    let feet = ["foot_L", "foot_R"].map(|name| wait_for_descendant(&mut app, first, name));
    // The marker itself eases toward the camera as the scene loads.
    let relative = |app: &App, part| global(app, part).reparented_to(&global(app, first));
    let planted = feet.map(|foot| relative(&app, foot).translation);
    let mut returned = false;
    let mut glanced = false;
    for _ in 0..200 {
        app.update();
        let socket = relative(&app, first_socket);
        returned |= [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .all(|point| socket.transform_point(point).distance(point) < 0.001);
        glanced |= socket.rotation.angle_between(Quat::IDENTITY) > 0.2;
        for (foot, anchor) in feet.into_iter().zip(planted) {
            assert!(relative(&app, foot).translation.distance(anchor) < 0.001);
        }
    }
    assert!(returned && glanced);
    let body_at_rest = global(&app, first);
    let socket_at_rest = global(&app, first_socket);
    click_cell(&mut app.world_mut().resource_mut::<BattleSim>(), at(3, 1));
    app.update();
    app.update();
    let walking_position = app.world().get::<Transform>(first).unwrap().translation;
    assert!(walking_position.x > body_at_rest.translation().x);
    assert!(walking_position.x < cell_centre(at(2, 1)).x);
    assert!(
        global(&app, first_socket)
            .translation()
            .distance(socket_at_rest.translation())
            > 0.01
    );
    press(&mut app, KeyCode::Space);
    assert_eq!(battle(&app).active(), Some(UnitId(2)));
    assert_eq!(
        named_descendant(&mut app, first, "helmet_socket"),
        Some(first_socket)
    );
    assert_eq!(
        named_descendant(&mut app, second, "helmet_socket"),
        Some(second_socket)
    );
    assert_eq!(
        named_descendant(&mut app, first, "Facing"),
        Some(first_player)
    );
    assert_accent(
        &mut app,
        first,
        "armor enamel",
        Color::srgb(0.29, 0.57, 0.72),
    );
    assert_accent(
        &mut app,
        second,
        "armor enamel",
        Color::srgb(0.98, 0.78, 0.28),
    );
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Ignite { unit: UnitId(2) });
    app.update();
    assert_accent(
        &mut app,
        second,
        "armor enamel",
        Color::srgb(0.95, 0.33, 0.16),
    );
    for socket in sockets {
        let head = app.world().get::<ChildOf>(socket).unwrap().parent();
        assert_eq!(app.world().get::<Name>(head).unwrap().as_str(), "head");
    }

    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::KeyR);
    press(&mut app, KeyCode::Enter);
    for ((agent, (pack, number)), socket) in agents.into_iter().zip(attachments).zip(sockets) {
        assert_eq!(
            named_descendant(&mut app, agent, "helmet_socket"),
            Some(socket)
        );
        assert_eq!(
            named_descendant(&mut app, agent, "patrol_spine"),
            Some(pack)
        );
        assert_eq!(
            named_descendant(&mut app, agent, "service_number"),
            Some(number)
        );
        assert_accent(&mut app, agent, "uniform", Color::srgb(0.21, 0.27, 0.34));
    }
}

#[test]
fn agents_wear_the_helmet_they_carry_and_change_it_in_the_field() {
    use sim::equipment::{Armour, Helmet, Item, Loadout};
    let agent = |id: u16, helmet| {
        let kit = Loadout {
            helmet,
            ..Loadout::default()
        };
        Unit::new(UnitId(id), Side::Squad, at(1, id), 10, 10 - id as u8).with_loadout(kit)
    };
    let striker = Unit::new(UnitId(6), Side::Enemy, at(3, 1), 10, 30);
    let victim = Unit::new(UnitId(7), Side::Squad, at(2, 1), 1, 1).with_loadout(Loadout {
        helmet: Helmet::RangeVisor,
        armour: Armour::None,
        ..Loadout::default()
    });
    let units = vec![
        agent(1, Helmet::TunnelHelmet),
        agent(2, Helmet::RangeVisor),
        agent(3, Helmet::ListeningHeadset),
        agent(4, Helmet::FlashVisor),
        agent(5, Helmet::ThermalVisor),
        striker,
        victim,
    ];
    let mut start = SimState::mission(arena(), 1, Battle::new(units).with_salvage(), 0);
    for command in [
        Command::Attack {
            unit: UnitId(6),
            target: UnitId(7),
        },
        Command::EndTurn,
    ] {
        sim::replay::apply(&mut start, &sim::replay::Command::Battle(command)).unwrap();
    }
    assert_eq!(start.battle().unwrap().active(), Some(UnitId(1)));
    let mut app = app_with_models(start);
    app.update();
    for (id, part) in [
        (1, "mirror_left"),
        (1, "ember_brim"),
        (2, "chin_panel"),
        (3, "iris_crest"),
        (4, "mirrored_visor"),
        (5, "lens"),
        (5, "stripe"),
    ] {
        let figure = marker(&mut app, UnitId(id));
        let head = wait_for_descendant(&mut app, figure, "helmet_socket");
        wait_for_descendant(&mut app, head, part);
    }
    // Somebody else's helmet, put down beside the first agent.
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Take {
            unit: UnitId(1),
            at: at(2, 1),
            item: Item::Helmet(Helmet::RangeVisor),
        });
    app.update();
    let figure = marker(&mut app, UnitId(1));
    let head = wait_for_descendant(&mut app, figure, "helmet_socket");
    wait_for_descendant(&mut app, head, "chin_panel");
    assert!(named_descendant(&mut app, head, "ember_brim").is_none());
}

#[test]
fn an_evacuating_civilian_recolors_its_existing_figure() {
    let mut grid = TileGridBuilder::new(14, 1, 1);
    for x in 0..14 {
        grid.place(at(x, 0), floor());
    }
    let mission = SimState::mission(
        grid.build(),
        1,
        Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, at(1, 0), 10, 9),
                Unit::new(UnitId(2), Side::Enemy, at(13, 0), 10, 1),
            ],
            vec![Civilian::new(CivilianId(1), at(2, 0), Affiliation::Public)],
        ),
        0,
    );
    let mut app = app_with_models(mission);
    app.update();
    let world = app.world_mut();
    let marker = world
        .query_filtered::<Entity, With<CivilianMarker>>()
        .single(world)
        .unwrap();
    let head = wait_for_descendant(&mut app, marker, "head");
    assert_accent(
        &mut app,
        marker,
        "role and status",
        Color::srgb(0.92, 0.87, 0.74),
    );
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(1),
        });
    assert!(app.world().resource::<BattleSim>().refusal().is_none());
    app.update();
    assert_eq!(named_descendant(&mut app, marker, "head"), Some(head));
    assert_accent(
        &mut app,
        marker,
        "role and status",
        Color::srgb(0.47, 0.90, 0.45),
    );
}

#[test]
fn a_walk_does_not_reveal_an_enemy_in_a_hidden_cell() {
    let enemy = UnitId(2);
    let target = at(2, 2);
    let mut app = app_with_models(state(vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(2, 1), 10, 9, Facing::East),
        Unit::new(enemy, Side::Enemy, at(1, 2), 10, 1),
    ]));
    app.update();
    let marker = marker(&mut app, enemy);
    let visibility = |app: &App| *app.world().get::<Visibility>(marker).unwrap();
    assert_eq!(visibility(&app), Visibility::Hidden);

    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    sim.send(Command::EndTurn);
    sim.send(Command::Move {
        unit: enemy,
        to: target,
    });
    assert!(sim.refusal().is_none());
    app.update();
    assert_eq!(app.world().get::<UnitMarker>(marker).unwrap().1, target);
    assert_eq!(visibility(&app), Visibility::Hidden);

    // The visible destination is shown when the figure reaches it.
    for _ in 0..24 {
        app.update();
    }
    assert_eq!(visibility(&app), Visibility::Inherited);
}

#[test]
fn space_ends_the_squad_units_turn() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 7),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    assert_eq!(battle(&app).active(), Some(UnitId(1)));
    press(&mut app, KeyCode::Space);
    assert_eq!(battle(&app).active(), Some(UnitId(2)));
}

#[test]
fn t_delays_the_squad_units_turn() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 7),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    press(&mut app, KeyCode::KeyT);
    assert_eq!(battle(&app).active(), Some(UnitId(2)));
    assert_eq!(battle(&app).queue_ids().last(), Some(UnitId(1)));
}

#[test]
fn enemy_turns_play_themselves_until_a_squad_unit_is_up() {
    // Squad unit ends its turn; the enemy acts through the AI with no input, and the
    // turn comes back to the squad.
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 0), 10, 5),
    ]);
    app.update();
    press(&mut app, KeyCode::Space);
    app.update();
    assert_eq!(battle(&app).active(), Some(UnitId(1)), "back to the squad");
    assert_eq!(battle(&app).round_number(), 2);
    let enemy = battle(&app).unit(UnitId(2)).unwrap();
    assert_ne!(enemy.pos(), at(5, 0), "the enemy moved on its own");
}

#[test]
fn every_unit_has_a_marker_and_dead_units_lose_theirs() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(
            UnitId(2),
            Side::Enemy,
            at(1, 0),
            sim::battle::ATTACK_DAMAGE,
            5,
        ),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    let count = |app: &mut App| {
        app.world_mut()
            .query::<&UnitMarker>()
            .iter(app.world())
            .count()
    };
    assert_eq!(count(&mut app), 3);
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(sim::battle::Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        });
    app.update();
    let gone = app.world().resource::<BattleSim>().battle().unwrap();
    assert!(gone.unit(UnitId(2)).is_none());
    for _ in 0..3 {
        app.update();
        assert_eq!(count(&mut app), 3, "the body stays where it fell");
    }
    let mut markers = app.world_mut().query::<&UnitMarker>();
    let body = markers.iter(app.world()).find(|m| m.0 == UnitId(2));
    assert_eq!(body.unwrap().1, at(1, 0));
}

#[test]
fn markers_follow_their_units() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 5),
    ]);
    app.update();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(sim::battle::Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        });
    app.update();
    let mut q = app.world_mut().query::<&UnitMarker>();
    let marker = q.iter(app.world()).find(|m| m.0 == UnitId(1)).unwrap();
    assert_eq!(marker.1, at(1, 0));
}

#[test]
fn the_hud_shows_round_active_unit_and_ap() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 5),
    ]);
    app.update();
    let text = app
        .world_mut()
        .query::<(&Text, &Hud)>()
        .iter(app.world())
        .next()
        .unwrap()
        .0
        .0
        .clone();
    assert!(text.contains("Round 1"), "{text}");
    assert!(text.contains("Unit 1"), "{text}");
    assert!(text.contains("AP 4"), "{text}");
}

#[test]
fn the_hud_announces_the_outcome() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(
            UnitId(2),
            Side::Enemy,
            at(1, 0),
            sim::battle::ATTACK_DAMAGE,
            5,
        ),
    ]);
    app.update();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(sim::battle::Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        });
    app.update();
    let text = app
        .world_mut()
        .query::<(&Text, &Hud)>()
        .iter(app.world())
        .next()
        .unwrap()
        .0
        .0
        .clone();
    assert!(text.contains("Squad wins"), "{text}");
}

#[test]
fn every_change_goes_through_replay_and_advances_the_tick() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 7),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    let before = app.world().resource::<BattleSim>().state().tick();
    press(&mut app, KeyCode::Space);
    let after = app.world().resource::<BattleSim>().state().tick();
    assert_eq!(after, before + 1, "one key, one command, one tick");
}

#[test]
fn the_session_log_replays_to_the_same_state() {
    // Every command the game sends is recorded, so replaying the log from the starting
    // state reproduces the final state exactly (AGENTS.md: record every playtest session).
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 0), 10, 5),
    ];
    let mut app = app(units.clone());
    app.update();
    press(&mut app, KeyCode::Space); // squad ends turn; enemy AI plays its turn
    app.update();
    let sim = app.world().resource::<BattleSim>();
    assert!(!sim.log().is_empty(), "commands were recorded");
    let replayed = sim::replay::replay(state(units), sim.log());
    assert_eq!(
        sim::replay::state_hash(&replayed),
        sim::replay::state_hash(sim.state()),
        "the recorded log reproduces the session"
    );
}

#[test]
fn a_full_squad_round_brings_the_enemies_closer_to_the_squad() {
    // The screenshot script plays a round; this checks the outcome from state, which is
    // what the picture can't show reliably: after one squad round, each enemy has moved
    // nearer to its nearest squad unit than it started.
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 8),
        Unit::new(UnitId(10), Side::Enemy, at(5, 5), 10, 5),
    ];
    let mut app = app(units);
    app.update();
    let dist = |app: &App| {
        let b = battle(app);
        let e = b.unit(UnitId(10)).unwrap().pos();
        [UnitId(1), UnitId(2)]
            .into_iter()
            .map(|id| {
                let p = b.unit(id).unwrap().pos();
                p.x.abs_diff(e.x) + p.y.abs_diff(e.y)
            })
            .min()
            .unwrap()
    };
    let before = dist(&app);
    press(&mut app, KeyCode::Space);
    app.update();
    press(&mut app, KeyCode::Space);
    app.update();
    assert!(
        dist(&app) < before,
        "enemy should close the gap: {} -> {}",
        before,
        dist(&app)
    );
}

#[test]
fn pump_street_motion_follows_authored_parts_visibility_and_removal() {
    use megacity_tactics::{CellPos, View};
    use sim::prototype_map::prototype_map;
    let deck = GridPos { x: 18, y: 2, z: 1 };
    let units = vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(4, 16), 10, 9, Facing::West),
        Unit::new(UnitId(2), Side::Squad, at(19, 13), 10, 8),
        Unit::new(UnitId(3), Side::Squad, GridPos { y: 3, ..deck }, 10, 7),
        Unit::new(UnitId(4), Side::Enemy, at(13, 8), 10, 1),
    ];
    let mut app = model_app(
        SimState::mission(prototype_map(), 1, Battle::new(units), 0),
        true,
    );
    app.update();
    let cell = |app: &mut App, pos| {
        let world = app.world_mut();
        world
            .query::<(Entity, &CellPos)>()
            .iter(world)
            .find(|(_, p)| p.0 == pos)
            .unwrap()
            .0
    };
    let market = at(2, 16);
    let stall = cell(&mut app, market);
    let tree = cell(&mut app, at(0, 19));
    let sign = cell(&mut app, at(19, 16));
    let trough = cell(&mut app, at(17, 16));
    let planter = cell(&mut app, deck);
    let [hem, roof, dust, crown, leaf, pollen, lamp, bloom, vine] = [
        (stall, "skirt_c"),
        (stall, "cover_a"),
        (stall, "sunlit dust"),
        (tree, "high"),
        (tree, "falling leaf"),
        (tree, "pollen"),
        (sign, "platform light"),
        (trough, "poppy"),
        (planter, "vine"),
    ]
    .map(|(root, name)| wait_for_descendant(&mut app, root, name));
    let fixed = wait_for_descendant(&mut app, stall, "post_a");
    let pose = |app: &App, e| *app.world().get::<Transform>(e).unwrap();
    let visible = |app: &App, e| *app.world().get::<Visibility>(e).unwrap();
    app.update();
    let parts = [hem, roof, dust, crown, leaf, pollen, lamp, bloom, vine];
    let before = parts.map(|e| pose(&app, e));
    let post = pose(&app, fixed);
    for _ in 0..8 {
        app.update();
    }
    for (e, old) in parts.into_iter().zip(before) {
        assert_ne!(
            pose(&app, e),
            old,
            "stationary {}",
            app.world().get::<Name>(e).unwrap()
        );
    }
    assert_eq!(pose(&app, fixed), post);
    assert!((pose(&app, hem).translation.x - 0.372).abs() < 0.001);
    assert_eq!(visible(&app, dust), Visibility::Inherited);
    let remembered = pose(&app, hem);
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Turn {
            unit: UnitId(1),
            facing: Facing::East,
        });
    let mut view = app.world_mut().resource_mut::<View>();
    view.0 = view.0.down();
    app.update();
    assert_eq!(visible(&app, planter), Visibility::Hidden);
    assert_eq!(visible(&app, stall), Visibility::Inherited);
    assert_eq!(visible(&app, dust), Visibility::Hidden);
    assert_eq!(pose(&app, hem), remembered);
    // Only a newly observed change should remove a remembered stall.
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    let unit = UnitId(1);
    sim.send(Command::Move {
        unit,
        to: at(3, 16),
    });
    sim.send(Command::AttackPart { unit, at: market });
    for _ in 0..4 {
        sim.send(Command::EndTurn);
    }
    sim.send(Command::AttackPart { unit, at: market });
    assert_eq!(sim.refusal(), None);
    assert_eq!(
        sim.state().grid().get(market).unwrap().kind,
        PartKind::Rubble
    );
    app.update();
    for e in [stall, hem, roof, dust] {
        assert!(app.world().get_entity(e).is_err());
    }
}

#[test]
fn a_damaged_stall_frightens_the_shopper_then_collapses_and_resets() {
    use sim::battle::ATTACK_DAMAGE;
    use sim::civilians::Movement;

    let stall = at(2, 2);
    let shopper = CivilianId(1);
    let unit = UnitId(1);
    let mut grid = TileGridBuilder::new(7, 7, 1);
    for x in 0..7 {
        for y in 0..7 {
            // Keep the enemy out of sight so the stall is the source of fear.
            let kind = if x == 5 {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            grid.place(at(x, y), MapPart { kind, ..floor() });
        }
    }
    grid.place(
        stall,
        MapPart {
            kind: PartKind::Prop,
            material: Material::Wood,
            hp: 2 * ATTACK_DAMAGE,
            ..floor()
        },
    );
    let scene = Battle::with_civilians(
        vec![
            Unit::with_facing(unit, Side::Squad, at(1, 2), 10, 9, Facing::East),
            Unit::new(UnitId(2), Side::Enemy, at(6, 6), 10, 1),
        ],
        vec![Civilian::new(shopper, at(2, 1), Affiliation::Public)],
    );
    let mut app = model_app(SimState::mission(grid.build(), 1, scene, 0), true);
    app.update();
    let stall_root = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<(Entity, &megacity_tactics::CellPos)>()
            .iter(world)
            .find(|(_, p)| p.0 == stall)
            .unwrap()
            .0
    };
    let root = stall_root(&mut app);
    let canopy = wait_for_descendant(&mut app, root, "cover_c");
    let shopper_model = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<CivilianMarker>>()
            .single(world)
            .unwrap()
    };
    wait_for_descendant(&mut app, shopper_model, "civilian lean");
    let parts = |app: &mut App, label: &str| {
        let world = app.world_mut();
        world
            .query::<(Entity, &Name)>()
            .iter(world)
            .filter_map(|(e, name)| (name.as_str() == label).then_some(e))
            .collect::<Vec<_>>()
    };
    let hit = Command::AttackPart { unit, at: stall };
    send_accepted(&mut app, hit);
    let civilian = battle(&app).crowd().get(shopper).unwrap();
    assert_eq!(civilian.movement(), Movement::Fleeing);
    assert_eq!(civilian.fear(), Some(stall));
    // The shopper ducks at the impact, then straightens up while waiting to run.
    let lean = |app: &mut App| {
        let body = parts(app, "civilian lean")[0];
        let rotation = app.world().get::<Transform>(body).unwrap().rotation;
        rotation.angle_between(Quat::IDENTITY)
    };
    let mut deepest = 0_f32;
    for _ in 0..30 {
        app.update();
        deepest = deepest.max(lean(&mut app));
    }
    assert!(deepest > 0.2, "the shopper leaned {deepest}");
    // Once the first impact fades, the original canopy and its wear remain.
    advance_frames(&mut app, 45);
    assert!(lean(&mut app) < 0.001);
    assert_eq!(named_descendant(&mut app, root, "cover_c"), Some(canopy));
    assert!(named_descendant(&mut app, root, "Surface wear").is_some());
    assert!(parts(&mut app, "Settling dust").is_empty());

    send_accepted(&mut app, hit);
    advance_frames(&mut app, 12);
    assert!(app.world().get_entity(root).is_err());
    assert!(parts(&mut app, "Surface wear").is_empty());
    let canvas = parts(&mut app, "Folding canvas");
    assert_eq!(canvas.len(), 10);
    let pose = |app: &App| *app.world().get::<Transform>(canvas[0]).unwrap();
    let falling = pose(&app);
    for label in ["Buckling frame", "Loose fruit", "Settling dust"] {
        assert!(!parts(&mut app, label).is_empty(), "{label}");
    }

    advance_frames(&mut app, 70);
    let settled = pose(&app);
    assert_ne!(falling, settled);
    assert!(parts(&mut app, "Buckling frame").is_empty());
    assert!(parts(&mut app, "Settling dust").is_empty());
    advance_frames(&mut app, 10);
    assert_eq!(pose(&app), settled);

    app.world_mut().resource_mut::<BattleSim>().restart();
    app.update();
    let restored = stall_root(&mut app);
    wait_for_descendant(&mut app, restored, "cover_c");
    assert_eq!(battle(&app).crowd().get(shopper).unwrap().fear(), None);
    for label in [
        "Scenery impact",
        "Folding canvas",
        "Loose fruit",
        "Surface wear",
    ] {
        assert!(parts(&mut app, label).is_empty(), "{label}");
    }
}

#[test]
fn shoppers_inspect_the_counter_and_release_the_pose_on_evacuation() {
    let from = at(2, 2);
    let shopper = CivilianId(1);
    let mut grid = TileGridBuilder::new(6, 6, 1);
    for x in 0..6 {
        for y in 0..6 {
            grid.place(at(x, y), floor());
        }
    }
    grid.place(
        at(3, 2),
        MapPart {
            kind: PartKind::Prop,
            material: Material::Wood,
            ..floor()
        },
    );
    let mut app = app_with_models(SimState::mission(
        grid.build(),
        1,
        Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
                Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 1),
            ],
            vec![Civilian::with_home(
                shopper,
                from,
                Affiliation::Public,
                from,
            )],
        ),
        0,
    ));
    // Asset loading may take an arbitrary number of updates. Start the gesture clock
    // only after the joints have been bound.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    app.update();
    let world = app.world_mut();
    let marker = world
        .query_filtered::<Entity, With<CivilianMarker>>()
        .single(world)
        .unwrap();
    let pivots = [
        "civilian lean",
        "civilian gaze",
        "civilian gesture",
        "civilian elbow",
    ]
    .map(|name| wait_for_descendant(&mut app, marker, name));
    let pose = |app: &App, e| *app.world().get::<Transform>(e).unwrap();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        20,
    )));
    for _ in 0..15 {
        app.update();
    }
    assert_eq!(pose(&app, marker).translation, cell_centre(from));
    assert!((pose(&app, marker).rotation * Vec3::Z).dot(Vec3::X) > 0.99);
    for e in pivots {
        assert_ne!(pose(&app, e), Transform::IDENTITY);
    }
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Evacuate {
            unit: UnitId(1),
            civilian: shopper,
        });
    assert!(app.world().resource::<BattleSim>().refusal().is_none());
    app.update();
    for e in pivots {
        assert_eq!(pose(&app, e), Transform::IDENTITY);
    }
}

#[test]
fn a_lift_carries_its_passenger_only_during_vertical_travel() {
    let start = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "excavation")
        .unwrap()
        .1
        .start();
    let id = UnitId(1);
    let pad = at(13, 4);
    let from = sim::grid::neighbours_on_level(pad)
        .find(|p| sim::path::is_standable(start.grid(), *p))
        .unwrap();
    let actors = Battle::new(vec![
        Unit::new(id, Side::Squad, from, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(21, 15), 10, 1),
    ]);
    let mut app = model_app(SimState::mission(start.grid().clone(), 17, actors, 0), true);
    app.update();
    let rider = marker(&mut app, id);
    for level in [0, 1] {
        app.world_mut()
            .resource_mut::<BattleSim>()
            .send(Command::Interact {
                unit: id,
                at: GridPos { z: level, ..pad },
            });
        assert_eq!(app.world().resource::<BattleSim>().refusal(), None);
        let mut in_transit = false;
        for _ in 0..100 {
            app.update();
            if let Some(deck) = named_descendant(&mut app, rider, "Lift carriage") {
                let centre = app
                    .world()
                    .get::<GlobalTransform>(deck)
                    .unwrap()
                    .translation();
                assert!((centre.x - 13.5).abs() < 0.001 && (centre.z - 4.5).abs() < 0.001);
                in_transit = true;
            } else if in_transit {
                break;
            }
        }
        assert!(in_transit);
        assert!(named_descendant(&mut app, rider, "Lift carriage").is_none());
    }
}

#[test]
fn creature_scenes_have_four_limbs_and_the_stoker_organ_tracks_discovery_and_shutdown() {
    use sim::battle::{bulwark_study, large_stoker_study, stoker_study};
    let id = UnitId(10);
    for study in [bulwark_study(), large_stoker_study(), stoker_study()] {
        let unit = study.battle().unwrap().unit(id).unwrap();
        let bulwark = unit.kind() == UnitKind::Bulwark;
        let mut app = app_with_models(study);
        app.update();
        let root = marker(&mut app, id);
        for joint in ["front_l", "front_r", "back_l", "back_r"] {
            wait_for_descendant(&mut app, root, joint);
        }
        if bulwark {
            wait_for_descendant(&mut app, root, "keystone");
            continue;
        }
        let bellows = wait_for_descendant(&mut app, root, "bellows");
        let glow = |app: &mut App| {
            let world = app.world_mut();
            let material = world
                .query::<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>()
                .iter(world)
                .find(|(name, _)| name.0 == "heat organ")
                .unwrap()
                .1;
            let finish = world
                .resource::<Assets<StandardMaterial>>()
                .get(&material.0)
                .unwrap();
            assert!(finish.base_color_texture.is_some());
            assert!(finish.metallic_roughness_texture.is_some());
            assert_eq!(finish.emissive_texture, finish.base_color_texture);
            finish.emissive
        };
        app.update();
        let hot = glow(&mut app);
        assert!(hot.red > hot.green && hot.green > 0.);
        press(&mut app, KeyCode::Space);
        press(&mut app, KeyCode::KeyQ);
        let exposed = glow(&mut app);
        assert!(exposed.green > hot.green && exposed.red > hot.red);
        app.world_mut()
            .resource_mut::<BattleSim>()
            .send(Command::AimedShot {
                unit: UnitId(2),
                target: id,
            });
        advance_frames(&mut app, 21);
        assert_eq!(glow(&mut app), exposed);
        advance_frames(&mut app, 2);
        assert_eq!(glow(&mut app), LinearRgba::BLACK);
        let contracting = app.world().get::<Transform>(bellows).unwrap().scale;
        advance_frames(&mut app, 32);
        let cold = app.world().get::<Transform>(bellows).unwrap().scale;
        app.update();
        assert!(cold.x < contracting.x && cold.x == 0.76);
        assert_eq!(app.world().get::<Transform>(bellows).unwrap().scale, cold);
    }
}

#[test]
fn creature_feet_alternate_support_and_settle_after_an_accepted_move() {
    use sim::battle::{bulwark_study, large_stoker_study, stoker_study};
    let id = UnitId(10);
    for study in [bulwark_study(), large_stoker_study(), stoker_study()] {
        let mut app = app_with_models(study);
        app.update();
        let root = marker(&mut app, id);
        let feet = ["front_l_foot", "front_r_foot", "back_l_foot", "back_r_foot"]
            .map(|name| wait_for_descendant(&mut app, root, name));
        let upper = wait_for_descendant(&mut app, root, "front_l");
        let lower = wait_for_descendant(&mut app, root, "front_l_lower");
        let torso = wait_for_descendant(&mut app, root, "torso");
        let pose = |app: &App, joint| *app.world().get::<Transform>(joint).unwrap();
        let rest = pose(&app, torso);
        for _ in 0..8 {
            app.update();
        }
        assert_ne!(pose(&app, torso), rest);
        assert!(
            feet.iter()
                .all(|&foot| pose(&app, foot).translation == Vec3::ZERO)
        );

        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(Command::EndTurn);
        sim.send(Command::EndTurn);
        let mut moved = false;
        for command in sim::enemy_ai::plan_turn(sim.state().grid(), sim.battle().unwrap()) {
            send_accepted(&mut app, command);
            if matches!(command, Command::AttackPart { .. }) {
                advance_frames(&mut app, 23);
            }
            if matches!(command, Command::Move { .. }) {
                moved = true;
                break;
            }
        }
        assert!(moved);
        let mut lifted = [false; 4];
        let mut bent = false;
        for _ in 0..60 {
            app.update();
            let heights = feet.map(|foot| pose(&app, foot).translation.y);
            assert!(heights.iter().all(|&h| h >= 0.));
            assert_eq!(heights[0], heights[3]);
            assert_eq!(heights[1], heights[2]);
            assert!(heights[0] == 0. || heights[1] == 0.);
            for (seen, h) in lifted.iter_mut().zip(heights) {
                *seen |= h > 0.025;
            }
            bent |= pose(&app, upper)
                .rotation
                .angle_between(pose(&app, lower).rotation)
                > 0.15;
        }
        assert!(lifted.into_iter().all(|seen| seen) && bent);
        assert!(
            feet.iter()
                .all(|&foot| pose(&app, foot) == Transform::IDENTITY)
        );
    }
}

fn advance_frames(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

fn send_accepted(app: &mut App, command: Command) {
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    sim.send(command);
    assert_eq!(sim.refusal(), None, "{command:?}");
}

#[test]
fn creature_plates_flash_only_on_a_block_and_only_at_contact() {
    let id = UnitId(10);
    for blocked in [true, false] {
        let mut app = app_with_models(sim::battle::bulwark_study());
        app.update();
        let root = marker(&mut app, id);
        wait_for_descendant(&mut app, root, "keystone");
        let torso = wait_for_descendant(&mut app, root, "torso");
        let plate = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>()
                .iter(world)
                .find(|(name, _)| name.0 == "honey scute")
                .unwrap()
                .1
                .0
                .clone()
        };
        let gold = plate(&mut app);
        if !blocked {
            send_accepted(&mut app, Command::EndTurn);
        }
        send_accepted(
            &mut app,
            Command::AimedShot {
                unit: if blocked { UnitId(1) } else { UnitId(2) },
                target: id,
            },
        );
        assert_eq!(
            battle(&app).unit(id).unwrap().hp() == sim::battle::BULWARK_HP,
            blocked
        );
        advance_frames(&mut app, 22);
        assert_eq!(plate(&mut app), gold);
        assert_eq!(
            app.world().get::<Transform>(torso).unwrap().translation.z,
            0.
        );
        advance_frames(&mut app, 3);
        assert_eq!(plate(&mut app) != gold, blocked);
        let pose = app.world().get::<Transform>(torso).unwrap();
        assert!(pose.translation.z < -0.02);
        assert_eq!(pose.rotation == Quat::IDENTITY, blocked);
        advance_frames(&mut app, 18);
        assert_eq!(plate(&mut app), gold);
        assert_eq!(
            app.world().get::<Transform>(torso).unwrap().translation.z,
            0.
        );
    }
}

#[test]
fn creature_breach_and_vent_reveal_rubble_and_steam_at_contact() {
    use megacity_tactics::MapGrid;
    let mut app = model_app(sim::battle::large_stoker_study(), true);
    app.update();
    let id = UnitId(10);
    let root = marker(&mut app, id);
    let torso = wait_for_descendant(&mut app, root, "torso");
    let cage = wait_for_descendant(&mut app, root, "cage");
    let wall = at(8, 6);
    let drawn = |app: &App| app.world().resource::<MapGrid>().0.get(wall).unwrap().kind;
    send_accepted(&mut app, Command::EndTurn);
    send_accepted(&mut app, Command::EndTurn);
    send_accepted(&mut app, Command::AttackPart { unit: id, at: wall });
    advance_frames(&mut app, 6);
    assert_eq!(drawn(&app), PartKind::Wall);
    assert!(app.world().get::<Transform>(torso).unwrap().translation.z < 0.);
    advance_frames(&mut app, 4);
    assert_eq!(drawn(&app), PartKind::Rubble);
    assert!(app.world().get::<Transform>(torso).unwrap().translation.z > 0.20);
    advance_frames(&mut app, 12);
    send_accepted(&mut app, Command::EndTurn);
    let steam = |app: &App| app.world().resource::<MapGrid>().0.cloud(at(8, 5));
    advance_frames(&mut app, 18);
    assert_eq!(steam(&app), None);
    assert!(app.world().get::<Transform>(cage).unwrap().scale.x > 1.16);
    advance_frames(&mut app, 4);
    assert!(steam(&app).is_some());
    advance_frames(&mut app, 16);
    assert!(app.world().get::<Transform>(cage).unwrap().scale.x < 1.03);
}

fn creature_kinds() -> [UnitKind; 4] {
    [
        UnitKind::Borer,
        UnitKind::Husk(sim::battle::HuskState::Living),
        UnitKind::Bulwark,
        UnitKind::Stoker(sim::battle::HeatOrgan::Exposed),
    ]
}

#[test]
fn creature_pivot_lifts_feet_and_strike_recovers_to_rest() {
    let id = UnitId(10);
    for kind in creature_kinds() {
        let mut app = app_with_models(state(vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 1),
            Unit::with_facing(id, Side::Enemy, at(2, 2), 10, 9, Facing::South).with_kind(kind),
        ]));
        app.update();
        let root = marker(&mut app, id);
        let torso = wait_for_descendant(&mut app, root, "torso");
        let feet =
            ["front_l_foot", "front_r_foot"].map(|name| wait_for_descendant(&mut app, root, name));
        let pose = |app: &App, part| *app.world().get::<Transform>(part).unwrap();
        advance_frames(&mut app, 2);
        send_accepted(
            &mut app,
            Command::Turn {
                unit: id,
                facing: Facing::West,
            },
        );
        let mut lifts = [false; 2];
        for _ in 0..36 {
            app.update();
            for (index, foot) in feet.iter().enumerate() {
                lifts[index] |= pose(&app, *foot).translation.y > 0.01;
            }
        }
        assert_eq!(lifts, [true; 2]);
        assert!((pose(&app, root).rotation * Vec3::Z).x < -0.99);
        send_accepted(
            &mut app,
            Command::Attack {
                unit: id,
                target: UnitId(1),
            },
        );
        advance_frames(&mut app, 5);
        assert!(pose(&app, torso).translation.z < 0.);
        advance_frames(&mut app, 5);
        assert!(pose(&app, torso).translation.z > 0.14);
        advance_frames(&mut app, 17);
        assert_eq!(pose(&app, torso).translation.z, 0.);
        for foot in feet {
            assert_eq!(pose(&app, foot), Transform::IDENTITY);
        }
    }
}

#[test]
fn dead_creatures_fold_their_limbs_and_stay_on_the_floor() {
    let id = UnitId(10);
    let husk = UnitKind::Husk(sim::battle::HuskState::Living);
    let dies = creature_kinds().into_iter().filter(|&kind| kind != husk);
    for kind in dies.chain([UnitKind::Vatborn]) {
        // One blow has to be enough, and the Borer's hide stops part of it.
        let hp = if kind == UnitKind::Borer { 2 } else { 4 };
        let mut app = app_with_models(state(vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
            Unit::with_facing(id, Side::Enemy, at(2, 2), hp, 1, Facing::East).with_kind(kind),
        ]));
        app.update();
        let root = marker(&mut app, id);
        let torso = wait_for_descendant(&mut app, root, "torso");
        let foot = wait_for_descendant(&mut app, root, "front_l_foot");
        let pose = |app: &App, part| *app.world().get::<Transform>(part).unwrap();
        send_accepted(
            &mut app,
            Command::Attack {
                unit: UnitId(1),
                target: id,
            },
        );
        assert!(battle(&app).unit(id).is_none());
        advance_frames(&mut app, 8);
        assert!(pose(&app, torso).translation.y > -0.02);
        advance_frames(&mut app, 26);
        assert!(pose(&app, torso).translation.y < -0.20);
        assert!((pose(&app, root).rotation * Vec3::Y).y > 0.99);
        let step = pose(&app, foot).translation;
        assert_eq!(step.y, 0.);
        if kind == UnitKind::Vatborn {
            assert!(step.x < 0. && step.z > 0.);
        } else if kind == UnitKind::Bulwark {
            assert!(step.z > 0.1);
        } else {
            assert!(step.x > 0.15);
        }
        advance_frames(&mut app, 60);
        assert!(pose(&app, torso).translation.y < -0.20);
        assert_eq!(app.world().get::<UnitMarker>(root).unwrap().1, at(2, 2));
    }
}

#[test]
fn a_murmuration_shows_a_bird_for_each_hit_point_it_has_left() {
    let id = UnitId(10);
    let mut app = app_with_models(state(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
        Unit::with_facing(id, Side::Enemy, at(2, 2), 3, 1, Facing::All)
            .with_kind(UnitKind::Murmuration),
    ]));
    app.update();
    let root = marker(&mut app, id);
    let birds = [1, 2, 3, 4, 5].map(|n| wait_for_descendant(&mut app, root, &format!("bird{n}")));
    let flying = |app: &App| {
        birds
            .iter()
            .filter(|&&bird| app.world().get::<Visibility>(bird) != Some(&Visibility::Hidden))
            .count()
    };
    advance_frames(&mut app, 60);
    assert_eq!(flying(&app), 3);
    // The blow would kill three ordinary creatures of this size. It takes one bird.
    send_accepted(
        &mut app,
        Command::Attack {
            unit: UnitId(1),
            target: id,
        },
    );
    advance_frames(&mut app, 90);
    assert_eq!(battle(&app).unit(id).unwrap().hp(), 2);
    assert_eq!(flying(&app), 2);
}

#[test]
fn shooting_the_last_bird_does_not_bring_the_others_back() {
    let id = UnitId(10);
    let mut app = app_with_models(state(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
        Unit::with_facing(id, Side::Enemy, at(2, 2), 1, 1, Facing::All)
            .with_kind(UnitKind::Murmuration),
    ]));
    app.update();
    let root = marker(&mut app, id);
    let others = [2, 3, 4, 5].map(|n| wait_for_descendant(&mut app, root, &format!("bird{n}")));
    advance_frames(&mut app, 60);
    send_accepted(
        &mut app,
        Command::Attack {
            unit: UnitId(1),
            target: id,
        },
    );
    assert!(battle(&app).unit(id).is_none());
    for _ in 0..90 {
        app.update();
        for bird in others {
            let look = app.world().get::<Visibility>(bird);
            assert!(look.is_none_or(|v| v == Visibility::Hidden));
        }
    }
}

#[test]
fn a_dying_unit_keeps_one_figure_while_the_blow_lands() {
    let id = UnitId(10);
    for kind in [UnitKind::Standard, UnitKind::Murmuration] {
        let mut app = app_with_models(state(vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
            Unit::with_facing(id, Side::Enemy, at(2, 2), 1, 1, Facing::East).with_kind(kind),
        ]));
        app.update();
        send_accepted(
            &mut app,
            Command::Attack {
                unit: UnitId(1),
                target: id,
            },
        );
        assert!(battle(&app).unit(id).is_none());
        for frame in 0..90 {
            app.update();
            let world = app.world_mut();
            let mut markers = world.query::<&UnitMarker>();
            let figures = markers.iter(world).filter(|m| m.0 == id).count();
            assert_eq!(figures, 1, "frame {frame}");
        }
    }
}

#[test]
fn a_killed_husk_gets_up_as_a_shell() {
    use sim::battle::HuskState;
    let id = UnitId(10);
    let state = state(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
        Unit::with_facing(id, Side::Enemy, at(2, 2), 4, 1, Facing::East)
            .with_kind(UnitKind::Husk(HuskState::Living)),
        // The mission goes on for as long as somebody else is up.
        Unit::new(UnitId(11), Side::Enemy, at(4, 0), 10, 0),
    ]);
    let mut app = app_with_models(state);
    app.update();
    let root = marker(&mut app, id);
    wait_for_descendant(&mut app, root, "barrel");
    send_accepted(
        &mut app,
        Command::Attack {
            unit: UnitId(1),
            target: id,
        },
    );
    assert!(battle(&app).unit(id).unwrap().is_shell());
    advance_frames(&mut app, 40);
    assert_eq!(marker(&mut app, id), root);
    wait_for_descendant(&mut app, root, "sheet1");
}

#[test]
fn creature_turns_to_face_a_rear_target_before_contact() {
    let id = UnitId(10);
    for kind in creature_kinds() {
        let mut app = app_with_models(state(vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 1),
            Unit::with_facing(id, Side::Enemy, at(2, 2), 10, 9, Facing::East).with_kind(kind),
        ]));
        app.update();
        let root = marker(&mut app, id);
        let torso = wait_for_descendant(&mut app, root, "torso");
        send_accepted(
            &mut app,
            Command::Attack {
                unit: id,
                target: UnitId(1),
            },
        );
        let mut struck = false;
        for _ in 0..40 {
            app.update();
            if app.world().get::<Transform>(torso).unwrap().translation.z > 0.14 {
                let forward = app.world().get::<Transform>(root).unwrap().rotation * Vec3::Z;
                assert!(forward.x < -0.99);
                struck = true;
                break;
            }
        }
        assert!(struck);
        app.world_mut().resource_mut::<BattleSim>().restart();
        app.update();
        let rebound = marker(&mut app, id);
        assert!((app.world().get::<Transform>(rebound).unwrap().rotation * Vec3::Z).x > 0.99);
        let torso = wait_for_descendant(&mut app, rebound, "torso");
        assert_eq!(
            app.world().get::<Transform>(torso).unwrap().translation.z,
            0.
        );
    }
}

#[test]
fn creature_vent_hidden_from_the_squad_stays_out_of_the_log() {
    for (facing, visible) in [(Facing::East, true), (Facing::West, false)] {
        let mut sim = BattleSim::new(state(vec![
            Unit::with_facing(UnitId(1), Side::Squad, at(1, 2), 10, 9, facing),
            Unit::new(UnitId(10), Side::Enemy, at(4, 2), 10, 1)
                .with_kind(UnitKind::Stoker(sim::battle::HeatOrgan::Unknown)),
        ]));
        sim.send(Command::EndTurn);
        sim.send(Command::EndTurn);
        assert!(sim.state().grid().cloud(at(3, 2)).is_some());
        assert_eq!(
            sim.combat_log()
                .all()
                .iter()
                .any(|line| line.contains("vents steam")),
            visible
        );
    }
}

#[test]
fn creature_animation_pauses_preserve_the_enemy_plan_with_zero_delay() {
    let id = UnitId(10);
    let start = state(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
        Unit::with_facing(id, Side::Enemy, at(2, 2), 10, 1, Facing::West)
            .with_kind(UnitKind::Bulwark),
    ]);
    let mut app = app_with_models(start);
    app.update();
    let root = marker(&mut app, id);
    wait_for_descendant(&mut app, root, "torso");
    app.world_mut()
        .remove_resource::<megacity_tactics::battle_view::EnemyPace>();
    send_accepted(&mut app, Command::EndTurn);
    let sim = app.world().resource::<BattleSim>();
    let plan = sim::enemy_ai::plan_turn(sim.state().grid(), battle(&app));
    assert!(matches!(plan.first(), Some(Command::Attack { .. })));
    app.update();
    assert_eq!(battle(&app).active(), Some(id));
    advance_frames(&mut app, 40);
    let sim = app.world().resource::<BattleSim>();
    let expected = plan
        .into_iter()
        .map(sim::replay::Command::Battle)
        .collect::<Vec<_>>();
    assert_eq!(&sim.log()[1..], expected);
}

#[test]
fn vatborn_drags_the_loaded_fist_then_strikes_and_recovers() {
    let id = UnitId(10);
    let mut app = app_with_models(sim::battle::vatborn_study());
    app.update();
    let root = marker(&mut app, id);
    let [fist, hand, foot, torso] = ["front_l_foot", "front_r_foot", "back_l_foot", "torso"]
        .map(|joint| wait_for_descendant(&mut app, root, joint));
    let part = |app: &App, joint| app.world().get::<Transform>(joint).unwrap().translation;
    for _ in 0..2 {
        send_accepted(&mut app, Command::EndTurn);
    }
    let plan = sim::enemy_ai::plan_turn(
        app.world().resource::<BattleSim>().state().grid(),
        battle(&app),
    );
    let mut struck = false;
    for command in plan {
        send_accepted(&mut app, command);
        match command {
            Command::Move { .. } => {
                let mut lifted = false;
                let mut dragged = false;
                for _ in 0..48 {
                    app.update();
                    let knuckles = part(&app, fist);
                    assert!((0.0..=0.019).contains(&knuckles.y));
                    lifted |= part(&app, foot).y > 0.075;
                    dragged |= knuckles.z.abs() > 0.105 && part(&app, torso).y < -0.04;
                }
                assert!(lifted && dragged);
            }
            Command::Attack { .. } => {
                let victim = marker(&mut app, UnitId(1));
                let start = part(&app, victim);
                advance_frames(&mut app, 5);
                assert!(part(&app, victim).distance(start) < 0.01);
                advance_frames(&mut app, 5);
                assert!(part(&app, fist).z > 0.45);
                assert!(part(&app, fist).y > 0.37);
                assert!(part(&app, hand).z < 0.);
                advance_frames(&mut app, 10);
                let airborne = part(&app, victim);
                assert!(
                    airborne.y > start.y && (0.25..0.8).contains(&(start.x - airborne.x)),
                    "{start:?} -> {airborne:?}"
                );
                advance_frames(&mut app, 13);
                assert_eq!(part(&app, fist), Vec3::ZERO);
                let landed = part(&app, victim);
                assert!(
                    landed.y < start.y && (0.8..1.2).contains(&(start.x - landed.x)),
                    "{landed:?}"
                );
                struck = true;
            }
            _ => {}
        }
    }
    assert!(struck);
    advance_frames(&mut app, 46);
    let victim = marker(&mut app, UnitId(1));
    assert!((app.world().get::<Transform>(victim).unwrap().rotation * Vec3::Y).y > 0.99);
}

#[test]
fn a_hurt_agent_guards_their_side_until_restart_without_moving_the_marker() {
    let (agent, enemy) = (UnitId(1), UnitId(2));
    let from = at(2, 2);
    let mut app = app_with_models(state(vec![
        Unit::new(agent, Side::Squad, from, 3, 8),
        Unit::new(enemy, Side::Enemy, at(2, 1), 10, 9),
    ]));
    app.update();
    let model = marker(&mut app, agent);
    let guard = wait_for_descendant(&mut app, model, "guard");
    let plate = wait_for_descendant(&mut app, model, "left_plate");
    let finish = |app: &App| {
        let world = app.world();
        world
            .get::<Children>(plate)
            .unwrap()
            .iter()
            .find_map(|e| world.get::<MeshMaterial3d<StandardMaterial>>(e))
            .unwrap()
            .0
            .clone()
    };
    let clean = finish(&app);
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Attack {
            unit: enemy,
            target: agent,
        });
    assert_eq!(battle(&app).unit(agent).unwrap().hp(), 1);
    app.update();
    assert_eq!(finish(&app), clean);
    for _ in 0..35 {
        app.update();
    }
    assert_ne!(finish(&app), clean);
    let pose = |app: &App, e| *app.world().get::<Transform>(e).unwrap();
    assert_ne!(pose(&app, guard), Transform::IDENTITY);
    assert_eq!(pose(&app, model).translation, cell_centre(from));
    app.world_mut().resource_mut::<BattleSim>().restart();
    app.update();
    assert_eq!(pose(&app, guard), Transform::IDENTITY);
    assert_eq!(finish(&app), clean);
}

#[test]
fn reloading_spends_the_visible_cell_without_replacing_the_skeleton() {
    use sim::equipment::{Armour, Backpack, Belt, Loadout, MainWeapon, Secondary};
    let (unit, target) = (UnitId(1), UnitId(2));
    let mut app = app_with_models(state(vec![
        Unit::with_facing(unit, Side::Squad, at(1, 1), 10, 9, Facing::East).with_loadout(Loadout {
            main: MainWeapon::CellCarbine,
            secondary: Secondary::Pistol,
            armour: Armour::SealedSuit,
            belt: [Belt::SpareCell, Belt::None],
            backpack: Backpack::SpotterDrone,
            ..default()
        }),
        Unit::new(target, Side::Enemy, at(4, 1), 10, 5),
    ]));
    app.update();
    let root = marker(&mut app, unit);
    for name in [
        "Belt item",
        "Spotter eye",
        "Pressure collar",
        "Cell jacket",
        "Sidearm enamel",
    ] {
        wait_for_descendant(&mut app, root, name);
    }
    let arm = wait_for_descendant(&mut app, root, "forearm_L");
    let send = |app: &mut App, cmd| {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(cmd);
        assert_eq!(sim.refusal(), None);
    };
    send(&mut app, Command::Shoot { unit, target });
    for _ in 0..42 {
        app.update();
    }
    let cell = wait_for_descendant(&mut app, root, "Fresh cell");
    let parent = app.world().get::<ChildOf>(cell).unwrap().parent();
    let held = |app: &App| *app.world().get::<Visibility>(parent).unwrap();
    assert_eq!(held(&app), Visibility::Hidden);
    send(&mut app, Command::Reload { unit });
    for _ in 0..16 {
        app.update();
    }
    assert_eq!(held(&app), Visibility::Inherited);
    for _ in 0..24 {
        app.update();
    }
    assert_eq!(held(&app), Visibility::Hidden);
    assert_eq!(marker(&mut app, unit), root);
    assert_eq!(named_descendant(&mut app, root, "forearm_L"), Some(arm));
    assert_eq!(named_descendant(&mut app, root, "Belt item"), None);
    assert!(named_descendant(&mut app, root, "Cell jacket").is_some());
}

#[test]
fn field_staff_wear_their_employers_work_clothes() {
    let staff = [sim::sites::PAX, sim::sites::RESERVE, sim::sites::CAISSON]
        .into_iter()
        .zip(1u16..)
        .map(|(f, i)| Civilian::new(CivilianId(i), at(i, 2), Affiliation::Faction(f)))
        .collect();
    let battle = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 1), 10, 10),
            Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 1),
        ],
        staff,
    );
    let mut app = app_with_models(SimState::mission(arena(), 1, battle, 0));
    app.update();
    let world = app.world_mut();
    let people: Vec<_> = world
        .query::<(Entity, &CivilianMarker)>()
        .iter(world)
        .map(|(e, c)| (e, c.0.0))
        .collect();
    assert_eq!(people.len(), 3);
    for (root, id) in people {
        wait_for_descendant(
            &mut app,
            root,
            ["Headset", "Office seal", "Work helmet"][id as usize - 1],
        );
    }
}

#[test]
fn the_sidearm_appears_only_for_its_own_shot() {
    use sim::equipment::{Loadout, Secondary};
    let (unit, target) = (UnitId(1), UnitId(2));
    let kit = Loadout {
        secondary: Secondary::SedativePistol,
        ..default()
    };
    let mut app = app_with_models(state(vec![
        Unit::with_facing(unit, Side::Squad, at(1, 1), 10, 9, Facing::East).with_loadout(kit),
        Unit::new(target, Side::Enemy, at(3, 1), 10, 5),
    ]));
    app.update();
    let root = marker(&mut app, unit);
    let accent = wait_for_descendant(&mut app, root, "Sidearm enamel");
    let hand = app.world().get::<ChildOf>(accent).unwrap().parent();
    let held = |app: &App| *app.world().get::<Visibility>(hand).unwrap();
    assert_eq!(held(&app), Visibility::Hidden);
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::SidearmShot { unit, target });
    assert_eq!(app.world().resource::<BattleSim>().refusal(), None);
    for _ in 0..14 {
        app.update();
    }
    assert_eq!(held(&app), Visibility::Inherited);
    for _ in 0..32 {
        app.update();
    }
    assert_eq!(held(&app), Visibility::Hidden);
}

#[test]
fn a_hand_tool_and_main_prop_never_share_the_swing() {
    use sim::equipment::{Loadout, MainWeapon, Secondary};
    let (unit, target) = (UnitId(1), UnitId(2));
    let kit = Loadout {
        main: MainWeapon::CellCarbine,
        secondary: Secondary::Knife,
        ..default()
    };
    let mut app = app_with_models(state(vec![
        Unit::with_facing(unit, Side::Squad, at(1, 1), 10, 9, Facing::East).with_loadout(kit),
        Unit::new(target, Side::Enemy, at(2, 1), 10, 5),
    ]));
    app.update();
    let root = marker(&mut app, unit);
    let jacket = wait_for_descendant(&mut app, root, "Cell jacket");
    let tool = wait_for_descendant(&mut app, root, "Tool enamel");
    let visible = |app: &App, child| {
        let parent = app.world().get::<ChildOf>(child).unwrap().parent();
        app.world().get::<Visibility>(parent) == Some(&Visibility::Inherited)
    };
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Attack { unit, target });
    assert_eq!(app.world().resource::<BattleSim>().refusal(), None);
    let mut drew_tool = false;
    for _ in 0..32 {
        app.update();
        drew_tool |= visible(&app, tool);
        assert_ne!(visible(&app, jacket), visible(&app, tool));
    }
    assert!(drew_tool && visible(&app, jacket));
}
