//! Exercise the complete dispatches against normal enemy turns. The routes
//! have perfect map knowledge so this measures traversal, not human difficulty.
use megacity_tactics::{
    battle_view::BattleSim,
    playtest::{replay_file, sections},
};
use sim::{
    battle::{Command, Outcome, Side, trial::TrialKind},
    enemy_ai::plan_turn,
    objectives::Task,
    replay::state_hash,
    turn::UnitId,
};

#[path = "../../sim/examples/support/route.rs"]
mod route;
#[path = "../../sim/examples/support/shot.rs"]
mod shot;
use route::order;

/// Play up to 30 rounds, with the squad waiting or following the scout's route. Returns how
/// many steps it took and how many civilians it called.
fn play(sim: &mut BattleSim, name: &str, idle: bool) -> (usize, usize) {
    let (mut walks, mut calls) = (0, 0);
    for _ in 0..600 {
        let b = sim.battle().unwrap();
        if b.outcome().is_some() || b.round_number() > 30 {
            break;
        }
        let id = b.active().unwrap();
        let grid = sim.state().grid();
        let orders = if b.unit(id).unwrap().side() == Side::Enemy {
            plan_turn(grid, b)
        } else {
            let c = if idle {
                Command::EndTurn
            } else {
                order(grid, b, id)
            };
            walks += usize::from(matches!(c, Command::Move { .. }));
            calls += usize::from(matches!(c, Command::Evacuate { .. }));
            vec![c]
        };
        for c in orders {
            if sim.battle().unwrap().outcome().is_some() {
                break;
            }
            sim.send(c);
            assert_eq!(sim.refusal(), None, "{name}: {c:?}");
        }
    }
    (walks, calls)
}

#[test]
fn complete_dispatches_replay_through_their_outcomes() {
    let mut failures = Vec::new();
    for idle in [true, false] {
        // Check long service return trips that challenged the fog-limited scout
        // in either audit, using the same sites with full map knowledge.
        let returns = ["Beds-service", "Assembly-service", "Nave-service"].map(|name| {
            let location = sim::sites::Location::from_key(name).unwrap();
            let mut plan = megacity_tactics::playtest::areas()
                .find(|p| {
                    p.location.building() == location.building()
                        && p.location.area() == location.area()
                })
                .unwrap();
            plan.location = location;
            plan.task = Task::Infiltration;
            (name, plan)
        });
        for (name, plan) in sections().chain(returns) {
            let dir = tempfile::tempdir().unwrap();
            let mut sim = BattleSim::new(plan.start());
            sim.record_to(dir.path().into());
            sim.launch(plan);
            let (walks, calls) = play(&mut sim, name, idle);
            let b = sim.battle().unwrap();
            println!(
                "{name} idle={idle} {:?} round {} moves {walks} orders {calls} commands {} {}",
                b.outcome(),
                b.round_number(),
                sim.log().len(),
                b.objective().status(b)
            );
            if name == "pax" {
                let security = b
                    .responders()
                    .iter()
                    .find(|t| t.assignment == sim::battle::Assignment::StaffSafety)
                    .unwrap();
                assert_eq!(
                    security.progress,
                    if idle {
                        sim::factions::Progress::Assigned
                    } else {
                        sim::factions::Progress::Assisted
                    }
                );
            }
            // The scout never uses cover, so an armed patrol can beat it. The site is still
            // sound if the same route wins against the earlier, unarmed patrol.
            let mut won = b.outcome() == Some(Outcome::SquadWon);
            if !idle && b.outcome() == Some(Outcome::EnemyWon) {
                let mut unarmed = BattleSim::new(
                    sim::city::MissionPlan {
                        issue: None,
                        crew: None,
                        salvage: false,
                        spread: false,
                        goods: false,
                        breach: false,
                        borer: false,
                        husk: false,
                        murmuration: false,
                        ..plan
                    }
                    .start()
                    .without_cover_seeking(),
                );
                play(&mut unarmed, name, idle);
                won = unarmed.battle().unwrap().outcome() == Some(Outcome::SquadWon);
            }
            if won == idle || (!idle && plan.task == Task::Rescue && calls == 0) {
                failures.push((name, idle));
            }
            let file = std::fs::read_dir(dir.path())
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            let replay = replay_file(&file).unwrap();
            assert_eq!(state_hash(&replay), state_hash(sim.state()));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn recorded_rooms_and_console_use_survive_replay_and_reject_piece_changes() {
    let dir = tempfile::tempdir().unwrap();
    let mut plan = sections().find(|(name, _)| *name == "residence").unwrap().1;
    plan.city_seed = 71;
    let mut sim = BattleSim::new(plan.start());
    sim.record_to(dir.path().into());
    sim.launch(plan);
    let unit = UnitId(1);
    // Cross to the side of the reception desk.
    for (x, y) in [(15, 0), (16, 0), (17, 0), (17, 1)] {
        sim.send(Command::Move {
            unit,
            to: sim::grid::GridPos { x, y, z: 0 },
        });
        assert_eq!(sim.refusal(), None);
    }
    for _ in 0..sim.battle().unwrap().unit_ids().len() {
        sim.send(Command::EndTurn);
        if sim.battle().unwrap().active() == Some(unit) {
            break;
        }
    }
    megacity_tactics::battle_view::click_cell(&mut sim, sim::grid::GridPos { x: 17, y: 2, z: 0 });
    assert!(matches!(
        sim.log().last(),
        Some(sim::replay::Command::Battle(Command::Interact { .. }))
    ));
    assert_eq!(sim.refusal(), None);
    let path = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(
        state_hash(&replay_file(&path).unwrap()),
        state_hash(sim.state())
    );
    let bytes = std::fs::read_to_string(&path).unwrap();
    let mut header: serde_json::Value =
        serde_json::from_str(bytes.lines().next().unwrap()).unwrap();
    assert_eq!(header["layout"]["rooms"].as_array().unwrap().len(), 4);
    assert_eq!(header["layout"]["levels"], 3);
    header["layout"].as_object_mut().unwrap().remove("levels");
    std::fs::write(&path, format!("{header}\n")).unwrap();
    assert!(
        replay_file(&path)
            .unwrap_err()
            .to_string()
            .contains("layout")
    );
    header["layout"]["levels"] = 3.into();
    header["layout"]["rooms"][0] = "unknown".into();
    std::fs::write(&path, format!("{header}\n")).unwrap();
    assert!(
        replay_file(&path)
            .unwrap_err()
            .to_string()
            .contains("layout")
    );
}

#[test]
fn two_level_recording_without_a_floor_count_still_loads() {
    let plan = megacity_tactics::playtest::areas()
        .find(|plan| plan.location.area() == sim::sites::Area::Security)
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.record_to(dir.path().into());
    sim.launch(plan);
    sim.send(Command::EndTurn);
    let file = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let bytes = std::fs::read_to_string(&file).unwrap();
    let (header, commands) = bytes.split_once('\n').unwrap();
    let mut header: serde_json::Value = serde_json::from_str(header).unwrap();
    let levels = header["layout"].as_object_mut().unwrap().remove("levels");
    assert_eq!(levels.unwrap(), 2);
    std::fs::write(&file, format!("{header}\n{commands}")).unwrap();
    assert_eq!(
        state_hash(&replay_file(&file).unwrap()),
        state_hash(sim.state())
    );
}

#[test]
fn version_18_tram_recordings_keep_their_own_rules_on_replay_resume_and_restart() {
    use sim::battle::ImpactRules;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("tram.jsonl");
    let fixture = include_str!("../src/playtest/checkpoints/tram-exit.jsonl");
    let mut header: serde_json::Value =
        serde_json::from_str(fixture.lines().next().unwrap()).unwrap();
    assert_eq!(header["version"], 18);
    for (extraction, rules) in [(true, ImpactRules::Original), (false, ImpactRules::Current)] {
        if !extraction {
            // The other version 18 writer had impact rules and automatic settlement.
            let layout = header["layout"].as_object_mut().unwrap();
            layout.remove("extraction");
            layout.remove("survivor");
            layout.remove("uses_cover");
            layout.remove("counts_unrest");
            layout.remove("collapses");
            layout.remove("spills");
            layout.remove("queues_at_exits");
            layout.remove("even_rescue");
            layout.remove("deliberate_area");
            layout.insert("prone_landings".into(), true.into());
            layout.insert("haymakers".into(), true.into());
            let start = sim::replay::SimState::trial(TrialKind::LastTram)
                .unwrap()
                .1
                .without_cover_seeking()
                .without_unrest()
                .without_collapse()
                .without_exit_queues()
                .without_even_rescue()
                .without_deliberate_area();
            header["start_hash"] = state_hash(&start).into();
        }
        std::fs::write(&file, format!("{header}\n")).unwrap();
        let replay = replay_file(&file).unwrap();
        let mut sim = BattleSim::new(sim::prototype_map::prototype_state());
        sim.launch_trial(TrialKind::LastTram, Some(&file)).unwrap();
        for state in [&replay, sim.state(), sim.start()] {
            let b = state.battle().unwrap();
            assert_eq!(b.impact_rules(), rules);
            assert_eq!(b.extraction_enabled(), extraction);
        }
        sim.restart();
        assert_eq!(sim.battle().unwrap().impact_rules(), rules);
        assert_eq!(sim.battle().unwrap().extraction_enabled(), extraction);
    }
}

#[test]
fn pre_health_studies_and_trials_keep_their_injury_rules_on_load() {
    use megacity_tactics::playtest::Study;
    #[derive(Clone, Copy, PartialEq)]
    enum Mission {
        Study(Study),
        Trial(TrialKind),
    }
    for (mission, version) in [
        (Mission::Study(Study::Orchard), 9),
        (Mission::Study(Study::Stoker), 10),
        (Mission::Study(Study::LargeStoker), 14),
        (Mission::Study(Study::Bulwark), 15),
        (Mission::Trial(TrialKind::EastWard), 9),
        (Mission::Trial(TrialKind::LastTram), 10),
        (Mission::Trial(TrialKind::DryLedger), 11),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut sim = BattleSim::new(sim::prototype_map::prototype_state());
        sim.record_to(dir.path().into());
        match mission {
            Mission::Study(study) => sim.launch_study(study),
            Mission::Trial(kind) => {
                sim.launch_trial(kind, None).unwrap();
            }
        }
        assert!(sim.state().civilian_health());
        let legacy = match mission {
            // Files this old sent six to Orchard Row.
            Mission::Study(Study::Orchard) => sim::orchard::mission(sim::orchard::Party::Six),
            Mission::Study(_) => sim.start().clone(),
            Mission::Trial(kind) => sim::replay::SimState::trial(kind).unwrap().1,
        }
        .with_legacy_injuries();
        let file = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut header: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        header["version"] = version.into();
        if mission == Mission::Study(Study::Orchard) {
            header["site"] = "orchard".into();
        }
        if mission == Mission::Trial(TrialKind::EastWard) {
            header["east_ward"] = true.into();
            header.as_object_mut().unwrap().remove("trial");
        }
        for key in [
            "civilian_health",
            "even_rescue",
            "deliberate_area",
            "extraction",
            "survivor",
        ] {
            header["layout"].as_object_mut().unwrap().remove(key);
        }
        header["start_hash"] = state_hash(&legacy).into();
        std::fs::write(&file, format!("{header}\n")).unwrap();
        let loaded = replay_file(&file).unwrap();
        assert!(!loaded.civilian_health());
        assert_eq!(state_hash(&loaded), state_hash(&legacy));
        if let Mission::Trial(kind) = mission {
            sim.launch_trial(kind, Some(&file)).unwrap();
            assert_eq!(state_hash(sim.state()), state_hash(&legacy));
            sim.restart();
            assert!(!sim.state().civilian_health());
        }
    }
}

#[test]
fn orchard_evacuation_replays_and_restarts_on_the_platform() {
    evacuate_orchard(
        megacity_tactics::playtest::Study::Orchard,
        sim::orchard::mission(sim::orchard::Party::Four),
    );
}

#[test]
fn all_four_can_finish_the_search_and_replay_the_evacuation() {
    use bevy::prelude::{
        App, ChildOf, Children, ImageNode, MinimalPlugins, Name, Text, With, Without,
    };
    let replay = evacuate_orchard(
        megacity_tactics::playtest::Study::OrchardSearch,
        sim::orchard::search(sim::orchard::Party::Four).with_extraction(None),
    );
    let b = replay.battle().unwrap();
    assert!(b.objective().search().unwrap().contact);
    use sim::battle::withdrawal::Fate;
    let field = b.field_report().unwrap();
    assert_eq!(field.agents.len(), 4);
    assert!(
        field
            .agents
            .iter()
            .all(|(_, fate)| matches!(fate, Fate::Extracted | Fate::Recovered))
    );
    let safe = sim::objectives::Objective::evacuated(b);
    assert!(safe >= 3);

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(megacity_tactics::results::ResultsPlugin)
        .insert_resource(BattleSim::new(replay));
    app.update();
    let world = app.world_mut();
    let report = world
        .query::<&Text>()
        .iter(world)
        .map(|text| text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let mut children = world.query::<&Children>();
    // Symbols and crests carry a name; portraits do not.
    let mut portraits = world.query_filtered::<&ChildOf, (With<ImageNode>, Without<Name>)>();
    assert_eq!(portraits.iter(world).count(), field.agents.len());
    assert!(report.contains(&format!("Bystanders safe  {safe}")));
    assert!(report.contains("Came up empty"));
    for ((_, fate), name) in field.agents.iter().zip(["Sera", "Tomas", "Imani", "Vale"]) {
        let fate = format!("{fate:?}");
        assert!(
            portraits.iter(world).any(|parent| {
                let labels = children
                    .query(world)
                    .iter_descendants(parent.parent())
                    .filter_map(|child| world.get::<Text>(child))
                    .map(|label| label.as_str())
                    .collect::<Vec<_>>();
                labels.contains(&name) && labels.contains(&fate.as_str())
            }),
            "missing portrait for {name} with outcome {fate}"
        );
    }
    assert!(report.contains("Five workers unaccounted for"));
    assert!(!report.contains("Window"));
}

fn evacuate_orchard(
    study: megacity_tactics::playtest::Study,
    initial: sim::replay::SimState,
) -> sim::replay::SimState {
    let dir = tempfile::tempdir().unwrap();
    let mut sim = BattleSim::new(sim::prototype_map::prototype_state());
    sim.record_to(dir.path().into());
    sim.launch_study(study);
    let start = state_hash(sim.state());
    assert_eq!(start, state_hash(&initial));
    let mut calls = 0;
    for _ in 0..300 {
        let battle = sim.battle().unwrap();
        if battle.outcome().is_some() {
            break;
        }
        let unit = battle.active().unwrap();
        let grid = sim.state().grid();
        let orders = if battle.unit(unit).unwrap().side() == Side::Enemy {
            plan_turn(grid, battle)
        } else {
            let shot = shot::shot(grid, battle, unit);
            vec![shot.unwrap_or_else(|| order(grid, battle, unit))]
        };
        for command in orders {
            if sim.battle().unwrap().outcome().is_some() {
                break;
            }
            sim.send(command);
            assert_eq!(sim.refusal(), None, "{command:?}");
            calls += usize::from(matches!(command, Command::Evacuate { .. }));
        }
    }
    assert!(calls > 0);
    assert_eq!(sim.battle().unwrap().outcome(), Some(Outcome::SquadWon));
    let path = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let replay = replay_file(&path).unwrap();
    assert_eq!(state_hash(&replay), state_hash(sim.state()));
    sim.restart();
    assert_eq!(state_hash(sim.state()), start);
    assert!(sim.log().is_empty());
    replay
}

#[test]
fn pax_can_finish_its_escort_while_the_bureau_still_has_work() {
    use sim::{civilians::Movement, results::mission_report};
    let plan = sections().find(|(name, _)| *name == "pax").unwrap().1;
    let mut sim = BattleSim::new(plan.start());
    let initial = sim.battle().unwrap();
    let cover = initial.protection().unwrap();
    let id = cover.occupant.unwrap();
    let view = sim::fog::squad_view(sim.state().grid(), initial);
    assert!(view.contains(&initial.crowd().get(id).unwrap().pos()));
    let team = initial.team().unwrap();
    assert_eq!(team.pax_target(sim.state().grid(), initial), Some(id));
    let mut guided = false;
    for _ in 0..100 {
        let b = sim.battle().unwrap();
        if b.team().unwrap().progress == sim::factions::Progress::Assisted {
            guided |= b
                .crowd()
                .get(id)
                .is_some_and(|c| c.movement() == Movement::Evacuating);
        }
        if b.contract_result().unwrap().fulfilled || b.outcome().is_some() {
            break;
        }
        let actor = b.unit(b.active().unwrap()).unwrap();
        let commands = if actor.side() == Side::Enemy {
            plan_turn(sim.state().grid(), b)
        } else {
            vec![Command::EndTurn]
        };
        for cmd in commands {
            sim.send(cmd);
            assert_eq!(sim.refusal(), None);
        }
    }
    let report = mission_report(sim.state(), plan.context);
    assert!(guided);
    assert!(report.protection.unwrap().fulfilled);
    assert!(report.evacuated < 3);
    assert_eq!(report.outcome, None);
    let replay = sim::replay::replay(plan.start(), sim.log());
    assert_eq!(mission_report(&replay, plan.context), report);
    assert_eq!(state_hash(&replay), state_hash(sim.state()));
}
