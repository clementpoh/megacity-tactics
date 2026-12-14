//! Renders the battle at the default view, zoomed in, and rotated, to check the camera by eye:
//!   cargo run -p megacity-tactics --example camera_check -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use megacity_tactics::camera::{CameraFocus, CameraRig};
use sim::prototype_map::{prototype_map, prototype_state, prototype_units};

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

fn shot(commands: &mut Commands, out: &Out, name: &str) {
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{}/{name}.png", out.0)));
}

fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut rig: ResMut<CameraRig>,
    focus: Res<CameraFocus>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    *frame += 1;
    let apply = |rig: &CameraRig, cameras: &mut Query<&mut Transform, With<Camera3d>>| {
        for mut t in cameras.iter_mut() {
            *t = rig.transform(focus.0);
        }
    };
    match *frame {
        20 => shot(&mut commands, &out, "cam_0_default"),
        30 => {
            for _ in 0..3 {
                rig.zoom(-1.0);
            }
            apply(&rig, &mut cameras);
        }
        50 => shot(&mut commands, &out, "cam_1_zoomed_in"),
        60 => {
            rig.rotate(std::f32::consts::FRAC_PI_2);
            apply(&rig, &mut cameras);
        }
        80 => shot(&mut commands, &out, "cam_2_rotated_90"),
        140 => std::process::exit(0),
        _ => {}
    }
}
