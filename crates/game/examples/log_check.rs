//! Renders the battle after the squad has acted, so the combat log has lines to show:
//!   cargo run -p megacity-tactics --example log_check -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use sim::battle::Command;
use sim::prototype_map::{prototype_map, prototype_state, prototype_units};
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: megacity_tactics::camera::start_focus(&prototype_units()),
        })
        .add_plugins(BattlePlugin {
            state: prototype_state(),
            enemy_delay: std::time::Duration::ZERO,
        })
        .insert_resource(Out(out))
        .add_systems(Update, drive)
        .run();
}

/// End the first unit's turn a few times, so the log records some turn changes, then shoot.
fn drive(mut frame: Local<u32>, mut commands: Commands, out: Res<Out>, mut sim: ResMut<BattleSim>) {
    *frame += 1;
    let f = *frame;
    if f.is_multiple_of(8) && f <= 40 {
        sim.send(Command::EndTurn);
    }
    if f == 80 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/log.png", out.0)));
    }
    if f == 120 {
        std::process::exit(0);
    }
    let _ = UnitId(1);
}
