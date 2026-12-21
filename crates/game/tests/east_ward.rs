//! Map traversal uses full terrain for a reproducible route, with normal enemy turns.
mod support;
use megacity_tactics::{battle_view::BattleSim, playtest::replay_file};
use sim::{
    battle::{Command, Outcome, Side, trial::*, ward::*},
    city::Campaign,
    civilians::Movement,
    enemy_ai::plan_turn,
    grid::neighbours_on_level,
    objectives::STAFF,
    path::find_path,
    prototype_map::{BIOTECH_HOUSE, EXITS, prototype_state},
    replay::state_hash,
    results::Disclosure,
    sites::PANORAMA,
    turn::UnitId,
};
use support::shortcut;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    NurseOnly,
    Keep,
    Return,
    Transmit,
    Withdraw,
}

fn order(sim: &BattleSim, route: Route) -> Command {
    let b = sim.battle().unwrap();
    let ward = b.ward().unwrap();
    let unit = b.active().unwrap();
    let actor = b.unit(unit).unwrap();
    let grid = sim.state().grid();
    let waiting = b
        .crowd()
        .get(STAFF)
        .is_some_and(|c| c.movement() == Movement::Staying);
    let exiting = unit != UnitId(1)
        || (!waiting
            && match route {
                Route::NurseOnly => true,
                Route::Keep => ward.register() == Register::Carried(unit),
                Route::Return | Route::Transmit => ward.recipient().is_some(),
                Route::Withdraw => true,
            })
        || route == Route::Withdraw;
    if let Some(cmd) = b
        .units()
        .filter(|u| u.side() == Side::Enemy)
        .map(|u| Command::Attack {
            unit,
            target: u.id(),
        })
        .find(|&c| b.check(grid, c).is_ok())
    {
        return cmd;
    }
    let mut goals = vec![];
    if exiting {
        if grid.is_exit(actor.pos()) {
            if unit == UnitId(1) && route != Route::Withdraw && !Ward::nurse_safe(b) {
                return Command::EndTurn;
            }
            return Command::Trial {
                unit,
                order: TrialOrder::Extract,
            };
        }
        goals.extend(EXITS);
    } else if let Some(c) = b
        .crowd()
        .get(STAFF)
        .filter(|c| c.movement() == Movement::Staying)
    {
        let cmd = Command::Evacuate {
            unit,
            civilian: STAFF,
        };
        if b.check(grid, cmd).is_ok() {
            return cmd;
        }
        goals.extend(neighbours_on_level(c.pos()));
    } else {
        let (goal, order) = match (route, ward.register()) {
            (Route::NurseOnly, _) => return Command::EndTurn,
            (_, Register::OnFloor(p)) => (p, TrialOrder::Collect),
            (Route::Return, Register::Carried(_)) => (CHUTE, TrialOrder::Return),
            (Route::Transmit, Register::Carried(_)) if !ward.copied() => {
                (TERMINAL, TrialOrder::Transmit)
            }
            _ => return Command::EndTurn,
        };
        if actor.pos() == goal {
            let cmd = Command::Trial { unit, order };
            return if b.check(grid, cmd).is_ok() {
                cmd
            } else {
                Command::EndTurn
            };
        }
        goals.push(goal);
    }
    let next = goals
        .into_iter()
        .filter_map(|goal| find_path(grid, actor.pos(), goal, |p| !b.grid_free(p)))
        .min_by_key(|path| path.cost)
        .and_then(|path| path.steps.first().copied())
        .map(|to| Command::Move { unit, to });
    next.filter(|&cmd| b.check(grid, cmd).is_ok())
        .unwrap_or(Command::EndTurn)
}

#[test]
fn four_ward_routes_and_early_departure_replay_through_filing() {
    for route in [
        Route::Withdraw,
        Route::NurseOnly,
        Route::Keep,
        Route::Return,
        Route::Transmit,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut sim = BattleSim::new(prototype_state());
        sim.record_to(dir.path().into());
        sim.launch_trial(sim::battle::trial::TrialKind::EastWard, None)
            .unwrap();
        let path = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        for _ in 0..800 {
            let b = sim.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            let actor = b.unit(b.active().unwrap()).unwrap();
            let commands = if actor.side() == Side::Squad {
                vec![order(&sim, route)]
            } else {
                plan_turn(sim.state().grid(), b)
            };
            for c in commands {
                if sim.battle().unwrap().outcome().is_some() {
                    break;
                }
                sim.send(c);
                assert_eq!(sim.refusal(), None, "{route:?} {c:?}");
                if matches!(
                    c,
                    Command::Trial {
                        order: TrialOrder::Transmit,
                        ..
                    }
                ) {
                    let mut resume = BattleSim::new(prototype_state());
                    resume
                        .launch_trial(sim::battle::trial::TrialKind::EastWard, Some(&path))
                        .unwrap();
                    assert_eq!(state_hash(resume.state()), state_hash(sim.state()));
                    assert_eq!(resume.log(), sim.log());
                }
            }
        }
        let b = sim.battle().unwrap();
        let w = b.ward().unwrap();
        assert_eq!(
            b.outcome(),
            Some(if route == Route::Withdraw {
                Outcome::EnemyWon
            } else {
                Outcome::SquadWon
            }),
            "{route:?} {w:?} {:?} {:?}",
            b.units().map(|u| (u.id(), u.pos())).collect::<Vec<_>>(),
            b.crowd().get(STAFF)
        );
        assert_eq!(b.trial().unwrap().escaped().len(), 4);
        assert!(b.crowd().witnesses().next().is_some());
        let (plan, _) = sim::replay::SimState::east_ward().unwrap();
        let report = sim::results::mission_report(sim.state(), plan.context);
        let selective = Campaign::trial_morning(sim.state(), Disclosure::Selective).unwrap();
        let public = Campaign::trial_morning(sim.state(), Disclosure::Publish).unwrap();
        assert!(public.secrecy() < selective.secrecy());
        assert_eq!(
            selective.standing(BIOTECH_HOUSE),
            report.standing.total() + if route == Route::Return { FAVOUR } else { 0 }
        );
        assert_eq!(
            public.standing(PANORAMA),
            if route == Route::Transmit { FAVOUR } else { 0 }
        );
        assert_eq!(
            w.recipient(),
            match route {
                Route::Transmit => Some(PANORAMA),
                Route::Return => Some(BIOTECH_HOUSE),
                _ => None,
            }
        );
        if route == Route::Keep || route == Route::Transmit {
            assert_eq!(w.register(), Register::Secured);
        }
        if route == Route::Transmit {
            assert!(w.signatures());
        }
        let choice = match route {
            Route::Keep => Disclosure::Selective,
            Route::NurseOnly => Disclosure::Publish,
            _ => Disclosure::Suppress,
        };
        let before = Campaign::trial_morning(sim.state(), choice).unwrap();
        if route == Route::Transmit {
            check_bulletin(&path, before.funding());
        }
        sim.send(Command::FileTrial(choice));
        assert_eq!(sim.refusal(), None);
        sim.send(Command::FileTrial(Disclosure::Suppress));
        assert!(sim.refusal().is_some());
        let replayed = replay_file(&path).unwrap();
        assert_eq!(state_hash(&replayed), state_hash(sim.state()));
        assert_eq!(Campaign::trial_morning(&replayed, choice), Some(before));
        assert_eq!(
            replayed.battle().unwrap().ward().unwrap().copied(),
            route == Route::Transmit
        );
        if route == Route::Transmit {
            // Version 9 used a boolean case flag and dedicated command tags.
            let text = std::fs::read_to_string(&path).unwrap();
            let (header, orders) = text.split_once('\n').unwrap();
            let mut h: serde_json::Value = serde_json::from_str(header).unwrap();
            h["version"] = 9.into();
            h["east_ward"] = true.into();
            h.as_object_mut().unwrap().remove("trial");
            let old = dir.path().join("v9.jsonl");
            let orders = orders
                .replace(r#""trial":"#, r#""ward":"#)
                .replace(r#""file_trial":"#, r#""file_ward":"#);
            std::fs::write(&old, format!("{h}\n{orders}")).unwrap();
            assert_eq!(
                state_hash(&replay_file(&old).unwrap()),
                state_hash(sim.state())
            );
        }
        sim.restart();
        assert_eq!(
            sim.battle().unwrap().ward().unwrap().register(),
            Register::OnFloor(ARCHIVE)
        );
    }
}

fn check_bulletin(path: &std::path::Path, funds: i32) {
    use bevy::prelude::*;
    use megacity_tactics::results::ResultsPlugin;
    let mut sim = BattleSim::new(prototype_state());
    sim.launch_trial(sim::battle::trial::TrialKind::EastWard, Some(path))
        .unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(ResultsPlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(sim);
    app.update();
    let text = |app: &mut App| {
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|t| t.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let preview = text(&mut app);
    assert!(
        preview.contains("Panorama holds a copy")
            && shortcut(&mut app, KeyCode::Digit1, "Suppress").is_some()
    );
    use megacity_tactics::controls::{Bind, Bindings};
    let mut bindings = Bindings::load(path.with_extension("bindings.json")).unwrap();
    bindings.rebind(Bind::One, KeyCode::KeyJ).unwrap();
    app.insert_resource(bindings);
    app.update();
    assert!(shortcut(&mut app, KeyCode::KeyJ, "Suppress").is_some());
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyJ);
    app.update();
    let morning = text(&mut app);
    assert!(morning.contains("A lift fault"));
    assert!(morning.contains("Hospital listed two contractors"));
    assert!(morning.contains(&format!("Morning funds {funds}")));
    assert!(shortcut(&mut app, KeyCode::Digit2, "Selective").is_none());
}
