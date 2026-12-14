//! Megacity Tactics: app entry point.
//!
//! Wires plugins together. Game rules live in `sim`; the map view lives in the
//! `megacity_tactics` library (see AGENTS.md, "Architecture principles").

use bevy::prelude::*;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use megacity_tactics::city::CityPlugin;
use megacity_tactics::results::{ResultsPlugin, prototype_faction_names};
use sim::prototype_map::{prototype_map, prototype_state};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Megacity Tactics".into(),
                ..default()
            }),
            ..default()
        }))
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
        .insert_resource(prototype_faction_names())
        .run();
}
