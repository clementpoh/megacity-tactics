//! Renders a late patrol in the street, to check the guns, the red Guard field and the
//! holster by eye (ADR 0021, 0022):
//!   cargo run -p megacity-tactics --example patrol_scene -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use megacity_tactics::camera::CameraTarget;
use sim::battle::{Battle, Side, Unit, UnitKind};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::issue::{Grade, Kit};
use sim::prototype_map::prototype_map;
use sim::ranged::CARBINE;
use sim::replay::SimState;
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// One of each: a rifleman, a drilled gunman, a turned gunman and an armed resident.
fn scene() -> SimState {
    let agent = |id, y| {
        Unit::with_facing(UnitId(id), Side::Squad, at(8, y), 10, 10, Facing::East)
            .with_weapon(CARBINE)
    };
    let enemy = |id, x, y, initiative, kit| {
        Unit::with_facing(
            UnitId(id),
            Side::Enemy,
            at(x, y),
            8,
            initiative,
            Facing::West,
        )
        .with_kit(kit, Grade::Full)
    };
    let units = vec![
        agent(1, 13),
        agent(2, 14),
        enemy(11, 12, 13, 20, Kit::Drilled),
        enemy(12, 13, 14, 1, Kit::LongGun),
        enemy(13, 11, 12, 1, Kit::Drilled).with_kind(UnitKind::Window),
    ];
    let resident = Civilian::new(CivilianId(1), at(10, 14), Affiliation::Public).with_pistol();
    let battle = Battle::with_civilians(units, vec![resident]);
    SimState::mission(prototype_map(), 3, battle, 0)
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
            focus: (11.5, 13.5),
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
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut camera: ResMut<CameraTarget>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        2 => camera.rig.zoom(-10.),
        // The drilled gunman fires once and keeps the last shot for whoever moves.
        110 => shoot(&mut commands, &out.0, "1-guard"),
        // Walk round to see the holster.
        111 => camera.rig.rotate(std::f32::consts::FRAC_PI_2),
        120 => keys.press(KeyCode::Tab),
        121 => keys.release(KeyCode::Tab),
        140 => shoot(&mut commands, &out.0, "2-target"),
        155 => {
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
