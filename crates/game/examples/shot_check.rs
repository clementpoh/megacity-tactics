//! Renders the prototype battle after the squad's second unit fires at the enemy it can see
//! from the start, so the frame shows the shot and the log shows its line.
//!   cargo run -p megacity-tactics --example shot_check -- <output-dir> [cover|watch]
//! The optional Pump Street duel covers a blocked shot, stray risks and a direct map shot.

use bevy::camera::{RenderTarget, ShadowLodOrigin};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use sim::battle::Command;
use sim::grid::FactionId;
use sim::prototype_map::{prototype_map, prototype_mission, prototype_units};
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String, bool, bool);

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let watch = std::env::args().nth(2).as_deref() == Some("watch");
    let cover = watch || std::env::args().nth(2).as_deref() == Some("cover");
    let state = if cover {
        use sim::battle::{Battle, Side, Unit};
        use sim::ranged::CARBINE;
        let at = |x, y| sim::grid::GridPos { x, y, z: 0 };
        let battle = if watch {
            Battle::new(vec![
                Unit::with_facing(
                    UnitId(2),
                    Side::Squad,
                    at(9, 8),
                    10,
                    10,
                    sim::fog::Facing::East,
                )
                .with_weapon(CARBINE),
                Unit::new(UnitId(1), Side::Squad, at(11, 12), 10, 9).with_weapon(CARBINE),
                Unit::new(UnitId(13), Side::Enemy, at(13, 8), 8, 3),
                Unit::new(UnitId(14), Side::Enemy, at(9, 12), 8, 2),
            ])
        } else {
            Battle::new(vec![
                Unit::new(UnitId(1), Side::Squad, at(11, 12), 10, 10).with_weapon(CARBINE),
                Unit::new(UnitId(2), Side::Squad, at(10, 8), 10, 9).with_weapon(CARBINE),
                sim::silt::silt(UnitId(13), at(12, 10), 1),
                Unit::new(UnitId(14), Side::Enemy, at(9, 12), 8, 2),
            ])
        };
        sim::replay::SimState::mission(prototype_map(), 3, battle, 0)
    } else {
        prototype_mission(FactionId(1), 0, 0)
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    // Match physical HUD hit tests to the offscreen image on HiDPI displays.
                    primary_window: Some(Window {
                        resolution: bevy::window::WindowResolution::new(1280, 720)
                            .with_scale_factor_override(1.0),
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: megacity_tactics::asset_root().display().to_string(),
                    ..default()
                }),
        )
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: megacity_tactics::camera::start_focus(&prototype_units()),
        })
        .add_plugins(BattlePlugin {
            state,
            enemy_delay: std::time::Duration::ZERO,
        })
        .insert_resource(Out(out, cover, watch))
        .insert_resource(megacity_tactics::results::prototype_faction_names())
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(1. / 30.),
        ))
        .add_systems(PostStartup, setup)
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .run();
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
    window: Single<&Window>,
) {
    let mut image = Image::new_target_texture(
        window.width() as u32,
        window.height() as u32,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    commands.entity(*camera).insert((
        RenderTarget::Image(images.add(image).into()),
        IsDefaultUiCamera,
        ShadowLodOrigin,
    ));
}

/// Exercise the live picker and HUD without committing the forecast.
fn drive(
    (mut frame, out): (Local<u32>, Res<Out>),
    mut commands: Commands,
    mut sim: ResMut<BattleSim>,
    mut window: Single<&mut Window>,
    camera: Single<(&Camera, &GlobalTransform, &RenderTarget), With<Camera3d>>,
    (mut keys, mut mouse): (
        ResMut<ButtonInput<KeyCode>>,
        ResMut<ButtonInput<MouseButton>>,
    ),
    (mut target, mut exit): (
        ResMut<megacity_tactics::camera::CameraTarget>,
        MessageWriter<AppExit>,
    ),
) {
    *frame += 1;
    if *frame > 10 && *frame < 60 && sim.battle().and_then(|b| b.active()) != Some(UnitId(2)) {
        sim.send(Command::EndTurn);
    }
    if (15..60).contains(&*frame) {
        target.focus = if out.1 { (11., 10.) } else { (7.5, 6.5) };
        if *frame == 15 {
            if out.1 {
                target.rig.rotate(std::f32::consts::FRAC_PI_4);
                target.rig.zoom(-1.);
            } else {
                target.rig.rotate(std::f32::consts::FRAC_PI_2);
                target.rig.zoom(1.);
            }
        }
        let cell = if *frame < 38 {
            keys.press(KeyCode::AltLeft);
            if out.1 {
                sim::grid::GridPos { x: 11, y: 8, z: 0 }
            } else {
                sim::grid::GridPos { x: 4, y: 2, z: 0 }
            }
        } else if out.1 && *frame < 45 {
            keys.release(KeyCode::AltLeft);
            sim.battle().unwrap().unit(UnitId(14)).unwrap().pos()
        } else {
            keys.release(KeyCode::AltLeft);
            sim.battle().unwrap().unit(UnitId(13)).unwrap().pos()
        };
        let point = sim.storey().centre(cell).with_y(sim.storey().floor(cell.z));
        window.set_cursor_position(camera.0.world_to_viewport(camera.1, point).ok());
    }
    if out.1 {
        for (frame_no, key) in [
            (46, KeyCode::Digit1),
            (52, KeyCode::Digit3),
            (59, KeyCode::Digit2),
        ] {
            if *frame == frame_no {
                keys.press(key);
            } else {
                keys.release(key);
            }
        }
    }
    if out.2 && *frame >= 60 {
        window.set_cursor_position(None);
        if *frame == 73 {
            keys.press(KeyCode::KeyG);
        } else {
            keys.release(KeyCode::KeyG);
        }
        if *frame == 92 {
            keys.press(KeyCode::Space);
        } else {
            keys.release(KeyCode::Space);
        }
    } else if out.1 && (60..=110).contains(&*frame) {
        let at = sim::prototype_map::WATER_MAIN_AT;
        let point = sim.storey().centre(at).with_y(sim.storey().floor(at.z));
        window.set_cursor_position(camera.0.world_to_viewport(camera.1, point).ok());
        keys.press(KeyCode::ShiftLeft);
        if *frame == 75 || *frame == 110 {
            mouse.press(MouseButton::Left);
        } else {
            mouse.release(MouseButton::Left);
        }
    }
    let name = match *frame {
        36 => "sight",
        43 if out.1 => "blocked",
        50 if out.1 => "quick",
        57 => "aim",
        84 if out.2 => {
            assert!(sim.battle().unwrap().unit(UnitId(2)).unwrap().watching());
            "watch"
        }
        112 if out.2 => "reaction",
        114 if out.2 => "reaction_mid",
        116 if out.2 => "reaction_end",
        139 if out.2 => {
            assert!(
                sim.combat_log()
                    .all()
                    .iter()
                    .any(|line| line.starts_with("Guard ·"))
            );
            "after"
        }
        60 if !out.1 => {
            window.set_cursor_position(None);
            sim.send(Command::Shoot {
                unit: UnitId(2),
                target: UnitId(13),
            });
            return;
        }
        69 if out.1 => "part",
        71 if !out.1 => "shot_mid",
        86 if out.1 => "shot_mid",
        100 => "shot",
        111 if out.1 => {
            mouse.release(MouseButton::Left);
            keys.release(KeyCode::ShiftLeft);
            window.set_cursor_position(None);
            return;
        }
        139 if out.1 => {
            assert_eq!(
                sim.state()
                    .grid()
                    .get(sim::prototype_map::WATER_MAIN_AT)
                    .unwrap()
                    .kind,
                sim::grid::PartKind::Rubble
            );
            "flood"
        }
        160 => {
            exit.write(AppExit::Success);
            return;
        }
        _ => return,
    };
    let RenderTarget::Image(image) = camera.2 else {
        return;
    };
    commands
        .spawn(Screenshot::image(image.handle.clone()))
        .observe(save_to_disk(format!("{}/{name}.png", out.0)));
}
