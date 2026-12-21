//! Scripted routes use full terrain knowledge and normal enemy turns.
mod support;
use megacity_tactics::{battle_view::BattleSim, playtest::replay_file};
use sim::{
    battle::{Command, Outcome, Side, trial::*},
    city::Campaign,
    enemy_ai::plan_turn,
    grid::GridPos,
    path::find_path,
    prototype_map::{EXITS, prototype_state},
    replay::{SimState, state_hash},
    results::{Disclosure, mission_report},
    sites::{CAISSON, SENATE},
};
use support::shortcut;

fn ledger(sim: &BattleSim) -> &Ledger {
    let Case::DryLedger(l) = sim.battle().unwrap().trial().unwrap().case() else {
        unreachable!()
    };
    l
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Route {
    Quiet,
    Withhold,
    Send,
    Withdraw,
}

impl Route {
    fn sends(self) -> bool {
        matches!(self, Self::Send | Self::Withdraw)
    }
}

fn order(sim: &BattleSim, lower: GridPos, route: Route) -> Command {
    let send = route.sends();
    let b = sim.battle().unwrap();
    let unit = b.active().unwrap();
    let actor = b.unit(unit).unwrap();
    let g = sim.state().grid();
    let l = ledger(sim);
    let at = actor.pos();
    let allowed = |cmd| b.check(g, cmd).is_ok();
    let transmit = Command::Trial {
        unit,
        order: TrialOrder::SendList,
    };
    if at == l.desk() && send && !l.sent() && allowed(transmit) {
        return transmit;
    }
    if let Some(cmd) = b
        .units()
        .filter(|u| u.side() == Side::Enemy)
        .map(|u| Command::Attack {
            unit,
            target: u.id(),
        })
        .find(|&c| allowed(c))
    {
        return cmd;
    }
    let markers = b.objective().markers(b);
    // On the quiet route two scouts cover the south exit before
    // bystanders arrive. The other routes send them home immediately.
    let cover = route == Route::Quiet && unit.0 >= 3 && b.round_number() <= 8;
    let silt = sim::turn::UnitId(13);
    let goals = if cover && let Some(target) = b.unit(silt) {
        let cmd = Command::Shoot { unit, target: silt };
        if allowed(cmd) && sim::fog::squad_view(g, b).contains(&target.pos()) {
            return cmd;
        }
        vec![GridPos { x: 19, y: 17, z: 0 }]
    } else if unit.0 == 1
        && ((send && !l.sent()) || (!send && !b.trial().unwrap().complete(b) && at != l.desk()))
    {
        vec![l.desk()]
    } else if unit.0 == 2 && route != Route::Withdraw && markers.contains(&lower) {
        vec![lower]
    } else if g.is_exit(at) {
        return Command::Trial {
            unit,
            order: TrialOrder::Extract,
        };
    } else {
        EXITS.to_vec()
    };
    goals
        .into_iter()
        .filter_map(|p| find_path(g, at, p, |q| !b.grid_free(q)))
        .min_by_key(|p| p.cost)
        .and_then(|p| p.steps.first().copied())
        .map(|to| Command::Move { unit, to })
        .filter(|&c| allowed(c))
        .unwrap_or(Command::EndTurn)
}

#[test]
fn ledger_routes_settle_only_the_matching_request_and_replay_filing() {
    for route in [Route::Quiet, Route::Withhold, Route::Send, Route::Withdraw] {
        let send = route.sends();
        let both = route != Route::Withdraw;
        let dir = tempfile::tempdir().unwrap();
        let mut sim = BattleSim::new(prototype_state());
        sim.record_to(dir.path().into());
        sim.launch_trial(TrialKind::DryLedger, None).unwrap();
        let file = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let b = sim.battle().unwrap();
        let markers = b.objective().markers(b);
        let lower = markers[0];
        assert_eq!(markers.len(), 2 + EXITS.len());
        assert_eq!(markers[1], ledger(&sim).desk());
        assert!(markers[1].z > lower.z);
        let mut resumed = false;
        for _ in 0..900 {
            let b = sim.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            if !resumed
                && ((send && ledger(&sim).sent()) || (!send && b.trial().unwrap().complete(b)))
            {
                let mut copy = BattleSim::new(prototype_state());
                assert!(copy.launch_trial(TrialKind::LastTram, Some(&file)).is_err());
                copy.launch_trial(TrialKind::DryLedger, Some(&file))
                    .unwrap();
                assert_eq!(state_hash(sim.state()), state_hash(copy.state()));
                assert_eq!(sim.log(), copy.log());
                resumed = true;
            }
            let actor = b.unit(b.active().unwrap()).unwrap();
            let cmds = if actor.side() == Side::Squad {
                vec![order(&sim, lower, route)]
            } else {
                plan_turn(sim.state().grid(), b)
            };
            for cmd in cmds {
                if sim.battle().unwrap().outcome().is_some() {
                    break;
                }
                sim.send(cmd);
                assert_eq!(sim.refusal(), None);
                if matches!(
                    cmd,
                    Command::Trial {
                        order: TrialOrder::SendList,
                        ..
                    }
                ) {
                    assert!(
                        sim.battle()
                            .unwrap()
                            .check(sim.state().grid(), cmd)
                            .is_err()
                    );
                }
            }
        }
        let b = sim.battle().unwrap();
        let plan = SimState::trial(TrialKind::DryLedger).unwrap().0;
        let report = mission_report(sim.state(), plan.context);
        assert_eq!(
            report.cover_up_cost == 0,
            route == Route::Quiet,
            "{route:?}"
        );
        check_preview(&file, route);
        assert!(resumed);
        assert_eq!(
            b.outcome(),
            Some(if both {
                Outcome::SquadWon
            } else {
                Outcome::EnemyWon
            })
        );
        assert_eq!(ledger(&sim).sent(), send);
        let city = Campaign::trial_morning(sim.state(), Disclosure::Suppress).unwrap();
        assert_eq!(
            city.standing(CAISSON),
            report.standing.total() + if send { FAVOUR } else { 0 }
        );
        assert_eq!(
            city.standing(SENATE),
            if both && !send { FAVOUR } else { 0 }
        );
        sim.send(Command::FileTrial(Disclosure::Suppress));
        assert_eq!(sim.refusal(), None);
        let replay = replay_file(&file).unwrap();
        assert_eq!(state_hash(&replay), state_hash(sim.state()));
        assert_eq!(
            Campaign::trial_morning(&replay, Disclosure::Suppress),
            Some(city)
        );
        sim.restart();
        assert!(!ledger(&sim).sent());
        assert_eq!(
            sim.battle()
                .unwrap()
                .objective()
                .markers(sim.battle().unwrap()),
            markers
        );
    }
}

fn check_preview(path: &std::path::Path, route: Route) {
    use bevy::prelude::*;
    use megacity_tactics::results::ResultsPlugin;
    let mut sim = BattleSim::new(prototype_state());
    sim.launch_trial(TrialKind::DryLedger, Some(path)).unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(ResultsPlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(sim);
    app.update();
    let panel = |app: &mut App| {
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|t| t.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let preview = panel(&mut app);
    assert!(preview.contains("THE DRY LEDGER"));
    assert_eq!(preview.contains("Senate +2"), !route.sends());
    let key = if route == Route::Quiet {
        assert!(
            shortcut(&mut app, KeyCode::Digit1, "File").is_some()
                && shortcut(&mut app, KeyCode::Digit2, "Selective").is_none()
        );
        assert!(preview.contains("Cost 0"));
        KeyCode::Digit1
    } else {
        assert!(
            shortcut(&mut app, KeyCode::Digit2, "Selective").is_some()
                && shortcut(&mut app, KeyCode::Digit3, "Publish").is_some()
        );
        KeyCode::Digit3
    };
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let morning = panel(&mut app);
    assert!(morning.contains("MORNING EDITION"));
    assert_eq!(morning.contains("Senate +2"), route == Route::Quiet);
    assert_eq!(morning.contains("The shift list arrived"), route.sends());
}
