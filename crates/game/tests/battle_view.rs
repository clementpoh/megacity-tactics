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
        // Leave enough time for these tests to issue enemy commands by hand.
        enemy_delay: Duration::from_secs(10),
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
fn turning_a_window_opens_its_eyes_and_unfurls_its_tendrils_once() {
    use sim::prototype_map::{WATER_MAIN_AT, prototype_civilians, prototype_map, prototype_units};
    use sim::windows::WINDOW_UNIT_BASE;

    let scout = UnitId(1);
    let silt = prototype_units()
        .into_iter()
        .find(|unit| unit.kind() == sim::battle::UnitKind::Silt)
        .unwrap();
    let mut app = app_with_models(SimState::mission(
        prototype_map(),
        1,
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
    let forehead = wait_for_descendant(&mut app, window, "window_forehead_eyes");
    let jaw = wait_for_descendant(&mut app, window, "window_jaw_eyes");
    let neck = wait_for_descendant(&mut app, window, "window_neck_eyes");
    let tendrils = wait_for_descendant(&mut app, window, "window_tendrils");
    let right_tendrils = wait_for_descendant(&mut app, window, "window_tendrils_right");
    let pose = |app: &App, part| *app.world().get::<Transform>(part).unwrap();
    let held = pose(&app, head).rotation;
    assert!(held.angle_between(Quat::IDENTITY) > 0.3);
    assert!(pose(&app, tendrils).rotation.angle_between(Quat::IDENTITY) > 0.4);
    assert!(
        pose(&app, right_tendrils)
            .rotation
            .angle_between(Quat::IDENTITY)
            > 0.4
    );
    for eyes in [forehead, jaw, neck] {
        assert!(pose(&app, eyes).scale.y < 0.06);
    }
    for _ in 0..10 {
        app.update();
    }
    let snapped = pose(&app, head).rotation;
    assert!(held.angle_between(snapped) > 1.);
    assert!(pose(&app, forehead).scale.y > 0.2);
    assert!(pose(&app, jaw).scale.y < 0.06);
    assert!(pose(&app, neck).scale.y < 0.06);
    for _ in 0..35 {
        app.update();
    }
    for part in [forehead, jaw, neck, tendrils, right_tendrils] {
        assert_eq!(pose(&app, part), Transform::IDENTITY);
    }
    let rest = pose(&app, head);
    assert!(rest.rotation.angle_between(Quat::IDENTITY) > 0.2);
    let fans = ["window_left_fan", "window_right_fan"]
        .map(|name| wait_for_descendant(&mut app, window, name));
    let before = fans.map(|fan| pose(&app, fan));
    app.update();
    assert_eq!(pose(&app, head), rest);
    for (fan, previous) in fans.into_iter().zip(before) {
        assert_ne!(pose(&app, fan).rotation, previous.rotation);
    }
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
        assert_eq!(app.world().get_entity(target_model).is_err(), hit);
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
    let mut grid = TileGridBuilder::new(6, 6, 1);
    for y in 0..6 {
        for x in 0..6 {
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
                Unit::new(UnitId(2), Side::Enemy, at(4, 2), 10, 1),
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

    press(&mut app, KeyCode::KeyR);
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
fn neighbours_share_a_rig_but_keep_their_own_wardrobe() {
    let mut app = app_with_models(sim::prototype_map::prototype_state());
    app.update();
    let world = app.world_mut();
    let mut markers: Vec<_> = world
        .query::<(Entity, &CivilianMarker)>()
        .iter(world)
        .map(|(e, m)| (m.0.0, e))
        .collect();
    markers.sort();
    assert_eq!(markers.len(), 8);
    for &(id, marker) in &markers[6..] {
        wait_for_descendant(&mut app, marker, "Face proportions");
        wait_for_descendant(&mut app, marker, "cap");
        assert_eq!(
            named_descendant(&mut app, marker, "Spectacles").is_some(),
            id == 21
        );
        assert_accent(&mut app, marker, "uniform", Color::srgb(0.26, 0.49, 0.43));
    }
    for ((id, marker), feature) in markers.into_iter().zip([
        "forelock",
        "Curls",
        "Chignon",
        "Short beard",
        "Bob",
        "Sun hat",
    ]) {
        wait_for_descendant(&mut app, marker, "Face proportions");
        wait_for_descendant(&mut app, marker, feature);
        let bag = wait_for_descendant(&mut app, marker, "satchel");
        assert_eq!(
            *app.world().get::<Visibility>(bag).unwrap() == Visibility::Hidden,
            id % 2 == 0
        );
        assert_eq!(
            named_descendant(&mut app, marker, "relaxed forearm").is_some(),
            id % 2 == 0
        );
    }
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
fn f_delays_the_squad_units_turn() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 7),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    press(&mut app, KeyCode::KeyF);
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
    assert_eq!(count(&mut app), 2, "the dead enemy's marker is removed");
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
    use megacity_tactics::{CellPos, MapGrid, View};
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
    app.world_mut()
        .resource_mut::<MapGrid>()
        .0
        .damage(market, 100);
    app.update();
    assert!(named_parts(&mut app, "Scenery impact").is_empty());
    for e in [stall, hem, roof, dust] {
        assert!(app.world().get_entity(e).is_err());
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

fn named_parts(app: &mut App, label: &str) -> Vec<Entity> {
    let world = app.world_mut();
    world
        .query::<(Entity, &Name)>()
        .iter(world)
        .filter_map(|(e, name)| (name.as_str() == label).then_some(e))
        .collect()
}

#[test]
fn a_damaged_stall_keeps_its_scars_then_folds_and_startles_only_nearby_civilians() {
    use sim::battle::ATTACK_DAMAGE;
    let stall = at(2, 2);
    let mut grid = TileGridBuilder::new(7, 7, 1);
    for x in 0..7 {
        for y in 0..7 {
            grid.place(at(x, y), floor());
        }
    }
    // Keep both shoppers unaware. Seeing an enemy on the same command
    // would correctly take priority over a scenery reaction.
    for y in 0..7 {
        grid.place(
            at(5, y),
            MapPart {
                kind: PartKind::Wall,
                ..floor()
            },
        );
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
    let mut app = model_app(
        SimState::mission(
            grid.build(),
            1,
            Battle::with_civilians(
                vec![
                    Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
                    Unit::new(UnitId(2), Side::Enemy, at(6, 6), 10, 1),
                ],
                vec![
                    Civilian::new(CivilianId(1), at(2, 1), Affiliation::Public),
                    Civilian::new(CivilianId(2), at(2, 5), Affiliation::Public),
                ],
            ),
            0,
        ),
        true,
    );
    app.update();
    let world = app.world_mut();
    let root = world
        .query::<(Entity, &megacity_tactics::CellPos)>()
        .iter(world)
        .find(|(_, p)| p.0 == stall)
        .unwrap()
        .0;
    let [near, far] = [1, 2].map(|id| {
        world
            .query::<(Entity, &CivilianMarker)>()
            .iter(world)
            .find(|(_, m)| m.0 == CivilianId(id))
            .unwrap()
            .0
    });
    let [near_lean, far_lean] =
        [near, far].map(|e| wait_for_descendant(&mut app, e, "civilian lean"));
    let canopy = wait_for_descendant(&mut app, root, "cover_c");
    let damage = |app: &mut App| {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.send(Command::AttackPart {
            unit: UnitId(1),
            at: stall,
        });
        assert!(sim.refusal().is_none());
    };
    let advance = |app: &mut App, n| {
        for _ in 0..n {
            app.update();
        }
    };
    damage(&mut app);
    advance(&mut app, 75);
    assert_eq!(named_descendant(&mut app, root, "cover_c"), Some(canopy));
    assert_eq!(named_parts(&mut app, "Surface wear").len(), 1);
    assert!(named_parts(&mut app, "Settling dust").is_empty());

    damage(&mut app);
    advance(&mut app, 12);
    assert!(app.world().get_entity(root).is_err());
    assert!(named_parts(&mut app, "Surface wear").is_empty());
    let canvas = named_parts(&mut app, "Folding canvas");
    assert_eq!(canvas.len(), 10);
    let pose = |app: &App, e| *app.world().get::<Transform>(e).unwrap();
    let falling = pose(&app, canvas[0]);
    assert!(!named_parts(&mut app, "Loose fruit").is_empty());
    assert!(!named_parts(&mut app, "Settling dust").is_empty());
    assert!((pose(&app, near_lean).rotation * Vec3::X).y < -0.4);
    assert!((pose(&app, far_lean).rotation * Vec3::X).y.abs() < 0.01);
    assert_eq!(pose(&app, near).translation, cell_centre(at(2, 1)));
    advance(&mut app, 70);
    let settled = pose(&app, canvas[0]);
    assert_ne!(falling, settled);
    assert!(named_parts(&mut app, "Buckling frame").is_empty());
    assert!(named_parts(&mut app, "Settling dust").is_empty());
    assert!((pose(&app, near_lean).rotation * Vec3::X).y.abs() < 0.01);
    advance(&mut app, 10);
    assert_eq!(pose(&app, canvas[0]), settled);
    app.world_mut().resource_mut::<BattleSim>().restart();
    app.update();
    assert!(named_parts(&mut app, "Scenery impact").is_empty());
    assert!(named_parts(&mut app, "Folding canvas").is_empty());
    assert!(named_parts(&mut app, "Loose fruit").is_empty());
}

#[test]
fn portraits_follow_service_numbers_and_fit_the_compact_hud() {
    let mut app = app_with_models(sim::prototype_map::prototype_state());
    let window = app.world_mut().spawn(Window::default()).id();
    let mut portraits = |width| {
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(width, 720.);
        app.update();
        let world = app.world_mut();
        let mut paths: Vec<_> = world
            .query::<&ImageNode>()
            .iter(world)
            .filter_map(|node| node.image.path().map(|p| p.to_string()))
            .collect();
        paths.sort();
        paths
    };
    assert_eq!(
        portraits(1280.),
        [
            "portraits/01.png",
            "portraits/01.png",
            "portraits/02.png",
            "portraits/03.png",
            "portraits/04.png"
        ]
    );
    assert_eq!(portraits(800.), ["portraits/01.png"]);
    assert!(portraits(640.).is_empty());
}

#[test]
fn a_hurt_agent_guards_their_side_until_restart_without_moving_the_marker() {
    let (agent, enemy) = (UnitId(1), UnitId(2));
    let from = at(2, 2);
    let mut app = app_with_models(state(vec![
        Unit::new(agent, Side::Squad, from, 5, 8),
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
