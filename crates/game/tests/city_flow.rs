//! The city map wired to the battle (ADR 0015): choosing a district launches its mission
//! with the district's heat, Enter on the results debriefs it, and heat carries over.

mod support;
use std::io::Write;
use support::shortcut;

use bevy::prelude::*;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePaused, BattlePlugin, BattleSim, CombatLogExpanded};
use megacity_tactics::camera::CameraTarget;
use megacity_tactics::city::{CityLayer, CityPlugin};
use megacity_tactics::playtest::replay_file;
use megacity_tactics::results::{MissionResults, ResultsPlugin};
use megacity_tactics::saves::VERSION;
use sim::battle::{Command, Outcome};
use sim::heat::{DECAY_PER_DAY, DistrictId};
use sim::prototype_map::{prototype_map, prototype_state};
use sim::replay::state_hash;
use sim::turn::UnitId;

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

/// Take the mission that just started in `path` back to the packed block of version 45, so
/// that what is played from here can stand in for an older journal.
fn repack(game: &App, path: &std::path::Path) {
    let mut campaign = city(game).campaign.clone();
    campaign.play_without(sim::city::Rule::Spread).unwrap();
    campaign.play_without(sim::city::Rule::Goods).unwrap();
    campaign.play_without(sim::city::Rule::Breach).unwrap();
    let plan = campaign.play_without(sim::city::Rule::Fieldcraft).unwrap();
    let hash = state_hash(&campaign.start_operation(plan));
    let mut journal: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let attempt = journal["active"].as_object_mut().unwrap();
    assert!(attempt["commands"].as_array().unwrap().is_empty());
    attempt.remove("spread").unwrap();
    attempt.remove("talents");
    attempt.remove("reflexes");
    attempt.remove("streetcraft").unwrap();
    attempt.remove("goods");
    attempt.remove("breach");
    attempt.remove("borer");
    attempt.remove("husk");
    attempt.remove("murmuration");
    attempt.remove("fieldcraft").unwrap();
    attempt.insert("start_hash".into(), hash.into());
    attempt.insert("hash".into(), hash.into());
    // What the squad saw from the other positions.
    journal.as_object_mut().unwrap().remove("terrain");
    std::fs::write(path, journal.to_string()).unwrap();
}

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

fn finish(app: &mut App) {
    // Drive a real outcome through logged commands so a reload can independently
    // reconstruct the report and its funding, heat and standing changes.
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    for _ in 0..120 {
        let b = sim.battle().unwrap();
        if b.outcome().is_some() {
            break;
        }
        let id = b.active().unwrap();
        if b.unit(id).unwrap().side() == sim::battle::Side::Squad {
            sim.send(Command::Ignite { unit: id });
        }
        sim.send(Command::EndTurn);
    }
    assert!(sim.battle().unwrap().outcome().is_some());
}

#[test]
fn restarting_at_results_cannot_debrief_or_save_the_previous_attempt() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let mut running = app();
    megacity_tactics::saves::install(&mut running, path.clone()).unwrap();
    let key = open_district(&running).0;
    tap(&mut running, key);
    finish(&mut running);
    running.update();
    let old = running.world().resource::<MissionResults>().clone();
    assert!(old.0.is_some());
    let before = city(&running).campaign.clone();
    tap(&mut running, KeyCode::Escape);
    tap(&mut running, KeyCode::KeyR);
    tap(&mut running, KeyCode::Enter);
    assert!(running.world().resource::<MissionResults>().0.is_none());
    // Even a stale panel cannot authorize a debrief.
    running.insert_resource(old);
    tap(&mut running, KeyCode::Enter);
    assert_eq!(city(&running).campaign, before);
    let mut restored = app();
    megacity_tactics::saves::install(&mut restored, path).unwrap();
    assert_eq!(city(&restored).campaign, before);
    assert!(restored.world().resource::<BattleSim>().log().is_empty());
}

#[test]
fn the_game_starts_on_the_city_map_with_the_battle_paused() {
    let app = app();
    assert!(paused(&app));
    assert!(city(&app).campaign.mission().is_none());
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
fn daymark_headquarters_uses_the_operational_name_while_the_archive_is_sealed() {
    let mut app = app();
    let texts = |app: &mut App| {
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|text| text.as_str().to_uppercase())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let map = texts(&mut app);
    assert!(map.contains("DAYMARK"));
    tap(&mut app, KeyCode::KeyI);
    let file = texts(&mut app);
    assert!(file.contains("VIGIL"));
    tap(&mut app, KeyCode::KeyB);
    let office = texts(&mut app);
    assert!(office.contains("VIGIL"));
    assert!(office.contains("SO THAT THE CITY MAY SLEEP."));
    assert!(office.contains("CARETAKER’S OFFICE"));
    tap(&mut app, KeyCode::KeyM);
    let mail = texts(&mut app);
    assert!(mail.contains("BUREAU OF CIVIC ASSURANCE"));
    assert!(!mail.contains("VIGIL"));
    for screen in [map, file, office, mail] {
        assert!(!screen.contains("CALYX"));
        assert!(!screen.contains("OFFICE OF CIVIC CONTINUITY"));
    }
}

#[test]
fn landmark_keys_only_control_the_active_screen() {
    let mut app = app();
    let (launch, district) = open_district(&app);
    let before = city(&app).campaign.clone();
    let focus = app.world().resource::<CameraTarget>().focus;
    let shows = |app: &mut App, name: &str| {
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .any(|t| t.as_str() == name)
    };
    tap(&mut app, KeyCode::KeyL);
    assert!(shows(&mut app, "Senate of Daymark"));
    assert!(!app.world().resource::<CombatLogExpanded>().0);
    tap(&mut app, KeyCode::ArrowRight);
    assert!(shows(&mut app, "Wellspring Authority"));
    assert_eq!(app.world().resource::<CameraTarget>().focus, focus);
    tap(&mut app, KeyCode::ArrowLeft);
    assert!(shows(&mut app, "Senate of Daymark"));
    assert_eq!(app.world().resource::<CameraTarget>().focus, focus);
    tap(&mut app, KeyCode::Space);
    tap(&mut app, launch);
    assert_eq!(city(&app).campaign, before);
    assert!(paused(&app) && city(&app).campaign.mission().is_none());
    assert!(app.world().resource::<BattleSim>().log().is_empty());

    tap(&mut app, KeyCode::Escape);
    tap(&mut app, launch);
    assert_eq!(
        city(&app).campaign.mission().map(|m| m.district),
        Some(district)
    );
    tap(&mut app, KeyCode::KeyL);
    assert!(app.world().resource::<CombatLogExpanded>().0);
    assert!(!shows(&mut app, "Senate of Daymark"));
    tap(&mut app, KeyCode::Escape);
    assert!(!app.world().resource::<CombatLogExpanded>().0);
}

#[test]
fn district_keys_only_select_shot_modes_after_dispatch() {
    let mut app = app();
    let (key, _) = open_district(&app);
    tap(&mut app, key);
    let mission = city(&app).campaign.mission().unwrap();
    for (key, mode) in [
        (None, "Standard"),
        (Some(KeyCode::Digit3), "Aimed"),
        (Some(KeyCode::Digit1), "Quick"),
        (Some(KeyCode::Digit2), "Standard"),
    ] {
        if let Some(key) = key {
            tap(&mut app, key);
        }
        assert!(
            app.world_mut()
                .query::<&Text>()
                .iter(app.world())
                .any(|t| t.as_str() == mode)
        );
        assert_eq!(city(&app).campaign.mission(), Some(mission));
        assert!(app.world().resource::<BattleSim>().log().is_empty());
    }
}

#[test]
fn heat_from_one_mission_starts_the_next_one_in_that_district() {
    let mut app = app();
    // The test burns the whole field team. Keep a reserve for the return trip.
    let reserve = app
        .world_mut()
        .resource_mut::<CityLayer>()
        .campaign
        .recruit()
        .unwrap();
    let (key, district) = open_district(&app);
    tap(&mut app, key);
    assert!(paused(&app), "review the proposed team with a reserve");
    tap(&mut app, KeyCode::Digit5);
    tap(&mut app, KeyCode::Enter);
    assert!(
        !paused(&app),
        "the battle takes input once a mission launches"
    );
    assert_eq!(
        city(&app).campaign.mission().map(|m| m.district),
        Some(district)
    );

    // Let time beyond the grace period generate real, replayable heat.
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        while sim.battle().unwrap().round_number() <= sim::scrutiny::GRACE_ROUNDS {
            sim.send(Command::EndTurn);
            assert_eq!(sim.refusal(), None);
        }
    }
    finish(&mut app);
    app.update();
    let heat_added = app
        .world()
        .resource::<MissionResults>()
        .0
        .as_ref()
        .unwrap()
        .heat_added;
    assert!(heat_added > DECAY_PER_DAY);
    tap(&mut app, KeyCode::Enter);
    assert!(paused(&app), "back on the city map");
    assert!(city(&app).campaign.mission().is_none());
    assert!(app.world().resource::<MissionResults>().0.is_none());
    assert_eq!(
        city(&app).campaign.heat(district),
        heat_added - DECAY_PER_DAY
    );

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
    assert_eq!(
        sim.battle().unwrap().unit(UnitId(1)).unwrap().soldier(),
        Some(reserve)
    );
    assert_eq!(sim.start().district_heat(), heat);
    assert!(sim.log().is_empty(), "a fresh mission, with a fresh log");
}

#[test]
fn a_playtest_recording_replays_after_a_restart() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = app();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(directory.path().to_owned());
    let (key, _) = open_district(&app);
    tap(&mut app, key);

    // The live recorder captures refusals and the same commands used by the player and AI.
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    sim.send(Command::Delay {
        unit: UnitId(u16::MAX),
    });
    assert!(sim.refusal().is_some());
    for _ in 0..4 {
        tap(&mut app, KeyCode::Space);
    }
    let sim = app.world().resource::<BattleSim>();
    let ticks = sim.state().tick();
    let hash = state_hash(sim.state());
    assert!(ticks > 5, "space passed play through to the enemy");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
    let first = std::fs::read_dir(directory.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();

    let site = city(&app).campaign.mission().unwrap().location;
    let data = std::fs::read_to_string(&first).unwrap();
    let header: serde_json::Value = serde_json::from_str(data.lines().next().unwrap()).unwrap();
    assert_eq!(header["version"], 66);
    assert_eq!(
        header["task"],
        city(&app).campaign.mission().unwrap().task.name()
    );
    assert_eq!(header["site"], site.key());
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::KeyR);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(app.world().resource::<BattleSim>().location(), Some(site));
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 2);
    // A process interrupted in the middle of a write leaves the complete prefix usable.
    std::fs::OpenOptions::new()
        .append(true)
        .open(&first)
        .unwrap()
        .write_all(b"{\"move\":")
        .unwrap();
    let replayed = replay_file(&first).unwrap();
    assert_eq!(replayed.tick(), ticks);
    assert_eq!(state_hash(&replayed), hash);

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_megacity-tactics"))
        .arg("--replay")
        .arg(&first)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        format!("Replayed {ticks} commands. State hash {hash:016x}")
    );
}

#[test]
fn only_legacy_recordings_default_to_pump_street() {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    let expected = sim::prototype_map::prototype_mission(sim::grid::FactionId(1), 2, 3)
        .with_legacy_injuries()
        .without_collapse();
    let mut header = serde_json::json!({
        "version":1,"owner":1,"heat":2,"seed":3,"start_hash":sim::replay::legacy_state_hash(&expected)
    });
    writeln!(file, "{header}").unwrap();
    assert_eq!(
        state_hash(&replay_file(file.path()).unwrap()),
        state_hash(&expected)
    );
    header["version"] = 2.into();
    header.as_object_mut().unwrap().remove("issue");
    header.as_object_mut().unwrap().remove("crew");
    header.as_object_mut().unwrap().remove("salvage");
    header.as_object_mut().unwrap().remove("spread");
    header.as_object_mut().unwrap().remove("talents");
    header.as_object_mut().unwrap().remove("reflexes");
    header.as_object_mut().unwrap().remove("streetcraft");
    header.as_object_mut().unwrap().remove("goods");
    header.as_object_mut().unwrap().remove("breach");
    header.as_object_mut().unwrap().remove("borer");
    header.as_object_mut().unwrap().remove("husk");
    header.as_object_mut().unwrap().remove("murmuration");
    header.as_object_mut().unwrap().remove("fieldcraft");
    for site in [serde_json::Value::Null, "unknown".into()] {
        header["site"] = site;
        std::fs::write(file.path(), format!("{header}\n")).unwrap();
        assert_eq!(
            replay_file(file.path()).unwrap_err().kind(),
            std::io::ErrorKind::InvalidData
        );
    }
}

#[test]
fn reopening_restores_city_then_a_live_mission_and_a_debrief() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let reopen = || {
        let mut fresh = app();
        megacity_tactics::saves::install(&mut fresh, path.clone()).unwrap();
        fresh
    };
    let mut running = reopen();
    tap(&mut running, KeyCode::Space);
    let mut restored = reopen();
    assert_eq!(city(&running).campaign, city(&restored).campaign);
    assert_eq!(city(&running).news, city(&restored).news);
    let i = city(&restored)
        .campaign
        .districts()
        .iter()
        .position(|d| {
            city(&restored)
                .campaign
                .incident(d.id)
                .is_some_and(|a| a.team.is_some())
        })
        .unwrap();
    tap(&mut restored, KEYS[i]);
    let plan = city(&restored).campaign.mission().unwrap();
    restored
        .world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Turn {
            unit: UnitId(1),
            facing: sim::fog::Facing::North,
        });
    restored.update();
    let state = restored.world().resource::<BattleSim>().state();
    let visible = sim::fog::squad_view(state.grid(), state.battle().unwrap());
    let memory = restored
        .world()
        .resource::<megacity_tactics::fog::FogMemory>();
    assert!(
        state
            .grid()
            .iter()
            .any(|(p, _)| memory.knows(p) && !visible.contains(&p)),
        "reload must preserve cells outside current sight"
    );
    let hash = state_hash(state);
    let mut live = reopen();
    assert!(!paused(&live));
    assert_eq!(city(&live).campaign.mission(), Some(plan));
    assert_eq!(
        state_hash(live.world().resource::<BattleSim>().state()),
        hash
    );
    assert_eq!(
        live.world().resource::<BattleSim>().log(),
        restored.world().resource::<BattleSim>().log()
    );
    live.update();
    assert_eq!(
        live.world().resource::<megacity_tactics::fog::FogMemory>(),
        restored
            .world()
            .resource::<megacity_tactics::fog::FogMemory>()
    );
    tap(&mut live, KeyCode::Escape);
    tap(&mut live, KeyCode::KeyR);
    tap(&mut live, KeyCode::Enter);
    let mut restarted = reopen();
    assert!(restarted.world().resource::<BattleSim>().log().is_empty());
    finish(&mut restarted);
    restarted.update();
    let mut results = reopen();
    results.update();
    assert!(results.world().resource::<MissionResults>().0.is_some());
    tap(&mut results, KeyCode::Enter);
    assert!(city(&results).campaign.mission().is_none());
    let debrief = reopen();
    assert!(paused(&debrief));
    assert!(
        city(&debrief)
            .campaign
            .record(plan.location.building())
            .is_some()
    );
    assert_eq!(city(&debrief).campaign, city(&results).campaign);
    assert_eq!(city(&debrief).news, city(&results).news);
}

#[test]
fn containment_can_finish_after_reopening_halfway_through_the_hold() {
    fn finish_round(sim: &mut BattleSim) {
        let battle = sim.battle().unwrap();
        let round = battle.round_number();
        for _ in 0..battle.unit_ids().len() {
            sim.send(Command::EndTurn);
            let b = sim.battle().unwrap();
            if b.outcome().is_some() || b.round_number() != round {
                return;
            }
        }
        panic!("round did not advance");
    }

    let dir = tempfile::tempdir().unwrap();
    let reopen = || {
        let mut fresh = app();
        megacity_tactics::saves::install(&mut fresh, dir.path().join("campaign.json")).unwrap();
        fresh
    };
    let mut running = reopen();
    tap(&mut running, KeyCode::Digit2);
    let mut sim = running.world_mut().resource_mut::<BattleSim>();
    let battle = sim.battle().unwrap();
    assert_eq!(
        battle.objective().task(),
        sim::objectives::Task::Containment
    );
    let seal = battle.objective().markers(battle)[0];
    let unit = UnitId(1);
    let start = battle.unit(unit).unwrap().pos();
    let path =
        sim::path::find_path(sim.state().grid(), start, seal, |p| !battle.grid_free(p)).unwrap();
    let mut practiced = false;
    for to in path.steps {
        let order = Command::Move { unit, to };
        if sim
            .battle()
            .unwrap()
            .check(sim.state().grid(), order)
            .is_err()
        {
            finish_round(&mut sim);
        }
        let shot = Command::AimedShot {
            unit,
            target: UnitId(13),
        };
        if !practiced
            && sim
                .battle()
                .unwrap()
                .check(sim.state().grid(), shot)
                .is_ok()
        {
            sim.send(shot);
            assert_eq!(sim.battle().unwrap().unit(unit).unwrap().hits(), 1);
            practiced = true;
            finish_round(&mut sim);
        }
        sim.send(order);
        assert_eq!(sim.refusal(), None);
    }
    assert!(practiced);
    finish_round(&mut sim);
    running.update();
    let mut resumed = reopen();
    let mut sim = resumed.world_mut().resource_mut::<BattleSim>();
    let b = sim.battle().unwrap();
    assert_eq!(b.objective().status(b), "Seal held  1/2 rounds");
    assert_eq!(
        b.unit(unit).unwrap().soldier().unwrap().proficiency.aimed,
        0
    );
    finish_round(&mut sim);
    let b = sim.battle().unwrap();
    assert!(b.primary_complete());
    assert_eq!(b.outcome(), None);
    let route = sim
        .state()
        .grid()
        .exits()
        .iter()
        .filter_map(|&exit| {
            sim::path::find_path(sim.state().grid(), seal, exit, |p| !b.grid_free(p))
        })
        .min_by_key(|path| path.steps.len())
        .unwrap();
    for to in route.steps {
        let order = Command::Move { unit, to };
        if sim
            .battle()
            .unwrap()
            .check(sim.state().grid(), order)
            .is_err()
        {
            finish_round(&mut sim);
        }
        sim.send(order);
        assert_eq!(sim.refusal(), None);
    }
    sim.send(Command::Extract { unit });
    assert_eq!(sim.refusal(), None);
    let next = sim.battle().unwrap().active().unwrap();
    sim.send(Command::Abandon { unit: next });
    assert_eq!(sim.battle().unwrap().outcome(), Some(Outcome::SquadWon));
    resumed.update();
    tap(&mut resumed, KeyCode::Enter);
    let mut next = reopen();
    assert_eq!(city(&next).campaign, city(&resumed).campaign);
    assert_eq!(
        city(&next).campaign.roster().members()[0].soldier.toughness,
        1
    );
    let logs = tempfile::tempdir().unwrap();
    next.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(logs.path().to_owned());
    let missing = city(&next).campaign.roster().missing();
    assert_eq!(missing.len(), 3);
    let (person, district) = missing[0];
    for _ in 0..60 {
        if city(&next).campaign.incident(district).is_some() {
            break;
        }
        tap(&mut next, KeyCode::Space);
    }
    tap(&mut next, KEYS[usize::from(district.0)]);
    let live = next.world().resource::<BattleSim>();
    assert_eq!(live.battle().unwrap().survivor(), Some(person.id));
    let veteran = live.battle().unwrap().unit(unit).unwrap();
    assert_eq!(veteran.hp(), 11);
    assert_eq!(veteran.soldier().unwrap().proficiency.aimed, 1);
    let file = std::fs::read_dir(logs.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(
        state_hash(&replay_file(&file).unwrap()),
        state_hash(live.state())
    );
    let again = reopen();
    assert_eq!(
        state_hash(again.world().resource::<BattleSim>().state()),
        state_hash(live.state())
    );
}

#[test]
fn autosave_preserves_the_last_valid_dispatch_if_the_battle_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let mut live = app();
    megacity_tactics::saves::install(&mut live, path.clone()).unwrap();
    let key = open_district(&live).0;
    tap(&mut live, key);
    let plan = city(&live).campaign.mission().unwrap();
    let saved = std::fs::read(&path).unwrap();
    let (_, other) = megacity_tactics::playtest::sections()
        .find(|(_, preview)| *preview != plan)
        .unwrap();
    live.world_mut().resource_mut::<BattleSim>().launch(other);
    live.update();
    assert_eq!(std::fs::read(&path).unwrap(), saved);
    let mut sim = live.world_mut().resource_mut::<BattleSim>();
    sim.launch(plan);
    sim.send(Command::EndTurn);
    live.update();
    assert_ne!(std::fs::read(&path).unwrap(), saved);
    let mut restored = app();
    megacity_tactics::saves::install(&mut restored, path).unwrap();
    assert_eq!(city(&restored).campaign.mission(), Some(plan));
    assert_eq!(
        restored.world().resource::<BattleSim>().log(),
        live.world().resource::<BattleSim>().log()
    );
}

#[test]
fn six_agent_dispatch_keeps_seat_order_through_recording_restart_reload_and_debrief() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let records = dir.path().join("records");
    let prior = serde_json::json!({
        "version": 15, "original_days": 0,
        "history": [
            {"Appoint": {"id":5, "aid":false}},
            {"Appoint": {"id":6, "aid":false}}
        ],
        "active":null
    });
    std::fs::write(&path, prior.to_string()).unwrap();
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game
    };
    let mut game = load();
    game.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(records.clone());
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    assert!(paused(&game));
    // Take both new hires, with the sixth recruit in the fifth seat.
    for k in [
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit6,
        KeyCode::Digit5,
        KeyCode::Enter,
    ] {
        tap(&mut game, k);
    }
    let start = state_hash(game.world().resource::<BattleSim>().start());
    let plan = city(&game).campaign.mission().unwrap();
    let mut sim = game.world_mut().resource_mut::<BattleSim>();
    let mut acted = [false; 2];
    for _ in 0..20 {
        let b = sim.battle().unwrap();
        let id = b.active().unwrap();
        if matches!(id.0, 5 | 6) {
            let expected = if id.0 == 5 { 6 } else { 5 };
            assert_eq!(b.unit(id).unwrap().soldier().unwrap().id.0, expected);
            assert!(b.ap(id) > 0);
            acted[usize::from(id.0 - 5)] = true;
        }
        sim.send(Command::EndTurn);
        if acted == [true, true] {
            break;
        }
    }
    assert_eq!(acted, [true, true]);
    game.update();
    let hash = state_hash(game.world().resource::<BattleSim>().state());
    let recording = std::fs::read_dir(records)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(state_hash(&replay_file(&recording).unwrap()), hash);
    let text = std::fs::read_to_string(recording).unwrap();
    let (header, log) = text.split_once('\n').unwrap();
    let mut old: serde_json::Value = serde_json::from_str(header).unwrap();
    assert_eq!(old["version"], 66);
    old["version"] = 16.into();
    old.as_object_mut().unwrap().remove("issue");
    old.as_object_mut().unwrap().remove("crew");
    old.as_object_mut().unwrap().remove("salvage");
    old.as_object_mut().unwrap().remove("spread");
    old.as_object_mut().unwrap().remove("talents");
    old.as_object_mut().unwrap().remove("reflexes");
    old.as_object_mut().unwrap().remove("streetcraft");
    old.as_object_mut().unwrap().remove("goods");
    old.as_object_mut().unwrap().remove("breach");
    old.as_object_mut().unwrap().remove("borer");
    old.as_object_mut().unwrap().remove("husk");
    old.as_object_mut().unwrap().remove("murmuration");
    old.as_object_mut().unwrap().remove("fieldcraft");
    let old_file = dir.path().join("older.jsonl");
    std::fs::write(&old_file, format!("{old}\n{log}")).unwrap();
    assert!(replay_file(&old_file).is_err());
    let mut journal: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        journal["active"]["chosen"],
        serde_json::json!([1, 2, 3, 4, 6, 5])
    );
    journal["version"] = 14.into();
    let invalid = dir.path().join("older.json");
    std::fs::write(&invalid, journal.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), invalid).is_err());

    let mut restored = load();
    assert_eq!(city(&restored).campaign.mission(), Some(plan));
    assert_eq!(
        state_hash(restored.world().resource::<BattleSim>().state()),
        hash
    );
    restored.world_mut().resource_mut::<BattleSim>().restart();
    assert_eq!(
        state_hash(restored.world().resource::<BattleSim>().state()),
        start
    );
    finish(&mut restored);
    restored.update();
    assert_eq!(
        restored
            .world()
            .resource::<MissionResults>()
            .0
            .as_ref()
            .unwrap()
            .soldiers
            .len(),
        6
    );
    tap(&mut restored, KeyCode::Enter);
    let after = load();
    assert!(city(&after).campaign.mission().is_none());
    assert_eq!(city(&after).campaign, city(&restored).campaign);
    let campaign = &city(&after).campaign;
    let roster = campaign.roster();
    assert!(roster.members().is_empty());
    assert_eq!(campaign.memorial().count() as u64, roster.losses());
    assert_eq!(roster.losses() + roster.missing().len() as u64, 6);
}

#[test]
fn chosen_equipment_survives_a_reload_and_reaches_the_field_and_the_recording() {
    use sim::equipment::{Armour, Backpack, Belt, Helmet, Loadout, MainWeapon, Secondary};
    use sim::makers::{CHARGE_PRICE, PRICE};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let records = dir.path().join("records");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game
    };
    let kits = |game: &App| -> Vec<_> {
        let roster = city(game).campaign.roster();
        roster.members().iter().map(|m| m.loadout).collect()
    };
    let mut game = load();
    // Headquarters, the last file, then its equipment sheet.
    for key in [KeyCode::KeyB, KeyCode::ArrowLeft, KeyCode::KeyE] {
        tap(&mut game, key);
    }
    // The applicant on file has nothing to equip.
    tap(&mut game, KeyCode::Enter);
    assert!(kits(&game).iter().all(|kit| *kit == Loadout::default()));
    // The next file is the first agent. Rifle, suppressed pistol and plate, then the
    // second agent: plate is already out, so they keep the vest.
    for key in [
        KeyCode::ArrowRight,
        KeyCode::KeyE,
        // Main weapon: one card along. Buy one from its maker and take one.
        KeyCode::Enter,
        KeyCode::ArrowRight,
        KeyCode::KeyP,
        KeyCode::Enter,
        KeyCode::Escape,
        // Secondary: the row below.
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::Escape,
        // Helmet: the first card along. Buy one from its maker and take it.
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::ArrowRight,
        KeyCode::KeyP,
        KeyCode::Enter,
        KeyCode::Escape,
        // Armour: past the vest they wear.
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::ArrowRight,
        KeyCode::Enter,
        KeyCode::Escape,
        // Second belt slot: past the canister to a charge. Buy one more and take one.
        KeyCode::ArrowDown,
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::ArrowRight,
        KeyCode::ArrowRight,
        KeyCode::KeyP,
        KeyCode::Enter,
        KeyCode::Escape,
        // Backpack: the first card along.
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::ArrowRight,
        KeyCode::Enter,
        KeyCode::Escape,
        KeyCode::ArrowUp,
        KeyCode::ArrowUp,
        KeyCode::ArrowUp,
        KeyCode::ArrowRight,
        KeyCode::Enter,
        KeyCode::ArrowRight,
        KeyCode::Enter,
    ] {
        tap(&mut game, key);
    }
    let chosen = Loadout {
        main: MainWeapon::MarksmanRifle,
        secondary: Secondary::SuppressedPistol,
        armour: Armour::Plate,
        belt: [Belt::SteamCanister, Belt::BreachingCharge],
        backpack: Backpack::MedicalPack,
        helmet: Helmet::RangeVisor,
    };
    let mut expected = vec![Loadout::default(); kits(&game).len()];
    expected[0] = chosen;
    assert_eq!(kits(&game), expected);
    assert_eq!(
        city(&game).refusal,
        Some(sim::city::CityError::OutOfStock),
        "the sheet says why"
    );

    let mut game = load();
    assert_eq!(kits(&game), expected);
    let campaign = &city(&game).campaign;
    let charge = sim::equipment::Item::Belt(sim::equipment::Pouch::First, Belt::BreachingCharge);
    assert_eq!(
        campaign.supply(charge),
        sim::city::Supply::Limited { free: 2, owned: 3 }
    );
    assert_eq!(
        campaign.funding(),
        sim::city::START_FUNDING - CHARGE_PRICE - 2 * PRICE
    );
    assert_eq!(
        campaign.supply(sim::equipment::Item::Main(MainWeapon::MarksmanRifle)),
        sim::city::Supply::Limited { free: 2, owned: 3 }
    );
    game.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(records.clone());
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let mut sim = game.world_mut().resource_mut::<BattleSim>();
    let unit = |sim: &BattleSim| sim.battle().unwrap().unit(UnitId(1)).unwrap().clone();
    assert_eq!(unit(&sim).loadout(), Some(chosen));
    sim.send(Command::EndTurn);
    let hash = state_hash(sim.state());
    game.update();
    let recording = std::fs::read_dir(records).unwrap().next().unwrap();
    let recording = recording.unwrap().path();
    assert_eq!(state_hash(&replay_file(&recording).unwrap()), hash);
    let restored = load();
    let sim = restored.world().resource::<BattleSim>();
    assert_eq!(state_hash(sim.state()), hash);
    assert_eq!(unit(sim).loadout(), Some(chosen));

    // An older journal cannot hold an equipment order, and an unknown item is refused.
    let journal: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    // Belt items and purchases came later than the other slots.
    let only = |order: &str| {
        let mut early = journal.clone();
        let orders = early["history"].as_array_mut().unwrap();
        orders.retain(|o| o.to_string().contains(order));
        assert_eq!(orders.len(), 1, "{order}");
        early["active"] = serde_json::Value::Null;
        let current = dir.path().join("current.json");
        std::fs::write(&current, early.to_string()).unwrap();
        assert!(megacity_tactics::saves::install(&mut app(), current).is_ok());
        early["version"] = 34.into();
        early
    };
    let (belt, buy) = (
        only(r#""item":"belt-2-breaching-charge""#),
        only(r#""Purchase":"belt"#),
    );
    let mut pack = only(r#""item":"medical-pack""#);
    pack["version"] = 49.into();
    let mut visor = only(r#""Purchase":"range-visor""#);
    visor["version"] = 67.into();
    // Version 36 wrote belt purchases under another name, and they still load.
    let mut v36 = buy.clone();
    v36["version"] = 36.into();
    assert!(v36["history"][0].is_object());
    v36["history"][0] = serde_json::json!({ "Buy": "belt-1-breaching-charge" });
    let file = dir.path().join("v36.json");
    std::fs::write(&file, v36.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), file).is_ok());
    let mut old = journal.clone();
    old["version"] = 30.into();
    let mut unknown = journal;
    unknown["history"][0]["Equip"]["item"] = "anvil".into();
    for (name, broken) in [
        ("old.json", old),
        ("unknown.json", unknown),
        ("belt.json", belt),
        ("buy.json", buy),
        ("pack.json", pack),
        ("visor.json", visor),
    ] {
        let file = dir.path().join(name);
        std::fs::write(&file, broken.to_string()).unwrap();
        assert!(megacity_tactics::saves::install(&mut app(), file).is_err());
    }
}

/// The items that every faction sells came in version 59 (ADR 0058).
#[test]
fn open_range_gear_goes_from_the_shop_to_a_mission_and_back_from_the_save() {
    use sim::equipment::{Belt, Loadout, MainWeapon};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("range.json");
    let records = dir.path().join("records");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone())?;
        game.update();
        std::io::Result::Ok(game)
    };
    let agent = {
        let game = load().unwrap();
        city(&game).campaign.roster().members()[0].soldier.id
    };
    let fresh: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let write = |version: u8, orders: Vec<serde_json::Value>| {
        let mut journal = fresh.clone();
        journal["version"] = version.into();
        journal["history"] = orders.into();
        std::fs::write(&path, journal.to_string()).unwrap();
    };
    let buy = |item: &str| serde_json::json!({ "Purchase": item });
    let equip = |item: &str| serde_json::json!({ "Equip": { "id": agent.0, "item": item } });

    // The version before it could not have sold one.
    write(57, vec![buy("shotgun")]);
    assert!(load().is_err());
    let items = ["shotgun", "belt-1-flash-canister"];
    let orders = items.map(buy).into_iter().chain(items.map(equip));
    write(59, orders.collect());
    let mut game = load().unwrap();
    let kit = Loadout {
        main: MainWeapon::Shotgun,
        belt: [Belt::FlashCanister, Belt::None],
        ..Loadout::default()
    };
    let funds = city(&game).campaign.funding();
    assert_eq!(funds, sim::city::START_FUNDING - 2 * sim::makers::PRICE);
    game.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(records.clone());
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let worn = |sim: &BattleSim| sim.battle().unwrap().unit(UnitId(1)).unwrap().loadout();
    let mut sim = game.world_mut().resource_mut::<BattleSim>();
    assert_eq!(worn(&sim), Some(kit));
    while sim.battle().unwrap().active() != Some(UnitId(1)) {
        sim.send(Command::EndTurn);
    }
    let (unit, at) = (
        UnitId(1),
        sim.battle().unwrap().unit(UnitId(1)).unwrap().pos(),
    );
    sim.send(Command::Toss {
        unit,
        at,
        item: Belt::FlashCanister,
    });
    assert_eq!(
        worn(&sim).unwrap().belt,
        kit.belt,
        "the kit is what they set out with"
    );
    assert!(
        !sim.battle()
            .unwrap()
            .unit(unit)
            .unwrap()
            .holds(Belt::FlashCanister)
    );
    let hash = state_hash(sim.state());
    game.update();
    let recording = std::fs::read_dir(records).unwrap().next().unwrap();
    let recording = recording.unwrap().path();
    assert_eq!(state_hash(&replay_file(&recording).unwrap()), hash);
    let restored = load().unwrap();
    let sim = restored.world().resource::<BattleSim>();
    assert_eq!(state_hash(sim.state()), hash);

    // Nor could a recording from before it.
    let text = std::fs::read_to_string(&recording).unwrap();
    let (header, log) = text.split_once('\n').unwrap();
    let mut header: serde_json::Value = serde_json::from_str(header).unwrap();
    header["version"] = 47.into();
    header.as_object_mut().unwrap().remove("breach");
    header.as_object_mut().unwrap().remove("borer");
    header.as_object_mut().unwrap().remove("husk");
    header.as_object_mut().unwrap().remove("murmuration");
    header.as_object_mut().unwrap().remove("talents");
    header.as_object_mut().unwrap().remove("reflexes");
    let old = format!("{header}\n{log}");
    std::fs::write(&recording, old).unwrap();
    assert!(replay_file(&recording).is_err());
}

/// The items for friends came in recording version 52 (ADR 0058).
#[test]
fn a_heavy_gunner_and_a_gas_canister_replay_from_the_recording() {
    use sim::equipment::{Belt, Item, MainWeapon, Pouch};
    let dir = tempfile::tempdir().unwrap();
    let mut game = app();
    let (gun, gas) = (
        Item::Main(MainWeapon::HeavyGun),
        Item::Belt(Pouch::First, Belt::GasCanister),
    );
    {
        let c = &mut game.world_mut().resource_mut::<CityLayer>().campaign;
        assert!(c.buy(gun).is_err(), "nobody is a friend yet");
        let mut after = c.clone();
        for item in [gun, gas] {
            // A clean mission for its maker, played out on a copy to keep the case open.
            let faction = c.maker(item).and_then(|m| m.faction()).unwrap();
            let mut open = after.districts().iter().map(|d| d.id);
            let district = open.find(|&d| after.incident(d).is_some()).unwrap();
            let plan = after.launch(district).unwrap();
            let mut report = sim::results::mission_report(&plan.start(), plan.context);
            report.outcome = Some(Outcome::SquadWon);
            report.standing.faction = faction;
            report.standing.from_outcome = 10;
            let squad = plan.lineup.into_iter().flat_map(|l| l.members());
            report.soldiers = squad
                .map(|agent| sim::soldiers::Service::returned(agent, 0, false))
                .collect();
            after.debrief(&report).unwrap();
        }
        let agent = after.roster().members()[0].soldier.id;
        for item in [gun, gas] {
            after.buy(item).unwrap();
            after.equip(agent, item).unwrap();
        }
        *c = after;
    }
    game.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(dir.path().to_owned());
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let mut sim = game.world_mut().resource_mut::<BattleSim>();
    let unit = UnitId(1);
    while sim.battle().unwrap().active() != Some(unit) {
        sim.send(Command::EndTurn);
    }
    let agent = sim.battle().unwrap().unit(unit).unwrap();
    assert_eq!(agent.loadout().unwrap().main, MainWeapon::HeavyGun);
    let at = agent.pos();
    sim.send(Command::Toss {
        unit,
        at,
        item: Belt::GasCanister,
    });
    let used = sim.battle().unwrap().unit(unit).unwrap();
    assert!(!used.holds(Belt::GasCanister));
    let hash = state_hash(sim.state());
    game.update();
    let recording = std::fs::read_dir(dir.path()).unwrap().next().unwrap();
    let recording = recording.unwrap().path();
    assert_eq!(state_hash(&replay_file(&recording).unwrap()), hash);
    let text = std::fs::read_to_string(&recording).unwrap();
    // Version 51 had no items for friends, and nothing counted towards Reflex.
    let (header, log) = text.split_once('\n').unwrap();
    let mut old: serde_json::Value = serde_json::from_str(header).unwrap();
    old["version"] = 51.into();
    assert!(old.as_object_mut().unwrap().remove("reflexes").is_some());
    std::fs::write(&recording, format!("{old}\n{log}")).unwrap();
    let refused = replay_file(&recording).unwrap_err().to_string();
    assert_eq!(refused, "invalid squad");
}

/// Version 30 brought captives home and still issued every agent the same gear.
#[test]
fn a_v30_dispatch_keeps_the_old_issue_through_two_reloads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v30.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let mut plan = city(&game).campaign.mission().unwrap();
    assert!(plan.lineup.unwrap().has_loadouts());
    plan.lineup = plan.lineup.map(sim::soldiers::Lineup::pre_loadouts);
    plan.issue = None;
    plan.crew = None;
    plan.salvage = false;
    plan.spread = false;
    plan.goods = false;
    plan.breach = false;
    plan.borer = false;
    plan.husk = false;
    plan.murmuration = false;
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft);
    let hash = state_hash(&city(&game).campaign.start_operation(plan));
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let mut journal = read();
    journal["version"] = 30.into();
    let attempt = journal["active"].as_object_mut().unwrap();
    assert!(attempt.remove("loadouts").is_some());
    assert!(attempt.remove("belts").is_some());
    assert!(attempt.remove("issued").is_some());
    assert!(attempt.remove("named").is_some());
    assert!(attempt.remove("salvage").is_some());
    assert!(attempt.remove("spread").is_some());
    attempt.remove("talents");
    attempt.remove("reflexes");
    assert!(attempt.remove("streetcraft").is_some());
    attempt.remove("goods");
    attempt.remove("breach");
    attempt.remove("borer");
    attempt.remove("husk");
    attempt.remove("murmuration");
    assert!(attempt.remove("fieldcraft").is_some());
    attempt.insert("start_hash".into(), hash.into());
    attempt.insert("hash".into(), hash.into());
    std::fs::write(&path, journal.to_string()).unwrap();
    // The first load upgrades the file. The second reads the upgraded one.
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        let sim = game.world().resource::<BattleSim>();
        assert_eq!(state_hash(sim.state()), hash);
        assert_eq!(read()["version"], VERSION);
    }
}

/// Version 34 had loadouts and nothing on the belt.
#[test]
fn a_v34_dispatch_keeps_its_empty_belts_through_two_reloads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v34.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let mut plan = city(&game).campaign.mission().unwrap();
    assert!(plan.lineup.unwrap().has_belts());
    plan.lineup = plan.lineup.map(sim::soldiers::Lineup::pre_belts);
    plan.issue = None;
    plan.crew = None;
    plan.salvage = false;
    plan.spread = false;
    plan.goods = false;
    plan.breach = false;
    plan.borer = false;
    plan.husk = false;
    plan.murmuration = false;
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft);
    let hash = state_hash(&city(&game).campaign.start_operation(plan));
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let mut journal = read();
    journal["version"] = 34.into();
    let attempt = journal["active"].as_object_mut().unwrap();
    assert!(attempt.remove("belts").is_some());
    assert!(attempt.remove("issued").is_some());
    assert!(attempt.remove("named").is_some());
    assert!(attempt.remove("salvage").is_some());
    assert!(attempt.remove("spread").is_some());
    attempt.remove("talents");
    attempt.remove("reflexes");
    assert!(attempt.remove("streetcraft").is_some());
    attempt.remove("goods");
    attempt.remove("breach");
    attempt.remove("borer");
    attempt.remove("husk");
    attempt.remove("murmuration");
    assert!(attempt.remove("fieldcraft").is_some());
    attempt.insert("start_hash".into(), hash.into());
    attempt.insert("hash".into(), hash.into());
    std::fs::write(&path, journal.to_string()).unwrap();
    // The first load upgrades the file. The second reads the upgraded one.
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        let sim = game.world().resource::<BattleSim>();
        assert_eq!(state_hash(sim.state()), hash);
        assert_eq!(read()["version"], VERSION);
    }
}

/// Version 36 returned the gear of the dead and the missing to the stores.
#[test]
fn a_v36_dispatch_loses_no_gear_and_the_next_one_can() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v36.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let mut plan = city(&game).campaign.mission().unwrap();
    assert!(plan.salvage);
    plan.salvage = false;
    plan.spread = false;
    plan.goods = false;
    plan.breach = false;
    plan.borer = false;
    plan.husk = false;
    plan.murmuration = false;
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft);
    plan.crew = None;
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let journal = read();
    assert_eq!(journal["active"]["salvage"], true);
    let mut old = journal.clone();
    old["version"] = 36.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    old["active"].as_object_mut().unwrap().remove("salvage");
    old["active"].as_object_mut().unwrap().remove("spread");
    old["active"].as_object_mut().unwrap().remove("talents");
    old["active"].as_object_mut().unwrap().remove("reflexes");
    old["active"].as_object_mut().unwrap().remove("streetcraft");
    old["active"].as_object_mut().unwrap().remove("goods");
    old["active"].as_object_mut().unwrap().remove("breach");
    old["active"].as_object_mut().unwrap().remove("borer");
    old["active"].as_object_mut().unwrap().remove("husk");
    old["active"].as_object_mut().unwrap().remove("murmuration");
    old["active"].as_object_mut().unwrap().remove("signature");
    old["active"].as_object_mut().unwrap().remove("fieldcraft");
    old["active"].as_object_mut().unwrap().remove("named");
    let hash = state_hash(&city(&game).campaign.start_operation(plan));
    old["active"]["start_hash"] = hash.into();
    old["active"]["hash"] = hash.into();
    std::fs::write(&path, old.to_string()).unwrap();
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        assert_eq!(read()["version"], VERSION);
    }
    std::fs::write(&path, journal.to_string()).unwrap();
    assert!(city(&load()).campaign.mission().unwrap().salvage);
}

/// Version 45 stood every squad in one packed block, whoever was quickest.
#[test]
fn a_v45_dispatch_keeps_its_packed_block_and_the_next_one_spreads_out() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v45.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let mut plan = city(&game).campaign.mission().unwrap();
    assert!(plan.spread);
    let spread = state_hash(game.world().resource::<BattleSim>().state());
    plan.spread = false;
    plan.goods = false;
    plan.breach = false;
    plan.borer = false;
    plan.husk = false;
    plan.murmuration = false;
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft);
    let packed = state_hash(&city(&game).campaign.start_operation(plan));
    assert_ne!(packed, spread);
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let journal = read();
    assert_eq!(journal["active"]["spread"], true);
    let mut old = journal.clone();
    old["version"] = 45.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    old["active"].as_object_mut().unwrap().remove("spread");
    old["active"].as_object_mut().unwrap().remove("talents");
    old["active"].as_object_mut().unwrap().remove("reflexes");
    old["active"].as_object_mut().unwrap().remove("streetcraft");
    old["active"].as_object_mut().unwrap().remove("goods");
    old["active"].as_object_mut().unwrap().remove("breach");
    old["active"].as_object_mut().unwrap().remove("borer");
    old["active"].as_object_mut().unwrap().remove("husk");
    old["active"].as_object_mut().unwrap().remove("murmuration");
    old["active"].as_object_mut().unwrap().remove("signature");
    old["active"].as_object_mut().unwrap().remove("fieldcraft");
    old["active"]["start_hash"] = packed.into();
    old["active"]["hash"] = packed.into();
    std::fs::write(&path, old.to_string()).unwrap();
    // The first load upgrades the file. The second reads the upgraded one.
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        let state = game.world().resource::<BattleSim>().state();
        assert_eq!(state_hash(state), packed);
        assert_eq!(read()["version"], VERSION);
    }
    std::fs::write(&path, journal.to_string()).unwrap();
    let game = load();
    let state = game.world().resource::<BattleSim>().state();
    assert_eq!(state_hash(state), spread);
}

/// Version 46 had sturdy furniture and glass, and floors that never fell.
#[test]
fn a_v46_dispatch_keeps_its_sturdy_map_and_the_next_one_can_collapse() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v46.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let plan = city(&game).campaign.mission().unwrap();
    let mut old_plan = plan;
    old_plan.goods = false;
    old_plan.breach = false;
    old_plan.lineup = old_plan
        .lineup
        .and_then(sim::soldiers::Lineup::pre_fieldcraft);
    let start = city(&game).campaign.start_operation(old_plan);
    assert!(start.grid().collapses());
    let sturdy = start.without_collapse();
    // Sprinkler controls and oil shut-offs came later.
    let fitted = |p: &serde_json::Value| {
        let n = |i: usize| p[0][i].as_u64().unwrap();
        let at = sim::grid::GridPos {
            x: n(0) as u16,
            y: n(1) as u16,
            z: n(2) as u8,
        };
        sturdy.grid().fixture(at).is_some()
    };
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let journal = read();
    let mut old = journal.clone();
    old["version"] = 46.into();
    old["active"].as_object_mut().unwrap().remove("talents");
    old["active"].as_object_mut().unwrap().remove("reflexes");
    old["active"].as_object_mut().unwrap().remove("streetcraft");
    old["active"].as_object_mut().unwrap().remove("goods");
    old["active"].as_object_mut().unwrap().remove("breach");
    old["active"].as_object_mut().unwrap().remove("borer");
    old["active"].as_object_mut().unwrap().remove("husk");
    old["active"].as_object_mut().unwrap().remove("murmuration");
    old["active"].as_object_mut().unwrap().remove("signature");
    old["active"].as_object_mut().unwrap().remove("fieldcraft");
    let layout = old["active"]["layout"].as_object_mut().unwrap();
    assert_eq!(layout.remove("collapses"), Some(true.into()));
    assert_eq!(layout.remove("spills"), Some(true.into()));
    layout["fixtures"].as_array_mut().unwrap().retain(fitted);
    let sturdy = state_hash(&sturdy);
    old["active"]["start_hash"] = sturdy.into();
    old["active"]["hash"] = sturdy.into();
    std::fs::write(&path, old.to_string()).unwrap();
    // The first load upgrades the file. The second reads the upgraded one.
    for _ in 0..2 {
        let game = load();
        let state = game.world().resource::<BattleSim>().state();
        assert_eq!(state_hash(state), sturdy);
        assert!(!state.grid().collapses());
        assert_eq!(read()["version"], VERSION);
    }
    std::fs::write(&path, journal.to_string()).unwrap();
    let game = load();
    assert!(
        game.world()
            .resource::<BattleSim>()
            .state()
            .grid()
            .collapses()
    );
}

/// Version 34 gave every patrol one pistol, however late in the campaign.
#[test]
fn a_dispatch_keeps_the_patrol_it_was_saved_with() {
    use sim::issue::{Grade, HOUSE_DAY};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("patrol.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let mut game = load();
    while city(&game).campaign.day() < HOUSE_DAY {
        tap(&mut game, KeyCode::Space);
    }
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    let plan = city(&game).campaign.mission().unwrap();
    assert_eq!(plan.issue.unwrap().grade, Grade::House);
    let hash = state_hash(game.world().resource::<BattleSim>().state());
    let again = load();
    assert_eq!(city(&again).campaign.mission(), Some(plan));
    assert_eq!(
        state_hash(again.world().resource::<BattleSim>().state()),
        hash
    );

    let journal = read();
    let mut old_plan = plan;
    old_plan.issue = None;
    old_plan.crew = None;
    old_plan.salvage = false;
    old_plan.spread = false;
    old_plan.goods = false;
    old_plan.breach = false;
    old_plan.borer = false;
    old_plan.husk = false;
    old_plan.murmuration = false;
    old_plan.lineup = old_plan
        .lineup
        .and_then(sim::soldiers::Lineup::pre_fieldcraft);
    let old_hash = state_hash(&city(&game).campaign.start_operation(old_plan));
    assert_ne!(old_hash, hash);
    let mut old = journal.clone();
    old["version"] = 34.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(
        megacity_tactics::saves::install(&mut app(), path.clone()).is_err(),
        "an old file cannot name a kit"
    );
    let attempt = old["active"].as_object_mut().unwrap();
    attempt.remove("issued").unwrap();
    attempt.remove("salvage").unwrap();
    attempt.remove("spread").unwrap();
    attempt.remove("talents");
    attempt.remove("reflexes");
    attempt.remove("streetcraft").unwrap();
    attempt.remove("goods");
    attempt.remove("breach");
    attempt.remove("borer");
    attempt.remove("husk");
    attempt.remove("murmuration");
    attempt.remove("fieldcraft").unwrap();
    attempt.remove("named").unwrap();
    attempt.insert("start_hash".into(), old_hash.into());
    attempt.insert("hash".into(), old_hash.into());
    std::fs::write(&path, old.to_string()).unwrap();
    // The first load upgrades the file. The second reads the upgraded one.
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(old_plan));
        let sim = game.world().resource::<BattleSim>();
        assert_eq!(state_hash(sim.state()), old_hash);
        assert_eq!(read()["version"], VERSION);
    }
}

/// Before version 84 a patrol brought nothing of its employer's own.
fn without_signature(plan: &mut sim::city::MissionPlan) {
    if let Some(issue) = &mut plan.issue {
        issue.signature = None;
    }
}

/// Version 83 sent patrols out without their employer's own item.
#[test]
fn a_mission_in_progress_keeps_a_patrol_without_a_signature_item() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("signature.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let mut game = load();
    // Wait for a patrol that has its item with it, once errands and creatures are counted.
    let (plan, old_plan, old_hash) = loop {
        let campaign = &city(&game).campaign;
        assert!(campaign.day() < 60, "nobody brought anything");
        let open = campaign
            .districts()
            .iter()
            .any(|d| campaign.incident(d.id).is_some());
        if open && campaign.raid_today().is_none() {
            let (key, district) = open_district(&game);
            let mut trial = campaign.clone();
            if let Ok(plan) = trial.launch(district) {
                let mut without = plan;
                without_signature(&mut without);
                let old = state_hash(&campaign.start_operation(without));
                if old != state_hash(&campaign.start_operation(plan)) {
                    tap(&mut game, key);
                    break (plan, without, old);
                }
            }
        }
        tap(&mut game, KeyCode::Space);
    };
    assert_eq!(city(&game).campaign.mission(), Some(plan));
    assert_eq!(city(&load()).campaign.mission(), Some(plan));

    let mut old = read();
    assert_eq!(old["active"]["signature"], true);
    old["version"] = 83.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(
        megacity_tactics::saves::install(&mut app(), path.clone()).is_err(),
        "an old file cannot have an item"
    );
    let attempt = old["active"].as_object_mut().unwrap();
    attempt.remove("signature").unwrap();
    attempt.insert("start_hash".into(), old_hash.into());
    attempt.insert("hash".into(), old_hash.into());
    std::fs::write(&path, old.to_string()).unwrap();
    // The first load upgrades the file. The second reads the upgraded one.
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(old_plan));
        assert_eq!(read()["version"], VERSION);
    }
}

#[test]
fn a_personal_dispatch_rejects_a_changed_contact_or_squad() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dispatch.json");
    let hired = serde_json::json!({
        "version": 15,
        "history": [{"Appoint": {"id": 5, "aid": false}}, "Wait"],
        "active": null
    });
    std::fs::write(&path, hired.to_string()).unwrap();
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    for key in [KeyCode::Digit4, KeyCode::Digit4, KeyCode::Enter] {
        tap(&mut game, key);
    }
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved["active"]["reference"], 5);
    assert_eq!(saved["active"]["chosen"], serde_json::json!([1, 2, 3, 5]));
    for (field, value) in [
        ("reference", serde_json::json!(2)),
        ("chosen", serde_json::json!([1, 2, 3, 4])),
        ("chosen", serde_json::json!([1, 2, 5, 5])),
    ] {
        let mut altered = saved.clone();
        altered["active"][field] = value;
        std::fs::write(&path, altered.to_string()).unwrap();
        assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    }
}

#[test]
fn old_hires_keep_zero_bonuses_after_upgrading_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old-hires.json");
    std::fs::write(
        &path,
        r#"{"version":11,"history":[{"Recruit":5}],"active":null}"#,
    )
    .unwrap();
    for _ in 0..2 {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        let c = &city(&game).campaign;
        let old = c.roster().members().last().unwrap().soldier;
        assert_eq!((old.id.0, old.aim, old.reflex, old.toughness), (5, 0, 0, 0));
        let new = c.roster().candidate(c.day()).unwrap();
        assert_ne!((new.aim, new.reflex, new.toughness), (0, 0, 0));
        game.update();
    }
}

#[test]
fn invalid_campaign_files_are_preserved() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    for bytes in [
        "{",
        r#"{"version":99,"history":[],"active":null,"explored":[]}"#,
        r#"{"version":1,"history":[{"Restore":"Containment"}],"active":null,"explored":[]}"#,
    ] {
        std::fs::write(&path, bytes).unwrap();
        let mut fresh = app();
        assert!(megacity_tactics::saves::install(&mut fresh, path.clone()).is_err());
        fresh.update();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), bytes);
    }
}

#[test]
fn standalone_sections_launch_and_replay_without_a_campaign() {
    let dir = tempfile::tempdir().unwrap();
    let mut sim = BattleSim::new(prototype_state());
    let mut names = Vec::new();
    for (name, plan) in megacity_tactics::playtest::sections() {
        names.push(name);
        let path = dir.path().join(name);
        sim.record_to(path.clone());
        sim.launch(plan);
        assert_eq!(sim.location(), Some(plan.location));
        sim.send(Command::EndTurn);
        let file = std::fs::read_dir(path)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let replayed = replay_file(&file).unwrap();
        assert_eq!(state_hash(&replayed), state_hash(sim.state()));
    }
    assert_eq!(
        names,
        [
            "senate",
            "amarant",
            "caisson",
            "residence",
            "market",
            "excavation",
            "pax",
            "patrol"
        ]
    );
}

#[test]
fn incompatible_layout_stops_campaign_restore_before_autosave() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.json");
    let mut running = app();
    megacity_tactics::saves::install(&mut running, path.clone()).unwrap();
    let slot = city(&running)
        .campaign
        .districts()
        .iter()
        .position(|d| city(&running).campaign.incident(d.id).is_some())
        .unwrap();
    tap(&mut running, KEYS[slot]);
    let mut journal: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    journal["active"]["layout"]["version"] = 99.into();
    let bytes = serde_json::to_vec(&journal).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let mut fresh = app();
    let error = megacity_tactics::saves::install(&mut fresh, path.clone()).unwrap_err();
    assert!(error.to_string().contains("layout"));
    fresh.update();
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn a_version_two_campaign_migrates_only_after_replay_validation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let mut live = app();
    megacity_tactics::saves::install(&mut live, path.clone()).unwrap();
    let (key, district) = open_district(&live);
    let old_start = city(&live)
        .campaign
        .clone()
        .launch_legacy(district)
        .unwrap()
        .start();
    tap(&mut live, key);
    repack(&live, &path);
    let mut live = app();
    megacity_tactics::saves::install(&mut live, path.clone()).unwrap();
    live.update();
    tap(&mut live, KeyCode::KeyQ);
    let sim = live.world().resource::<BattleSim>();
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    json["version"] = 2.into();
    json["active"].as_object_mut().unwrap().remove("chosen");
    for field in ["extraction", "survivor"] {
        json["active"]["layout"]
            .as_object_mut()
            .unwrap()
            .remove(field);
    }
    let old_end = sim::replay::replay(old_start.clone(), sim.log());
    for field in [
        "staffed",
        "proficiency",
        "pressure",
        "knacks",
        "spotting",
        "specialists",
        "loadouts",
        "belts",
        "issued",
        "named",
        "salvage",
        "spread",
        "fieldcraft",
        "talents",
        "reflexes",
        "streetcraft",
        "goods",
        "breach",
        "borer",
        "husk",
        "murmuration",
    ] {
        json["active"].as_object_mut().unwrap().remove(field);
    }
    json["active"]["start_hash"] = sim::replay::legacy_state_hash(&old_start).into();
    json["active"]["hash"] = sim::replay::legacy_state_hash(&old_end).into();
    json["explored"] = json["terrain"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["cell"].clone())
        .collect();
    json.as_object_mut().unwrap().remove("terrain");
    std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    let mut restored = app();
    megacity_tactics::saves::install(&mut restored, path.clone()).unwrap();
    restored.update();
    assert_eq!(
        restored
            .world()
            .resource::<megacity_tactics::fog::FogMemory>(),
        live.world().resource::<megacity_tactics::fog::FogMemory>()
    );
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["version"], VERSION);
    assert_eq!(json["active"]["hash"], state_hash(&old_end));
    assert!(!json["terrain"].as_array().unwrap().is_empty());
    json["active"]["hash"] = sim::replay::legacy_state_hash(&old_end).into();
    std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path).is_err());
}

#[test]
fn disclosure_controls_and_reload_match_the_simulation() {
    use sim::disclosure::{Filing, Route};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("disclosure.json");
    let reopen = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game
    };
    let mut game = reopen();
    // Find a genuine campaign section with opening witnesses. The wait log
    // and the orders used to reach the results must also survive a reload.
    let mut found = false;
    for _day in 0..100 {
        let c = &city(&game).campaign;
        let key = c.districts().iter().enumerate().find_map(|(i, d)| {
            let plan = c.clone().launch(d.id).ok()?;
            let s = plan.start();
            s.battle()?
                .crowd()
                .witnesses()
                .any(|w| w.nature() == sim::civilians::Nature::Human)
                .then_some(KEYS[i])
        });
        if let Some(k) = key {
            tap(&mut game, k);
            found = true;
            break;
        }
        tap(&mut game, KeyCode::Space);
    }
    assert!(found, "no campaign case with witnesses");
    // A version 25 journal is rebuilt from this mission below.
    repack(&game, &path);
    let mut game = reopen();
    finish(&mut game);
    game.update();
    let report = game.world().resource::<MissionResults>().0.clone().unwrap();
    assert!(report.has_testimony());
    let before = std::fs::read(&path).unwrap();
    for (route, key) in [
        (Route::Suppress, KeyCode::Enter),
        (Route::Pax, KeyCode::Digit1),
        (Route::Panorama, KeyCode::Digit2),
        (Route::Senate, KeyCode::Digit3),
        (Route::Publish, KeyCode::Digit3),
    ] {
        std::fs::write(&path, &before).unwrap();
        let mut live = reopen();
        live.update();
        let original = city(&live).campaign.clone();
        let mut expected = original.clone();
        let district = expected.mission().unwrap().district;
        let news = expected
            .debrief_with(&report, Filing::Testimony(route))
            .unwrap();
        if route.support().is_some() {
            tap(&mut live, KeyCode::Digit2);
            assert_eq!(city(&live).campaign, original);
            assert!(shortcut(&mut live, KeyCode::Digit1, "Pax Mutual").is_some());
            tap(&mut live, KeyCode::Escape);
            assert_eq!(city(&live).campaign, original);
            assert!(shortcut(&mut live, KeyCode::Digit2, "Selective").is_some());
            tap(&mut live, KeyCode::Digit2);
        }
        let world = live.world_mut();
        let labels = world
            .query::<&Text>()
            .iter(world)
            .map(|t| t.0.clone())
            .collect::<Vec<_>>();
        assert!(labels.contains(&format!("Secrecy {}", expected.secrecy())));
        let spread = expected.conditions(district).spread;
        assert!(labels.contains(&format!("Spread {spread}")));
        // Each choice keeps its words and adds a symbol, or the recipient's crest.
        let pictures = world
            .query_filtered::<&Name, With<ImageNode>>()
            .iter(world)
            .map(|n| n.to_string())
            .collect::<Vec<_>>();
        let choices = if route.support().is_some() {
            ["Pax crest", "Panorama crest", "Senate crest"]
        } else {
            ["Suppress", "Selective", "Publish"]
        };
        for name in choices.into_iter().chain(["Funds", "Secrecy", "Spread"]) {
            assert!(pictures.iter().any(|p| p == name), "{route:?}: no {name}");
        }
        assert!(labels.contains(&format!(
            "After day: {} funds · Heat {}",
            expected.funding(),
            expected.heat(district)
        )));
        let names = live
            .world()
            .resource::<megacity_tactics::results::FactionNames>();
        let host = report.standing.faction;
        let projected = |id| {
            format!(
                "{} {:+} → {:+}",
                names.name(id),
                original.standing(id),
                expected.standing(id)
            )
        };
        // Match one complete column, including the other factions affected
        // overnight. The same host can feature in several filing options.
        let mut changes = vec![projected(host)];
        for (id, _) in original.standings().chain(expected.standings()) {
            if original.standing(id) != expected.standing(id) && !changes.contains(&projected(id)) {
                changes.push(projected(id));
            }
        }
        assert!(
            labels.iter().any(|text| {
                text.starts_with(&changes[0])
                    && text.lines().count() == changes.len()
                    && changes
                        .iter()
                        .all(|entry| text.lines().any(|line| line.starts_with(entry)))
            }),
            "{route:?} expected {changes:?}"
        );
        tap(&mut live, key);
        assert_eq!(city(&live).campaign, expected);
        let mut restored = reopen();
        assert_eq!(city(&restored).campaign, expected);
        assert_eq!(city(&restored).news, news);
        if route.support().is_some() {
            tap(&mut restored, KeyCode::Space);
            assert_eq!(city(&reopen()).campaign.support(), route.support());
        }
        if route == Route::Pax {
            // Rebuild an actual v25 entry. An upgrade must not invent a recipient.
            let mut old: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            old["version"] = 25.into();
            let invalid = dir.path().join("premature-testimony.json");
            std::fs::write(&invalid, old.to_string()).unwrap();
            assert!(megacity_tactics::saves::install(&mut app(), invalid).is_err());
            let history = old["history"].as_array_mut().unwrap();
            history.pop(); // wait
            let entry = history.last_mut().unwrap();
            *entry = serde_json::json!({"Selective":entry["Testimony"]["attempt"]});
            entry["Selective"].as_object_mut().unwrap().remove("issued");
            entry["Selective"].as_object_mut().unwrap().remove("named");
            entry["Selective"]
                .as_object_mut()
                .unwrap()
                .remove("salvage");
            entry["Selective"].as_object_mut().unwrap().remove("spread");
            entry["Selective"]
                .as_object_mut()
                .unwrap()
                .remove("talents");
            entry["Selective"]
                .as_object_mut()
                .unwrap()
                .remove("reflexes");
            entry["Selective"]
                .as_object_mut()
                .unwrap()
                .remove("streetcraft");
            entry["Selective"]
                .as_object_mut()
                .unwrap()
                .remove("fieldcraft");
            std::fs::write(&path, old.to_string()).unwrap();
            let mut legacy = original.clone();
            legacy.preserve_pre_helmets();
            legacy.preserve_tips_from(3);
            legacy
                .debrief_with(&report, sim::results::Disclosure::Selective)
                .unwrap();
            assert_eq!(city(&reopen()).campaign, legacy);
            assert_eq!(city(&reopen()).campaign, legacy);
        }
    }
}

#[test]
fn clicking_a_bleeding_ally_and_reloading_preserves_the_wake_clock() {
    use sim::soldiers::Down;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    let key = open_district(&game).0;
    tap(&mut game, key);
    // The second agent starts beside the first, and the orders suit an older journal.
    repack(&game, &path);
    let mut game = app();
    let records = dir.path().join("attempts");
    game.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(records.clone());
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    let patient = UnitId(1);
    let expected = {
        let mut sim = game.world_mut().resource_mut::<BattleSim>();
        for _ in 0..100 {
            let b = sim.battle().unwrap();
            if b.unit(patient).unwrap().down().is_some() {
                break;
            }
            if b.active() == Some(patient) && matches!(b.round_number(), 1 | 3) {
                sim.send(Command::Ignite { unit: patient });
            }
            sim.send(Command::EndTurn);
        }
        let b = sim.battle().unwrap();
        assert_eq!(b.unit(patient).unwrap().down(), Some(Down::Bleeding(3)));
        let at = b.unit(patient).unwrap().pos();
        let before = b.ap_units(UnitId(2));
        megacity_tactics::battle_view::click_cell(&mut sim, at);
        assert_eq!(sim.refusal(), None);
        let b = sim.battle().unwrap();
        assert_eq!(b.ap_units(UnitId(2)), before - 2 * sim::ap::UNITS_PER_AP);
        assert_eq!(b.unit(patient).unwrap().down(), Some(Down::Unconscious(3)));
        state_hash(sim.state())
    };
    game.update();
    let mut prior_plan = city(&game).campaign.mission().unwrap();
    prior_plan.response = sim::city::ResponseRules::Original;
    prior_plan.lineup = prior_plan.lineup.map(sim::soldiers::Lineup::pre_loadouts);
    prior_plan.lineup = (prior_plan.lineup).and_then(sim::soldiers::Lineup::pre_fieldcraft);
    let pre_start = prior_plan.start();
    let pre_end = sim::replay::replay(
        pre_start.clone(),
        game.world().resource::<BattleSim>().log(),
    );
    let old_hash = sim::replay::pre_assistance_state_hash(&pre_end);
    let upgraded_hash = state_hash(&pre_end);
    assert_ne!(old_hash, upgraded_hash);
    let mut old: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let prior = dir.path().join("v14.json");
    old["version"] = 14.into();
    for field in [
        "chosen",
        "loadouts",
        "belts",
        "issued",
        "named",
        "salvage",
        "spread",
        "fieldcraft",
        "talents",
        "reflexes",
        "streetcraft",
        "goods",
        "breach",
        "borer",
        "husk",
        "murmuration",
    ] {
        old["active"].as_object_mut().unwrap().remove(field);
    }
    old["active"]["layout"]
        .as_object_mut()
        .unwrap()
        .remove("extraction");
    old["active"]["start_hash"] = state_hash(&pre_start).into();
    old["active"]["hash"] = old_hash.into();
    std::fs::write(&prior, old.to_string()).unwrap();
    for _ in 0..2 {
        let mut upgraded = app();
        megacity_tactics::saves::install(&mut upgraded, prior.clone()).unwrap();
        upgraded.update();
        assert_eq!(
            state_hash(upgraded.world().resource::<BattleSim>().state()),
            upgraded_hash
        );
        let journal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&prior).unwrap()).unwrap();
        assert_eq!(journal["version"], VERSION);
        assert_eq!(journal["active"]["hash"], upgraded_hash);
    }
    old["version"] = 15.into();
    std::fs::write(&prior, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), prior).is_err());
    let mut restored = app();
    megacity_tactics::saves::install(&mut restored, path).unwrap();
    assert_eq!(
        state_hash(restored.world().resource::<BattleSim>().state()),
        expected
    );
    let file = std::fs::read_dir(records)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(state_hash(&replay_file(&file).unwrap()), expected);
    let text = std::fs::read_to_string(&file).unwrap();
    let (header, commands) = text.split_once('\n').unwrap();
    let mut header: serde_json::Value = serde_json::from_str(header).unwrap();
    header["version"] = 16.into();
    header.as_object_mut().unwrap().remove("issue");
    header.as_object_mut().unwrap().remove("crew");
    header.as_object_mut().unwrap().remove("salvage");
    header.as_object_mut().unwrap().remove("spread");
    header.as_object_mut().unwrap().remove("talents");
    header.as_object_mut().unwrap().remove("reflexes");
    header.as_object_mut().unwrap().remove("streetcraft");
    header.as_object_mut().unwrap().remove("goods");
    header.as_object_mut().unwrap().remove("breach");
    header.as_object_mut().unwrap().remove("borer");
    header.as_object_mut().unwrap().remove("husk");
    header.as_object_mut().unwrap().remove("murmuration");
    header.as_object_mut().unwrap().remove("fieldcraft");
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("extraction");
    header["start_hash"] = state_hash(&pre_start).into();
    for soldier in header["squad"].as_array_mut().unwrap() {
        // Before v17 a soldier had no reflex, and before v29 no equipment.
        let fields = soldier.as_array_mut().unwrap();
        assert!(fields.pop().unwrap().is_array());
        assert_eq!(fields.pop(), Some(0.into()));
    }
    std::fs::write(&file, format!("{header}\n{commands}")).unwrap();
    assert_eq!(state_hash(&replay_file(&file).unwrap()), upgraded_hash);
}

#[test]
fn anonymous_v4_attempt_keeps_its_original_squad_on_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v4.json");
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    let (key, district) = open_district(&game);
    let old = city(&game)
        .campaign
        .clone()
        .launch_legacy(district)
        .unwrap();
    tap(&mut game, key);
    let mut file: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    file["version"] = 4.into();
    file["active"].as_object_mut().unwrap().remove("chosen");
    for field in ["extraction", "survivor"] {
        file["active"]["layout"]
            .as_object_mut()
            .unwrap()
            .remove(field);
    }
    let start = state_hash(&old.start());
    let attempt = &mut file["active"];
    for field in [
        "staffed",
        "proficiency",
        "pressure",
        "knacks",
        "spotting",
        "specialists",
        "loadouts",
        "belts",
        "issued",
        "named",
        "salvage",
        "spread",
        "fieldcraft",
        "talents",
        "reflexes",
        "streetcraft",
        "goods",
        "breach",
        "borer",
        "husk",
        "murmuration",
    ] {
        attempt.as_object_mut().unwrap().remove(field);
    }
    attempt["start_hash"] = start.into();
    attempt["hash"] = start.into();
    std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
    for _ in 0..2 {
        let mut restored = app();
        megacity_tactics::saves::install(&mut restored, path.clone()).unwrap();
        assert_eq!(city(&restored).campaign.mission(), Some(old));
        restored.update();
        assert_eq!(
            state_hash(restored.world().resource::<BattleSim>().state()),
            start
        );
    }
}

#[test]
fn older_campaigns_and_recordings_keep_the_original_staffed_lineup() {
    for version in 5..=14 {
        check_staffed_lineup(version);
    }
}

fn check_staffed_lineup(version: u8) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let records = dir.path().join("records");
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    game.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(records.clone());
    let (key, district) = open_district(&game);
    let mut historical = city(&game).campaign.clone();
    historical.preserve_pre_contract_days(1);
    // Before squad selection, even a roster with reserves sent the first four.
    if version >= 12 {
        historical.recruit_legacy().unwrap();
        historical.recruit_legacy().unwrap();
    }
    let old = match version {
        5 => historical.launch_pre_proficiency(district),
        6 => historical.launch_pre_pressure(district),
        7 => historical.launch_pre_knacks(district),
        8 => historical.launch_pre_spotting(district),
        9 => historical.launch_pre_research(district),
        10 => historical.launch_pre_specialists(district),
        11 | 12 => historical.launch_pre_large(district),
        _ => historical.launch_pre_selection(district),
    }
    .unwrap();
    assert_eq!(old.lineup.unwrap().members().count(), 4);
    let start = state_hash(&old.start());
    tap(&mut game, key);
    let read = |p: &std::path::Path| -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
    };
    let mut journal = read(&path);
    journal["version"] = version.into();
    if version >= 12 {
        journal["history"] = serde_json::json!([{"Recruit":5}, {"Recruit":6}]);
    }
    journal["active"].as_object_mut().unwrap().remove("chosen");
    for field in ["extraction", "survivor"] {
        journal["active"]["layout"]
            .as_object_mut()
            .unwrap()
            .remove(field);
    }
    let attempt = &mut journal["active"];
    for (field, since) in [
        ("proficiency", 6),
        ("pressure", 7),
        ("knacks", 8),
        ("spotting", 9),
        ("specialists", 11),
        ("loadouts", 31),
        ("belts", 36),
        ("issued", 35),
        ("named", 41),
        ("salvage", 39),
        ("spread", 46),
        ("fieldcraft", 52),
        ("talents", 63),
        ("reflexes", 71),
        ("streetcraft", 56),
        ("goods", 58),
        ("breach", 62),
        ("borer", 70),
        ("husk", 73),
        ("murmuration", 79),
    ] {
        if version < since {
            attempt.as_object_mut().unwrap().remove(field);
        }
    }
    attempt["start_hash"] = start.into();
    attempt["hash"] = start.into();
    std::fs::write(&path, serde_json::to_vec(&journal).unwrap()).unwrap();
    for _ in 0..2 {
        let mut restored = app();
        megacity_tactics::saves::install(&mut restored, path.clone()).unwrap();
        assert_eq!(
            city(&restored).campaign.mission(),
            Some(old),
            "journal v{version}"
        );
        restored.update();
        assert_eq!(
            state_hash(restored.world().resource::<BattleSim>().state()),
            start
        );
    }
    let file = std::fs::read_dir(records)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut header = read(&file);
    header["version"] = (version + 1).into();
    header.as_object_mut().unwrap().remove("issue");
    header.as_object_mut().unwrap().remove("crew");
    header.as_object_mut().unwrap().remove("salvage");
    header.as_object_mut().unwrap().remove("spread");
    header.as_object_mut().unwrap().remove("talents");
    header.as_object_mut().unwrap().remove("reflexes");
    header.as_object_mut().unwrap().remove("streetcraft");
    header.as_object_mut().unwrap().remove("goods");
    header.as_object_mut().unwrap().remove("breach");
    header.as_object_mut().unwrap().remove("borer");
    header.as_object_mut().unwrap().remove("husk");
    header.as_object_mut().unwrap().remove("murmuration");
    header.as_object_mut().unwrap().remove("fieldcraft");
    for field in ["extraction", "survivor"] {
        header["layout"].as_object_mut().unwrap().remove(field);
    }
    if version < 7 {
        header.as_object_mut().unwrap().remove("conditions");
    }
    header["start_hash"] = start.into();
    let fields = match version {
        5 => 4,
        6 | 7 => 5,
        8 => 6,
        9 | 10 => 7,
        _ => 8,
    };
    for record in header["squad"].as_array_mut().unwrap() {
        record.as_array_mut().unwrap().truncate(fields);
    }
    std::fs::write(&file, format!("{header}\n")).unwrap();
    assert_eq!(state_hash(&replay_file(&file).unwrap()), start);
}

#[test]
fn recordings_preserve_earned_knacks_and_partial_progress() {
    use sim::soldiers::{Knacks, Lineup};
    let game = app();
    let (_, district) = open_district(&game);
    let mut plan = city(&game).campaign.clone().launch(district).unwrap();
    let mut veteran = plan.lineup.unwrap().at(UnitId(1)).unwrap();

    veteran.knacks = Knacks::checked([6, 3, 2, 0, 5, 6, 2]).unwrap();
    plan.lineup = Lineup::checked([Some(veteran), None, None, None]);
    let dir = tempfile::tempdir().unwrap();
    let mut sim = BattleSim::new(prototype_state());
    sim.record_to(dir.path().into());
    sim.launch(plan);
    sim.send(Command::EndTurn);
    let path = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let restored = replay_file(&path).unwrap();
    assert_eq!(state_hash(&restored), state_hash(sim.state()));
    assert_eq!(
        restored
            .battle()
            .unwrap()
            .unit(UnitId(1))
            .unwrap()
            .soldier(),
        Some(veteran)
    );
    let original = std::fs::read_to_string(&path).unwrap();
    let (first, commands) = original.split_once('\n').unwrap();
    let mut header: serde_json::Value = serde_json::from_str(first).unwrap();
    header["squad"][0][5] = serde_json::json!([6, 4, 3, 6]);
    std::fs::write(&path, format!("{header}\n{commands}")).unwrap();
    assert!(replay_file(&path).is_err());
}

#[test]
fn legacy_waits_survive_upgrading_and_new_days_use_the_new_grant() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v6.json");
    std::fs::write(
        &path,
        r#"{"version":6,"history":["Wait","Wait"],"active":null}"#,
    )
    .unwrap();
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    game.update();
    assert_eq!(city(&game).campaign.funding(), 230);
    tap(&mut game, KeyCode::Space);
    let mut restored = app();
    megacity_tactics::saves::install(&mut restored, path).unwrap();
    assert_eq!(city(&restored).campaign.funding(), 240);
    assert_eq!(city(&restored).campaign, city(&game).campaign);
}

#[test]
fn a_recorded_outbreak_rebuilds_the_encounter_and_validates_pressure() {
    let mut plan = megacity_tactics::playtest::areas().next().unwrap();
    plan.conditions = Some(sim::pressure::Conditions {
        secrecy: 0,
        spread: 30,
    });
    let dir = tempfile::tempdir().unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.record_to(dir.path().into());
    sim.launch(plan);
    assert!(sim.battle().unwrap().crowd().has_press());
    sim.send(Command::EndTurn);
    let file = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let original = std::fs::read_to_string(&file).unwrap();
    assert_eq!(
        state_hash(&replay_file(&file).unwrap()),
        state_hash(sim.state())
    );
    let (first, commands) = original.split_once('\n').unwrap();
    let mut header: serde_json::Value = serde_json::from_str(first).unwrap();
    assert_eq!(header["conditions"], serde_json::json!([0, 30]));
    for bad in [[0, 29], [101, 30]] {
        header["conditions"] = serde_json::json!(bad);
        std::fs::write(&file, format!("{header}\n{commands}")).unwrap();
        assert!(replay_file(&file).is_err());
    }
}

#[test]
fn v7_waits_keep_their_case_sequence_across_reloads() {
    use sim::city::{Campaign, PROTOTYPE_SEED, Pacing, prototype_districts};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v7.json");
    std::fs::write(
        &path,
        r#"{"version":7,"history":["Wait","Wait","Wait"],"active":null}"#,
    )
    .unwrap();
    let (mut old, _) =
        Campaign::with_pacing(prototype_districts(), PROTOTYPE_SEED, Pacing::Original);
    old.preserve_pre_contract_days(3);
    old.preserve_escape_from(6);
    for _ in 0..3 {
        old.wait().unwrap();
    }
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    game.update();
    let restored = &city(&game).campaign;
    for d in old.districts() {
        assert_eq!(restored.incident(d.id), old.incident(d.id));
        assert_eq!(restored.conditions(d.id), old.conditions(d.id));
    }
    tap(&mut game, KeyCode::Space);
    let fresh = city(&game)
        .news
        .iter()
        .filter(|e| matches!(e, sim::city::CityEvent::IncidentOpened { .. }))
        .count();
    assert_eq!(fresh, 2);
    let mut again = app();
    megacity_tactics::saves::install(&mut again, path.clone()).unwrap();
    assert_eq!(city(&again).campaign, city(&game).campaign);
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["original_days"], 3);
    json["original_days"] = 5.into();
    std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path).is_err());
}

#[test]
fn v7_active_mission_keeps_its_original_day_until_settled() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("active.json");
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    tap(&mut game, KeyCode::Space);
    let (key, district) = open_district(&game);
    let mut historical = city(&game).campaign.clone();
    historical.preserve_pre_contract_days(1);
    let start = historical.launch_pre_knacks(district).unwrap().start();
    tap(&mut game, key);
    tap(&mut game, KeyCode::KeyQ);
    let hash = state_hash(&sim::replay::replay(
        start.clone(),
        game.world().resource::<BattleSim>().log(),
    ));
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    json["version"] = 7.into();
    json["active"].as_object_mut().unwrap().remove("chosen");
    for field in ["extraction", "survivor"] {
        json["active"]["layout"]
            .as_object_mut()
            .unwrap()
            .remove(field);
    }
    json["active"]["start_hash"] = state_hash(&start).into();
    json["active"]["hash"] = hash.into();
    for field in [
        "knacks",
        "spotting",
        "specialists",
        "loadouts",
        "belts",
        "issued",
        "named",
        "salvage",
        "spread",
        "fieldcraft",
        "talents",
        "reflexes",
        "streetcraft",
        "goods",
        "breach",
        "borer",
        "husk",
        "murmuration",
    ] {
        json["active"].as_object_mut().unwrap().remove(field);
    }
    json.as_object_mut().unwrap().remove("original_days");
    std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    for _ in 0..2 {
        let mut resumed = app();
        megacity_tactics::saves::install(&mut resumed, path.clone()).unwrap();
        resumed.update();
        assert_eq!(
            state_hash(resumed.world().resource::<BattleSim>().state()),
            hash
        );
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["original_days"], 2);
    }
    let mut resumed = app();
    megacity_tactics::saves::install(&mut resumed, path.clone()).unwrap();
    finish(&mut resumed);
    resumed.update();
    tap(&mut resumed, KeyCode::Enter);
    let settled = city(&resumed);
    assert!(settled.campaign.mission().is_none());
    assert_eq!(
        settled
            .news
            .iter()
            .filter(|e| matches!(e, sim::city::CityEvent::IncidentOpened { .. }))
            .count(),
        1
    );
    let mut again = app();
    megacity_tactics::saves::install(&mut again, path).unwrap();
    assert_eq!(city(&again).campaign, settled.campaign);
}

#[test]
fn both_expiring_cases_are_marked_on_the_city_map() {
    let mut game = app();
    tap(&mut game, KeyCode::Space);
    let world = game.world_mut();
    let due = world
        .query::<&Text>()
        .iter(world)
        .filter(|t| t.as_str() == "Due today")
        .count();
    assert_eq!(due, 2);
}

#[test]
fn old_active_slot_and_recording_retain_stepwise_exit_choices() {
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("campaign.json");
    let log = dir.path().join("attempts");
    let mut live = app();
    megacity_tactics::saves::install(&mut live, slot.clone()).unwrap();
    live.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(log.clone());
    let (key, district) = open_district(&live);
    let mut historical = city(&live).campaign.clone();
    historical.preserve_pre_contract_days(1);
    let plan = historical.launch_pre_knacks(district).unwrap();
    tap(&mut live, key);
    let legacy = plan.start_with_legacy_exits().with_legacy_injuries();
    let hash = state_hash(&legacy);
    assert_ne!(hash, state_hash(&plan.start()));
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&slot).unwrap()).unwrap();
    json["version"] = 8.into();
    json["active"].as_object_mut().unwrap().remove("chosen");
    for field in ["extraction", "survivor"] {
        json["active"]["layout"]
            .as_object_mut()
            .unwrap()
            .remove(field);
    }
    let active = &mut json["active"];
    for field in [
        "knacks",
        "spotting",
        "specialists",
        "loadouts",
        "belts",
        "issued",
        "named",
        "salvage",
        "spread",
        "fieldcraft",
        "talents",
        "reflexes",
        "streetcraft",
        "goods",
        "breach",
        "borer",
        "husk",
        "murmuration",
    ] {
        active.as_object_mut().unwrap().remove(field);
    }
    active["layout"]
        .as_object_mut()
        .unwrap()
        .remove("uses_cover");
    active["layout"]
        .as_object_mut()
        .unwrap()
        .remove("counts_unrest");
    active["layout"]
        .as_object_mut()
        .unwrap()
        .remove("queues_at_exits");
    active["layout"]
        .as_object_mut()
        .unwrap()
        .remove("even_rescue");
    active["layout"]
        .as_object_mut()
        .unwrap()
        .remove("deliberate_area");
    active["layout"]
        .as_object_mut()
        .unwrap()
        .remove("civilian_health");
    active["layout"]
        .as_object_mut()
        .unwrap()
        .remove("persistent_exits");
    active["start_hash"] = hash.into();
    active["hash"] = hash.into();
    std::fs::write(&slot, serde_json::to_vec(&json).unwrap()).unwrap();
    let file = std::fs::read_dir(log)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut header: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("persistent_exits");
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("uses_cover");
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("counts_unrest");
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("queues_at_exits");
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("even_rescue");
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("deliberate_area");
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("civilian_health");
    header.as_object_mut().unwrap().remove("east_ward");
    header["version"] = 8.into();
    header.as_object_mut().unwrap().remove("issue");
    header.as_object_mut().unwrap().remove("crew");
    header.as_object_mut().unwrap().remove("salvage");
    header.as_object_mut().unwrap().remove("spread");
    header.as_object_mut().unwrap().remove("talents");
    header.as_object_mut().unwrap().remove("reflexes");
    header.as_object_mut().unwrap().remove("streetcraft");
    header.as_object_mut().unwrap().remove("goods");
    header.as_object_mut().unwrap().remove("breach");
    header.as_object_mut().unwrap().remove("borer");
    header.as_object_mut().unwrap().remove("husk");
    header.as_object_mut().unwrap().remove("murmuration");
    header.as_object_mut().unwrap().remove("fieldcraft");
    for field in ["extraction", "survivor"] {
        header["layout"].as_object_mut().unwrap().remove(field);
    }
    for record in header["squad"].as_array_mut().unwrap() {
        record.as_array_mut().unwrap().truncate(5);
    }
    header["start_hash"] = hash.into();
    std::fs::write(&file, format!("{header}\n")).unwrap();
    assert_eq!(state_hash(&replay_file(&file).unwrap()), hash);
    for _ in 0..2 {
        let mut restored = app();
        megacity_tactics::saves::install(&mut restored, slot.clone()).unwrap();
        restored.update();
        let sim = restored.world().resource::<BattleSim>();
        assert_eq!(state_hash(sim.state()), hash);
        assert!(!sim.state().persistent_exits());
        assert!(!sim.state().civilian_health());
    }
}

#[test]
fn playtest_picker_reaches_each_decision_and_leaves_the_campaign_untouched() {
    use sim::battle::trial::{Case, Request, TrialKind::*, TrialOrder::*};
    use sim::results::Disclosure;
    let mut game = app();
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("campaign.json");
    megacity_tactics::saves::install(&mut game, save.clone()).unwrap();
    tap(&mut game, KeyCode::Space);
    let before = city(&game).clone();
    let journal = std::fs::read(&save).unwrap();
    tap(&mut game, KeyCode::Enter);
    tap(&mut game, KeyCode::Space);
    for (key, kind, order, count) in [
        (KeyCode::Digit1, EastWard, None, 0),
        (KeyCode::Digit2, EastWard, Some(Return), 348),
        (KeyCode::Digit3, EastWard, Some(Transmit), 354),
        (KeyCode::Digit4, EastWard, None, 367),
        (KeyCode::Digit5, LastTram, None, 0),
        (KeyCode::Digit6, LastTram, Some(Extract), 178),
        (KeyCode::Digit7, DryLedger, None, 0),
        (KeyCode::Digit8, DryLedger, Some(SendList), 126),
        (KeyCode::Digit9, DryLedger, None, 338),
    ] {
        tap(&mut game, key);
        assert!(!paused(&game), "{key:?}");
        let sim = game.world().resource::<BattleSim>();
        assert_eq!(sim.log().len(), count);
        assert_eq!(
            sim.state().civilian_health(),
            count == 0 || kind == LastTram
        );
        assert_eq!(sim.battle().unwrap().extraction_enabled(), kind == LastTram);
        let b = sim.battle().unwrap();
        let trial = b.trial().unwrap();
        assert_eq!(trial.kind(), kind);
        assert_eq!(trial.filing(), None);
        if let Some(order) = order {
            let unit = b.active().unwrap();
            let actor = b.unit(unit).unwrap();
            assert!(trial.actions(sim.state().grid(), actor).any(|a| a == order));
            if let Case::LastTram(t) = trial.case() {
                assert_eq!(t.worker(), Request::Open);
                assert_eq!(t.senate(), Request::Earned);
                assert_eq!(trial.escaped().len(), 3);
            }
            let mut sim = game.world_mut().resource_mut::<BattleSim>();
            sim.send(Command::Trial { unit, order });
            assert_eq!(sim.refusal(), None, "{key:?}");
        } else if count > 0 {
            let results = game.world().resource::<MissionResults>();
            assert!(results.0.as_ref().unwrap().cover_up_cost > 0);
            tap(&mut game, KeyCode::Digit3);
            let b = game.world().resource::<BattleSim>().battle().unwrap();
            assert_eq!(b.trial().unwrap().filing(), Some(Disclosure::Publish));
        } else {
            assert_eq!(state_hash(sim.state()), state_hash(sim.start()));
        }
        tap(&mut game, KeyCode::Escape);
        tap(&mut game, KeyCode::Enter);
        assert!(paused(&game));
        game.update();
        assert!(game.world().resource::<MissionResults>().0.is_none());
        assert_eq!(city(&game).campaign, before.campaign);
        assert_eq!(city(&game).news, before.news);
        assert_eq!(std::fs::read(&save).unwrap(), journal);
    }
    tap(&mut game, KeyCode::Escape);
    let key = open_district(&game).0;
    tap(&mut game, key);
    assert!(city(&game).campaign.mission().is_some());
    assert!(
        game.world()
            .resource::<BattleSim>()
            .battle()
            .unwrap()
            .trial()
            .is_none()
    );
}

#[test]
fn replaying_a_checkpoint_restores_fog_and_records_a_complete_new_attempt() {
    use megacity_tactics::fog::FogMemory;
    let mut game = app();
    let dir = tempfile::tempdir().unwrap();
    game.world_mut()
        .resource_mut::<BattleSim>()
        .record_to(dir.path().to_owned());
    tap(&mut game, KeyCode::Enter);
    tap(&mut game, KeyCode::Digit8);
    let fog = game.world().resource::<FogMemory>().clone();
    let at_desk = state_hash(game.world().resource::<BattleSim>().state());
    tap(&mut game, KeyCode::Space);
    let after = state_hash(game.world().resource::<BattleSim>().state());
    assert_ne!(at_desk, after);
    tap(&mut game, KeyCode::Escape);
    tap(&mut game, KeyCode::Enter);
    tap(&mut game, KeyCode::Digit8);
    assert_eq!(game.world().resource::<FogMemory>(), &fog);
    assert_eq!(
        state_hash(game.world().resource::<BattleSim>().state()),
        at_desk
    );
    let mut recorded = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| state_hash(&replay_file(&e.unwrap().path()).unwrap()))
        .collect::<Vec<_>>();
    recorded.sort();
    let mut expected = [at_desk, after];
    expected.sort();
    assert_eq!(recorded, expected);
    tap(&mut game, KeyCode::Escape);
    tap(&mut game, KeyCode::KeyR);
    tap(&mut game, KeyCode::Enter);
    assert!(game.world().resource::<BattleSim>().log().is_empty());
}

#[test]
fn city_and_trial_shortcuts_use_live_bindings_even_for_literal_brackets() {
    use megacity_tactics::controls::{Bind, Bindings};
    let mut game = app();
    assert!(shortcut(&mut game, KeyCode::Enter, "Playtests").is_some());
    tap(&mut game, KeyCode::Enter);
    let mut bindings = game.world_mut().resource_mut::<Bindings>();
    bindings.rebind(Bind::Nine, KeyCode::BracketLeft).unwrap();
    bindings.rebind(Bind::Two, KeyCode::Backspace).unwrap();
    game.update();
    assert!(
        shortcut(
            &mut game,
            KeyCode::BracketLeft,
            "File with the list withheld"
        )
        .is_some()
    );
    assert!(shortcut(&mut game, KeyCode::Digit9, "File with the list withheld").is_none());
    tap(&mut game, KeyCode::BracketLeft);
    assert!(shortcut(&mut game, KeyCode::Backspace, "Selective").is_some());
    assert!(shortcut(&mut game, KeyCode::Digit2, "Selective").is_none());
    tap(&mut game, KeyCode::Backspace);
    assert_eq!(
        game.world()
            .resource::<BattleSim>()
            .battle()
            .unwrap()
            .trial()
            .unwrap()
            .filing(),
        Some(sim::results::Disclosure::Selective)
    );
    assert!(shortcut(&mut game, KeyCode::Backspace, "Selective").is_none());
    assert!(shortcut(&mut game, KeyCode::Escape, "Mission menu").is_some());
}

#[test]
fn tram_checkpoint_confirms_the_last_exit_without_filing_on_the_same_key() {
    let mut game = app();
    tap(&mut game, KeyCode::Enter);
    tap(&mut game, KeyCode::Digit6);
    let initial = state_hash(game.world().resource::<BattleSim>().state());
    for key in [KeyCode::Escape, KeyCode::Enter] {
        for _ in 0..3 {
            tap(&mut game, KeyCode::Enter);
        }
        assert!(
            game.world_mut()
                .query::<&Text>()
                .iter(game.world())
                .any(|s| s.contains("Leave the arcade?"))
        );
        assert!(
            game.world_mut()
                .query::<&Text>()
                .iter(game.world())
                .any(|s| s.contains("Mira Vey still inside"))
        );
        assert_eq!(
            state_hash(game.world().resource::<BattleSim>().state()),
            initial
        );
        tap(&mut game, key);
    }
    let b = game.world().resource::<BattleSim>().battle().unwrap();
    assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    assert_eq!(b.safe_count(), 4);
    assert_eq!(b.trial().unwrap().filing(), None);
}

#[test]
fn old_dispatch_bids_survive_a_new_day_and_a_second_reload() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("prior.json");
    let mut old = sim::city::Campaign::prototype().0;
    let mut new = old.clone();
    old.preserve_pre_contract_days(40);
    let days = (1..=40)
        .find(|_| old.wait().unwrap() != new.wait().unwrap())
        .unwrap();
    let mut expected = sim::city::Campaign::prototype().0;
    expected.preserve_pre_contract_days(days as u64);
    expected.preserve_pre_helmets();
    expected.preserve_escape_from(days as u64 + 3);
    expected.preserve_tips_from(days as u64 + 2);
    for _ in 0..days {
        expected.wait().unwrap();
    }
    let prior = serde_json::json!({"version": 17, "history": vec!["Wait"; days], "active": null});
    std::fs::write(&path, prior.to_string()).unwrap();
    let mut game = app();
    megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
    assert_eq!(city(&game).campaign, expected);
    game.update();
    tap(&mut game, KeyCode::Space);
    expected.wait().unwrap();
    let mut restored = app();
    megacity_tactics::saves::install(&mut restored, path).unwrap();
    assert_eq!(city(&restored).campaign, expected);
    let (key, _) = open_district(&restored);
    tap(&mut restored, key);
    assert!(
        restored
            .world()
            .resource::<BattleSim>()
            .battle()
            .unwrap()
            .protection()
            .is_some()
    );
}

#[test]
fn each_new_campaign_keeps_its_own_seed_in_the_save() {
    use megacity_tactics::saves::{fresh_seed, install_seeded};
    use sim::city::Campaign;
    let dir = tempfile::tempdir().unwrap();
    let calls =
        |c: &Campaign| -> Vec<_> { c.districts().iter().map(|d| c.incident(d.id)).collect() };
    assert_ne!(fresh_seed(), fresh_seed());
    // Seeds use the whole u64 range, which JSON must carry exactly.
    let seeds = [u64::MAX, 0x9E37_79B9_7F4A_7C15];
    let mut openings = Vec::new();
    for (i, seed) in seeds.into_iter().enumerate() {
        let path = dir.path().join(format!("{i}.json"));
        let mut game = app();
        install_seeded(&mut game, path.clone(), false, seed).unwrap();
        game.update();
        openings.push(calls(&city(&game).campaign));
        // Leave before the first order, then reload with a different offer.
        let mut game = app();
        install_seeded(&mut game, path.clone(), false, 5).unwrap();
        assert_eq!(calls(&city(&game).campaign), openings[i]);
        tap(&mut game, KeyCode::Space);
        let key = open_district(&game).0;
        tap(&mut game, key);
        finish(&mut game);
        game.update();
        let fought = state_hash(game.world().resource::<BattleSim>().state());
        let mut restored = app();
        install_seeded(&mut restored, path.clone(), false, 6).unwrap();
        assert_eq!(city(&restored).campaign, city(&game).campaign);
        assert_eq!(
            state_hash(restored.world().resource::<BattleSim>().state()),
            fought
        );
        let mut json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(json["seed"], seed);
        json.as_object_mut().unwrap().remove("seed");
        std::fs::write(&path, json.to_string()).unwrap();
        assert!(install_seeded(&mut app(), path, false, seed).is_err());
    }
    assert_ne!(openings[0], openings[1]);
}

#[test]
fn saves_from_before_campaign_seeds_keep_the_original_one() {
    use megacity_tactics::saves::install_seeded;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v18.json");
    std::fs::write(
        &path,
        r#"{"version":18,"pre_contract_days":0,"history":["Wait"],"active":null}"#,
    )
    .unwrap();
    let mut expected = sim::city::Campaign::prototype().0;
    expected.preserve_pre_helmets();
    expected.preserve_tips_from(3);
    expected.wait().unwrap();
    for _ in 0..2 {
        let mut game = app();
        install_seeded(&mut game, path.clone(), false, 99).unwrap();
        game.update();
        assert_eq!(city(&game).campaign, expected);
    }
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json["version"], VERSION);
    assert_eq!(json["seed"], sim::city::PROTOTYPE_SEED);
}

/// The README's first personal rescue names its people and district, so it needs this seed.
#[test]
fn the_first_campaign_slot_opens_the_documented_campaign() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("first-campaign.json");
    std::fs::write(&path, include_str!("fixtures/first-campaign.json")).unwrap();
    let mut game = app();
    megacity_tactics::saves::install_seeded(&mut game, path, false, 99).unwrap();
    let mut expected = sim::city::Campaign::prototype().0;
    expected.preserve_pre_helmets();
    expected.preserve_tips_from(2);
    assert_eq!(city(&game).campaign, expected);
}

#[test]
fn active_v18_dispatch_keeps_coverage_through_two_reloads() {
    check_coverage_upgrade(18, sim::city::PROTOTYPE_SEED);
}

#[test]
fn seeded_v19_dispatch_keeps_seed_and_coverage_through_two_reloads() {
    check_coverage_upgrade(19, u64::MAX);
}

fn check_coverage_upgrade(version: u8, seed: u64) {
    use sim::city::ResponseRules;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("coverage.json");
    let mut game = app();
    megacity_tactics::saves::install_seeded(&mut game, path.clone(), false, seed).unwrap();
    game.update();
    game.world_mut()
        .resource_mut::<CityLayer>()
        .campaign
        .preserve_pre_team_days(1);
    let (key, _) = open_district(&game);
    tap(&mut game, key);
    assert_eq!(
        city(&game).campaign.mission().unwrap().response,
        ResponseRules::Coverage
    );
    let mut plan = city(&game).campaign.mission().unwrap();
    plan.lineup = plan.lineup.map(sim::soldiers::Lineup::pre_loadouts);
    plan.spread = false;
    plan.goods = false;
    plan.breach = false;
    plan.borer = false;
    plan.husk = false;
    plan.murmuration = false;
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft);
    let hash = state_hash(&city(&game).campaign.start_operation(plan));
    let mut journal: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    for field in [
        "loadouts",
        "belts",
        "named",
        "salvage",
        "spread",
        "fieldcraft",
        "talents",
        "reflexes",
        "streetcraft",
        "goods",
        "breach",
        "borer",
        "husk",
        "murmuration",
    ] {
        journal["active"].as_object_mut().unwrap().remove(field);
    }
    journal["active"]["start_hash"] = hash.into();
    journal["active"]["hash"] = hash.into();
    journal["version"] = version.into();
    if version < 19 {
        journal.as_object_mut().unwrap().remove("seed");
    }
    journal.as_object_mut().unwrap().remove("pre_team_days");
    std::fs::write(&path, journal.to_string()).unwrap();
    for _ in 0..2 {
        let mut restored = app();
        megacity_tactics::saves::install(&mut restored, path.clone()).unwrap();
        restored.update();
        assert_eq!(
            city(&restored).campaign.mission().unwrap().response,
            ResponseRules::Coverage
        );
        assert_eq!(
            state_hash(restored.world().resource::<BattleSim>().state()),
            hash
        );
        journal = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(journal["seed"], seed);
        assert_eq!(journal["pre_team_days"], 1);
        assert_eq!(journal["version"], VERSION);
    }
    journal["pre_team_days"] = 2.into();
    std::fs::write(&path, journal.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path).is_err());
}

#[test]
fn v22_waits_keep_existing_calls_before_the_vatborn_escape() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pre-escape.json");
    let mut journal: serde_json::Value =
        serde_json::from_slice(include_bytes!("fixtures/vatborn-escape.json")).unwrap();
    journal["version"] = 22.into();
    journal.as_object_mut().unwrap().remove("escape_from");
    std::fs::write(&path, journal.to_string()).unwrap();
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let district = sim::sites::Location::ISOLATION_WING.building().district();
    let escape = |game: &App| {
        city(game)
            .campaign
            .incident(district)
            .is_some_and(|i| i.graft == Some(sim::city::Graft::Vatborn))
    };
    let mut game = load();
    assert_eq!(city(&game).campaign.day(), 5);
    for _ in 0..sim::city::INCIDENT_DAYS {
        assert!(!escape(&game));
        tap(&mut game, KeyCode::Space);
        assert_eq!(city(&game).campaign, city(&load()).campaign);
    }
    for _ in 0..5 {
        if escape(&game) {
            break;
        }
        tap(&mut game, KeyCode::Space);
    }
    assert!(escape(&game));
    assert_eq!(city(&game).campaign, city(&load()).campaign);
}

#[test]
fn vigil_tour_pages_through_the_live_rooms_without_advancing_the_campaign() {
    use sim::headquarters::Room;
    let mut app = app();
    app.world_mut()
        .resource_mut::<CityLayer>()
        .campaign
        .restore(Room::Workshop)
        .unwrap();
    let before = city(&app).campaign.clone();
    let shows = |app: &mut App, name: &str| {
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .any(|t| t.as_str().contains(name))
    };
    tap(&mut app, KeyCode::KeyB);
    tap(&mut app, KeyCode::Enter);
    assert!(!shows(&mut app, "Restoration ledger"));
    assert!(shows(&mut app, "VIGIL    /    OVERVIEW"));
    tap(&mut app, KeyCode::ArrowLeft);
    assert!(shows(&mut app, "VIGIL    /    09    OF    09"));
    assert!(shows(&mut app, "Needs Laboratory"));
    for title in [
        "Headquarters",
        "Dispatch",
        "Briefing room   ·   2 districts with active incidents",
        "Caretaker’s office   ·   The archive lies below",
        "Quarters   ·   Awaiting restoration",
        "Infirmary   ·   0 agents recovering",
        "Workshop   ·   Work in progress",
        "Laboratory   ·   Needs Quarters",
        "Evidence office   ·   0 creature files",
        "Containment   ·   Needs Laboratory",
        "Headquarters",
    ] {
        tap(&mut app, KeyCode::ArrowRight);
        assert!(shows(&mut app, title), "missing {title}");
        assert!(!shows(&mut app, "CALYX"));
        assert!(!shows(&mut app, "Office of Civic Continuity"));
    }
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::Digit1);
    for _ in 0..12 {
        tap(&mut app, KeyCode::ArrowRight);
        if shows(&mut app, "Laboratory   ·") {
            break;
        }
    }
    assert!(shows(&mut app, "Laboratory   ·"));
    tap(&mut app, KeyCode::Enter);
    assert!(shows(&mut app, "FIELD EVIDENCE"));
    assert!(shows(&mut app, "No Stoker or Vatborn tissue"));
    tap(&mut app, KeyCode::Escape);
    assert!(shows(&mut app, "Restoration ledger"));
    assert_eq!(city(&app).campaign, before);
}

#[test]
fn a_named_kit_is_typed_saved_and_given_to_another_agent() {
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };
    use sim::equipment::{Armour, Loadout};
    fn enter(game: &mut App, key: Key, text: Option<&str>) {
        // The letters are also shortcuts: B is headquarters and M is the mail.
        game.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyB);
        game.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyB,
            logical_key: key,
            state: ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        game.update();
        let mut keys = game.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("campaign.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game
    };
    let worn = |game: &App, i: usize| city(game).campaign.roster().members()[i].loadout;
    let names = |game: &App| -> Vec<_> {
        let kits = city(game).kits.iter();
        kits.map(|kit| kit.name.clone()).collect()
    };
    let mut game = load();
    for key in [KeyCode::KeyB, KeyCode::ArrowLeft, KeyCode::ArrowRight] {
        tap(&mut game, key);
    }
    // The first agent in plate, then the kits, where the only row saves a new one.
    for key in [
        KeyCode::KeyE,
        KeyCode::ArrowDown,
        KeyCode::ArrowDown,
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::ArrowRight,
        KeyCode::Enter,
        KeyCode::KeyK,
        KeyCode::Enter,
    ] {
        tap(&mut game, key);
    }
    let plate = Loadout {
        armour: Armour::Plate,
        ..Loadout::default()
    };
    assert_eq!(worn(&game, 0), plate);
    for letter in ["B", "o", "m", "b", "s"] {
        enter(&mut game, Key::Character(letter.into()), Some(letter));
    }
    enter(&mut game, Key::Backspace, None);
    enter(&mut game, Key::Enter, Some("\r"));
    assert_eq!(names(&game), ["Bomb"]);

    // The only plate is out, so the second agent gets nothing until the first gives it up.
    let mut game = load();
    assert_eq!(names(&game), ["Bomb"]);
    for key in [KeyCode::KeyB, KeyCode::ArrowLeft, KeyCode::ArrowRight] {
        tap(&mut game, key);
    }
    for key in [
        KeyCode::KeyE,
        KeyCode::KeyK,
        KeyCode::ArrowRight,
        KeyCode::Enter,
    ] {
        tap(&mut game, key);
    }
    assert_eq!(worn(&game, 1), Loadout::default());
    for key in [
        KeyCode::Escape,
        KeyCode::ArrowLeft,
        KeyCode::ArrowDown,
        KeyCode::ArrowDown,
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::ArrowLeft,
        KeyCode::Enter,
        KeyCode::KeyK,
        KeyCode::ArrowRight,
        KeyCode::Enter,
    ] {
        tap(&mut game, key);
    }
    assert_eq!(worn(&game, 0).armour, Armour::Vest);
    assert_eq!(worn(&game, 1), plate);

    // Delete asks once more, and moving away forgets the question.
    let mut game = load();
    assert_eq!(worn(&game, 1), plate);
    for key in [KeyCode::KeyB, KeyCode::ArrowLeft, KeyCode::ArrowRight] {
        tap(&mut game, key);
    }
    for key in [
        KeyCode::KeyE,
        KeyCode::KeyK,
        KeyCode::KeyX,
        KeyCode::ArrowDown,
        KeyCode::ArrowUp,
        KeyCode::KeyX,
    ] {
        tap(&mut game, key);
    }
    assert_eq!(names(&game), ["Bomb"]);
    tap(&mut game, KeyCode::KeyX);
    assert!(names(&game).is_empty());
    assert!(city(&load()).kits.is_empty());
}

#[test]
fn v71_through_v74_dispatches_keep_their_growth_rules_after_resave() {
    for version in 71..=74 {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("growth.json");
        let load = || {
            let mut game = app();
            megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
            game.update();
            game
        };
        let mut game = load();
        let campaign = &city(&game).campaign;
        let i = campaign
            .districts()
            .iter()
            .position(|d| campaign.clone().launch(d.id).is_ok())
            .unwrap();
        tap(&mut game, KEYS[i]);
        let mut plan = city(&game).campaign.mission().unwrap();
        assert!(plan.lineup.unwrap().tracks_uncanny_deeds());
        plan.lineup = if version == 71 {
            plan.lineup.and_then(sim::soldiers::Lineup::pre_veterans)
        } else {
            plan.lineup.map(sim::soldiers::Lineup::pre_uncanny_deeds)
        };
        assert_eq!(plan.lineup.unwrap().tracks_veterans(), version >= 72);
        assert!(!plan.lineup.unwrap().tracks_uncanny_deeds());
        assert!(plan.lineup.unwrap().tracks_reflexes());
        let hash = state_hash(&city(&game).campaign.start_operation(plan));
        let mut old: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        old["version"] = version.into();
        old["active"]["start_hash"] = hash.into();
        old["active"]["hash"] = hash.into();
        std::fs::write(&path, old.to_string()).unwrap();
        for _ in 0..2 {
            let restored = load();
            assert_eq!(city(&restored).campaign.mission(), Some(plan));
            let upgraded: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            assert_eq!(upgraded["version"], VERSION);
            let flag = if version == 71 {
                "legacy_growth"
            } else {
                "legacy_uncanny"
            };
            assert_eq!(upgraded["active"][flag], true);
        }
    }
}

#[test]
fn a_v62_dispatch_keeps_streetcraft_without_new_abilities_on_reload() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v62.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let campaign = &city(&game).campaign;
    let i = campaign
        .districts()
        .iter()
        .position(|d| campaign.clone().launch(d.id).is_ok())
        .unwrap();
    tap(&mut game, KEYS[i]);
    let mut plan = city(&game).campaign.mission().unwrap();
    assert!(plan.lineup.unwrap().tracks_talents());
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_talents);
    let fingerprint = state_hash(&city(&game).campaign.start_operation(plan));
    let mut old: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    old["version"] = 62.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    old["active"]
        .as_object_mut()
        .unwrap()
        .remove("talents")
        .unwrap();
    old["active"].as_object_mut().unwrap().remove("reflexes");
    old["active"]["start_hash"] = fingerprint.into();
    old["active"]["hash"] = fingerprint.into();
    std::fs::write(&path, old.to_string()).unwrap();
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        assert_eq!(
            state_hash(game.world().resource::<BattleSim>().state()),
            fingerprint
        );
    }
}

/// Reflex stayed as hired through version 70.
#[test]
fn a_v70_dispatch_keeps_its_fixed_reflex() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v70.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let campaign = &city(&game).campaign;
    let i = campaign
        .districts()
        .iter()
        .position(|d| campaign.clone().launch(d.id).is_ok())
        .unwrap();
    tap(&mut game, KEYS[i]);
    let mut plan = city(&game).campaign.mission().unwrap();
    assert!(plan.lineup.unwrap().tracks_reflexes());
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_reflexes);
    let fingerprint = state_hash(&city(&game).campaign.start_operation(plan));
    let mut old: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    old["version"] = 70.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    let attempt = old["active"].as_object_mut().unwrap();
    assert_eq!(attempt.remove("reflexes"), Some(true.into()));
    old["active"]["start_hash"] = fingerprint.into();
    old["active"]["hash"] = fingerprint.into();
    std::fs::write(&path, old.to_string()).unwrap();
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        assert!(plan.lineup.unwrap().tracks_talents());
        assert_eq!(
            state_hash(game.world().resource::<BattleSim>().state()),
            fingerprint
        );
    }
}

/// The Ferrymen of version 57 had no crate and fought like anyone else.
#[test]
fn a_v57_dispatch_meets_ferrymen_without_a_crate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v57.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let campaign = &city(&game).campaign;
    let ids: Vec<_> = campaign.districts().iter().map(|d| d.id).collect();
    let key = ids
        .iter()
        .position(|&d| campaign.clone().launch(d).is_ok_and(|plan| plan.goods))
        .map(|i| KEYS[i])
        .expect("Ferrymen on the first day");
    tap(&mut game, key);
    let mut plan = city(&game).campaign.mission().unwrap();
    let state = game.world().resource::<BattleSim>().state();
    assert!(state.battle().unwrap().goods().is_some());
    let new = state_hash(state);
    plan.goods = false;
    plan.breach = false;
    plan.borer = false;
    plan.husk = false;
    plan.murmuration = false;
    without_signature(&mut plan);
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_talents);
    let before = city(&game).campaign.start_operation(plan);
    assert_eq!(before.battle().unwrap().goods(), None);
    let before = state_hash(&before);
    assert_ne!(before, new);
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let journal = read();
    assert_eq!(journal["active"]["goods"], true);
    let mut old = journal.clone();
    old["version"] = 57.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    old["active"].as_object_mut().unwrap().remove("goods");
    old["active"].as_object_mut().unwrap().remove("breach");
    old["active"].as_object_mut().unwrap().remove("borer");
    old["active"].as_object_mut().unwrap().remove("husk");
    old["active"].as_object_mut().unwrap().remove("murmuration");
    old["active"].as_object_mut().unwrap().remove("signature");
    old["active"].as_object_mut().unwrap().remove("talents");
    old["active"].as_object_mut().unwrap().remove("reflexes");
    old["active"]["start_hash"] = before.into();
    old["active"]["hash"] = before.into();
    std::fs::write(&path, old.to_string()).unwrap();
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        let state = game.world().resource::<BattleSim>().state();
        assert_eq!(state_hash(state), before);
        assert_eq!(read()["version"], VERSION);
    }
    std::fs::write(&path, journal.to_string()).unwrap();
    let game = load();
    let state = game.world().resource::<BattleSim>().state();
    assert_eq!(state_hash(state), new);
}

#[test]
fn a_v61_dispatch_meets_the_old_garrison_without_a_charge() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v61.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    // They are for hire from day 14.
    let key = (0..60)
        .find_map(|_| {
            let campaign = &city(&game).campaign;
            let ids: Vec<_> = campaign.districts().iter().map(|d| d.id).collect();
            let found = ids
                .iter()
                .position(|&d| campaign.clone().launch(d).is_ok_and(|plan| plan.breach));
            if found.is_none() {
                tap(&mut game, KeyCode::Space);
            }
            found.map(|i| KEYS[i])
        })
        .expect("the Old Garrison");
    assert!(city(&game).campaign.day() >= sim::issue::FULL_DAY);
    tap(&mut game, key);
    let mut plan = city(&game).campaign.mission().unwrap();
    let state = game.world().resource::<BattleSim>().state();
    let armed = |state: &sim::replay::SimState| {
        let b = state.battle().unwrap();
        b.units().any(|u| b.sapping(u.id()))
    };
    assert!(armed(state));
    let new = state_hash(state);
    plan.breach = false;
    plan.borer = false;
    plan.husk = false;
    plan.murmuration = false;
    without_signature(&mut plan);
    plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_talents);
    let before = city(&game).campaign.start_operation(plan);
    assert!(!armed(&before));
    let before = state_hash(&before);
    assert_ne!(before, new);
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let journal = read();
    assert_eq!(journal["active"]["breach"], true);
    let mut old = journal.clone();
    old["version"] = 61.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    old["active"].as_object_mut().unwrap().remove("breach");
    old["active"].as_object_mut().unwrap().remove("borer");
    old["active"].as_object_mut().unwrap().remove("husk");
    old["active"].as_object_mut().unwrap().remove("murmuration");
    old["active"].as_object_mut().unwrap().remove("signature");
    old["active"].as_object_mut().unwrap().remove("talents");
    old["active"].as_object_mut().unwrap().remove("reflexes");
    old["active"]["start_hash"] = before.into();
    old["active"]["hash"] = before.into();
    std::fs::write(&path, old.to_string()).unwrap();
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        let state = game.world().resource::<BattleSim>().state();
        assert_eq!(state_hash(state), before);
        assert_eq!(read()["version"], VERSION);
    }
    std::fs::write(&path, journal.to_string()).unwrap();
    let game = load();
    let state = game.world().resource::<BattleSim>().state();
    assert_eq!(state_hash(state), new);
}

#[test]
fn a_v69_dispatch_meets_no_borer() {
    use sim::battle::UnitKind::Borer;
    fn picked(plan: &mut sim::city::MissionPlan) -> &mut bool {
        &mut plan.borer
    }
    old_dispatch_meets_none(69, "borer", sim::city::BORER_DAY, picked, |k| k == Borer);
}

#[test]
fn a_v72_dispatch_meets_no_husk() {
    use sim::battle::UnitKind::Husk;
    fn picked(plan: &mut sim::city::MissionPlan) -> &mut bool {
        &mut plan.husk
    }
    old_dispatch_meets_none(72, "husk", sim::city::HUSK_DAY, picked, |k| {
        matches!(k, Husk(_))
    });
}

#[test]
fn a_v78_dispatch_meets_no_murmuration() {
    use sim::battle::UnitKind::Murmuration;
    fn picked(plan: &mut sim::city::MissionPlan) -> &mut bool {
        &mut plan.murmuration
    }
    let first = sim::city::MURMURATION_DAY;
    old_dispatch_meets_none(78, "murmuration", first, picked, |k| k == Murmuration);
}

/// A mission with the creature that `picked` names, reopened from a journal of `version`,
/// which did not know it.
fn old_dispatch_meets_none(
    version: u8,
    name: &str,
    first_day: u64,
    picked: fn(&mut sim::city::MissionPlan) -> &mut bool,
    is: fn(sim::battle::UnitKind) -> bool,
) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.json");
    let load = || {
        let mut game = app();
        megacity_tactics::saves::install(&mut game, path.clone()).unwrap();
        game.update();
        game
    };
    let mut game = load();
    let key = (0..60)
        .find_map(|_| {
            let campaign = &city(&game).campaign;
            let ids: Vec<_> = campaign.districts().iter().map(|d| d.id).collect();
            let found = ids.iter().position(|&d| {
                campaign
                    .clone()
                    .launch(d)
                    .is_ok_and(|mut plan| *picked(&mut plan))
            });
            if found.is_none() {
                tap(&mut game, KeyCode::Space);
            }
            found.map(|i| KEYS[i])
        })
        .expect(name);
    assert!(city(&game).campaign.day() >= first_day);
    tap(&mut game, key);
    let mut plan = city(&game).campaign.mission().unwrap();
    let state = game.world().resource::<BattleSim>().state();
    let met = |state: &sim::replay::SimState| {
        let b = state.battle().unwrap();
        b.units().any(|u| is(u.kind()))
    };
    assert!(met(state));
    let new = state_hash(state);
    *picked(&mut plan) = false;
    without_signature(&mut plan);
    // Reflex growth came after the Borer and before the Husk.
    let still = version < 71;
    if still {
        plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_reflexes);
    } else if version < 75 {
        plan.lineup = plan.lineup.map(sim::soldiers::Lineup::pre_uncanny_deeds);
    }
    let before = city(&game).campaign.start_operation(plan);
    assert!(!met(&before));
    let before = state_hash(&before);
    assert_ne!(before, new);
    let read =
        || -> serde_json::Value { serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap() };
    let journal = read();
    assert_eq!(journal["active"][name], true);
    let mut old = journal.clone();
    old["version"] = version.into();
    std::fs::write(&path, old.to_string()).unwrap();
    assert!(megacity_tactics::saves::install(&mut app(), path.clone()).is_err());
    old["active"].as_object_mut().unwrap().remove(name);
    old["active"].as_object_mut().unwrap().remove("signature");
    if still {
        old["active"].as_object_mut().unwrap().remove("reflexes");
    }
    old["active"]["start_hash"] = before.into();
    old["active"]["hash"] = before.into();
    std::fs::write(&path, old.to_string()).unwrap();
    for _ in 0..2 {
        let game = load();
        assert_eq!(city(&game).campaign.mission(), Some(plan));
        let state = game.world().resource::<BattleSim>().state();
        assert_eq!(state_hash(state), before);
        assert_eq!(read()["version"], VERSION);
    }
    std::fs::write(&path, journal.to_string()).unwrap();
    let game = load();
    let state = game.world().resource::<BattleSim>().state();
    assert_eq!(state_hash(state), new);
}
