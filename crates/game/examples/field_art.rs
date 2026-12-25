//! Compare the six numbered uniforms from both sides at gameplay scale.
//! cargo run --example field_art -- <output-directory> [rescue|walk|civilian] [--reverse] [--frames]
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::camera::CameraTarget;
use sim::battle::{Battle, Command, Side, Unit};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::equipment::{Armour, Backpack, Loadout, Secondary};
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::prototype_map::prototype_map;
use sim::replay::SimState;
use sim::turn::UnitId;

#[derive(Resource)]
struct Out {
    prefix: String,
    scene: Scene,
    reverse: bool,
    frames: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Uniforms,
    Rescue,
    Walk,
    Civilian,
}

const PATIENT: CivilianId = CivilianId(1);

fn scene(mode: Scene) -> SimState {
    let rescue = mode != Scene::Uniforms;
    use Armour::{BulwarkPlate, Plate, SealedSuit, Vest, WatchersCoat};
    let mut units = Vec::new();
    for (i, (armour, backpack)) in [
        (Vest, Backpack::MedicalPack),
        (Armour::None, Backpack::None),
        (SealedSuit, Backpack::None),
        (Plate, Backpack::Jammer),
        (BulwarkPlate, Backpack::None),
        (WatchersCoat, Backpack::None),
    ]
    .into_iter()
    .enumerate()
    {
        let at = GridPos {
            x: 11 + (i as u16 / 3) * 2,
            y: 12 + i as u16 % 3,
            z: 0,
        };
        units.push(
            Unit::with_facing(
                UnitId(i as u16 + 1),
                Side::Squad,
                at,
                if rescue && i == 1 { 1 } else { 10 },
                20 - i as u8,
                Facing::East,
            )
            .with_loadout(Loadout {
                armour,
                backpack,
                ..Default::default()
            }),
        );
    }
    let other = UnitId(11);
    let at = GridPos { x: 10, y: 13, z: 0 };
    let (battle, order) = if mode == Scene::Civilian {
        let patient = Civilian::new(PATIENT, units.remove(1).pos(), Affiliation::Public);
        units.push(
            Unit::new(other, Side::Squad, at, 8, 30).with_loadout(Loadout {
                secondary: Secondary::Baton,
                ..default()
            }),
        );
        units.push(Unit::new(
            UnitId(12),
            Side::Enemy,
            GridPos { x: 17, y: 13, z: 0 },
            8,
            1,
        ));
        (
            Battle::with_civilians(units, vec![patient]),
            Command::SubdueCivilian {
                unit: other,
                civilian: PATIENT,
            },
        )
    } else {
        units.push(Unit::new(other, Side::Enemy, at, 8, 30));
        (
            Battle::new(units),
            Command::Attack {
                unit: other,
                target: UnitId(2),
            },
        )
    };
    let mut state = SimState::mission(prototype_map(), 3, battle, 0).with_extraction(None);
    sim::replay::apply_with_roll(&mut state, &sim::replay::Command::Battle(order), Some(true))
        .unwrap();
    sim::replay::apply(&mut state, &sim::replay::Command::Battle(Command::EndTurn)).unwrap();
    state
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let options: Vec<_> = args.collect();
    let mode = options
        .iter()
        .find(|a| !a.starts_with("--"))
        .map_or("uniforms", String::as_str);
    let scenario = match mode {
        "walk" => Scene::Walk,
        "rescue" => Scene::Rescue,
        "uniforms" => Scene::Uniforms,
        "civilian" => Scene::Civilian,
        _ => panic!("unknown field art scene {mode}"),
    };
    let reverse = options.iter().any(|a| a == "--reverse");
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: (12., 13.),
        })
        .add_plugins(BattlePlugin {
            state: scene(scenario),
            enemy_delay: std::time::Duration::from_millis(100),
        })
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ))
        .insert_resource(Out {
            prefix: format!("{out}/{mode}{}", if reverse { "-reverse" } else { "" }),
            scene: scenario,
            reverse,
            frames: options.iter().any(|a| a == "--frames"),
        })
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .add_systems(PostStartup, off_screen)
        .run();
}

fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    canvas: Res<Canvas>,
    mut camera: ResMut<CameraTarget>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let (unit, target) = (UnitId(1), UnitId(2));
    let mut send = |order| {
        sim.send(order);
        assert_eq!(sim.refusal(), None, "{order:?}");
    };
    let rescue = out.scene != Scene::Uniforms;
    let walk = matches!(out.scene, Scene::Walk | Scene::Civilian);
    let sequence = out.frames && (114..=291).contains(&*frame) && frame.is_multiple_of(3);
    if sequence {
        shoot(
            &mut commands,
            &canvas.0,
            &out.prefix,
            &format!("frame-{:03}", *frame),
        );
    }
    let mut capture = |key| {
        if !out.frames {
            shoot(&mut commands, &canvas.0, &out.prefix, key);
        }
    };
    match *frame {
        60 => capture("1-play"),
        61 => camera.rig.zoom(-20.),
        90 => capture("2-near"),
        91 => {
            if !out.reverse {
                camera.rig.rotate(std::f32::consts::PI);
            }
            camera.rig.zoom(1.);
        }
        120 => capture("3-front"),
        121 if out.scene == Scene::Civilian => send(Command::CarryCivilian {
            unit,
            civilian: PATIENT,
        }),
        121 if walk => send(Command::CarryAgent { unit, target }),
        121 if rescue => send(Command::Stabilise { unit, target }),
        121 => send(Command::Heal { unit, target }),
        145 if walk => capture("4-lift"),
        145 => capture("4-treat"),
        180 if walk => send(Command::Move {
            unit,
            to: GridPos { x: 12, y: 12, z: 0 },
        }),
        180 if rescue => send(Command::CarryAgent { unit, target }),
        180 => send(Command::Throw {
            unit,
            at: GridPos { x: 11, y: 16, z: 0 },
        }),
        190 if !rescue => capture("5-throw"),
        201 if !rescue => capture("6-release"),
        225 if !rescue => capture("7-rest"),
        186 if walk => capture("5-step"),
        200 if rescue && !walk => capture("5-lift"),
        230 if rescue => capture("6-carry"),
        240 if out.scene == Scene::Civilian => send(Command::SetDownCivilian {
            unit,
            to: GridPos { x: 12, y: 13, z: 0 },
        }),
        240 if rescue => send(Command::SetDownAgent {
            unit,
            to: GridPos {
                x: if walk { 12 } else { 11 },
                y: 13,
                z: 0,
            },
        }),
        260 if rescue => capture("7-lower"),
        290 if rescue => capture("8-rest"),
        300 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn shoot(commands: &mut Commands, canvas: &Handle<Image>, out: &str, name: &str) {
    commands
        .spawn(Screenshot::image(canvas.clone()))
        .observe(save_to_disk(format!("{out}-{name}.png")));
}

/// Draw to an image, so the pictures come out even while the screen is locked.
fn off_screen(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
    window: Single<&Window>,
) {
    let size = window.physical_size();
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.insert_resource(Canvas(handle.clone()));
    commands
        .entity(*camera)
        .insert((RenderTarget::Image(handle.into()), IsDefaultUiCamera));
}

#[derive(Resource)]
struct Canvas(Handle<Image>);
