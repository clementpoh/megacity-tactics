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
    timing: bool,
    film: bool,
    frame: u32,
}

pub(super) fn run(out: String, args: &[String]) {
    let key = args.first().expect("cast orchard|witness|aperture|hollow");
    let seed = match key.as_str() {
        "orchard" | "witness" => 0,
        "aperture" => 1,
        "hollow" => 2,
        _ => panic!("unknown cast scene {key}"),
    };
    let orchard = key == "orchard";
    let timing = args.iter().any(|a| a == "--time");
    let film = args.iter().any(|a| a == "--film");
    assert!(!timing || orchard && !film);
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
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            resolution: WindowResolution::new(1280, 720),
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
        app.add_systems(PostStartup, off_screen)
            .add_systems(PostUpdate, portrait.before(TransformSystems::Propagate));
    }
    app.run();
}

// Inspect the mesh at eye level only after the ordinary deployment capture.
fn portrait(
    review: Res<Review>,
    sim: Res<BattleSim>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut actors: Query<(&UnitMarker, &Transform, &mut Visibility), Without<Camera3d>>,
) {
    if review.frame < 90 {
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
    if !review.orchard {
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
    let capture = if review.film {
        (90..210).contains(&frame) && frame.is_multiple_of(2)
    } else if review.orchard {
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
