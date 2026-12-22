//! Exercise the complete dispatches against normal enemy turns. The routes
//! have perfect map knowledge so this measures traversal, not human difficulty.
use megacity_tactics::{
    battle_view::BattleSim,
    playtest::{replay_file, sections},
};
use sim::{
    battle::{Battle, Command, Outcome, Side, trial::TrialKind},
    civilians::Movement,
    enemy_ai::plan_turn,
    grid::{TileGrid, neighbours_on_level},
    objectives::{STAFF, Task},
    path::find_path,
    replay::state_hash,
    turn::UnitId,
};

fn order(grid: &TileGrid, b: &Battle, id: UnitId) -> Command {
    let from = b.unit(id).unwrap().pos();
    let obj = b.objective();
    let task = obj.task();
    let markers = obj.markers(b);
    let mut targets = Vec::new();
    if b.extraction_enabled() && b.primary_complete() {
        if b.holds_field() {
            return Command::Secure { unit: id };
        }
        if grid.is_exit(from) {
            return Command::Extract { unit: id };
        }
        targets.extend_from_slice(grid.exits());
    } else {
        match task {
            Task::Rescue if id != UnitId(1) => return Command::EndTurn,
            Task::Rescue | Task::Evacuation => {
                for c in b.crowd().present() {
                    if (task == Task::Rescue && c.id() != STAFF)
                        || c.movement() != Movement::Staying
                    {
                        continue;
                    }
                    let command = Command::Evacuate {
                        unit: id,
                        civilian: c.id(),
                    };
                    if b.check(grid, command).is_ok() {
                        return command;
                    }
                    targets.extend(neighbours_on_level(c.pos()).filter(|p| b.grid_free(*p)));
                }
            }
            Task::Investigation => targets.extend(markers),
            Task::Containment | Task::Infiltration if id == UnitId(1) => targets.extend(markers),
            _ => return Command::EndTurn,
        }
    }
    // Step aside after the order so the worker can use the same stair.
    if task == Task::Rescue
        && targets.is_empty()
        && from.z == 1
        && sim::path::stairs_link(grid, from, sim::grid::GridPos { z: 0, ..from })
    {
        targets.extend(neighbours_on_level(from).filter(|p| b.grid_free(*p)));
    }
    let next = targets
        .into_iter()
        .filter_map(|p| find_path(grid, from, p, |p| !b.grid_free(p)))
        .min_by_key(|p| p.cost)
        .and_then(|path| path.steps.first().copied())
        .map(|to| Command::Move { unit: id, to });
    next.filter(|&c| b.check(grid, c).is_ok())
        .unwrap_or(Command::EndTurn)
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
            let mut walks = 0;
            let mut calls = 0;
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
            let b = sim.battle().unwrap();
            println!(
                "{name} idle={idle} {:?} round {} moves {walks} orders {calls} commands {} {}",
                b.outcome(),
                b.round_number(),
                sim.log().len(),
                b.objective().status(b)
            );
            if (b.outcome() == Some(Outcome::SquadWon)) == idle
                || (!idle && plan.task == Task::Rescue && calls == 0)
            {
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
        if mission == Mission::Trial(TrialKind::EastWard) {
            header["east_ward"] = true.into();
            header.as_object_mut().unwrap().remove("trial");
        }
        for key in ["civilian_health", "extraction", "survivor"] {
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
        sim::orchard::mission(),
    );
}

#[test]
fn five_founders_can_finish_the_search_and_replay_the_evacuation() {
    use bevy::prelude::{App, MinimalPlugins, Text};
    let replay = evacuate_orchard(
        megacity_tactics::playtest::Study::OrchardSearch,
        sim::orchard::search().with_extraction(None),
    );
    let b = replay.battle().unwrap();
    assert!(b.objective().search().unwrap().contact);
    use sim::battle::withdrawal::Fate;
    let field = b.field_report().unwrap();
    assert_eq!(field.agents.len(), 5);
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
    let report = app
        .world_mut()
        .query::<&Text>()
        .single(app.world())
        .unwrap();
    assert!(report.contains(&format!("Bystanders safe  {safe}")));
    assert!(report.contains("Tomas missing"));
    for ((_, fate), name) in field
        .agents
        .iter()
        .zip(["Sera", "Imani", "Ren", "Cass", "Vale"])
    {
        assert!(report.contains(&format!("{name} {fate:?}")));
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
            vec![order(grid, battle, unit)]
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
