//! Headless tests for the results panel: it appears when a report is set, is replaced
//! when the report changes, and goes away when the report is cleared.

use bevy::prelude::*;
use megacity_tactics::battle_view::BattleSim;
use megacity_tactics::results::{MissionResults, ResultsPanel, ResultsPlugin};
use sim::battle::{ATTACK_DAMAGE, Battle, Command, Side, Unit};
use sim::grid::FactionId;
use sim::grid::{GridPos, TileGrid};
use sim::replay::SimState;
use sim::results::{MissionContext, MissionReport, Stance, standing_change};
use sim::turn::UnitId;
use std::collections::BTreeMap;

fn report(damage: u32) -> MissionReport {
    let mission = MissionContext {
        district_owner: FactionId(1),
        stance: Stance::Requested,
    };
    MissionReport {
        assistance: vec![],
        encounters: Default::default(),
        field: None,
        soldiers: vec![],
        outcome: None,
        collateral: BTreeMap::from([(FactionId(1), damage)]),
        public_witnesses: 0,
        press_witnesses: 0,
        faction_witnesses: BTreeMap::new(),
        evacuated: 0,
        teams: Vec::new(),
        protection: None,
        injury_cost: 0,
        civilians_hurt: 0,
        civilians_dead: 0,
        standing: standing_change(mission, None, damage),
        scrutiny: 0,
        heat_added: 0,
        press_on_site: false,
        scrutiny_band: sim::scrutiny::Band::Low,
        cover_up_cost: 0,
    }
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_plugins(ResultsPlugin);
    app
}

fn panels(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<(), With<ResultsPanel>>()
        .iter(app.world())
        .count()
}

fn texts(app: &mut App) -> Vec<String> {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|t| t.0.clone())
        .collect()
}

#[test]
fn no_panel_until_a_report_is_set() {
    let mut app = app();
    app.update();
    assert_eq!(panels(&mut app), 0);
}

#[test]
fn setting_a_report_shows_one_panel_with_its_numbers() {
    let mut app = app();
    app.update();
    app.world_mut().resource_mut::<MissionResults>().0 = Some(report(150));
    app.update();
    assert_eq!(panels(&mut app), 1);
    let text = texts(&mut app).join("\n");
    assert!(text.contains("Faction 1: 150"), "{text}");
    assert!(text.contains("requested the mission): -3"), "{text}");
}

#[test]
fn a_new_report_replaces_the_panel_and_clearing_removes_it() {
    let mut app = app();
    app.world_mut().resource_mut::<MissionResults>().0 = Some(report(50));
    app.update();
    app.world_mut().resource_mut::<MissionResults>().0 = Some(report(500));
    app.update();
    assert_eq!(panels(&mut app), 1);
    assert!(texts(&mut app).join("\n").contains("Faction 1: 500"));
    app.world_mut().resource_mut::<MissionResults>().0 = None;
    app.update();
    assert_eq!(panels(&mut app), 0);
    assert!(texts(&mut app).is_empty(), "the panel's text goes with it");
}

#[test]
fn the_report_appears_when_the_battle_is_decided() {
    let at = |x| GridPos { x, y: 0, z: 0 };
    let state = SimState::mission(
        TileGrid::new(3, 1, 1),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(1), ATTACK_DAMAGE, 5),
        ]),
        0,
    );
    let mut app = app();
    app.insert_resource(BattleSim::new(state));
    app.update();
    assert_eq!(panels(&mut app), 0, "no panel while the battle runs");
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        });
    app.update();
    assert_eq!(panels(&mut app), 1);
    assert!(texts(&mut app).join("\n").contains("squad victorious"));
}
