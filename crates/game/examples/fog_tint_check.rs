//! Renders the battle after the squad has walked east, so the cells it passed through are
//! remembered but no longer in view, to check the grey fog tint by eye:
//!   cargo run -p megacity-tactics --example fog_tint_check -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::fog::{FogMemory, FogTint};
use sim::battle::Command;
use sim::prototype_map::{prototype_map, prototype_state, prototype_units};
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
            state: prototype_state(),
            enemy_delay: std::time::Duration::ZERO,
        })
        .insert_resource(Out(out))
        .add_systems(Update, drive)
        .run();
}

/// Walk unit 1 east along row 2, a few steps a turn, ending each turn, so the view slides off
/// the cells it passed. Then shoot the result.
fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut sim: ResMut<BattleSim>,
    plates: Query<Entity, With<FogTint>>,
    memory: Res<FogMemory>,
) {
    *frame += 1;
    let f = *frame;
    if f.is_multiple_of(6) && f <= 150 {
        let Some(battle) = sim.battle() else { return };
        let Some(active) = battle.active() else {
            return;
        };
        if active == UnitId(1) {
            // Move to the reachable cell furthest east, so the squad keeps walking away from the
            // cells it has seen. The reach set comes from the sim, so every step is legal.
            if let Some(pos) = battle.unit(UnitId(1)).map(|u| u.pos()) {
                let best = battle
                    .reach(sim.state().grid())
                    .into_keys()
                    .filter(|c| c.z == pos.z && c.x == pos.x + 1 && c.y == pos.y)
                    .max_by_key(|c| (c.x, std::cmp::Reverse(c.y)));
                if let Some(to) = best {
                    sim.send(Command::Move {
                        unit: UnitId(1),
                        to,
                    });
                }
            }
        }
    }
    if f == 260 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}/fog_moved.png", out.0)));
    }
    if f == 290 {
        let grid = sim.state().grid();
        let view = sim
            .battle()
            .map(|b| sim::fog::squad_view(grid, b))
            .unwrap_or_default();
        let remembered = grid
            .iter()
            .map(|(p, _)| p)
            .filter(|p| memory.knows(*p) && !view.contains(p))
            .count();
        println!(
            "DIAG plates={} seen_now={} remembered_not_in_view={}",
            plates.iter().count(),
            view.len(),
            remembered
        );
    }
    if f == 300 {
        std::process::exit(0);
    }
}
