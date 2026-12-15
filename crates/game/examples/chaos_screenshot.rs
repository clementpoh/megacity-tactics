//! Plays a short scripted bit of the prototype mission and saves screenshots, to check
//! that the map view draws chaos: the squad starts beside the city systems, bursts the
//! water main, lights the market's gas line, steams the flood with the spine's gas line,
//! and then cuts the power conduit into the water. Enemies play through the AI.
//!   cargo run -p megacity-tactics --example chaos_screenshot -- <output-dir>

use std::collections::{BTreeMap, VecDeque};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::results::{ResultsPlugin, prototype_faction_names};
use sim::battle::{Battle, Command, Side, Unit};
use sim::grid::GridPos;
use sim::prototype_map::{
    CONDUIT_AT, MARKET_GAS_AT, SPINE_GAS_AT, WATER_MAIN_AT, prototype_civilians, prototype_map,
    prototype_units,
};
use sim::replay::SimState;
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

/// What each squad unit does on its turns, in order; an empty list ends its turn.
#[derive(Resource)]
struct Script(BTreeMap<UnitId, VecDeque<Command>>);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn start() -> SimState {
    let squad = [
        (1, (11, 10), 9),
        (2, (2, 13), 8),
        (3, (10, 12), 7),
        (4, (3, 3), 6),
    ];
    let mut units: Vec<Unit> = squad
        .into_iter()
        .map(|(id, (x, y), init)| Unit::new(UnitId(id), Side::Squad, at(x, y), 10, init))
        .collect();
    units.extend(
        prototype_units()
            .into_iter()
            .filter(|u| u.side() == Side::Enemy),
    );
    SimState::mission(
        prototype_map(),
        1,
        Battle::with_civilians(units, prototype_civilians()),
        0,
    )
}

fn script() -> Script {
    let hit = |unit: u16, p: GridPos| Command::AttackPart {
        unit: UnitId(unit),
        at: p,
    };
    let end = Command::EndTurn;
    Script(BTreeMap::from([
        (
            UnitId(1),
            VecDeque::from([
                hit(1, WATER_MAIN_AT),
                hit(1, WATER_MAIN_AT),
                end,
                Command::Move {
                    unit: UnitId(1),
                    to: at(12, 10),
                },
                hit(1, CONDUIT_AT),
                end,
                hit(1, CONDUIT_AT),
            ]),
        ),
        (
            UnitId(2),
            VecDeque::from([hit(2, MARKET_GAS_AT), hit(2, MARKET_GAS_AT)]),
        ),
        (
            UnitId(3),
            VecDeque::from([hit(3, SPINE_GAS_AT), hit(3, SPINE_GAS_AT)]),
        ),
    ]))
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: megacity_tactics::camera::start_focus(&sim::prototype_map::prototype_units()),
        })
        .add_plugins(BattlePlugin {
            state: start(),
            enemy_delay: std::time::Duration::ZERO,
        })
        .add_plugins(ResultsPlugin)
        .insert_resource(prototype_faction_names())
        .insert_resource(Out(out))
        .insert_resource(script())
        .add_systems(Update, drive)
        .run();
}

/// One squad command a frame from frame 10, until the script runs out (a unit whose
/// list is empty ends its turn; the conduit cut is the script's last command). Then a
/// screenshot, and exit.
fn drive(
    mut frame: Local<u32>,
    mut done_at: Local<Option<u32>>,
    mut commands: Commands,
    out: Res<Out>,
    mut sim: ResMut<BattleSim>,
    mut script: ResMut<Script>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    if let Some(done) = *done_at {
        if *frame == done + 15 {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/chaos.png", out.0)));
        }
        if *frame == done + 30 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if *frame < 10 {
        return;
    }
    let Some(battle) = sim.battle() else { return };
    let Some(id) = battle.active() else { return };
    if battle.unit(id).map(|u| u.side()) != Some(Side::Squad) {
        return;
    }
    let next = script.0.get_mut(&id).and_then(VecDeque::pop_front);
    let last = next.is_some() && script.0.values().all(VecDeque::is_empty);
    sim.send(next.unwrap_or(Command::EndTurn));
    if let Some(r) = sim.refusal() {
        println!("refused: {r:?}");
    }
    if last {
        *done_at = Some(*frame);
    }
}
