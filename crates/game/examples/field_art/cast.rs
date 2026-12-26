//! A public crowd and a controlled turn of commuter 5 on Pump Street.
//! Keep the reveal on the real simulation, scene-load and animation paths.
use super::*;
use megacity_tactics::{battle_view::UnitMarker, playtest::Study};
use sim::prototype_map::{WATER_MAIN_AT, prototype_civilians, prototype_units};
use std::time::{Duration, Instant};

#[derive(Resource)]
struct Review {
    prefix: String,
    orchard: bool,
    portrait: Option<Portrait>,
    timing: bool,
    film: bool,
    frame: u32,
}

use sim::battle::{HeatOrgan, HuskState, UnitKind};
use sim::crews::Crew;

struct Portrait {
    height: f32,
    distance: f32,
}

// A fixed patch of open street for scales from pavement to two tiles.
// The mixed lineup is for timing only. No orders are sent in these scenes.
fn lineup(key: &str) -> (SimState, Portrait) {
    use UnitKind::*;
    let cast = [
        ("silt", Silt, -0.24, 1.35),
        ("vatborn", Vatborn, 0.22, 2.35),
        ("bulwark", Bulwark, 0.23, 3.35),
        ("stoker", Stoker(HeatOrgan::Unknown), 0.10, 2.1),
        ("borer", Borer, -0.04, 1.85),
        ("husk", Husk(HuskState::Living), 0.04, 1.91),
        ("shell", Husk(HuskState::Shell), 0.04, 1.91),
        ("murmuration", Murmuration, 0.16, 1.95),
    ];
    let at = |x, y| GridPos { x, y, z: 0 };
    let mut units = vec![Unit::with_facing(
        UnitId(1),
        Side::Squad,
        at(9, 14),
        10,
        20,
        Facing::East,
    )];
    let mut add = |id, kind, x, y| {
        let hp = if kind == Murmuration {
            sim::battle::FLOCK_BIRDS
        } else {
            8
        };
        units.push(
            Unit::with_facing(UnitId(id), Side::Enemy, at(x, y), hp, 1, Facing::South)
                .with_kind(kind),
        );
    };
    let crew = Crew::from_key(key);
    let (height, distance) = if key == "lineup" {
        for (i, (_, kind, ..)) in cast.into_iter().enumerate() {
            let i = i as u16;
            add(i + 2, kind, 11 + 2 * (i % 4), 12 + 2 * (i / 4));
        }
        for i in 0..4 {
            add(10 + i, Standard, 11 + i, 16);
        }
        (0., 1.)
    } else if let Some((_, kind, h, d)) = cast.into_iter().find(|row| row.0 == key) {
        add(2, kind, 12, 14);
        (h, d)
    } else {
        assert!(crew.is_some() || key == "patrol", "unknown scene {key}");
        add(2, Standard, 12, 14);
        (0., 1.49)
    };
    let mut battle = Battle::new(units);
    if let Some(crew) = crew.or((key == "lineup").then_some(Crew::Sumpers)) {
        battle = battle.with_crew(crew);
    }
    (
        SimState::mission(prototype_map(), 3, battle, 0),
        Portrait { height, distance },
    )
}

pub(super) fn run(out: String, args: &[String]) {
    let key = args.first().expect("cast scene key, e.g. orchard or silt");
    let seed = match key.as_str() {
        "aperture" => 1,
        "hollow" => 2,
        _ => 0,
    };
    let orchard = key == "orchard";
    let timing = args.iter().any(|a| a == "--time");
    let film = args.iter().any(|a| a == "--film");
    assert!(!timing || (orchard || key == "lineup") && !film);
    let (state, portrait) =
        if !matches!(key.as_str(), "orchard" | "witness" | "aperture" | "hollow") {
            let (state, portrait) = lineup(key);
            (state, Some(portrait))
        } else {
            let scout = Unit::new(
                UnitId(1),
                Side::Squad,
                GridPos { x: 11, y: 12, z: 0 },
                10,
                9,
            );
            let silt = prototype_units()
                .into_iter()
                .find(|u| u.kind() == sim::battle::UnitKind::Silt)
                .unwrap();
            let state = SimState::mission(
                prototype_map(),
                seed,
                Battle::with_civilians(vec![scout, silt], prototype_civilians()),
                0,
            );
            (state, None)
        };
    let mut resolution = WindowResolution::new(1280, 720);
    if args.iter().any(|a| a == "--720p") {
        resolution = resolution.with_scale_factor_override(1.);
    }
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            resolution,
            ..default()
        }),
        ..default()
    }))
    .add_plugins(MapViewPlugin {
        grid: prototype_map(),
        focus: (11.5, 13.),
    })
    .add_plugins(BattlePlugin {
        state,
        enemy_delay: Duration::ZERO,
    })
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_secs_f64(1. / 60.),
    ))
    .insert_resource(Review {
        prefix: format!("{out}/{key}"),
        orchard,
        portrait,
        timing,
        film,
        frame: 0,
    })
    .add_systems(PreUpdate, drive.after(bevy::input::InputSystems));
    if orchard {
        app.world_mut()
            .resource_mut::<BattleSim>()
            .launch_study(Study::Orchard);
    }
    if !timing {
        app.add_systems(PostStartup, off_screen).add_systems(
            PostUpdate,
            frame_portrait.before(TransformSystems::Propagate),
        );
    }
    app.run();
}

// Inspect the mesh at eye level only after the ordinary deployment capture.
fn frame_portrait(
    review: Res<Review>,
    sim: Res<BattleSim>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut actors: Query<(&UnitMarker, &Transform, &mut Visibility), Without<Camera3d>>,
) {
    if review.frame < 90 {
        return;
    }
    if let Some(shot) = &review.portrait {
        let (_, pose, _) = actors
            .iter_mut()
            .find(|(unit, ..)| unit.0 == UnitId(2))
            .unwrap();
        let focus = pose.translation + Vec3::Y * shot.height;
        let angle = -0.35 + (review.frame as f32 - 90.) * 3.35 / 120.;
        let offset = Vec3::new(angle.sin(), 0.32, angle.cos()) * shot.distance;
        **camera = Transform::from_translation(focus + offset).looking_at(focus, Vec3::Y);
        return;
    }
    let (focus, angle) = if review.orchard {
        let pos = sim.battle().unwrap().unit(UnitId(1)).unwrap().pos();
        (
            sim.storey().centre(pos),
            -0.58 + (review.frame as f32 - 90.) * 3.28 / 120.,
        )
    } else {
        // The scout has turned away. Lift fog on the subject for this
        // inspection camera only. Never change its simulated visibility.
        let mut focus = Vec3::new(11.5, 0.64, 13.5);
        for (unit, pose, mut shown) in &mut actors {
            if unit.0 == UnitId(sim::windows::WINDOW_UNIT_BASE + 5) {
                *shown = Visibility::Inherited;
                focus = pose.translation + Vec3::Y * 0.04;
            }
        }
        (focus, 0.42)
    };
    let offset = Vec3::new(angle.sin(), 0.26, angle.cos()) * 1.44;
    **camera = Transform::from_translation(focus + offset).looking_at(focus, Vec3::Y);
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut review: ResMut<Review>,
    mut commands: Commands,
    canvas: Option<Res<Canvas>>,
    mut sim: ResMut<BattleSim>,
    mut target: ResMut<CameraTarget>,
    window: Single<&Window>,
    mut last: Local<Option<Instant>>,
    mut samples: Local<Vec<f64>>,
    mut exit: MessageWriter<AppExit>,
) {
    review.frame += 1;
    let frame = review.frame;
    if review.timing {
        let now = Instant::now();
        let prev = last.replace(now);
        if frame > 90 {
            samples.push(now.duration_since(prev.unwrap()).as_secs_f64() * 1000.);
        }
        if (210..330).contains(&frame) {
            target.rig.rotate(std::f32::consts::TAU / 120.);
        }
        if frame == 330 {
            println!(
                "pixels,{},{}",
                window.physical_width(),
                window.physical_height()
            );
            for (i, ms) in samples.iter().enumerate() {
                let view = if i < 120 { "deployment" } else { "orbit" };
                println!("sample,{view},{ms:.4}");
            }
            exit.write(AppExit::Success);
        }
        return;
    }
    if !review.orchard && review.portrait.is_none() {
        if frame == 78 {
            // All-round units take their heading from the gameplay rig.
            target.rig.rotate(std::f32::consts::PI);
        }
        let mut send = |order| {
            sim.send(order);
            assert_eq!(sim.refusal(), None);
        };
        match frame {
            112 => {
                for _ in 0..2 {
                    send(Command::AttackPart {
                        unit: UnitId(1),
                        at: WATER_MAIN_AT,
                    });
                }
            }
            145 => {
                for _ in 0..2 {
                    send(Command::EndTurn);
                }
            }
            _ => {}
        }
        if frame == 210 {
            assert!(
                sim.battle()
                    .unwrap()
                    .unit(UnitId(sim::windows::WINDOW_UNIT_BASE + 5))
                    .is_some()
            );
        }
    }
    let capture = if review.portrait.is_some() && frame == 75 {
        true
    } else if review.film {
        (90..210).contains(&frame) && frame.is_multiple_of(2)
    } else if review.orchard || review.portrait.is_some() {
        matches!(frame, 75 | 90 | 120 | 150 | 180)
    } else {
        matches!(frame, 75 | 105 | 150 | 158 | 168 | 190 | 208)
    };
    if capture {
        shoot(
            &mut commands,
            &canvas.unwrap().0,
            &review.prefix,
            &format!("{frame:03}"),
        );
    }
    if frame == 228 {
        exit.write(AppExit::Success);
    }
}
