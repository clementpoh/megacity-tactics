//! Deterministic traversal with full terrain and ordinary enemy turns.
use megacity_tactics::{battle_view::BattleSim, playtest::replay_file};
use sim::{
    battle::{Command, Outcome, Side, trial::*},
    city::Campaign,
    civilians::{CivilianId, Movement},
    enemy_ai::plan_turn,
    grid::{GridPos, neighbours_on_level},
    objectives::Objective,
    path::find_path_weighted,
    prototype_map::{EXITS, prototype_state},
    ranged::distance,
    replay::state_hash,
    results::Disclosure,
    sites::{CAISSON, SENATE},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Route {
    Split,
    LeaveEarly,
    Shoppers,
    Late,
    Withdraw,
}
fn order(sim: &BattleSim, route: Route) -> Command {
    let b = sim.battle().unwrap();
    let unit = b.active().unwrap();
    let actor = b.unit(unit).unwrap();
    let g = sim.state().grid();
    if let Some(cmd) = b
        .units()
        .filter(|u| u.side() == Side::Enemy)
        .map(|u| Command::Attack {
            unit,
            target: u.id(),
        })
        .find(|&c| b.check(g, c).is_ok())
    {
        return cmd;
    }
    let safe = Objective::evacuated(b);
    if route == Route::Late && !b.crowd().has_press() {
        return Command::EndTurn;
    }
    let id = match unit.0 {
        1 => WORKER,
        2 => CivilianId(4),
        3 => CivilianId(5),
        _ => CivilianId(1),
    };
    let target = b.crowd().get(id).filter(|c| {
        route != Route::Withdraw
            && c.movement() == Movement::Staying
            && (id != WORKER || route != Route::Shoppers)
    });
    let goals = if let Some(c) = target {
        let cmd = Command::Evacuate { unit, civilian: id };
        if b.check(g, cmd).is_ok() {
            // Whoever leaves early sends the worker off late, and does not wait for them.
            if route == Route::LeaveEarly && id == WORKER && safe == 0 {
                return Command::EndTurn;
            }
            return cmd;
        }
        neighbours_on_level(c.pos()).collect::<Vec<_>>()
    } else {
        if g.is_exit(actor.pos()) {
            if route != Route::Withdraw
                && b.living(Side::Squad) == 1
                && (safe < TRAM_GOAL
                    || (matches!(route, Route::Split | Route::Late)
                        && b.crowd().get(WORKER).is_some()))
            {
                return Command::EndTurn;
            }
            return Command::Trial {
                unit,
                order: TrialOrder::Extract,
            };
        }
        EXITS.to_vec()
    };
    // Keep clear of a patrol waiting on the way, as a player would.
    let near = |p: GridPos| {
        b.units()
            .filter(|u| u.side() == Side::Enemy && u.pos().z == p.z)
            .any(|u| distance(u.pos(), p) <= 2)
    };
    let extra = |p| if near(p) { 32 } else { 0 };
    goals
        .into_iter()
        .filter_map(|p| find_path_weighted(g, actor.pos(), p, |q| !b.grid_free(q), extra))
        .min_by_key(|p| p.cost)
        .and_then(|p| p.steps.first().copied())
        .map(|to| Command::Move { unit, to })
        .filter(|&c| b.check(g, c).is_ok())
        .unwrap_or(Command::EndTurn)
}
#[test]
fn tram_routes_record_independent_receipts_and_resume_through_filing() {
    for route in [
        Route::Split,
        Route::LeaveEarly,
        Route::Shoppers,
        Route::Late,
        Route::Withdraw,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut sim = BattleSim::new(prototype_state());
        sim.record_to(dir.path().into());
        sim.launch_trial(TrialKind::LastTram, None).unwrap();
        let path = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut resumed = false;
        for _ in 0..600 {
            let b = sim.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            if !resumed && Objective::evacuated(b) >= TRAM_GOAL {
                let mut copy = BattleSim::new(prototype_state());
                assert!(copy.launch_trial(TrialKind::EastWard, Some(&path)).is_err());
                copy.launch_trial(TrialKind::LastTram, Some(&path)).unwrap();
                assert_eq!(state_hash(copy.state()), state_hash(sim.state()));
                assert_eq!(copy.log(), sim.log());
                resumed = true;
            }
            let actor = b.unit(b.active().unwrap()).unwrap();
            let cmds = if actor.side() == Side::Squad {
                vec![order(&sim, route)]
            } else {
                plan_turn(sim.state().grid(), b)
            };
            for cmd in cmds {
                if sim.battle().unwrap().outcome().is_some() {
                    break;
                }
                sim.send(cmd);
                assert_eq!(sim.refusal(), None);
            }
        }
        let b = sim.battle().unwrap();
        let trial = b.trial().unwrap();
        let won = route != Route::Withdraw;
        assert_eq!(
            b.outcome(),
            Some(if won {
                Outcome::SquadWon
            } else {
                Outcome::EnemyWon
            }),
            "{route:?}"
        );
        assert_eq!(resumed, won);
        assert_eq!(trial.escaped().len(), 4);
        let Case::LastTram(tram) = trial.case() else {
            panic!("expected tram dispatch")
        };
        let worker = matches!(route, Route::Split | Route::Late);
        let fast = matches!(route, Route::Split | Route::LeaveEarly);
        assert_eq!(tram.worker() == Request::Earned, worker, "{route:?}");
        assert_eq!(tram.senate() == Request::Earned, fast, "{route:?}");
        if route == Route::Split {
            assert!(b.crowd().has_press());
            assert!(
                b.crowd()
                    .evacuated()
                    .iter()
                    .position(|c| c.id() == WORKER)
                    .unwrap()
                    >= TRAM_GOAL
            );
        }
        if route == Route::LeaveEarly {
            assert!(b.crowd().get(WORKER).is_some());
        }
        if route == Route::Late {
            assert_eq!(tram.senate(), Request::Missed);
        }
        let city = Campaign::trial_morning(sim.state(), Disclosure::Suppress).unwrap();
        assert_eq!(city.standing(CAISSON), if worker { FAVOUR } else { 0 });
        assert_eq!(city.standing(SENATE), if fast { FAVOUR } else { 0 });
        sim.send(Command::FileTrial(Disclosure::Suppress));
        assert_eq!(sim.refusal(), None);
        let replayed = replay_file(&path).unwrap();
        assert_eq!(state_hash(&replayed), state_hash(sim.state()));
        assert_eq!(
            Campaign::trial_morning(&replayed, Disclosure::Suppress),
            Some(city)
        );
        sim.restart();
        assert_eq!(Objective::evacuated(sim.battle().unwrap()), 0);
        let Case::LastTram(fresh) = sim.battle().unwrap().trial().unwrap().case() else {
            unreachable!()
        };
        assert_eq!(
            (fresh.worker(), fresh.senate()),
            (Request::Open, Request::Open)
        );
    }
}
