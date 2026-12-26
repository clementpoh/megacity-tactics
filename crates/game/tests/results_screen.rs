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
        gear: None,
        captives: vec![],
        encounters: Default::default(),
        field: None,
        soldiers: vec![],
        outcome: None,
        collateral: BTreeMap::from([(FactionId(1), damage)]),
        sabotage: Default::default(),
        public_witnesses: 0,
        press_witnesses: 0,
        faction_witnesses: BTreeMap::new(),
        evacuated: 0,
        teams: Vec::new(),
        raid: None,
        protection: None,
        injury_cost: 0,
        civilians_hurt: 0,
        civilians_dead: 0,
        civilians_taken: 0,
        goods: false,
        chalk: 0,
        secret_spread: 0,
        vatborn_lost: false,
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

#[test]
fn debrief_follows_dispatch_order_and_preserves_recovery_and_direct_help() {
    use sim::{
        battle::withdrawal::{Fate, FieldReport},
        results::Assistance,
        soldiers::{RECOVERY_DAYS, Roster, Service},
    };
    let mut app = app();
    let roster = Roster::default();
    let mut r = report(0);
    let sol = roster.members()[3].soldier;
    let mara = roster.members()[0].soldier;
    let nell = roster.members()[2].soldier;
    r.soldiers = vec![
        Service::returned(sol, 0, true),
        Service::returned(mara, 0, false),
    ];
    r.field = Some(FieldReport {
        agents: vec![(UnitId(1), Fate::Extracted), (UnitId(2), Fate::Recovered)],
        survivor: Some((nell.id, Fate::Missing)),
        search: None,
        early_ward: None,
        shift: None,
        taps: None,
        primary_complete: false,
    });
    r.assistance.push(Assistance::Stabilised {
        helper: mara.id,
        patient: sol.id,
    });
    app.world_mut().resource_mut::<MissionResults>().0 = Some(r);
    app.update();

    let world = app.world_mut();
    let panel = world
        .query_filtered::<Entity, With<ResultsPanel>>()
        .single(world)
        .unwrap();
    let mut state = world.query::<&Children>();
    let children = state.query(world);
    let faces = children
        .iter_descendants(panel)
        // Symbols and crests carry a name; portraits do not.
        .filter(|&id| world.get::<ImageNode>(id).is_some() && world.get::<Name>(id).is_none())
        .collect::<Vec<_>>();
    assert_eq!(faces.len(), 3);
    let cards = faces
        .iter()
        .map(|&face| {
            let card = world.get::<ChildOf>(face).unwrap().parent();
            children
                .iter_descendants(card)
                .filter_map(|id| world.get::<Text>(id))
                .map(|t| t.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>();
    assert!(cards[0].contains("Sol Extracted"), "{cards:?}");
    assert!(cards[0].contains(&format!("{RECOVERY_DAYS} days to recover")));
    assert!(!cards[0].contains("stabilised"));
    assert!(cards[1].contains("Mara Recovered") && cards[1].contains("Mara stabilised Sol"));
    assert_eq!(cards[2], "Search  ·  Nell Missing");
    assert!(!cards.iter().any(|s| s.contains("+0")));
    app.world_mut().resource_mut::<MissionResults>().0 = None;
    app.update();
    assert_eq!(
        app.world_mut()
            .query::<&ImageNode>()
            .iter(app.world())
            .count(),
        0
    );
}

#[test]
fn scrolling_a_long_debrief_leaves_the_map_camera_still() {
    use bevy::input::mouse::AccumulatedMouseScroll;
    use megacity_tactics::{MapViewPlugin, camera::CameraTarget};
    use sim::soldiers::{Roster, Service};
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(MapViewPlugin {
            grid: TileGrid::new(3, 3, 1),
            focus: (1., 1.),
        })
        .add_plugins(ResultsPlugin);
    let mut r = report(0);
    r.soldiers.push(Service::returned(
        Roster::default().members()[0].soldier,
        0,
        false,
    ));
    app.world_mut().resource_mut::<MissionResults>().0 = Some(r);
    app.update();
    let distance = app.world().resource::<CameraTarget>().rig.distance();
    let body = app
        .world_mut()
        .query::<(Entity, &Node)>()
        .iter(app.world())
        .find(|(_, node)| node.overflow == Overflow::scroll_y())
        .unwrap()
        .0;
    let mut node = app.world_mut().get_mut::<ComputedNode>(body).unwrap();
    node.size.y = 400.;
    node.content_size.y = 600.;
    node.inverse_scale_factor = 0.5;
    app.insert_resource(AccumulatedMouseScroll {
        delta: Vec2::new(0., -10.),
        ..default()
    });
    app.update();
    assert_eq!(
        app.world().resource::<CameraTarget>().rig.distance(),
        distance
    );
    assert_eq!(app.world().get::<ScrollPosition>(body).unwrap().0.y, 100.);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::PageUp);
    app.update();
    assert_eq!(app.world().get::<ScrollPosition>(body).unwrap().0.y, 0.);
}

#[test]
fn the_debrief_marks_each_faction_and_figure() {
    use sim::{
        prototype_map::{DISTRICT_OWNER, WATER_MONOPOLY},
        results::Assistance,
        sites::SENATE,
        soldiers::{Proficiency, Roster, Service},
    };
    let mut app = app();
    let mut r = report(0);
    let [agent, patient] = [0, 1].map(|i| Roster::default().members()[i].soldier);
    let practice = Proficiency {
        quick: 1,
        aimed: 1,
        guard: 1,
    };
    r.soldiers
        .push(Service::returned_with_practice(agent, 3, false, practice));
    r.assistance.push(Assistance::Stabilised {
        helper: agent.id,
        patient: patient.id,
    });
    r.collateral = BTreeMap::from([(WATER_MONOPOLY, 40), (DISTRICT_OWNER, 20)]);
    r.faction_witnesses = BTreeMap::from([(SENATE, 1)]);
    app.world_mut().resource_mut::<MissionResults>().0 = Some(r);
    app.update();

    // Each picture stands in the same row as the line it explains.
    let world = app.world_mut();
    let mut rows = BTreeMap::new();
    for (id, text) in world.query::<(Entity, &Text)>().iter(world) {
        let row = world.get::<ChildOf>(id).unwrap().parent();
        let mark = world.get::<Children>(row).unwrap().iter().find_map(|c| {
            let picture = world.get::<Children>(c)?.first()?;
            Some(world.get::<Name>(*picture)?.to_string())
        });
        rows.insert(text.0.clone(), mark);
    }
    let mark = |start: &str| {
        let (_, mark) = rows
            .iter()
            .find(|(text, _)| text.starts_with(start))
            .unwrap_or_else(|| panic!("no {start} in {rows:?}"));
        mark.as_deref()
    };
    let owner = |id: FactionId| format!("Faction {}", id.0);
    assert_eq!(
        mark(&format!("{}: 40", owner(WATER_MONOPOLY))),
        Some("Conservancy crest")
    );
    assert_eq!(mark(&format!("{}: 20", owner(DISTRICT_OWNER))), None);
    assert_eq!(
        mark(&format!("{} personnel", owner(SENATE))),
        Some("Senate crest")
    );
    assert_eq!(mark("Citizens"), Some("Witness"));
    assert_eq!(mark("Press"), Some("Press"));
    assert_eq!(mark("Scrutiny"), Some("Scrutiny"));
    assert_eq!(mark("Cost to cover up"), Some("Funds"));
    assert_eq!(mark("Adds 0"), Some("Heat"));
    for (gain, symbol) in [
        ("Aim +", "Aim"),
        ("Toughness +", "Toughness"),
        ("Quick +", "Quick order"),
        ("Aimed +", "Aimed order"),
        ("Guard +", "Guard order"),
        ("Mara stabilised", "Stabilise order"),
    ] {
        assert_eq!(mark(gain), Some(symbol));
    }
}
