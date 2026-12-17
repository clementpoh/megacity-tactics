//! Renders the prototype battle after the squad's second unit fires at the enemy it can see
//! from the start, so the frame shows the shot and the log shows its line.
//!   cargo run -p megacity-tactics --example shot_check -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use sim::battle::Command;
use sim::grid::FactionId;
use sim::prototype_map::{prototype_map, prototype_mission, prototype_units};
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
            // Seed 0: unit 2's shot on enemy 13 lands, so the frame shows a hit, not a miss.
            state: prototype_mission(FactionId(1), 0, 0),
            enemy_delay: std::time::Duration::ZERO,
        })
        .insert_resource(Out(out))
        .add_systems(Update, drive)
        .run();
}

/// Unit 2 shoots enemy 13 (the only enemy in its sight and reach at the start), then the frame
/// is saved so the shot and its log line can be checked by eye.
fn drive(mut frame: Local<u32>, mut commands: Commands, out: Res<Out>, mut sim: ResMut<BattleSim>) {
    *frame += 1;
    // Wait for unit 2's own turn before firing: a shot on another unit's turn is refused.
    if *frame > 10 && *frame < 60 && sim.battle().and_then(|b| b.active()) != Some(UnitId(2)) {
        sim.send(Command::EndTurn);
    }
    if *frame == 60 {
        sim.send(Command::Shoot {
            unit: UnitId(2),
            target: UnitId(13),
        });
    }
    // Two frames: mid-shot (the firing pose) and after (the log line and the HP).
    if *frame == 75 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/shot_mid.png", out.0)));
    }
    if *frame == 100 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/shot.png", out.0)));
    }
    if *frame == 140 {
        std::process::exit(0);
    }
}
