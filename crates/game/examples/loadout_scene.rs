//! Renders the equipment sheet, or the gear in a fight, to check the layout by eye:
//!   cargo run -p megacity-tactics --example loadout_scene -- <output-dir> [city|battle|belt|drop] [width height scale]

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use sim::battle::{Battle, Command, Side, Unit};
use sim::equipment::{Armour, Belt, Loadout, MainWeapon, Secondary};
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::prototype_map::{prototype_map, prototype_state};
use sim::replay::SimState;
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// Two agents with different gear facing an armed enemy in the street. The first stands at
/// `lead`.
fn scene(lead: (u16, u16)) -> SimState {
    let agent = |id, (x, y), armour, secondary| {
        Unit::with_facing(UnitId(id), Side::Squad, at(x, y), 10, 20, Facing::East).with_loadout(
            Loadout {
                main: MainWeapon::Carbine,
                secondary,
                armour,
                belt: [Belt::SteamCanister, Belt::BreachingCharge],
            },
        )
    };
    let enemy = |id, x, y| {
        Unit::with_facing(UnitId(id), Side::Enemy, at(x, y), 8, 1, Facing::West)
            .with_weapon(sim::ranged::PISTOL)
    };
    let units = vec![
        agent(1, lead, Armour::Plate, Secondary::SuppressedPistol),
        agent(2, (8, 14), Armour::Vest, Secondary::Knife),
        enemy(11, 12, 13),
        enemy(12, 22, 1),
    ];
    SimState::mission(prototype_map(), 3, Battle::new(units), 0)
}

/// An agent beside an armed enemy who is nearly down.
fn dropped() -> SimState {
    let agent = |id, x, y, loadout| {
        Unit::with_facing(UnitId(id), Side::Squad, at(x, y), 10, 20, Facing::East)
            .with_loadout(loadout)
    };
    let units = vec![
        agent(1, 11, 13, Loadout::default()),
        agent(2, 8, 14, Loadout::default()),
        Unit::with_facing(UnitId(11), Side::Enemy, at(12, 13), 4, 1, Facing::West)
            .with_weapon(sim::ranged::MARKSMAN_RIFLE),
        Unit::with_facing(UnitId(12), Side::Enemy, at(22, 1), 8, 1, Facing::West),
    ];
    SimState::mission(prototype_map(), 3, Battle::new(units).with_salvage(), 0)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let mode = args.next().unwrap_or_else(|| "city".into());
    let city = mode == "city";
    let size: Vec<f32> = args.filter_map(|a| a.parse().ok()).collect();
    let [width, height, scale] = size.try_into().unwrap_or([1280., 720., 1.]);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new((width * scale) as u32, (height * scale) as u32)
                    .with_scale_factor_override(scale),
                ..default()
            }),
            ..default()
        }),
    )
    .add_plugins(MapViewPlugin {
        grid: prototype_map(),
        focus: (10.0, 13.0),
    })
    .add_plugins(BattlePlugin {
        state: match mode.as_str() {
            "city" => prototype_state(),
            "belt" => scene((10, 12)),
            "drop" => dropped(),
            _ => scene((8, 13)),
        },
        enemy_delay: std::time::Duration::from_millis(100),
    })
    .insert_resource(Out(out))
    .add_systems(PostStartup, off_screen);
    if city {
        let save = std::env::temp_dir().join(format!("loadout-scene-{}.json", std::process::id()));
        app.add_plugins(megacity_tactics::results::ResultsPlugin)
            .add_plugins(megacity_tactics::city::CityPlugin);
        megacity_tactics::saves::install(&mut app, save).expect("a new campaign");
        app.add_systems(PreUpdate, drive_city.after(bevy::input::InputSystems));
    } else if mode == "drop" {
        app.add_systems(PreUpdate, drive_drop.after(bevy::input::InputSystems));
    } else if mode == "belt" {
        app.add_systems(PreUpdate, drive_belt.after(bevy::input::InputSystems));
    } else {
        app.add_systems(PreUpdate, drive_battle.after(bevy::input::InputSystems));
    }
    app.run();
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

/// Press one key every few frames, then take a picture where a step asks for one.
fn play(
    frame: u32,
    steps: &[(KeyCode, Option<&str>)],
    keys: &mut ButtonInput<KeyCode>,
    commands: &mut Commands,
    (canvas, out): (&Handle<Image>, &str),
) -> bool {
    const START: u32 = 60;
    const STEP: u32 = 16;
    let Some(since) = frame.checked_sub(START) else {
        return false;
    };
    let Some(&(key, name)) = steps.get((since / STEP) as usize) else {
        return true;
    };
    match since % STEP {
        0 => keys.press(key),
        1 => keys.release(key),
        12 => {
            if let Some(name) = name {
                commands
                    .spawn(Screenshot::image(canvas.clone()))
                    .observe(save_to_disk(format!("{out}/{name}.png")));
            }
        }
        _ => {}
    }
    false
}

fn drive_city(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let steps = [
        (KeyB, None),
        // Back from the roster opens the applicant's file. Forward again is the first agent.
        (ArrowLeft, None),
        (ArrowRight, Some("1-file")),
        (KeyE, Some("2-standard-issue")),
        (Enter, None),
        (ArrowRight, Some("3-compare")),
        (Enter, None),
        (Escape, None),
        (ArrowDown, None),
        (Enter, Some("4-secondary")),
        (ArrowRight, Some("4-baton")),
        (Escape, None),
        (ArrowDown, None),
        (Enter, None),
        (ArrowRight, None),
        (Enter, None),
        (Escape, Some("5-chosen")),
        (ArrowRight, None),
        (Enter, None),
        (ArrowRight, None),
        (Enter, Some("6-none-left")),
        (Escape, None),
        (ArrowDown, None),
        (ArrowDown, None),
        (Enter, Some("7-belt-empty")),
        (ArrowRight, None),
        (ArrowRight, Some("8-charge")),
        (KeyP, None),
        (Enter, Some("9-bought")),
        (Escape, Some("10-belts")),
        // Back to the charge, and buy until the money runs out.
        (Enter, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, Some("11-no-funds")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

fn drive_battle(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    if *frame == 50 && sim.battle().is_some_and(|b| b.active() != Some(UnitId(1))) {
        sim.send(Command::EndTurn);
    }
    let steps = [
        (Tab, Some("1-targets")),
        (Digit4, Some("2-sidearm")),
        (Enter, None),
        (Space, None),
        (Space, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("3-after-fire")),
        (KeyL, Some("4-log")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Throw a canister, then set a charge on the gas line and wait for it.
#[allow(clippy::too_many_arguments)]
fn drive_belt(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut sim: ResMut<BattleSim>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    if *frame == 50 && sim.battle().is_some_and(|b| b.active() != Some(UnitId(1))) {
        sim.send(Command::EndTurn);
    }
    // F24 does nothing. It waits, or keeps the pointer still for a picture.
    let steps = [
        (F24, None),
        (F24, Some("1-throw-menu")),
        (ArrowDown, None),
        (F24, Some("2-throw")),
        (Enter, None),
        (F24, Some("3-steam")),
        (F24, None),
        (F24, Some("4-charge-menu")),
        (ArrowUp, Some("5-charge")),
        (Enter, None),
        (F24, Some("6-placed")),
        (Space, None),
        (Space, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (Space, None),
        (F24, Some("7-went-off")),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("8-after")),
    ];
    let step = frame.saturating_sub(60) / 16;
    let target = if step < 6 { at(14, 12) } else { at(10, 11) };
    let point = sim.storey().centre(target);
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if *frame == 65 || *frame == 60 + 16 * 6 + 5 {
        mouse.press(MouseButton::Right);
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Knock the enemy down for good, then swap guns with what they dropped.
#[allow(clippy::too_many_arguments)]
fn drive_drop(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut sim: ResMut<BattleSim>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    if *frame == 50 {
        if sim.battle().is_some_and(|b| b.active() != Some(UnitId(1))) {
            sim.send(Command::EndTurn);
        }
        sim.send(Command::Attack {
            unit: UnitId(1),
            target: UnitId(11),
        });
    }
    let steps = [
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("1-dropped")),
        (F24, Some("2-menu")),
        (ArrowDown, Some("3-take")),
        (Enter, None),
        (F24, Some("4-taken")),
        (KeyQ, None),
        (KeyQ, None),
        (KeyQ, None),
        (KeyQ, None),
        (F24, Some("5-behind")),
    ];
    let storey = sim.storey();
    let point = storey.centre(at(12, 13)).with_y(storey.floor(0));
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if *frame == 60 + 16 * 12 + 5 {
        mouse.press(MouseButton::Right);
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}
