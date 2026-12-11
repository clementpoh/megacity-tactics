//! Megacity Tactics: app entry point.
//!
//! Wires plugins together. Game rules live in `sim`; the map view lives in the
//! `megacity_tactics` library (see AGENTS.md, "Architecture principles").

use bevy::prelude::*;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::results::ResultsPlugin;
use sim::prototype_map::prototype_map;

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
        })
        // Shows the results panel once the battle sets `MissionResults`.
        .add_plugins(ResultsPlugin)
        .run();
}
