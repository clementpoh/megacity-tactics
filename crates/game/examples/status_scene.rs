//! Renders the prototype battle with one squad unit burning and one knocked down, to check
//! the status looks (ADR 0009) by eye, then exits:
//!   cargo run -p megacity-tactics --example status_scene -- <output-dir>
//!
//! The statuses are applied with the battle's own Ignite and KnockDown commands, so this is
//! the same state a fire or live wire would leave, not a hand-made one.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use sim::battle::Command;
use sim::prototype_map::{prototype_map, prototype_state};
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let mut state = prototype_state();
    let mut grid = state.grid.clone();
    if let Some(b) = state.battle.as_mut() {
        // Unit 2 burns; unit 3 is knocked down while it waits, so it stays down in frame.
        let _ = b.apply(&mut grid, Command::Ignite { unit: UnitId(2) });
        let _ = b.apply(&mut grid, Command::KnockDown { unit: UnitId(3) });
    }
    state.grid = grid;
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: megacity_tactics::camera::start_focus(&sim::prototype_map::prototype_units()),
        })
        .add_plugins(BattlePlugin {
            state,
            enemy_delay: std::time::Duration::ZERO,
        })
        .insert_resource(Out(out))
        .add_systems(Update, drive)
        .run();
}

/// Frame 30: shoot. Frame 40: exit.
fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        30 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/statuses.png", out.0)));
        }
        40 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
