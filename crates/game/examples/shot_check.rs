//! Renders the prototype battle after the squad's second unit fires at the enemy it can see
//! from the start, so the frame shows the shot and the log shows its line.
//!   cargo run -p megacity-tactics --example shot_check -- <output-dir> [cover|watch|stoker|stoker-large|bulwark|vatborn|borer|husk|murmuration|office]
//! Append `walk` after bulwark or stoker-large to capture a moving creature,
//! one frame per file. Disable the Stoker organ first so steam cannot hide it.
//! Append `actions` to capture plate deflection and collapse, or a live breach and vent.
//! Use `vatborn dodge` to evade the swing, or `vatborn haymaker` to step back a tile and wait for a charged strike.
//! `borer` captures every fourth frame as the creature digs through a wall and comes at the squad.
//! `husk` and `murmuration` capture every eighth frame as the squad shoots at them.
//! Use `stoker-large defeat` for the disabled Stoker’s final collapse.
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

#[derive(Resource)]
enum CreatureCapture {
    Bulwark,
    Stoker,
    Deflect,
    Vent,
    Defeat,
    Vatborn,
    Haymaker { dodge: bool },
    Borer,
    Husk,
    Murmuration,
}

impl CreatureCapture {
    fn drive(&self, frame: u32, sim: &mut BattleSim, keys: &mut ButtonInput<KeyCode>) {
        let id = UnitId(10);
        match (self, frame) {
            (Self::Bulwark | Self::Deflect, 1) => {
                sim.launch_study(megacity_tactics::playtest::Study::Bulwark)
            }
            (Self::Vatborn | Self::Haymaker { .. }, 1) => {
                sim.launch_study(megacity_tactics::playtest::Study::Vatborn)
            }
            (Self::Borer, 1) => sim.launch_study(megacity_tactics::playtest::Study::Borer),
            (Self::Borer, 24 | 30 | 100 | 106 | 176 | 182) => keys.press(KeyCode::Space),
            (Self::Borer, _) => {}
            (Self::Husk, 1) => sim.launch_study(megacity_tactics::playtest::Study::Husk),
            (Self::Murmuration, 1) => {
                sim.launch_study(megacity_tactics::playtest::Study::Murmuration)
            }
            (Self::Husk | Self::Murmuration, 24..) if frame.is_multiple_of(40) => {
                let grid = sim.state().grid();
                let Some(b) = sim.battle().filter(|b| b.outcome().is_none()) else {
                    return;
                };
                let Some(unit) = b.active().filter(|&u| {
                    b.unit(u)
                        .is_some_and(|u| u.side() == sim::battle::Side::Squad)
                }) else {
                    return;
                };
                let order = b
                    .units()
                    .filter(|t| t.side() == sim::battle::Side::Enemy && !t.is_shell())
                    .map(|t| Command::Shoot {
                        unit,
                        target: t.id(),
                    })
                    .find(|&shot| b.check(grid, shot).is_ok());
                sim.send(order.unwrap_or(Command::EndTurn));
            }
            (Self::Husk | Self::Murmuration, _) => {}
            (Self::Haymaker { .. }, 14) => sim.send(Command::Move {
                unit: UnitId(1),
                to: sim::grid::GridPos { x: 3, y: 5, z: 0 },
            }),
            (Self::Vatborn | Self::Haymaker { .. }, 24 | 30)
            | (Self::Haymaker { .. }, 120 | 126) => keys.press(KeyCode::Space),
            (Self::Haymaker { dodge: true }, 106) => sim.send(Command::Move {
                unit: UnitId(1),
                to: sim::grid::GridPos { x: 3, y: 4, z: 0 },
            }),
            (Self::Haymaker { .. }, _) => {}
            (Self::Vatborn, 128 | 153) => sim.send(Command::Shoot {
                unit: UnitId(1),
                target: id,
            }),
            (Self::Vatborn, _) => {}
            (_, 1) => sim.launch_large_stoker(),
            (Self::Deflect, 14) => sim.send(Command::AimedShot {
                unit: UnitId(1),
                target: id,
            }),
            (Self::Deflect, 44) => sim.restart(),
            (Self::Deflect, 55 | 85) => sim.send(Command::TerrainShot {
                unit: UnitId(1),
                at: sim::grid::GridPos {
                    x: if frame == 55 { 7 } else { 5 },
                    y: 3,
                    z: 0,
                },
            }),
            (Self::Deflect, _) => {}
            (_, 14 | 60) | (Self::Defeat, 178) => keys.press(KeyCode::Space),
            (Self::Stoker | Self::Defeat, 18) => keys.press(KeyCode::KeyQ),
            (Self::Stoker | Self::Defeat, 23) => sim.send(Command::AimedShot {
                unit: UnitId(2),
                target: id,
            }),
            (Self::Defeat, 97 | 124 | 151 | 181) => sim.send(Command::Shoot {
                unit: if frame == 181 { UnitId(2) } else { UnitId(1) },
                target: id,
            }),
            _ => {}
        }
        assert!(
            sim.refusal().is_none(),
            "frame {frame}: {:?}",
            sim.refusal()
        );
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let watch = std::env::args().nth(2).as_deref() == Some("watch");
    let cover = watch || std::env::args().nth(2).as_deref() == Some("cover");
    let state = if std::env::args().nth(2).as_deref() == Some("bulwark") {
        sim::battle::bulwark_study()
    } else if std::env::args().nth(2).as_deref() == Some("stoker-large") {
        sim::battle::large_stoker_study()
    } else if std::env::args().nth(2).as_deref() == Some("stoker") {
        sim::battle::stoker_study()
    } else if std::env::args().nth(2).as_deref() == Some("office") {
        sim::office::mission(sim::office::SEED)
    } else if std::env::args().nth(2).as_deref() == Some("vatborn") {
        sim::battle::vatborn_study()
    } else if std::env::args().nth(2).as_deref() == Some("borer") {
        sim::battle::borer_study()
    } else if std::env::args().nth(2).as_deref() == Some("husk") {
        sim::battle::husk_study()
    } else if std::env::args().nth(2).as_deref() == Some("murmuration") {
        sim::battle::murmuration_study()
    } else if cover {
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
    let mut app = App::new();
    if std::env::args().nth(2).as_deref() == Some("vatborn") {
        app.insert_resource(match std::env::args().nth(3).as_deref() {
            Some("dodge") => CreatureCapture::Haymaker { dodge: true },
            Some("haymaker") => CreatureCapture::Haymaker { dodge: false },
            _ => CreatureCapture::Vatborn,
        });
    } else if std::env::args().nth(2).as_deref() == Some("borer") {
        app.insert_resource(CreatureCapture::Borer);
    } else if std::env::args().nth(2).as_deref() == Some("husk") {
        app.insert_resource(CreatureCapture::Husk);
    } else if std::env::args().nth(2).as_deref() == Some("murmuration") {
        app.insert_resource(CreatureCapture::Murmuration);
    } else if let Some(mode) = std::env::args().nth(3) {
        app.insert_resource(match (std::env::args().nth(2).as_deref(), mode.as_str()) {
            (Some("bulwark"), "walk") => CreatureCapture::Bulwark,
            (Some("stoker-large"), "walk") => CreatureCapture::Stoker,
            (Some("bulwark"), "actions") => CreatureCapture::Deflect,
            (Some("stoker-large"), "actions") => CreatureCapture::Vent,
            (Some("stoker-large"), "defeat") => CreatureCapture::Defeat,
            _ => panic!(
                "expected bulwark or stoker-large with walk or actions, or stoker-large defeat"
            ),
        });
    }
    app.add_plugins(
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
    (mut frame, out, capture): (Local<u32>, Res<Out>, Option<Res<CreatureCapture>>),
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
    if let Some(study) = capture {
        keys.reset_all();
        mouse.reset_all();
        study.drive(*frame, &mut sim, &mut keys);
        let (name, frames) = match *study {
            CreatureCapture::Vatborn => ("vatborn", 12..=188),
            CreatureCapture::Haymaker { dodge } => {
                (if dodge { "dodge" } else { "haymaker" }, 12..=188)
            }
            CreatureCapture::Borer => ("borer", 12..=252),
            CreatureCapture::Husk => ("husk", 16..=640),
            CreatureCapture::Murmuration => ("murmuration", 16..=640),
            CreatureCapture::Defeat => ("defeat", 179..=220),
            CreatureCapture::Deflect | CreatureCapture::Vent => ("actions", 12..=124),
            _ => ("walk", 12..=124),
        };
        let every = match name {
            "borer" => 4,
            "husk" | "murmuration" => 8,
            _ => 1,
        };
        if frames.contains(&*frame)
            && *frame % every == 0
            && let RenderTarget::Image(image) = camera.2
        {
            commands
                .spawn(Screenshot::image(image.handle.clone()))
                .observe(save_to_disk(format!("{}/{name}-{:03}.png", out.0, *frame)));
        }
        if *frame == frames.end() + 11 {
            let id = UnitId(10);
            if matches!(
                *study,
                CreatureCapture::Deflect
                    | CreatureCapture::Defeat
                    | CreatureCapture::Vatborn
                    | CreatureCapture::Murmuration
            ) {
                assert_eq!(
                    sim.battle().unwrap().outcome(),
                    Some(sim::battle::Outcome::SquadWon)
                );
            } else {
                assert_ne!(
                    sim.start().battle().unwrap().unit(id).unwrap().pos(),
                    sim.battle().unwrap().unit(id).unwrap().pos()
                );
            }
            exit.write(AppExit::Success);
        }
        return;
    }
    if sim.start().battle().is_some_and(|b| b.raid().is_some()) {
        keys.reset_all();
        match *frame {
            1 => sim.launch_study(megacity_tactics::playtest::Study::Office),
            // Follow the captive, then let two rounds pass without an answer.
            44 | 170 => keys.press(KeyCode::KeyO),
            110..=150 if *frame % 10 == 0 => keys.press(KeyCode::Space),
            40 | 100 | 160 | 200 => {
                if let RenderTarget::Image(image) = camera.2 {
                    commands
                        .spawn(Screenshot::image(image.handle.clone()))
                        .observe(save_to_disk(format!("{}/office-{}.png", out.0, *frame)));
                }
            }
            212 => {
                exit.write(AppExit::Success);
            }
            _ => {}
        }
        return;
    }
    if sim.start().battle().is_some_and(|b| {
        b.units()
            .any(|u| u.kind() == sim::battle::UnitKind::Bulwark)
    }) {
        keys.reset_all();
        mouse.reset_all();
        if (132..=202).contains(&*frame) {
            keys.press(KeyCode::ShiftLeft);
            let at = sim::grid::GridPos {
                x: if *frame < 163 { 7 } else { 5 },
                y: 3,
                z: 0,
            };
            let point = sim.storey().centre(at);
            window.set_cursor_position(camera.0.world_to_viewport(camera.1, point).ok());
        }
        match *frame {
            1 => sim.launch_study(megacity_tactics::playtest::Study::Bulwark),
            45 | 87 => keys.press(KeyCode::Tab),
            64 => keys.press(KeyCode::Escape),
            69 => keys.press(KeyCode::Space),
            38 | 58 | 100 | 146 | 192 => {
                if let RenderTarget::Image(image) = camera.2 {
                    commands
                        .spawn(Screenshot::image(image.handle.clone()))
                        .observe(save_to_disk(format!("{}/bulwark-{}.png", out.0, *frame)));
                }
            }
            115 => {
                assert_eq!(sim.battle().unwrap().active(), Some(UnitId(2)));
                sim.restart();
            }
            150 | 198 => mouse.press(MouseButton::Left),
            220 => {
                assert_eq!(
                    sim.battle().unwrap().outcome(),
                    Some(sim::battle::Outcome::SquadWon),
                    "{:?}",
                    sim.log()
                );
                exit.write(AppExit::Success);
            }
            _ => {}
        }
        return;
    }
    if sim.start().battle().is_some_and(|b| {
        b.units()
            .any(|u| matches!(u.kind(), sim::battle::UnitKind::Stoker(_)))
    }) {
        if *frame == 1 {
            if std::env::args().nth(2).as_deref() == Some("stoker-large") {
                sim.launch_large_stoker();
            } else {
                sim.launch_stoker();
            }
        }
        keys.reset_all();
        mouse.reset_all();
        if *frame > 55 {
            let at = sim::grid::GridPos { x: 9, y: 5, z: 0 };
            let point = sim.storey().centre(at) + Vec3::Y * 0.61;
            window.set_cursor_position(camera.0.world_to_viewport(camera.1, point).ok());
        }
        match *frame {
            48 => keys.press(KeyCode::Space),
            52 => keys.press(KeyCode::KeyQ),
            56 => keys.press(KeyCode::Digit3),
            72 => mouse.press(MouseButton::Left),
            84 => keys.press(KeyCode::Enter),
            116 if std::env::args().nth(2).as_deref() == Some("stoker-large") => {
                keys.press(KeyCode::Space)
            }
            42 | 68 | 80 | 110 | 169 => {
                if let RenderTarget::Image(image) = camera.2 {
                    commands
                        .spawn(Screenshot::image(image.handle.clone()))
                        .observe(save_to_disk(format!("{}/stoker-{}.png", out.0, *frame)));
                }
            }
            125 if std::env::args().nth(2).as_deref() != Some("stoker-large") => {
                assert_eq!(
                    sim.battle().unwrap().unit(UnitId(10)).unwrap().kind(),
                    sim::battle::UnitKind::Stoker(sim::battle::HeatOrgan::Disabled)
                );
                exit.write(AppExit::Success);
            }
            186 => {
                let monster = sim.battle().unwrap().unit(UnitId(10)).unwrap();
                assert_eq!(
                    monster.kind(),
                    sim::battle::UnitKind::Stoker(sim::battle::HeatOrgan::Disabled)
                );
                assert!(monster.pos().x < 9);
                exit.write(AppExit::Success);
            }
            _ => {}
        }
        return;
    }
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
