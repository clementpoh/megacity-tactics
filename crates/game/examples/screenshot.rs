//! Renders the prototype map and saves one screenshot per viewed level, then exits.
//! Used to look at the grey-box view without a screen-capture permission:
//!   cargo run -p megacity-tactics --example screenshot -- <output-dir>

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::battle_view::{BattlePlugin, BattleSim, click_cell};
use megacity_tactics::{MapViewPlugin, View};
use sim::battle::{Command, Side};
use sim::grid::GridPos;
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

/// Frame 20: shoot the top level. Frame 25: step down one level. Frame 45: shoot
/// again. Frames 50 to 80: play every squad turn of round 1 by moving each squad unit
/// east twice, so the enemies get their AI turns. Frame 100: shoot the result. Frame
/// 110: exit.
fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut view: ResMut<View>,
    mut sim: ResMut<BattleSim>,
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
        50..=80 => {
            // One squad step per frame: move the active squad unit east, or end its turn
            // after two steps. Enemy turns are played by the plugin's AI system.
            let Some(battle) = sim.battle() else { return };
            let Some(id) = battle.active() else { return };
            let Some(unit) = battle.unit(id) else { return };
            if unit.side() != Side::Squad || battle.round_number() > 1 {
                return;
            }
            // Step to the first free neighbour, east, south, west, north. A squad unit has
            // no free neighbour only when boxed in, then it ends its turn.
            let p = unit.pos();
            let free = [
                (p.x.checked_add(1), Some(p.y)),
                (Some(p.x), p.y.checked_add(1)),
                (p.x.checked_sub(1), Some(p.y)),
                (Some(p.x), p.y.checked_sub(1)),
            ]
            .into_iter()
            .filter_map(|(x, y)| {
                Some(GridPos {
                    x: x?,
                    y: y?,
                    z: p.z,
                })
            })
            .find(|c| battle.grid_free(*c));
            match free {
                Some(to) if battle.ap(id) > 2 => click_cell(&mut sim, to),
                _ => sim.send(Command::EndTurn),
            }
        }
        100 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/after_round1.png", out.0)));
        }
        110 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
