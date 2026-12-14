//! Renders the battle and saves frames to check the facing arc and the camera by eye:
//!   cargo run -p megacity-tactics --example arc_check -- <output-dir>
//! Frame 15: the start. Frame 25: after selecting the first squad unit and pressing E (turn
//! right). Frame 45: after one more E. Frame 55: exit. The squad's first unit is the active
//! one at the start, so E turns it.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::{MapViewPlugin, View};
use sim::battle::Command;
use sim::prototype_map::{prototype_map, prototype_state};

#[derive(Resource)]
struct Out(String);

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: megacity_tactics::camera::start_focus(&sim::prototype_map::prototype_units()),
        })
        .add_plugins(BattlePlugin {
            state: prototype_state(),
            enemy_delay: std::time::Duration::ZERO,
        })
        .insert_resource(Out(out))
        .add_systems(Update, drive)
        .run();
}

fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut sim: ResMut<BattleSim>,
    mut view: ResMut<View>,
) {
    *frame += 1;
    let _ = &mut view;
    match *frame {
        15 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/arc_0_start.png", out.0)));
        }
        20 => {
            // The turn key E sends Command::Turn { facing: turned_right() } for the active unit.
            let id = sim
                .battle()
                .and_then(|b| b.active())
                .expect("a unit is active");
            let now = sim.battle().map_or(sim::fog::Facing::All, |b| b.facing(id));
            sim.send(Command::Turn {
                unit: id,
                facing: now.turned_right(),
            });
        }
        35 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/arc_1_turned.png", out.0)));
        }
        120 => std::process::exit(0),
        _ => {}
    }
}
