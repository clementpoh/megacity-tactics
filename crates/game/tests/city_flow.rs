//! The city map wired to the battle (ADR 0015): choosing a district launches its mission
//! with the district's heat, Enter on the results debriefs it, and heat carries over.

use bevy::prelude::*;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePaused, BattlePlugin, BattleSim};
use megacity_tactics::city::{CityLayer, CityPlugin};
use megacity_tactics::results::{MissionResults, ResultsPlugin};
use sim::battle::Outcome;
use sim::heat::{DECAY_PER_DAY, DistrictId};
use sim::prototype_map::{prototype_map, prototype_state};
use sim::results::mission_report;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: (13.0, 13.0),
        })
        .add_plugins(BattlePlugin {
            state: prototype_state(),
            enemy_delay: std::time::Duration::ZERO,
        })
        .add_plugins(ResultsPlugin)
        .add_plugins(CityPlugin);
    app.update();
    app
}

/// Press and release a key over one frame.
fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}

fn city(app: &App) -> &CityLayer {
    app.world().resource::<CityLayer>()
}

fn paused(app: &App) -> bool {
    app.world().contains_resource::<BattlePaused>()
}

const KEYS: [KeyCode; 4] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
];

/// The key for the first district with an incident, and that district.
fn open_district(app: &App) -> (KeyCode, DistrictId) {
    let c = &city(app).campaign;
    let (i, d) = c
        .districts()
        .iter()
        .enumerate()
        .find(|(_, d)| c.incident(d.id).is_some())
        .expect("an incident is open");
    (KEYS[i], d.id)
}

/// Finish the running mission with a fixed report and press Enter to debrief it.
fn finish_and_debrief(app: &mut App, heat_added: u32) {
    let plan = city(app).mission.expect("a mission is running");
    let mut report = mission_report(app.world().resource::<BattleSim>().state(), plan.context);
    report.outcome = Some(Outcome::SquadWon);
    report.heat_added = heat_added;
    app.world_mut().resource_mut::<MissionResults>().0 = Some(report);
    tap(app, KeyCode::Enter);
}

#[test]
fn the_game_starts_on_the_city_map_with_the_battle_paused() {
    let app = app();
    assert!(paused(&app));
    assert!(city(&app).mission.is_none());
}

#[test]
fn space_on_the_city_map_waits_a_day_instead_of_ending_a_turn() {
    let mut app = app();
    let log_before = app.world().resource::<BattleSim>().log().len();
    tap(&mut app, KeyCode::Space);
    assert_eq!(city(&app).campaign.day(), 2);
    assert_eq!(app.world().resource::<BattleSim>().log().len(), log_before);
}

#[test]
fn heat_from_one_mission_starts_the_next_one_in_that_district() {
    let mut app = app();
    let (key, district) = open_district(&app);
    tap(&mut app, key);
    assert!(
        !paused(&app),
        "the battle takes input once a mission launches"
    );
    assert_eq!(city(&app).mission.map(|m| m.district), Some(district));

    finish_and_debrief(&mut app, 7);
    assert!(paused(&app), "back on the city map");
    assert!(city(&app).mission.is_none());
    assert!(app.world().resource::<MissionResults>().0.is_none());
    assert_eq!(city(&app).campaign.heat(district), 7 - DECAY_PER_DAY);

    // Wait for a new incident there, then go back.
    for _ in 0..200 {
        if city(&app).campaign.incident(district).is_some() {
            break;
        }
        tap(&mut app, KeyCode::Space);
    }
    let heat = city(&app).campaign.heat(district);
    let i = city(&app)
        .campaign
        .districts()
        .iter()
        .position(|d| d.id == district)
        .expect("listed");
    tap(&mut app, KEYS[i]);
    let sim = app.world().resource::<BattleSim>();
    assert_eq!(sim.start().district_heat, heat);
    assert!(sim.log().is_empty(), "a fresh mission, with a fresh log");
}
