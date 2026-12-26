//! Compare the six numbered uniforms from both sides at gameplay scale.
//! cargo run --example field_art -- <output-directory> [rescue|walk|civilian|reload|contact|staff|equipment] [--reverse|--profile|--detail] [--frames]
//! For the cast review use `cast` with orchard, witness, aperture or hollow.
#[path = "field_art/cast.rs"]
mod cast;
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
    yaw: f32,
    frames: bool,
    detail: bool,
    tick: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Uniforms,
    Equipment,
    Reload,
    Contact,
    Staff,
    Rescue,
    Walk,
    Civilian,
}

const PATIENT: CivilianId = CivilianId(1);

fn showcase(mode: Scene) -> SimState {
    use sim::equipment::{Belt, MainWeapon};
    use sim::{prototype_map::*, sites::*};
    let at = |x, y| GridPos { x, y, z: 0 };
    let unit = UnitId(1);
    let target = UnitId(2);
    let lead = Unit::with_facing(unit, Side::Squad, at(11, 12), 10, 20, Facing::South)
        .with_loadout(Loadout {
            main: MainWeapon::CellCarbine,
            belt: [Belt::SpareCell, Belt::None],
            secondary: if mode == Scene::Contact {
                Secondary::Knife
            } else {
                Secondary::SedativePistol
            },
            ..default()
        });
    if mode == Scene::Staff {
        let staff = [
            POWER_UTILITY,
            CAISSON,
            WATER_MONOPOLY,
            SENATE,
            RESERVE,
            SKYWARD,
            PAX,
            BIOTECH_HOUSE,
            PANORAMA,
        ]
        .into_iter()
        .zip(0u16..)
        .map(|(f, i)| {
            Civilian::new(
                CivilianId(i + 1),
                at(11 + i / 3, 13 + i % 3),
                Affiliation::Faction(f),
            )
        })
        .collect();
        let battle = Battle::with_civilians(
            vec![lead, Unit::new(target, Side::Enemy, at(17, 13), 10, 1)],
            staff,
        );
        return SimState::mission(prototype_map(), 3, battle, 0);
    }
    let close = mode == Scene::Contact;
    let other = Unit::with_facing(
        target,
        Side::Enemy,
        at(11, if close { 13 } else { 14 }),
        if close { 1 } else { 10 },
        1,
        Facing::North,
    );
    let battle = Battle::new(vec![lead, other]);
    let order = if close {
        Command::Attack { unit, target }
    } else {
        Command::Shoot { unit, target }
    };
    (1..100)
        .find_map(|seed| {
            let start = SimState::mission(prototype_map(), seed, battle.clone(), 0);
            let events = sim::events::apply_with_events(
                &mut start.clone(),
                &sim::replay::Command::Battle(order),
            )
            .ok()?;
            events
                .iter()
                .any(|e| matches!(e, sim::events::Event::Hit { .. }))
                .then_some(start)
        })
        .expect("a seed for contact")
}

fn scene(mode: Scene) -> SimState {
    if matches!(mode, Scene::Contact | Scene::Reload | Scene::Staff) {
        return showcase(mode);
    }
    let rescue = !matches!(mode, Scene::Uniforms | Scene::Equipment);
    use Armour::{BulwarkPlate, Plate, SealedSuit, Vest, WatchersCoat};
    let mut units = Vec::new();
    for (i, (armour, backpack)) in [
        (Vest, Backpack::MedicalPack),
        (Armour::None, Backpack::None),
        (SealedSuit, Backpack::SpotterDrone),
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
                helmet: sim::equipment::Helmet::ALL[i],
                main: {
                    use sim::equipment::MainWeapon::*;
                    [
                        Carbine,
                        MarksmanRifle,
                        CellCarbine,
                        Shotgun,
                        HeavyGun,
                        GarrisonRifle,
                    ][i]
                },
                secondary: [
                    Secondary::Knife,
                    Secondary::Baton,
                    Secondary::Pistol,
                    Secondary::Hammer,
                    Secondary::RiotShield,
                    Secondary::Loudhailer,
                ][i],
                belt: [
                    sim::equipment::Belt::SteamCanister,
                    sim::equipment::Belt::None,
                ],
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
    if options.first().is_some_and(|a| a == "cast") {
        cast::run(out, &options[1..]);
        return;
    }
    let mode = options
        .iter()
        .find(|a| !a.starts_with("--"))
        .map_or("uniforms", String::as_str);
    let scenario = match mode {
        "equipment" => Scene::Equipment,
        "reload" => Scene::Reload,
        "contact" => Scene::Contact,
        "staff" => Scene::Staff,
        "walk" => Scene::Walk,
        "rescue" => Scene::Rescue,
        "uniforms" => Scene::Uniforms,
        "civilian" => Scene::Civilian,
        _ => panic!("unknown field art scene {mode}"),
    };
    let detail = options.iter().any(|a| a == "--detail");
    let (angle, yaw) = if detail {
        ("-detail", 0.)
    } else if options.iter().any(|a| a == "--profile") {
        ("-profile", -std::f32::consts::FRAC_PI_2)
    } else if options.iter().any(|a| a == "--reverse") {
        ("-reverse", 0.)
    } else {
        ("", std::f32::consts::PI)
    };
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
            prefix: format!("{out}/{mode}{angle}"),
            scene: scenario,
            tick: 0,
            detail,
            yaw,
            frames: options.iter().any(|a| a == "--frames"),
        })
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .add_systems(PostStartup, off_screen)
        .add_systems(
            PostUpdate,
            detail_camera.before(TransformSystems::Propagate),
        )
        .run();
}

// Frame the actual equipped figure after deployment, without moving the unit.
fn detail_camera(
    out: Res<Out>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    actors: Query<(&megacity_tactics::battle_view::UnitMarker, &Transform), Without<Camera3d>>,
    mut ui: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
) {
    if out.tick < 100 {
        return;
    }
    let (id, center, offset) = match out.scene {
        Scene::Equipment => (
            1 + ((out.tick - 100) / 20).min(5) as u16,
            Vec3::new(0.22, 0.12, 0.),
            Vec3::new(0.12, 0.08, 0.59),
        ),
        Scene::Reload if out.detail => (1, Vec3::new(0., 0.07, 0.28), Vec3::new(-1.11, 0.19, 0.32)),
        Scene::Contact if out.detail => (1, Vec3::new(0., 0., 0.49), Vec3::new(-1.54, 0.28, 0.28)),
        _ => return,
    };
    // The HUD and health rows still use the tactical projection. Only the
    // inspection views hide them, after the unaltered deployment captures.
    for mut shown in &mut ui {
        *shown = Visibility::Hidden;
    }
    if let Some((_, actor)) = actors.iter().find(|(m, _)| m.0 == UnitId(id)) {
        let focus = actor.translation + center;
        **camera = Transform::from_translation(focus + offset).looking_at(focus, Vec3::Y);
    }
}

fn drive(
    mut commands: Commands,
    mut out: ResMut<Out>,
    canvas: Res<Canvas>,
    mut camera: ResMut<CameraTarget>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    out.tick += 1;
    let frame = &out.tick;
    let (unit, target) = (UnitId(1), UnitId(2));
    let mut send = |order| {
        sim.send(order);
        assert_eq!(sim.refusal(), None, "{order:?}");
    };
    let rescue = out.scene != Scene::Uniforms;
    let walk = matches!(out.scene, Scene::Walk | Scene::Civilian);
    let sequence = out.frames && (114..=291).contains(frame) && frame.is_multiple_of(3);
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
    if out.scene == Scene::Equipment && *frame >= 100 {
        if *frame == 230 {
            exit.write(AppExit::Success);
        }
        if (110..=210).contains(frame) && (*frame - 110).is_multiple_of(20) {
            shoot(
                &mut commands,
                &canvas.0,
                &out.prefix,
                &format!("{}", 1 + (*frame - 110) / 20),
            );
        }
        return;
    }
    match *frame {
        60 => capture("1-play"),
        61 => camera.rig.zoom(-20.),
        90 => capture("2-near"),
        91 => {
            camera.rig.rotate(out.yaw);
            camera.rig.zoom(1.);
        }
        120 => capture("3-front"),
        121 if out.scene == Scene::Reload => send(Command::Shoot { unit, target }),
        121 if out.scene == Scene::Contact => send(Command::Attack { unit, target }),
        184 if out.scene == Scene::Reload => send(Command::Reload { unit }),
        143 if out.scene == Scene::Reload => capture("4-shot"),
        145 if out.scene == Scene::Contact => capture("4-contact"),
        205 if out.scene == Scene::Reload => capture("5-reload"),
        300 => {
            exit.write(AppExit::Success);
        }
        _ if matches!(out.scene, Scene::Staff | Scene::Reload | Scene::Contact) => {}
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
