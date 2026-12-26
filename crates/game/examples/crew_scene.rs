//! Stands three members of a gang or private force in the street, to compare their clothes,
//! headgear and patches by eye (ADR 0053):
//!   cargo run -p megacity-tactics --example crew_scene -- <output-dir> tallymen [width height]
//! The other keys are `sumpers`, `ferrymen`, `quiet-hours` and `old-garrison`.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use megacity_tactics::camera::CameraTarget;
use sim::battle::{Battle, Side, Unit};
use sim::crews::Crew;
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::issue::{Grade, Kit};
use sim::prototype_map::prototype_map;
use sim::ranged::CARBINE;
use sim::replay::SimState;
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

fn scene(crew: Crew) -> SimState {
    let unit = |id, side, x, y, initiative, facing| {
        let at = GridPos { x, y, z: 0 };
        Unit::with_facing(UnitId(id), side, at, 8, initiative, facing)
    };
    let enemy = |id, x, y, facing| {
        unit(id, Side::Enemy, x, y, 1, facing).with_kit(Kit::Drilled, Grade::Full)
    };
    let units = vec![
        unit(1, Side::Squad, 9, 13, 20, Facing::East).with_weapon(CARBINE),
        enemy(11, 12, 12, Facing::West),
        enemy(12, 12, 13, Facing::East),
        enemy(13, 12, 14, Facing::South),
    ];
    let battle = Battle::new(units).with_crew(crew);
    SimState::mission(prototype_map(), 3, battle, 0)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let key = args.next().unwrap_or_else(|| "tallymen".into());
    let crew = Crew::from_key(&key).expect("a group's key, such as old-garrison");
    let size: Vec<u32> = args.filter_map(|a| a.parse().ok()).collect();
    let [width, height] = size.try_into().unwrap_or([1280, 720]);
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(width, height).with_scale_factor_override(1.),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: (12., 13.),
        })
        .add_plugins(BattlePlugin {
            state: scene(crew),
            enemy_delay: std::time::Duration::from_millis(100),
        })
        .insert_resource(Out(format!("{out}/{key}")))
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .run();
}

fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut camera: ResMut<CameraTarget>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        // First as the game opens, then close, then from the other side.
        60 => shoot(&mut commands, &out.0, "1-play"),
        61 => camera.rig.zoom(-20.),
        90 => shoot(&mut commands, &out.0, "2-near"),
        91 => camera.rig.rotate(std::f32::consts::PI),
        120 => shoot(&mut commands, &out.0, "3-behind"),
        130 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn shoot(commands: &mut Commands, out: &str, name: &str) {
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{out}-{name}.png")));
}
