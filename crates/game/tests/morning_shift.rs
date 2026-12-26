//! Play through the opening with real key presses and replay the recorded walk.
use bevy::prelude::*;
use megacity_tactics::{
    MapViewPlugin,
    battle_view::{BattlePlugin, BattleSim, MorningShiftPlugin},
    keycap::Keycap,
    playtest::replay_file,
};
use sim::{
    grid::GridPos,
    prototype_map::{prototype_map, prototype_state},
    replay::state_hash,
    turn::UnitId,
};

#[path = "../../sim/examples/support/route.rs"]
mod route;
#[path = "../../sim/examples/support/shot.rs"]
mod shot;
mod support;

fn investigation(dir: &tempfile::TempDir) -> App {
    game(dir, false)
}

fn game(dir: &tempfile::TempDir, campaign: bool) -> App {
    boot(dir, campaign, false)
}

fn title(dir: &tempfile::TempDir) -> App {
    boot(dir, true, true)
}

fn boot(dir: &tempfile::TempDir, campaign: bool, menu: bool) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: (3., 3.),
        })
        .add_plugins(BattlePlugin {
            state: prototype_state(),
            enemy_delay: std::time::Duration::ZERO,
        });
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    if campaign {
        sim.record_to(dir.path().join("recordings"));
        app.add_plugins(megacity_tactics::results::ResultsPlugin)
            .add_plugins(megacity_tactics::city::CityPlugin);
        if menu {
            app.add_plugins(megacity_tactics::city::TitlePlugin(dir.path().into()));
        } else {
            megacity_tactics::saves::install_opening(&mut app, dir.path().join("campaign.json"))
                .unwrap();
        }
    } else {
        sim.record_to(dir.path().into());
        app.add_plugins(MorningShiftPlugin);
    }
    app.world_mut().spawn(Window::default());
    app.update();
    app
}

fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
}

/// From New Campaign on the menu, read all three pages of the briefing and begin.
fn read_briefing_and_begin(app: &mut App) {
    for _ in 0..4 {
        tap(app, KeyCode::Enter);
    }
}

fn count(app: &mut App, line: &str) -> usize {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .filter(|t| t.contains(line))
        .count()
}

#[test]
fn both_orchard_leads_reveal_the_same_case_and_replay_the_founders_walk() {
    for first in [KeyCode::Digit1, KeyCode::Digit2] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = investigation(&dir);
        assert_eq!(count(&mut app, "Five inspectors overdue"), 2);
        assert_eq!(count(&mut app, "End turn"), 0);
        tap(&mut app, KeyCode::Space);
        assert!(app.world().resource::<BattleSim>().log().is_empty());
        for (i, key) in [first, KeyCode::Enter].into_iter().enumerate() {
            tap(&mut app, key);
            let log = (first == KeyCode::Digit2) == (i == 0);
            if log {
                assert_eq!(count(&mut app, "06:42"), 5);
                assert_eq!(count(&mut app, "06:42:17"), 0);
            } else {
                assert_eq!(count(&mut app, "all five homes"), 1);
            }
            tap(&mut app, KeyCode::Enter);
            if log {
                assert_eq!(count(&mut app, "06:42:17"), 5);
            } else {
                assert_eq!(count(&mut app, "green cord"), 1);
            }
            assert_eq!(count(&mut app, "Send Tomas"), i);
        }
        tap(&mut app, KeyCode::Enter);
        assert_eq!(count(&mut app, "Two taps"), 1);
        let sim = app.world().resource::<BattleSim>();
        let battle = sim.battle().unwrap();
        assert_eq!(battle.active(), Some(UnitId(2)));
        assert_eq!(
            battle.unit(UnitId(1)).unwrap().pos(),
            GridPos { x: 7, y: 5, z: 1 }
        );
        assert_eq!(
            battle.unit(UnitId(2)).unwrap().pos(),
            GridPos { x: 6, y: 4, z: 1 }
        );
        assert_eq!(battle.round_number(), 1);
        assert_eq!(sim.refusal(), None);
        let before = sim.version();
        tap(&mut app, KeyCode::Digit2);
        assert_eq!(count(&mut app, "Two taps"), 1);
        let sim = app.world().resource::<BattleSim>();
        assert_eq!(sim.version(), before);
        let recording = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            state_hash(&replay_file(&recording).unwrap()),
            state_hash(sim.state())
        );
        tap(&mut app, KeyCode::Enter);
        assert_eq!(count(&mut app, "Lift key returned warm"), 1);
        assert_eq!(count(&mut app, "Five badges read"), 1);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(count(&mut app, "Take command"), 0);
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(count(&mut app, "The lift came up empty"), 1);
        assert_eq!(count(&mut app, "Take command"), 1);
        assert_eq!(count(&mut app, "End turn"), 0);
        assert_eq!(
            app.world().resource::<megacity_tactics::View>().0.level(),
            1
        );
        assert_eq!(app.world().resource::<BattleSim>().version(), before);
        tap(&mut app, KeyCode::Enter);
        app.update();
        assert_eq!(count(&mut app, "End turn"), 1);
        assert_eq!(count(&mut app, "Five badges read"), 0);
        let sim = app.world().resource::<BattleSim>();
        assert!(sim.log().is_empty());
        assert_eq!(
            state_hash(sim.state()),
            state_hash(&sim::orchard::search(sim::orchard::Party::Four).with_extraction(None))
        );
        assert_eq!(count(&mut app, "Search the flooded gallery"), 1);
        assert_eq!(count(&mut app, "E13"), 0);
        assert_eq!(count(&mut app, "Lift came up empty"), 1);
        assert_eq!(count(&mut app, "Tomas missing"), 0);
        assert_eq!(
            app.world().resource::<megacity_tactics::View>().0.level(),
            1
        );
        tap(&mut app, KeyCode::Space);
        assert_eq!(
            app.world()
                .resource::<BattleSim>()
                .battle()
                .unwrap()
                .active(),
            Some(UnitId(2))
        );
        let checkpoint = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|path| path != &recording)
            .unwrap();
        assert_eq!(
            state_hash(&replay_file(&checkpoint).unwrap()),
            state_hash(app.world().resource::<BattleSim>().state())
        );
        app.world_mut().resource_mut::<BattleSim>().restart();
        assert_eq!(
            state_hash(app.world().resource::<BattleSim>().state()),
            state_hash(&sim::orchard::search(sim::orchard::Party::Four).with_extraction(None))
        );
    }
}

#[test]
fn restarting_the_investigation_clears_the_evidence_and_restores_the_party() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = investigation(&dir);
    tap(&mut app, KeyCode::Digit2);
    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(count(&mut app, "06:42:17"), 0);
    assert_eq!(count(&mut app, "Talk to the supervisor"), 1);
    let sim = app.world().resource::<BattleSim>();
    assert!(sim.log().is_empty());
    assert_eq!(
        state_hash(sim.state()),
        state_hash(&sim::orchard::mission(sim::orchard::Party::Four))
    );
}

#[test]
fn restarting_during_the_call_or_from_the_file_starts_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = investigation(&dir);
    for ticks in [3, 35, 60] {
        for _ in 0..6 {
            tap(&mut app, KeyCode::Enter);
        }
        for _ in 0..ticks {
            app.update();
        }
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(count(&mut app, "Talk to the supervisor"), 1);
        assert_eq!(
            app.world().resource::<megacity_tactics::View>().0.level(),
            1
        );
        assert_eq!(
            state_hash(app.world().resource::<BattleSim>().state()),
            state_hash(&sim::orchard::mission(sim::orchard::Party::Four))
        );
    }
}

#[test]
fn orchard_clues_use_the_displayed_shortcuts_and_accept_map_clicks() {
    use megacity_tactics::controls::{Bind, Bindings};
    let dir = tempfile::tempdir().unwrap();
    let mut app = investigation(&dir);
    app.world_mut()
        .resource_mut::<Bindings>()
        .rebind(Bind::Two, KeyCode::KeyJ)
        .unwrap();
    app.update();
    assert!(support::shortcut(&mut app, KeyCode::KeyJ, "Read").is_some());
    assert!(support::shortcut(&mut app, KeyCode::Escape, "Restart").is_some());
    tap(&mut app, KeyCode::Digit2);
    assert_eq!(count(&mut app, "06:42"), 0);
    tap(&mut app, KeyCode::KeyJ);
    assert_eq!(count(&mut app, "06:42"), 5);
    tap(&mut app, KeyCode::Escape);

    // Supply the rectangle a UI layout pass would have placed over the supervisor.
    let world = app.world_mut();
    let pin = world
        .query::<(&Keycap, &ChildOf)>()
        .iter(world)
        .find(|(cap, parent)| {
            **cap == Keycap::Key(KeyCode::Digit1)
                && world.get::<Children>(parent.parent()).unwrap().len() == 1
        })
        .unwrap()
        .1
        .parent();
    let point = Vec2::new(320., 200.);
    world.get_mut::<ComputedNode>(pin).unwrap().size = Vec2::splat(34.);
    world
        .entity_mut(pin)
        .insert(UiGlobalTransform::from_translation(point));
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .set_cursor_position(Some(point));
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    assert_eq!(count(&mut app, "all five homes"), 1);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
}

fn dispatch(app: &mut App) {
    use sim::battle::{Outcome, Side};
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    for _ in 0..600 {
        let b = sim.battle().unwrap();
        if b.outcome().is_some() {
            break;
        }
        let unit = b.active().unwrap();
        let grid = sim.state().grid();
        let orders = if b.unit(unit).unwrap().side() == Side::Enemy {
            sim::enemy_ai::plan_turn(grid, b)
        } else {
            // Shooting back brings all four home from the opening. Later calls keep the plain route.
            let opening = b.objective().search().is_some();
            let shot = opening.then(|| shot::shot(grid, b, unit)).flatten();
            vec![shot.unwrap_or_else(|| route::order(grid, b, unit))]
        };
        for order in orders {
            if sim.battle().unwrap().outcome().is_some() {
                break;
            }
            sim.send(order);
            assert_eq!(sim.refusal(), None, "{order:?}");
        }
    }
    assert_eq!(sim.battle().unwrap().outcome(), Some(Outcome::SquadWon));
}

fn campaign(app: &App) -> &sim::city::Campaign {
    &app.world()
        .resource::<megacity_tactics::city::CityLayer>()
        .campaign
}

#[test]
fn morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro() {
    play_the_chapter(false);
}

/// A campaign begun before ADR 0054, saved by each of the versions it passed through.
#[test]
fn a_campaign_that_lost_tomas_plays_on_through_every_older_save() {
    play_the_chapter(true);
}

/// An older save that had not taken command yet has nothing to keep.
#[test]
fn an_older_save_still_at_the_tram_stop_starts_the_new_opening() {
    let dir = tempfile::tempdir().unwrap();
    drop(game(&dir, true));
    edit_save(&dir, |save| save["version"] = 41.into());
    let app = game(&dir, true);
    assert_eq!(campaign(&app).roster().members().len(), 4);
    assert_ne!(campaign(&app).changed(), sim::city::Changed::Tomas);
}

fn edit_save(dir: &tempfile::TempDir, edit: impl FnOnce(&mut serde_json::Value)) {
    let path = dir.path().join("campaign.json");
    let mut save = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    edit(&mut save);
    std::fs::write(path, save.to_string()).unwrap();
}

fn lost_tomas(app: &App) -> bool {
    campaign(app).changed() == sim::city::Changed::Tomas
}

fn play_the_chapter(lost: bool) {
    use sim::city::{Disposition, INCIDENT_DAYS};
    use sim::sites::Building;
    let dir = tempfile::tempdir().unwrap();
    let mut app = game(&dir, true);
    if lost {
        drop(app);
        edit_save(&dir, |save| save["lost_tomas"] = true.into());
        app = game(&dir, true);
    }
    assert_eq!(lost_tomas(&app), lost);
    assert!(count(&mut app, "Five inspectors overdue") > 0);
    tap(&mut app, KeyCode::Digit2);
    for _ in 0..6 {
        tap(&mut app, KeyCode::Enter);
    }
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(count(&mut app, "Take command"), 1);
    tap(&mut app, KeyCode::Enter);
    let expected = state_hash(app.world().resource::<BattleSim>().state());
    let path = dir.path().join("campaign.json");
    let mut edited: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    if lost {
        // A v17 opening precedes day one. Upgrading at the lift must not
        // suppress the first ordinary assignment's new premises coverage.
        edited["version"] = 17.into();
        let fields = edited.as_object_mut().unwrap();
        fields.remove("pre_contract_days");
        fields.remove("lost_tomas");
        std::fs::write(&path, edited.to_string()).unwrap();
    }
    edited["active"]["chosen"][1] = sim::soldiers::CASS.0.into();
    let bad = dir.path().join("wrong-badges.json");
    std::fs::write(&bad, edited.to_string()).unwrap();
    assert!(megacity_tactics::saves::install_opening(&mut App::new(), bad).is_err());
    let mut app = game(&dir, true);
    assert_eq!(
        state_hash(app.world().resource::<BattleSim>().state()),
        expected
    );
    assert_eq!(count(&mut app, "Take command"), 0);
    dispatch(&mut app);
    let hash = state_hash(app.world().resource::<BattleSim>().state());
    assert!(
        std::fs::read_dir(dir.path().join("recordings"))
            .unwrap()
            .any(|e| state_hash(&replay_file(&e.unwrap().path()).unwrap()) == hash)
    );
    app.update();
    let mut app = game(&dir, true);
    assert_eq!(
        state_hash(app.world().resource::<BattleSim>().state()),
        hash
    );
    assert!(count(&mut app, "Five workers unaccounted for") > 0);
    tap(&mut app, KeyCode::Enter);
    let filed = campaign(&app).clone();
    assert_eq!(filed.day(), 1);
    assert!(
        filed
            .history(sim::soldiers::TOMAS)
            .any(|entry| entry.event == sim::city::ServiceEvent::MissingAtLift)
            == lost
    );
    assert!(filed.opening_file().unwrap().search.contact);
    assert!(filed.mission().is_none());
    assert_eq!(
        filed
            .roster()
            .members()
            .iter()
            .map(|m| m.soldier.id.given_name())
            .collect::<Vec<_>>(),
        if lost {
            vec!["Sera", "Imani", "Ren", "Cass", "Vale"]
        } else {
            vec!["Sera", "Tomas", "Imani", "Vale"]
        }
    );
    assert_eq!(
        filed
            .districts()
            .iter()
            .filter_map(|d| filed.incident(d.id).map(|a| a.days_left))
            .collect::<Vec<_>>(),
        [INCIDENT_DAYS; 2]
    );
    assert_eq!(
        filed
            .incident(Building::Caisson.district())
            .unwrap()
            .contact
            .unwrap()
            .name(),
        "J. Okoro"
    );
    let case = if lost {
        "Tomas missing"
    } else {
        "Inspection crew · Orchard Row"
    };
    assert_eq!(count(&mut app, case), 1);
    let mut app = game(&dir, true);
    assert_eq!(campaign(&app), &filed);
    assert_eq!(count(&mut app, "FIELD STAFF"), 1);
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::Digit4);
    assert!(count(&mut app, "Get J. Okoro out") > 0);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(
        campaign(&app).mission().unwrap().district,
        Building::Caisson.district()
    );
    repack(&app, &path);
    let mut app = game(&dir, true);
    assert!(
        app.world()
            .resource::<BattleSim>()
            .battle()
            .unwrap()
            .protection()
            .is_some()
    );
    dispatch(&mut app);
    for _ in 0..20 {
        app.update();
    }
    tap(&mut app, KeyCode::Enter);
    let mut app = game(&dir, true);
    assert_eq!(campaign(&app).day(), 2);
    assert_eq!(
        campaign(&app).inspector_disposition(),
        Some(Disposition::Rescued)
    );
    tap(&mut app, KeyCode::KeyB);
    assert_eq!(count(&mut app, "Four inspectors missing"), 1);
    assert_eq!(count(&mut app, case), 1);
    if !lost {
        assert_eq!(count(&mut app, "Tomas missing"), 0);
        assert_eq!(count(&mut app, "I didn’t look back"), 1);
        click_hq(&mut app, "Crew file");
        app.update();
        assert_eq!(count(&mut app, "INSPECTION CREW"), 1);
        assert_eq!(count(&mut app, "J. Okoro    Safe"), 1);
        // Nobody has met the worker yet, so the file does not say who it is.
        assert_eq!(count(&mut app, "Missing · Orchard Row register"), 4);
        tap(&mut app, KeyCode::Escape);
    }
    tap(&mut app, KeyCode::Escape);
    if lost {
        upgrade_day_five(&path);
    }
    two_taps_after_okoro(&dir, app);
}

// These runs always suppress. Before journal 26, even a witnessed report
// was stored as a plain Debrief with no testimony standing change.
fn legacy_opening(path: &std::path::Path, version: u8) -> serde_json::Value {
    let mut old: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    old["version"] = version.into();
    for entry in old["history"].as_array_mut().unwrap() {
        if let Some(testimony) = entry.get_mut("Testimony") {
            assert_eq!(testimony["route"], "Suppress");
            *entry = serde_json::json!({"Debrief": testimony["attempt"].take()});
        }
    }
    without_issue(&mut old);
    old
}

/// Take the mission that just started back to the packed block of journals through v45, so
/// that what is played from here can stand in for an older journal.
fn repack(app: &App, path: &std::path::Path) {
    let mut packed = campaign(app).clone();
    // The Tomas fixture will be read as v24. Play the commands with that
    // patrol and salvage policy from the start, before recording either hash.
    if lost_tomas(app) {
        packed.play_without(sim::city::Rule::Issue).unwrap();
        packed.play_without(sim::city::Rule::Crew).unwrap();
        packed.play_without(sim::city::Rule::Salvage).unwrap();
    }
    packed.play_without(sim::city::Rule::Spread).unwrap();
    packed.play_without(sim::city::Rule::Goods).unwrap();
    packed.play_without(sim::city::Rule::Breach).unwrap();
    let plan = packed.play_without(sim::city::Rule::Fieldcraft).unwrap();
    let start = state_hash(&packed.start_operation(plan));
    let mut journal: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let attempt = journal["active"].as_object_mut().unwrap();
    assert!(attempt["commands"].as_array().unwrap().is_empty());
    attempt.remove("spread").unwrap();
    attempt.remove("talents");
    attempt.remove("reflexes");
    attempt.remove("streetcraft");
    attempt.remove("goods");
    attempt.remove("breach");
    attempt.remove("borer");
    attempt.remove("husk");
    attempt.remove("murmuration");
    if lost_tomas(app) {
        for field in ["issued", "named", "salvage"] {
            attempt.remove(field);
        }
    }
    attempt.remove("fieldcraft");
    attempt.insert("start_hash".into(), start.into());
    attempt.insert("hash".into(), start.into());
    std::fs::write(path, journal.to_string()).unwrap();
}

/// Before journal 35 every patrol had the same pistol.
fn without_issue(journal: &mut serde_json::Value) {
    for entry in journal["history"].as_array_mut().unwrap() {
        let attempt = match entry.get("Testimony") {
            Some(_) => entry.pointer_mut("/Testimony/attempt"),
            None => entry.get_mut("Debrief"),
        };
        if let Some(attempt) = attempt.and_then(|a| a.as_object_mut()) {
            attempt.remove("issued");
            attempt.remove("named");
            attempt.remove("salvage");
            attempt.remove("spread");
            attempt.remove("talents");
            attempt.remove("reflexes");
            attempt.remove("streetcraft");
            attempt.remove("goods");
            attempt.remove("breach");
            attempt.remove("borer");
            attempt.remove("husk");
            attempt.remove("murmuration");
            attempt.remove("fieldcraft");
        }
    }
}

fn upgrade_day_five(day_two: &std::path::Path) {
    // Reconstruct a v21 journal that advanced through day four before Two Taps existed.
    let dir = tempfile::tempdir().unwrap();
    let mut old = legacy_opening(day_two, 21);
    old.as_object_mut().unwrap().remove("pre_taps_days");
    for _ in 0..3 {
        old["history"].as_array_mut().unwrap().push("Wait".into());
    }
    std::fs::write(dir.path().join("campaign.json"), old.to_string()).unwrap();
    let mut app = game(&dir, true);
    let market = sim::sites::Building::Caisson.district();
    assert_eq!(campaign(&app).day(), 5);
    assert!(
        campaign(&app)
            .incident(market)
            .is_none_or(|case| case.two_taps.is_none())
    );
    for _ in 0..8 {
        tap(&mut app, KeyCode::Space);
        if campaign(&app)
            .incident(market)
            .is_some_and(|case| case.two_taps.is_some())
        {
            break;
        }
    }
    assert!(
        campaign(&app)
            .incident(market)
            .is_some_and(|case| case.two_taps.is_some())
    );
    let restored = game(&dir, true);
    assert_eq!(campaign(&app), campaign(&restored));
}

fn two_taps_after_okoro(dir: &tempfile::TempDir, mut app: App) {
    use sim::battle::{
        Command,
        taps::{ARCHIVE, Identification, LAST, LIFT, Lead, Ledger, Order, Passage, bay},
    };
    use sim::city::{Finding, INSPECTORS};
    let district = sim::sites::Building::Caisson.district();
    for _ in 0..8 {
        if campaign(&app)
            .incident(district)
            .is_some_and(|a| a.two_taps == Some(Lead::Okoro))
        {
            break;
        }
        tap(&mut app, KeyCode::Space);
    }
    assert!(campaign(&app).day() >= 4);
    tap(&mut app, KeyCode::Digit4);
    assert!(count(&mut app, "Two Taps") > 0);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(
        campaign(&app).mission().unwrap().two_taps,
        Some(Lead::Okoro)
    );
    repack(&app, &dir.path().join("campaign.json"));
    let mut app = game(dir, true);
    app.update();
    assert_eq!(count(&mut app, "gold lift bay"), 1);
    // The lead agent can trace, copy and intercept without sacrificing the rescue.
    for (target, order) in [
        (LIFT, Order::Follow),
        (ARCHIVE, Order::Copy),
        (LAST, Order::Hold),
    ] {
        let mut done = false;
        for _ in 0..90 {
            let mut sim = app.world_mut().resource_mut::<BattleSim>();
            let b = sim.battle().unwrap();
            let grid = sim.state().grid();
            let unit = UnitId(1);
            let from = b.unit(unit).unwrap().pos();
            let cmd = if b.active() != Some(unit) {
                Command::EndTurn
            } else if from != bay(target) {
                let path =
                    sim::path::find_path(grid, from, bay(target), |p| !b.grid_free(p)).unwrap();
                Command::Move {
                    unit,
                    to: path.steps[0],
                }
            } else {
                Command::Passage { unit, order }
            };
            let cmd = if b.check(grid, cmd).is_ok() {
                cmd
            } else {
                Command::EndTurn
            };
            sim.send(cmd);
            assert_eq!(sim.refusal(), None, "{cmd:?}");
            if matches!(cmd, Command::Passage { .. }) {
                done = true;
                break;
            }
        }
        let hash = state_hash(app.world().resource::<BattleSim>().state());
        assert!(
            done,
            "{order:?} {:?}",
            app.world()
                .resource::<BattleSim>()
                .battle()
                .unwrap()
                .two_taps()
        );
        app.update();
        app = game(dir, true);
        let sim = app.world().resource::<BattleSim>();
        assert_eq!(state_hash(sim.state()), hash);
        assert!(
            std::fs::read_dir(dir.path().join("recordings"))
                .unwrap()
                .any(|e| state_hash(&replay_file(&e.unwrap().path()).unwrap()) == hash)
        );
    }
    let t = app
        .world()
        .resource::<BattleSim>()
        .battle()
        .unwrap()
        .two_taps()
        .unwrap();
    let lost = lost_tomas(&app);
    let (name, met) = (t.who.name(), t.identified);
    let expected = if lost {
        Identification::Ren
    } else {
        Identification::LiftLog
    };
    assert_eq!(met, Some(expected));
    assert_eq!(t.passage, Passage::Custody);
    assert!(t.traced);
    assert_eq!(t.ledger, Ledger::Secured);
    dispatch(&mut app);
    for _ in 0..20 {
        app.update();
    }
    let custody = format!("{name} in custody");
    assert!(count(&mut app, &custody) > 0);
    tap(&mut app, KeyCode::Enter);
    let mut app = game(dir, true);
    let c = campaign(&app);
    assert_eq!(c.opening_file().unwrap().encounter, Some(t));
    assert_eq!(
        INSPECTORS.map(|who| c.inspector_file(who).unwrap()),
        register(c, [Finding::Safe, Finding::LowerRegister])
    );
    tap(&mut app, KeyCode::KeyB);
    assert_eq!(count(&mut app, &custody), 1);
    assert_eq!(count(&mut app, "P. Das signed in below"), 1);
    tap(&mut app, KeyCode::Escape);
    if lost {
        upgrade_before_b42(&dir.path().join("campaign.json"));
    }
    below_after_custody(dir, app);
}

fn walk_to(app: &mut App, target: GridPos) {
    use sim::battle::Command;
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    for _ in 0..130 {
        let b = sim.battle().unwrap();
        let unit = UnitId(1);
        let grid = sim.state().grid();
        let from = b.unit(unit).unwrap().pos();
        if from == target {
            return;
        }
        let path = sim::path::find_path(grid, from, target, |p| !b.grid_free(p)).unwrap();
        let step = Command::Move {
            unit,
            to: path.steps[0],
        };
        let cmd = if b.check(grid, step).is_ok() {
            step
        } else {
            Command::EndTurn
        };
        sim.send(cmd);
        assert_eq!(sim.refusal(), None);
    }
    panic!("could not reach {target:?}");
}

fn upgrade_before_b42(path: &std::path::Path) {
    let dir = tempfile::tempdir().unwrap();
    let mut old = legacy_opening(path, 24);
    old.as_object_mut().unwrap().remove("pre_shift_days");
    for _ in 0..2 {
        old["history"].as_array_mut().unwrap().push("Wait".into());
    }
    std::fs::write(dir.path().join("campaign.json"), old.to_string()).unwrap();
    let mut app = game(&dir, true);
    let market = sim::sites::Building::Caisson.district();
    let offered = |app: &App| {
        campaign(app)
            .incident(market)
            .is_some_and(|i| i.third_shift.is_some())
    };
    assert!(!offered(&app));
    for _ in 0..8 {
        tap(&mut app, KeyCode::Space);
        if offered(&app) {
            break;
        }
    }
    assert!(offered(&app));
    assert_eq!(campaign(&app), campaign(&game(&dir, true)));
}

fn below_after_custody(dir: &tempfile::TempDir, mut app: App) {
    use sim::{
        battle::shift::{CLOCK, Das, Roll, Worker},
        city::{Finding, INSPECTORS},
        sites::Building,
    };
    let market = Building::Caisson.district();
    for _ in 0..8 {
        if campaign(&app)
            .incident(market)
            .is_some_and(|a| a.third_shift.is_some())
        {
            break;
        }
        tap(&mut app, KeyCode::Space);
    }
    tap(&mut app, KeyCode::Digit4);
    assert!(count(&mut app, "Their badge opens the east gate") > 0);
    tap(&mut app, KeyCode::Enter);
    let brief = campaign(&app).mission().unwrap().third_shift.unwrap();
    assert_eq!(brief.worker(), Worker::InCustody);
    assert!(brief.ledger() && brief.traced());
    repack(&app, &dir.path().join("campaign.json"));
    let mut app = game(dir, true);
    app.update();
    // Fork the live operation and leave Das behind. Only Okoro can testify.
    let mut solo = campaign(&app).clone();
    let plan = solo.mission().unwrap();
    let mut lost = solo.start_operation(plan);
    sim::replay::apply(
        &mut lost,
        &sim::replay::Command::Battle(sim::battle::Command::Abandon { unit: UnitId(1) }),
    )
    .unwrap();
    solo.debrief(&sim::results::mission_report(&lost, plan.context))
        .unwrap();
    for _ in 0..3 {
        solo.wait().unwrap();
    }
    assert_eq!(solo.returnees(), Some(sim::city::Returnees::Okoro));
    let terrace = Building::Amarant.district();
    for _ in 0..8 {
        if solo
            .incident(terrace)
            .is_some_and(|i| i.early_ward.is_some())
        {
            break;
        }
        solo.wait().unwrap();
    }
    assert_eq!(
        solo.incident(terrace).unwrap().early_ward,
        Some(sim::battle::early_ward::Returnee::Okoro)
    );
    assert_eq!(count(&mut app, "Gold · East inspection post"), 1);
    walk_to(&mut app, CLOCK);
    app.update();
    assert_eq!(count(&mut app, "All five clocked in"), 1);
    let hash = state_hash(app.world().resource::<BattleSim>().state());
    let mut app = game(dir, true);
    assert_eq!(
        state_hash(app.world().resource::<BattleSim>().state()),
        hash
    );
    assert!(
        std::fs::read_dir(dir.path().join("recordings"))
            .unwrap()
            .any(|e| state_hash(&replay_file(&e.unwrap().path()).unwrap()) == hash)
    );
    dispatch(&mut app);
    for _ in 0..20 {
        app.update();
    }
    assert!(count(&mut app, "P. Das safe") > 0);
    tap(&mut app, KeyCode::Enter);
    let mut app = game(dir, true);
    let city = campaign(&app);
    let file = city.opening_file().unwrap();
    let report = file.below.unwrap();
    assert_eq!(report.das, Das::Rescued);
    assert_eq!(report.shift.roll, Roll::Bureau);
    assert_eq!(
        file.encounter.unwrap().passage,
        sim::battle::taps::Passage::Custody
    );
    assert_eq!(
        INSPECTORS.map(|i| city.inspector_file(i).unwrap()),
        register(city, [Finding::Safe, Finding::Safe])
    );
    tap(&mut app, KeyCode::KeyB);
    assert_eq!(count(&mut app, "P. Das safe · Master roll secured"), 1);
    tap(&mut app, KeyCode::Escape);
    returnee_assessment(dir, app);
}

/// The five names in order, with the worker's custody on their own entry.
fn register(
    c: &sim::city::Campaign,
    [okoro, das]: [sim::city::Finding; 2],
) -> [sim::city::Finding; 5] {
    use sim::city::{Finding, INSPECTORS, Inspector};
    INSPECTORS.map(|who| match who {
        Inspector::Okoro => okoro,
        Inspector::Das => das,
        _ if c.changed().inspector() == Some(who) => Finding::InCustody,
        _ => Finding::Missing,
    })
}

// Use the actual HQ buttons, with the rectangle supplied by the headless test.
fn click_hq(app: &mut App, caption: &str) {
    let world = app.world_mut();
    let control = world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .find(|(text, _)| text.0.starts_with(caption))
        .unwrap_or_else(|| panic!("missing control {caption}"))
        .1
        .parent();
    let point = Vec2::new(320., 200.);
    world.get_mut::<ComputedNode>(control).unwrap().size = Vec2::splat(34.);
    world
        .entity_mut(control)
        .insert(UiGlobalTransform::from_translation(point));
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .set_cursor_position(Some(point));
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .reset_all();
}

fn returnee_assessment(dir: &tempfile::TempDir, mut app: App) {
    use sim::{
        city::{CityEvent, Research, Returnees, STUDY_COST},
        headquarters::{Room, RoomStatus},
    };
    let file = campaign(&app).opening_file();
    let path = dir.path().join("campaign.json");
    // Replay a pre-assessment journal after the roll was secured.
    let mut old: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    if lost_tomas(&app) {
        old["version"] = 26.into();
        without_issue(&mut old);
        std::fs::write(&path, old.to_string()).unwrap();
    }
    app = game(dir, true);
    tap(&mut app, KeyCode::Space);
    assert!(campaign(&app).returnees().is_none());
    tap(&mut app, KeyCode::Space);
    assert_eq!(campaign(&app).returnees(), Some(Returnees::DasAndOkoro));
    assert!(
        app.world()
            .resource::<megacity_tactics::city::CityLayer>()
            .news
            .contains(&CityEvent::ReturneesObserved)
    );
    tap(&mut app, KeyCode::KeyB);
    tap(&mut app, KeyCode::Digit1);
    assert_eq!(count(&mut app, "blank wall"), 1);
    assert_eq!(count(&mut app, "Across town"), 1);
    assert_eq!(count(&mut app, "day early"), 1);
    assert_eq!(count(&mut app, "restore the laboratory"), 1);
    tap(&mut app, KeyCode::Escape);
    for room in [Room::Quarters, Room::Laboratory] {
        while campaign(&app).funding() < room.price() + STUDY_COST {
            let before = campaign(&app).funding();
            click_hq(&mut app, "Wait a day");
            assert!(campaign(&app).funding() > before);
        }
        click_hq(&mut app, &format!("Restore  {}", room.price()));
        assert_eq!(campaign(&app).headquarters().project(), Some(room));
        for _ in 0..room.days() {
            click_hq(&mut app, "Wait a day");
        }
        assert_eq!(
            campaign(&app)
                .headquarters()
                .status(room, campaign(&app).day()),
            RoomStatus::Open
        );
    }
    // Enter on the ledger tours the office even when an assessment is available.
    let before_tour = campaign(&app).clone();
    tap(&mut app, KeyCode::Enter);
    assert_eq!(count(&mut app, "Headquarters"), 1);
    tap(&mut app, KeyCode::Digit1);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(count(&mut app, "Headquarters"), 1);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(campaign(&app), &before_tour);
    click_hq(&mut app, "The Returnees");
    assert_eq!(count(&mut app, "Lab exposure +1"), 1);
    assert_eq!(count(&mut app, "Assess exposure"), 1);
    let funds = campaign(&app).funding();
    tap(&mut app, KeyCode::Enter);
    assert_eq!(count(&mut app, "Observation in progress"), 1);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(campaign(&app).funding(), funds - STUDY_COST);
    let mut resumed = game(dir, true);
    assert_eq!(campaign(&resumed), campaign(&app));
    assert!(matches!(
        campaign(&resumed).assessment(),
        Research::Studying { .. }
    ));
    let mut invalid: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(invalid["version"], megacity_tactics::saves::VERSION);
    invalid["version"] = 26.into();
    let premature = dir.path().join("premature.json");
    std::fs::write(&premature, invalid.to_string()).unwrap();
    assert!(megacity_tactics::saves::install_opening(&mut App::new(), premature).is_err());
    invalid["version"] = 27.into();
    invalid["history"]
        .as_array_mut()
        .unwrap()
        .push("AssessExposure".into());
    let duplicate = dir.path().join("duplicate.json");
    std::fs::write(&duplicate, invalid.to_string()).unwrap();
    assert!(megacity_tactics::saves::install_opening(&mut App::new(), duplicate).is_err());
    // Filing a normal deployment also completes the work, even with no survivors.
    let mut active = campaign(&resumed).clone();
    let ward = active
        .districts()
        .iter()
        .find(|d| active.incident(d.id).is_some())
        .unwrap()
        .id;
    let plan = active.launch(ward).unwrap();
    let mut state = active.start_operation(plan);
    sim::replay::apply(
        &mut state,
        &sim::replay::Command::Battle(sim::battle::Command::Abandon { unit: UnitId(1) }),
    )
    .unwrap();
    let events = active
        .debrief(&sim::results::mission_report(&state, plan.context))
        .unwrap();
    assert!(events.contains(&CityEvent::BaselineFiled));
    assert!(matches!(active.assessment(), Research::Complete(_)));
    tap(&mut resumed, KeyCode::Space);
    assert!(
        resumed
            .world()
            .resource::<megacity_tactics::city::CityLayer>()
            .news
            .contains(&CityEvent::BaselineFiled)
    );
    let mut restored = game(dir, true);
    assert_eq!(campaign(&restored), campaign(&resumed));
    assert_eq!(campaign(&restored).opening_file(), file);
    tap(&mut restored, KeyCode::KeyB);
    tap(&mut restored, KeyCode::Digit1);
    assert_eq!(count(&mut restored, "Baseline filed · Cause unknown"), 1);
    assert_eq!(count(&mut restored, "separate interview"), 1);
    assert_eq!(count(&mut restored, "Assess exposure"), 0);
    tap(&mut restored, KeyCode::Escape);
    tap(&mut restored, KeyCode::Escape);
    early_ward_and_screening(dir, restored);
}

fn early_ward_and_screening(dir: &tempfile::TempDir, mut app: App) {
    use sim::{
        battle::early_ward::{DESK, Disposition, PATIENTS, Returnee},
        city::{CityEvent, Research, STUDY_COST},
        sites::Building,
    };
    let district = Building::Amarant.district();
    for _ in 0..16 {
        if campaign(&app)
            .incident(district)
            .is_some_and(|a| a.early_ward.is_some())
            && campaign(&app).funding() >= STUDY_COST
        {
            break;
        }
        tap(&mut app, KeyCode::Space);
    }
    assert_eq!(
        campaign(&app).incident(district).unwrap().early_ward,
        Some(Returnee::Das)
    );
    let tomas = campaign(&app).opening_file().unwrap().encounter;
    // The register changes on a second loss, the previous observations do not.
    let mut missed = campaign(&app).clone();
    let plan = missed.launch(district).unwrap();
    let mut state = missed.start_operation(plan);
    sim::replay::apply(
        &mut state,
        &sim::replay::Command::Battle(sim::battle::Command::Abandon { unit: UnitId(1) }),
    )
    .unwrap();
    missed
        .debrief(&sim::results::mission_report(&state, plan.context))
        .unwrap();
    assert_eq!(
        missed.inspector_file(sim::city::Inspector::Das),
        Some(sim::city::Finding::Unconfirmed)
    );
    assert_eq!(missed.returnees(), Some(sim::city::Returnees::DasAndOkoro));
    assert_eq!(missed.screening(), Research::Missing);
    tap(&mut app, KeyCode::Digit3);
    assert!(count(&mut app, "Amarant wants custody") > 0);
    tap(&mut app, KeyCode::Enter);
    app.update();
    assert_eq!(count(&mut app, "C20 P. Das"), 1);
    walk_to(&mut app, DESK);
    app.update();
    let hash = state_hash(app.world().resource::<BattleSim>().state());
    let mut app = game(dir, true);
    assert_eq!(
        state_hash(app.world().resource::<BattleSim>().state()),
        hash
    );
    assert!(
        std::fs::read_dir(dir.path().join("recordings"))
            .unwrap()
            .any(|e| state_hash(&replay_file(&e.unwrap().path()).unwrap()) == hash)
    );
    dispatch(&mut app);
    for _ in 0..20 {
        app.update();
    }
    assert!(count(&mut app, "Amarant care") > 0);
    tap(&mut app, KeyCode::Enter);
    let mut app = game(dir, true);
    let file = campaign(&app).opening_file().unwrap();
    assert_eq!(file.encounter, tomas);
    let report = file.ward.unwrap();
    assert!(report.ward.transfer && report.recovered() >= 2);
    assert_eq!(campaign(&app).screening(), Research::Recovered(district));
    while campaign(&app).funding() < STUDY_COST {
        tap(&mut app, KeyCode::Space);
    }
    tap(&mut app, KeyCode::KeyB);
    tap(&mut app, KeyCode::Digit1);
    assert_eq!(count(&mut app, "Screen patients"), 1);
    let funds = campaign(&app).funding();
    click_hq(&mut app, "Screen patients");
    tap(&mut app, KeyCode::Enter);
    assert_eq!(campaign(&app).funding(), funds - STUDY_COST);
    assert_eq!(count(&mut app, "Screening in progress"), 1);
    assert_eq!(count(&mut app, "Active link"), 0);
    let mut resumed = game(dir, true);
    assert_eq!(campaign(&app), campaign(&resumed));
    let Research::Studying { ready_day, .. } = campaign(&resumed).screening() else {
        panic!()
    };
    assert_eq!(ready_day, campaign(&resumed).day() + 3);
    for _ in 0..3 {
        tap(&mut resumed, KeyCode::Space);
    }
    assert!(
        resumed
            .world()
            .resource::<megacity_tactics::city::CityLayer>()
            .news
            .contains(&CityEvent::ScreeningFiled)
    );
    let mut reviewed = game(dir, true);
    assert_eq!(campaign(&reviewed), campaign(&resumed));
    tap(&mut reviewed, KeyCode::KeyB);
    tap(&mut reviewed, KeyCode::Digit1);
    assert_eq!(count(&mut reviewed, "Screen patients"), 0);
    for (id, fate) in PATIENTS.into_iter().zip(report.patients) {
        assert_eq!(
            campaign(&reviewed).diagnosis(id).is_some(),
            fate == Disposition::Evacuated
        );
    }
    let labels = ["Trauma ·", "Exposure ·", "Active link ·"];
    assert_eq!(
        labels
            .map(|l| count(&mut reviewed, l))
            .into_iter()
            .sum::<usize>(),
        report.recovered()
    );
    suppression_therapy(dir, reviewed);
}

fn suppression_therapy(dir: &tempfile::TempDir, mut app: App) {
    use sim::{
        boards::Clue,
        city::{CityEvent, Diagnosis, PatientCare, Suppression, THERAPY_COST},
    };
    let id = campaign(&app).linked_patient().unwrap();
    let before = campaign(&app).clone();
    assert_eq!(count(&mut app, "Suppression therapy"), 1);
    assert_eq!(count(&mut app, "Amarant care"), 1);
    if lost_tomas(&app) {
        tap(&mut app, KeyCode::Enter);
    } else {
        click_hq(&mut app, "Suppression therapy");
    }
    tap(&mut app, KeyCode::Enter);
    assert_eq!(campaign(&app).funding(), before.funding() - THERAPY_COST);
    assert_eq!(count(&mut app, "Suppression underway"), 1);
    let mut resumed = game(dir, true);
    assert_eq!(campaign(&app), campaign(&resumed));
    let path = dir.path().join("campaign.json");
    let mut invalid: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        invalid["history"].as_array().unwrap().last().unwrap(),
        "SuppressLink"
    );
    invalid["version"] = 65.into();
    let premature = dir.path().join("premature-therapy.json");
    std::fs::write(&premature, invalid.to_string()).unwrap();
    assert!(megacity_tactics::saves::install_opening(&mut App::new(), premature).is_err());
    tap(&mut resumed, KeyCode::Space);
    assert!(
        resumed
            .world()
            .resource::<megacity_tactics::city::CityLayer>()
            .news
            .contains(&CityEvent::PatientStabilised(id))
    );
    let mut reviewed = game(dir, true);
    assert_eq!(campaign(&reviewed), campaign(&resumed));
    let c = campaign(&reviewed);
    assert_eq!(
        c.patient_care(id),
        Some(PatientCare::Isolation(Suppression::Stable))
    );
    assert_eq!(c.diagnosis(id), Some(Diagnosis::ActiveLink));
    assert_eq!(c.opening_file(), before.opening_file());
    assert!(
        c.evidence()
            .iter()
            .any(|&(clue, _)| clue == Clue::WardAccount)
    );
    tap(&mut reviewed, KeyCode::KeyB);
    tap(&mut reviewed, KeyCode::Digit1);
    assert_eq!(count(&mut reviewed, "Stable under suppression"), 1);
    assert_eq!(count(&mut reviewed, "Suppression therapy"), 0);
    tap(&mut reviewed, KeyCode::Enter);
    assert_eq!(campaign(&reviewed), campaign(&resumed));
}

#[test]
fn third_shift_without_a_ledger_reveals_the_post_at_the_time_desk() {
    use sim::battle::shift::{DESK, POST};
    let dir = tempfile::tempdir().unwrap();
    let mut app = game(&dir, true);
    app.world_mut()
        .resource_mut::<BattleSim>()
        .launch(megacity_tactics::playtest::third_shift());
    let marked = |app: &App| {
        let b = app.world().resource::<BattleSim>().battle().unwrap();
        b.objective().markers(b).contains(&POST)
    };
    assert!(!marked(&app));
    walk_to(&mut app, DESK);
    assert!(marked(&app));
    let sim = app.world().resource::<BattleSim>();
    let hash = state_hash(sim.state());
    assert!(
        std::fs::read_dir(dir.path().join("recordings"))
            .unwrap()
            .any(|e| state_hash(&replay_file(&e.unwrap().path()).unwrap()) == hash)
    );
    app.world_mut().resource_mut::<BattleSim>().restart();
    assert!(!marked(&app));
    // Let the worker take the roll. The ordinary rescue route must still work.
    for _ in 0..60 {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        if sim.battle().unwrap().round_number() >= 8 {
            break;
        }
        sim.send(sim::battle::Command::EndTurn);
    }
    walk_to(&mut app, DESK);
    dispatch(&mut app);
    let b = app.world().resource::<BattleSim>().battle().unwrap();
    let r = b.field_report().unwrap().shift.unwrap();
    assert_eq!(r.das, sim::battle::shift::Das::Rescued);
    assert_eq!(r.shift.roll, sim::battle::shift::Roll::Taken);
    assert!(r.shift.read);
}

#[test]
fn opening_rejects_an_ordinary_save_without_replacing_it() {
    use megacity_tactics::saves;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ordinary.json");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(BattleSim::new(prototype_state()));
    saves::install(&mut app, path.clone()).unwrap();
    app.update();
    let before = std::fs::read(&path).unwrap();
    assert!(saves::install_opening(&mut App::new(), path.clone()).is_err());
    assert_eq!(std::fs::read(path).unwrap(), before);
    assert_eq!(campaign(&app).roster().members().len(), 4);
    assert!(campaign(&app).opening_file().is_none());
}

#[test]
fn title_new_campaign_protects_existing_files_and_continue_resumes_the_lift() {
    let dir = tempfile::tempdir().unwrap();
    let occupied = dir.path().join("daymark-001.json");
    std::fs::write(&occupied, b"broken").unwrap();
    std::fs::write(dir.path().join("controls.json"), b"{}").unwrap();
    let mut app = title(&dir);
    assert_eq!(count(&mut app, "New Campaign"), 1);
    assert_eq!(count(&mut app, "Day 1"), 0);
    assert_eq!(count(&mut app, "Five inspectors overdue"), 0);
    // The broken slot stays on the list, so Continue is selected first.
    tap(&mut app, KeyCode::ArrowDown);
    read_briefing_and_begin(&mut app);
    app.update();
    assert_eq!(count(&mut app, "Five inspectors overdue"), 2);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    assert_eq!(std::fs::read(&occupied).unwrap(), b"broken");
    assert!(dir.path().join("daymark-002.json").is_file());
    tap(&mut app, KeyCode::Digit2);
    for _ in 0..6 {
        tap(&mut app, KeyCode::Enter);
    }
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(count(&mut app, "Take command"), 1);
    tap(&mut app, KeyCode::Enter);
    let expected = state_hash(app.world().resource::<BattleSim>().state());
    drop(app);
    let mut restored = title(&dir);
    tap(&mut restored, KeyCode::Enter);
    restored.update();
    assert_eq!(
        state_hash(restored.world().resource::<BattleSim>().state()),
        expected
    );
    assert_eq!(count(&mut restored, "Five inspectors overdue"), 0);
    assert_eq!(count(&mut restored, "Continue"), 0);
}

#[test]
fn a_new_campaign_opens_with_a_briefing_that_can_be_paged_left_or_skipped() {
    use KeyCode::{ArrowLeft, Enter, Escape};
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("daymark-001.json");
    let mut app = title(&dir);
    tap(&mut app, Enter);
    assert_eq!(count(&mut app, "BRIEFING  1 OF 3"), 1);
    assert_eq!(count(&mut app, "New Campaign"), 0);
    tap(&mut app, Enter);
    assert_eq!(count(&mut app, "BRIEFING  2 OF 3"), 1);
    tap(&mut app, Enter);
    assert_eq!(count(&mut app, "BRIEFING  3 OF 3"), 1);
    assert_eq!(count(&mut app, "Skip briefing"), 0);
    // Esc turns back a page at a time, and leaving never makes a save.
    for page in ["2 OF 3", "1 OF 3"] {
        tap(&mut app, Escape);
        assert_eq!(count(&mut app, page), 1);
    }
    tap(&mut app, Escape);
    assert_eq!(count(&mut app, "New Campaign"), 1);
    assert_eq!(count(&mut app, "BRIEFING"), 0);
    assert!(!slot.exists());
    // New Campaign is still selected. Skip sits beside Next.
    tap(&mut app, Enter);
    tap(&mut app, ArrowLeft);
    tap(&mut app, Enter);
    app.update();
    assert!(slot.is_file());
    assert_eq!(count(&mut app, "Five inspectors overdue"), 2);
    assert_eq!(count(&mut app, "BRIEFING"), 0);
}

#[test]
fn a_failed_start_returns_from_the_briefing_to_an_error_on_the_menu() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = title(&dir);
    // A file where the saves folder should be stops the slot from being written.
    std::fs::remove_dir_all(dir.path()).unwrap();
    std::fs::write(dir.path(), b"").unwrap();
    read_briefing_and_begin(&mut app);
    app.update();
    assert_eq!(count(&mut app, "New Campaign"), 1);
    assert_eq!(count(&mut app, "Cannot open campaign"), 1);
    std::fs::remove_file(dir.path()).unwrap();
}

#[test]
fn loading_a_missing_slot_stays_on_the_menu_and_never_creates_a_replacement() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("legacy.json");
    let mut old = App::new();
    old.add_plugins(MinimalPlugins)
        .insert_resource(BattleSim::new(prototype_state()));
    megacity_tactics::saves::install(&mut old, path.clone()).unwrap();
    old.update();
    let bytes = std::fs::read(&path).unwrap();
    let mut app = title(&dir);
    for key in [KeyCode::ArrowDown, KeyCode::ArrowDown, KeyCode::Enter] {
        tap(&mut app, key);
    }
    assert_eq!(count(&mut app, "legacy"), 2);
    std::fs::remove_file(&path).unwrap();
    tap(&mut app, KeyCode::Enter);
    app.update();
    assert_eq!(count(&mut app, "Save missing"), 1);
    assert!(!path.exists());
    std::fs::write(&path, b"{}").unwrap();
    tap(&mut app, KeyCode::Enter);
    app.update();
    assert_eq!(std::fs::read(&path).unwrap(), b"{}");
    assert_eq!(count(&mut app, "Invalid or incompatible"), 1);
    std::fs::write(&path, bytes).unwrap();
    tap(&mut app, KeyCode::Enter);
    app.update();
    assert_eq!(campaign(&app).day(), 1);
    assert_eq!(count(&mut app, "DAYMARK"), 1);
    assert_eq!(count(&mut app, "New Campaign"), 0);
}

#[test]
fn settings_and_developer_playtests_leave_the_campaign_unstarted() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = title(&dir);
    for key in [KeyCode::ArrowDown, KeyCode::Enter, KeyCode::Enter] {
        tap(&mut app, key);
    }
    assert_eq!(count(&mut app, "Sound     ·     Off"), 1);
    for key in [
        KeyCode::Escape,
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::Enter,
    ] {
        tap(&mut app, key);
    }
    app.update();
    assert_eq!(count(&mut app, "PLAYTESTS"), 1);
    tap(&mut app, KeyCode::Digit1);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::Enter);
    app.update();
    assert_eq!(count(&mut app, "PLAYTESTS"), 1);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(count(&mut app, "Political missions"), 1);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    app.update();
    assert_eq!(count(&mut app, "Five inspectors overdue"), 2);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(count(&mut app, "Political missions"), 1);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(count(&mut app, "New Campaign"), 1);
    assert!(!std::fs::read_dir(dir.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .path()
            .extension()
            .is_some_and(|e| e == "json")
    }));
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::ArrowUp);
    read_briefing_and_begin(&mut app);
    app.update();
    assert_eq!(count(&mut app, "Five inspectors overdue"), 2);
}

#[test]
fn two_taps_opens_from_developer_playtests_without_creating_a_save() {
    use KeyCode::{ArrowDown, Enter};
    let dir = tempfile::tempdir().unwrap();
    let mut app = title(&dir);
    for key in [
        ArrowDown, ArrowDown, Enter, ArrowDown, ArrowDown, ArrowDown, Enter,
    ] {
        tap(&mut app, key);
    }
    app.update();
    let sim = app.world().resource::<BattleSim>();
    assert_eq!(
        sim.battle().unwrap().two_taps().unwrap().lead,
        sim::battle::taps::Lead::Manifest
    );
    assert!(!std::fs::read_dir(dir.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .path()
            .extension()
            .is_some_and(|e| e == "json")
    }));
}

// Title pages select their first row on entry. Find a row by its displayed
// caption so adding another study cannot redirect a test into the wrong case.
fn open_title_row(app: &mut App, caption: &str) {
    let world = app.world_mut();
    let mut rows: Vec<_> = world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .filter_map(|(text, parent)| {
            let node = world.get::<Node>(parent.parent())?;
            let Val::Px(y) = node.top else { return None };
            (node.border.left == px(1.)).then_some(())?;
            Some((y, text.0.clone()))
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let index = rows
        .iter()
        .position(|(_, name)| name == caption)
        .unwrap_or_else(|| panic!("missing {caption} in {rows:?}"));
    for _ in 0..index {
        tap(app, KeyCode::ArrowDown);
    }
    tap(app, KeyCode::Enter);
}

#[test]
fn developer_pages_return_from_a_creature_and_a_city_section_without_saving() {
    use KeyCode::{ArrowDown, ArrowUp, Enter, Escape};
    let dir = tempfile::tempdir().unwrap();
    let mut app = title(&dir);
    for key in [ArrowDown, ArrowDown, Enter, ArrowUp, ArrowUp, Enter] {
        tap(&mut app, key);
    }
    assert_eq!(count(&mut app, "Large Stoker"), 1);
    for key in [Enter, Escape, Enter] {
        tap(&mut app, key);
    }
    app.update();
    assert_eq!(count(&mut app, "Large Stoker"), 1);
    for key in [ArrowUp, ArrowUp, Enter] {
        tap(&mut app, key);
    }
    assert_eq!(count(&mut app, "Below — The Third Shift"), 1);
    app.update();
    open_title_row(&mut app, "The Early Ward");
    app.update();
    assert!(
        app.world()
            .resource::<BattleSim>()
            .battle()
            .unwrap()
            .early_ward()
            .is_some()
    );
    tap(&mut app, Escape);
    tap(&mut app, Enter);
    app.update();
    assert_eq!(count(&mut app, "The Early Ward"), 1);
    // Returning preserves the highlighted ward row. Next page is one row below, and on that page
    // it is under the other three.
    for key in [
        ArrowDown, Enter, ArrowDown, ArrowDown, ArrowDown, ArrowDown, Enter,
    ] {
        tap(&mut app, key);
    }
    app.update();
    assert_eq!(count(&mut app, "Amarant"), 1);
    open_title_row(&mut app, "Amarant");
    let (_, amarant) = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "amarant")
        .unwrap();
    assert_eq!(
        app.world().resource::<BattleSim>().location(),
        Some(amarant.location)
    );
    tap(&mut app, Escape);
    tap(&mut app, Enter);
    app.update();
    assert_eq!(count(&mut app, "Amarant"), 1);
    assert!(
        std::fs::read_dir(dir.path())
            .unwrap()
            .all(|entry| entry.unwrap().file_name() == "recordings")
    );
}

#[test]
fn continue_selects_the_newest_journal_and_load_can_reach_the_oldest() {
    use KeyCode::{ArrowDown, ArrowUp, Enter};
    use std::time::{Duration, UNIX_EPOCH};

    let dir = tempfile::tempdir().unwrap();
    let mut new = title(&dir);
    read_briefing_and_begin(&mut new);
    drop(new);
    let oldest = dir.path().join("daymark-001.json");
    std::fs::File::open(&oldest)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(1))
        .unwrap();

    // Keep the newest filename last alphabetically, independent of filesystem clock resolution.
    let mut old = App::new();
    old.add_plugins(MinimalPlugins)
        .insert_resource(BattleSim::new(prototype_state()));
    let legacy = dir.path().join("zulu.json");
    megacity_tactics::saves::install(&mut old, legacy.clone()).unwrap();
    old.update();
    for name in ["alpha", "bravo", "charlie"] {
        let path = dir.path().join(format!("{name}.json"));
        std::fs::copy(&legacy, &path).unwrap();
        std::fs::File::open(&path)
            .unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(2))
            .unwrap();
    }
    let mut app = title(&dir);
    assert_eq!(count(&mut app, "Resume zulu"), 1);
    tap(&mut app, Enter);
    app.update();
    assert_eq!(count(&mut app, "DAYMARK"), 1);
    drop(app);
    let mut app = title(&dir);
    for key in [ArrowDown, ArrowDown, Enter, ArrowUp, ArrowUp, Enter] {
        tap(&mut app, key);
    }
    assert_eq!(count(&mut app, "2 OF 2"), 1);
    tap(&mut app, Enter);
    app.update();
    assert_eq!(count(&mut app, "Five inspectors overdue"), 2);
}

#[test]
fn disclosure_desk_previews_files_restarts_and_returns_without_a_save() {
    use KeyCode::{ArrowDown, ArrowUp, Enter, Escape};
    let dir = tempfile::tempdir().unwrap();
    let mut app = title(&dir);
    for key in [ArrowDown, ArrowDown, Enter, ArrowUp, ArrowUp, Enter] {
        tap(&mut app, key);
    }
    open_title_row(&mut app, "Selective disclosure");
    app.update();
    assert_eq!(count(&mut app, "The night register"), 1);
    assert_eq!(count(&mut app, "File report"), 1);
    tap(&mut app, ArrowDown);
    assert_eq!(count(&mut app, "Pax gets the evidence"), 1);
    assert_eq!(count(&mut app, "Filed   0 / 3"), 1);
    tap(&mut app, Enter);
    assert_eq!(count(&mut app, "The locked ward"), 1);
    assert_eq!(count(&mut app, "Mission heat +1"), 1);
    for key in [ArrowUp, ArrowUp] {
        tap(&mut app, key);
    }
    assert_eq!(count(&mut app, "Stipend +10"), 1);
    tap(&mut app, ArrowUp);
    assert_eq!(count(&mut app, "Panorama exposes Amarant"), 1);
    tap(&mut app, Enter);
    assert_eq!(count(&mut app, "The discharge slips"), 1);
    tap(&mut app, ArrowUp);
    tap(&mut app, Enter);
    assert_eq!(count(&mut app, "Try again"), 1);
    assert_eq!(count(&mut app, "Panorama exposes Amarant"), 1);
    assert_eq!(count(&mut app, "File report"), 0);
    tap(&mut app, Enter);
    assert_eq!(count(&mut app, "Filed   0 / 3"), 1);
    tap(&mut app, Escape);
    app.update();
    assert_eq!(count(&mut app, "Selective disclosure"), 1);
    assert_eq!(count(&mut app, "File report"), 0);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
}
