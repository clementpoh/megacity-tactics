//! Megacity Tactics: app entry point.
//!
//! Wires plugins together. Game rules live in `sim`; the map view lives in the
//! `megacity_tactics` library (see AGENTS.md, "Architecture principles").

use bevy::prelude::*;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::city::CityPlugin;
use megacity_tactics::playtest::replay_file;
use megacity_tactics::results::{ResultsPlugin, prototype_faction_names};
use sim::prototype_map::{prototype_map, prototype_state};
use sim::replay::state_hash;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    if let Some(flag) = args.next() {
        if flag == "--replay"
            && let Some(path) = args.next()
            && args.next().is_none()
        {
            let state = replay_file(path.as_ref())?;
            println!(
                "Replayed {} commands. State hash {:016x}",
                state.tick(),
                state_hash(&state)
            );
            return Ok(());
        }
        return Err(std::io::Error::other(
            "usage: megacity-tactics [--replay <file>]",
        ));
    }

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: megacity_tactics::asset_root()
                    .to_string_lossy()
                    .into_owned(),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Megacity Tactics".into(),
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(MapViewPlugin {
        grid: prototype_map(),
        focus: megacity_tactics::camera::start_focus(&sim::prototype_map::prototype_units()),
    })
    .add_plugins(BattlePlugin {
        state: prototype_state(),
        enemy_delay: std::time::Duration::from_millis(350),
    })
    // Shows the results panel once the battle sets `MissionResults`.
    .add_plugins(ResultsPlugin)
    // Starts on the city map; choosing a district launches its mission (ADR 0015).
    .add_plugins(CityPlugin)
    .insert_resource(prototype_faction_names());
    app.world_mut()
        .resource_mut::<BattleSim>()
        .record_to("playtests".into());
    app.run();
    Ok(())
}
