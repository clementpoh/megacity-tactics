//! Renders one enemy of each kind restrained, then takes the last one alive through the tile
//! menu (ADR 0027), to check the poses, icons and wording by eye, then exits:
//!   cargo run -p megacity-tactics --example capture_scene -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use sim::battle::{Battle, Command, HeatOrgan, Side, Unit, UnitKind};
use sim::events::apply_with_events_decided;
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::prototype_map::prototype_map;
use sim::replay::{Command as ReplayCommand, SimState};
use sim::soldiers::Down;
use sim::turn::UnitId;

const HERO: UnitId = UnitId(1);
const LAST: UnitId = UnitId(11);

#[derive(Resource)]
struct Out(String);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// Agents in the street west of the enemies, which all look east, with everyone but the
/// first enemy already restrained and the first agent to act.
fn scene() -> SimState {
    let kinds = [
        (UnitKind::Standard, at(9, 13)),
        (UnitKind::Window, at(11, 13)),
        (UnitKind::Silt, at(13, 13)),
        (UnitKind::Stoker(HeatOrgan::Unknown), at(15, 13)),
        (UnitKind::Vatborn, at(17, 13)),
        (UnitKind::Bulwark, at(19, 12)),
    ];
    let mut units = Vec::new();
    for (i, (kind, pos)) in (0u8..).zip(kinds) {
        let agent = UnitId(u16::from(i) + 1);
        let west = at(pos.x - 1, pos.y);
        units.push(Unit::with_facing(
            agent,
            Side::Squad,
            west,
            10,
            20 - i,
            Facing::East,
        ));
        let enemy = UnitId(u16::from(i) + 11);
        units.push(
            Unit::with_facing(enemy, Side::Enemy, pos, 3, 9 - i, Facing::East).with_kind(kind),
        );
    }
    // Someone left standing, so the last capture does not end the battle.
    units.push(Unit::with_facing(
        UnitId(17),
        Side::Enemy,
        at(22, 1),
        8,
        1,
        Facing::North,
    ));
    let mut state = SimState::mission(prototype_map(), 0, Battle::new(units), 0);
    loop {
        let battle = state.battle().unwrap();
        let active = battle.active().unwrap();
        let held = |id: u16| battle.unit(UnitId(id)).unwrap().down() == Some(Down::Restrained);
        if active == HERO && (12..=16).all(held) {
            return state;
        }
        let unit = active;
        let target = UnitId(active.0 + 10);
        let mut orders = vec![Command::EndTurn];
        if (2..=6).contains(&active.0) && !held(target.0) {
            orders = vec![
                Command::Subdue { unit, target },
                Command::Restrain { unit, target },
                Command::EndTurn,
            ];
        }
        for order in orders {
            apply_with_events_decided(&mut state, &ReplayCommand::Battle(order), true).unwrap();
        }
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let state = scene();
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: (14.0, 13.0),
        })
        .add_plugins(BattlePlugin {
            state,
            enemy_delay: std::time::Duration::from_secs(600),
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
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let mut shoot = |name: &str| {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/{name}.png", out.0)));
    };
    let (unit, target) = (HERO, LAST);
    match *frame {
        120 => shoot("1-all-kinds"),
        130 | 142 => keys.press(KeyCode::Enter),
        136 => keys.press(KeyCode::ArrowUp),
        131 | 143 => keys.release(KeyCode::Enter),
        137 => keys.release(KeyCode::ArrowUp),
        170 => shoot("2-standing-menu"),
        175 => keys.press(KeyCode::Escape),
        176 => keys.release(KeyCode::Escape),
        180 => sim.send(Command::Subdue { unit, target }),
        230 | 242 => keys.press(KeyCode::Enter),
        231 | 243 => keys.release(KeyCode::Enter),
        236 => keys.press(KeyCode::ArrowUp),
        237 => keys.release(KeyCode::ArrowUp),
        270 => shoot("3-unconscious-menu"),
        275 => keys.press(KeyCode::Escape),
        276 => keys.release(KeyCode::Escape),
        280 => sim.send(Command::Restrain { unit, target }),
        330 => shoot("4-restrained"),
        345 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
