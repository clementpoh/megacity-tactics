//! Renders the equipment sheet, or the gear in a fight, to check the layout by eye:
//!   cargo run -p megacity-tactics --example loadout_scene -- <output-dir> [city|battle] [width height scale]

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use sim::battle::{Battle, Command, Side, Unit};
use sim::equipment::{Armour, Loadout, MainWeapon, Secondary};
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

/// Two agents with different gear facing an armed enemy in the street.
fn scene() -> SimState {
    let agent = |id, y, armour, secondary| {
        Unit::with_facing(UnitId(id), Side::Squad, at(8, y), 10, 20, Facing::East).with_loadout(
            Loadout {
                main: MainWeapon::Carbine,
                secondary,
                armour,
            },
        )
    };
    let enemy = |id, x, y| {
        Unit::with_facing(UnitId(id), Side::Enemy, at(x, y), 8, 1, Facing::West)
            .with_weapon(sim::ranged::PISTOL)
    };
    let units = vec![
        agent(1, 13, Armour::Plate, Secondary::SuppressedPistol),
        agent(2, 14, Armour::Vest, Secondary::Knife),
        enemy(11, 12, 13),
        enemy(12, 22, 1),
    ];
    SimState::mission(prototype_map(), 3, Battle::new(units), 0)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let city = args.next().is_none_or(|mode| mode == "city");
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
        state: if city { prototype_state() } else { scene() },
        enemy_delay: std::time::Duration::from_millis(100),
    })
    .insert_resource(Out(out));
    if city {
        let save = std::env::temp_dir().join(format!("loadout-scene-{}.json", std::process::id()));
        app.add_plugins(megacity_tactics::results::ResultsPlugin)
            .add_plugins(megacity_tactics::city::CityPlugin);
        megacity_tactics::saves::install(&mut app, save).expect("a new campaign");
        app.add_systems(PreUpdate, drive_city.after(bevy::input::InputSystems));
    } else {
        app.add_systems(PreUpdate, drive_battle.after(bevy::input::InputSystems));
    }
    app.run();
}

/// Press one key every few frames, then take a picture where a step asks for one.
fn play(
    frame: u32,
    steps: &[(KeyCode, Option<&str>)],
    keys: &mut ButtonInput<KeyCode>,
    commands: &mut Commands,
    out: &str,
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
                    .spawn(Screenshot::primary_window())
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
    out: Res<Out>,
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
    ];
    if play(*frame, &steps, &mut keys, &mut commands, &out.0) {
        exit.write(AppExit::Success);
    }
}

fn drive_battle(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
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
    if play(*frame, &steps, &mut keys, &mut commands, &out.0) {
        exit.write(AppExit::Success);
    }
}
