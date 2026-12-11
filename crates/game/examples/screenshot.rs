//! Renders the prototype map and saves one screenshot per viewed level, then exits.
//! Used to look at the grey-box view without a screen-capture permission:
//!   cargo run -p megacity-tactics --example screenshot -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::{MapViewPlugin, View};
use sim::prototype_map::prototype_map;

#[derive(Resource)]
struct Out(String);

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
        })
        .insert_resource(Out(out))
        .add_systems(Update, drive)
        .run();
}

/// Frame 20: shoot the top level. Frame 25: step down one level. Frame 45: shoot
/// again. Frame 60: exit.
fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut view: ResMut<View>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        20 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/level1.png", out.0)));
        }
        25 => view.0 = view.0.down(),
        45 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/level0.png", out.0)));
        }
        60 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
