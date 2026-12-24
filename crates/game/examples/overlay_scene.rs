//! Renders everything the battle draws over the map, to check it by eye, then exits:
//!   cargo run -p megacity-tactics --example overlay_scene -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, WindowResolution};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim, cell_centre};
use megacity_tactics::camera::CameraTarget;
use sim::battle::{Battle, Command, Side, Unit, UnitKind};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::equipment::{Belt, Loadout};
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

/// The lead agent has the first turn. A second is on the same street, a drilled gunman holds
/// the far end, and there are bystanders between them.
fn scene() -> SimState {
    let agent = |id, x, y, initiative| {
        Unit::with_facing(
            UnitId(id),
            Side::Squad,
            at(x, y),
            10,
            initiative,
            Facing::East,
        )
        .with_weapon(CARBINE)
    };
    let enemy = |id, x, y, initiative| {
        Unit::with_facing(
            UnitId(id),
            Side::Enemy,
            at(x, y),
            8,
            initiative,
            Facing::West,
        )
        .with_kit(Kit::Drilled, Grade::Full)
    };
    let units = vec![
        agent(1, 9, 15, 30).with_loadout(Loadout {
            belt: [Belt::BreachingCharge, Belt::None],
            ..default()
        }),
        agent(2, 8, 12, 29),
        enemy(11, 15, 14, 40),
        enemy(12, 17, 13, 1).with_kind(UnitKind::Bulwark),
    ];
    let people = [(1, at(11, 15)), (2, at(13, 12))]
        .map(|(id, p)| Civilian::new(CivilianId(id), p, Affiliation::Public));
    let battle = Battle::with_civilians(units, people.into());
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
            enemy_delay: std::time::Duration::from_secs(600),
        })
        .insert_resource(Out(out))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(33),
        ))
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .run();
}

#[expect(
    clippy::too_many_arguments,
    reason = "One system scripts the whole scene"
)]
fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut target: ResMut<CameraTarget>,
    mut sim: ResMut<BattleSim>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let mut shoot = |name: &str| {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/{name}.png", out.0)));
    };
    let mut point = |p: GridPos| {
        let spot = cell_centre(p) - Vec3::Y * 0.38;
        window.set_cursor_position(camera.0.world_to_viewport(camera.1, spot).ok());
    };
    match *frame {
        // The gunman holds the lane before anyone moves.
        1 => sim.send(Command::Watch { unit: UnitId(11) }),
        2 => target.rig.zoom(-6.),
        120 => shoot("1-reach"),
        // A route across the gunman's line.
        125..150 => point(at(11, 13)),
        150 => shoot("2-route"),
        155 => point(at(15, 14)),
        175 => shoot("3-aim"),
        // The lead agent goes on Guard, so the second one is up.
        180 => {
            window.set_cursor_position(None);
            let near = (8..=10).flat_map(|x| (14..=16).map(move |y| at(x, y)));
            let unit = UnitId(1);
            let place = near.map(|at| Command::PlaceCharge { unit, at }).find(|&c| {
                let battle = sim.battle().unwrap();
                battle.check(sim.state().grid(), c).is_ok()
            });
            sim.send(place.expect("a prop stands beside the agent"));
            sim.send(Command::Watch { unit: UnitId(1) });
        }
        200 => shoot("4-guard"),
        201 => keys.press(KeyCode::Tab),
        202 => keys.release(KeyCode::Tab),
        220 => shoot("5-target"),
        // The whole map, and back again.
        224 => keys.press(KeyCode::Escape),
        225 => keys.release(KeyCode::Escape),
        230 => keys.press(KeyCode::KeyM),
        231 => keys.release(KeyCode::KeyM),
        275 => shoot("6-overview"),
        280 => keys.press(KeyCode::KeyM),
        281 => keys.release(KeyCode::KeyM),
        // The mission menu.
        310 => keys.press(KeyCode::Escape),
        311 => keys.release(KeyCode::Escape),
        316 => shoot("7-menu"),
        325 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
