//! Renders the office deck coming down when a charge takes out the landing that holds it, to
//! check the forecast, the hole and the debris by eye (ADR 0055):
//!   cargo run -p megacity-tactics --example collapse_scene -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::camera::CameraTarget;
use sim::battle::{Battle, Command, Side, Unit};
use sim::equipment::{Belt, Loadout};
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::prototype_map::prototype_map;
use sim::replay::SimState;
use sim::turn::UnitId;

const LANDING: GridPos = GridPos { x: 14, y: 8, z: 1 };

const FOCUS: (f32, f32) = (17., 6.5);
/// Frames that walk down the menu to the charge, one press at a time.
const CHARGE_STEPS: std::ops::Range<u32> = 36..36 + 2 * 3;

/// Beside the foot of the stairs.
const STREET: GridPos = GridPos { x: 13, y: 8, z: 0 };

#[derive(Resource)]
struct Out(String);

/// An agent with a charge beside the stairs, and two enemies further along the deck.
fn scene() -> SimState {
    let kit = Loadout {
        belt: [Belt::BreachingCharge, Belt::None],
        ..Loadout::default()
    };
    let enemy = |id, x, y| Unit::new(UnitId(id), Side::Enemy, GridPos { x, y, z: 1 }, 10, 1);
    let units = vec![
        Unit::with_facing(UnitId(1), Side::Squad, STREET, 10, 10, Facing::East).with_loadout(kit),
        enemy(11, 17, 6),
        enemy(12, 19, 7),
    ];
    SimState::mission(prototype_map(), 3, Battle::new(units), 0)
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(2560, 1440).with_scale_factor_override(2.),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: FOCUS,
        })
        .add_plugins(BattlePlugin {
            state: scene(),
            enemy_delay: std::time::Duration::from_millis(100),
        })
        .insert_resource(Out(out))
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .run();
}

fn drive(
    (mut frame, mut warm): (Local<u32>, Local<u32>),
    mut commands: Commands,
    out: Res<Out>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut camera: ResMut<CameraTarget>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    let unit = UnitId(1);
    let foot = GridPos { z: 0, ..LANDING };
    // The first frames come out blank while the shaders compile.
    if *warm < 40 {
        *warm += 1;
        camera.focus = FOCUS;
        return;
    }
    *frame += 1;
    match *frame {
        2 => camera.rig.zoom(-4.),
        // Up the stairs, seeing on the way what holds the deck.
        4 => {
            sim.send(Command::Move { unit, to: foot });
            sim.send(Command::Move { unit, to: LANDING });
        }
        5..=24 => camera.focus = FOCUS,
        25 => shoot(&mut commands, &out.0, "1-before"),
        // Enter puts the cursor on the agent, then opens the actions for the tile underfoot.
        28 | 32 => keys.press(KeyCode::Enter),
        29 | 33 => keys.release(KeyCode::Enter),
        n if CHARGE_STEPS.contains(&n) && n % 2 == 0 => keys.press(KeyCode::ArrowDown),
        n if CHARGE_STEPS.contains(&n) => keys.release(KeyCode::ArrowDown),
        52 => shoot(&mut commands, &out.0, "2-forecast"),
        54 | 58 => keys.press(KeyCode::Escape),
        55 | 59 => keys.release(KeyCode::Escape),
        60 => {
            sim.send(Command::PlaceCharge { unit, at: LANDING });
            // Down the stairs and clear before it goes off, then watch the deck.
            sim.send(Command::Move { unit, to: foot });
            sim.send(Command::Move { unit, to: STREET });
            let facing = Facing::East;
            sim.send(Command::Turn { unit, facing });
            info!("refused: {:?}", sim.refusal());
        }
        62 => sim.send(Command::EndTurn),
        // The enemies act, then the charge goes off as the agent's turn comes round.
        63..=110 => {
            camera.focus = FOCUS;
            let gone = sim.state().grid().get(LANDING).is_none();
            if gone && *frame < 100 {
                *frame = 100;
            }
            match *frame {
                101 => shoot(&mut commands, &out.0, "3-falling"),
                109 => shoot(&mut commands, &out.0, "4-after"),
                _ => {}
            }
        }
        125 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn shoot(commands: &mut Commands, out: &str, name: &str) {
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{out}/{name}.png")));
}
