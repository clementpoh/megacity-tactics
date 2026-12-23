//! Renders health pips, countdowns and callouts on the prototype street, to check them by eye,
//! then exits:
//!   cargo run -p megacity-tactics --example vitals_scene -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use sim::battle::{Battle, Command, Side, Unit, UnitKind};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::events::apply_with_events_decided;
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::prototype_map::prototype_map;
use sim::replay::{Command as ReplayCommand, SimState};
use sim::turn::UnitId;

const LEAD: UnitId = UnitId(1);
const LAST: UnitId = UnitId(11);

#[derive(Resource)]
struct Out(String);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// Four agents facing four enemies, with one enemy wounded, one out cold, one agent burning and
/// bystanders behind them.
fn scene() -> SimState {
    let agent = |id, pos, hp, initiative| {
        Unit::with_facing(UnitId(id), Side::Squad, pos, hp, initiative, Facing::East)
    };
    let enemy = |id, pos, hp| Unit::with_facing(UnitId(id), Side::Enemy, pos, hp, 1, Facing::West);
    let units = vec![
        agent(1, at(10, 13), 10, 20),
        agent(2, at(10, 15), 14, 30),
        agent(3, at(13, 15), 10, 29),
        agent(4, at(7, 13), 10, 28),
        enemy(11, at(11, 13), 3),
        enemy(12, at(11, 15), 8),
        enemy(13, at(14, 15), 3),
        enemy(14, at(17, 13), 8).with_kind(UnitKind::Bulwark),
    ];
    let people = [(1, at(15, 13)), (2, at(12, 16)), (3, at(8, 15))]
        .map(|(id, p)| Civilian::new(CivilianId(id), p, Affiliation::Public));
    let battle = Battle::with_civilians(units, people.into());
    let mut state = SimState::mission(prototype_map(), 0, battle, 0);
    for order in [
        Command::Attack {
            unit: UnitId(2),
            target: UnitId(12),
        },
        Command::EndTurn,
        Command::Subdue {
            unit: UnitId(3),
            target: UnitId(13),
        },
        Command::EndTurn,
        Command::Ignite { unit: UnitId(4) },
        Command::EndTurn,
    ] {
        apply_with_events_decided(&mut state, &ReplayCommand::Battle(order), true).unwrap();
    }
    state
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: (12.0, 14.0),
        })
        .add_plugins(BattlePlugin {
            state: scene(),
            enemy_delay: std::time::Duration::from_secs(600),
        })
        .insert_resource(Out(out))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(33),
        ))
        .add_systems(Update, drive)
        .run();
}

fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let mut shoot = |name: &str| {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/{name}.png", out.0)));
    };
    match *frame {
        120 => shoot("1-pips"),
        125 => sim.send(Command::Subdue {
            unit: LEAD,
            target: LAST,
        }),
        // Mid-swing, then just after the blow lands.
        128 => shoot("2-before-contact"),
        150 => shoot("3-callouts"),
        // The rest pass, and the civilian phase sets the frightened bystanders running.
        220 => (0..3).for_each(|_| sim.send(Command::EndTurn)),
        235 => shoot("4-next-round"),
        250 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
