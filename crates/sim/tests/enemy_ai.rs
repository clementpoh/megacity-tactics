//! Scenario tests for the enemy AI (ADR 0003, provisional). The AI is a pure function
//! from battle state and grid to the commands the active unit takes this turn.

mod support;
use sim::ap::TURN_AP;
use sim::battle::{ATTACK_AP, ATTACK_DAMAGE, Battle, Command, PERSON_DAMAGE, Side, Unit, UnitKind};
use sim::enemy_ai::plan_turn;
use sim::events::apply_with_events_decided;
use sim::grid::{GridPos, MapPart, PartKind, TileGrid, TileGridBuilder};
use sim::replay::{self, SimState};
use sim::turn::UnitId;
use support::{at, floor, open as arena, unit};

/// Apply every command the AI plans for the active unit, in order. Returns the first
/// refusal, so a test fails with the command that broke a rule.
fn run_active_turn(grid: &mut TileGrid, battle: &mut Battle) -> Result<Vec<Command>, String> {
    let plan = plan_turn(grid, battle);
    for c in &plan {
        battle
            .apply(grid, *c)
            .map_err(|e| format!("planned {c:?} was refused: {e:?}"))?;
    }
    Ok(plan)
}

#[test]
fn an_adjacent_enemy_is_attacked_first() {
    let mut grid = arena(5, 5);
    let mut b = Battle::new(vec![
        unit(1, Side::Enemy, at(2, 2), 9),
        unit(2, Side::Squad, at(2, 3), 5),
    ]);
    let plan = plan_turn(&grid, &b);
    assert_eq!(
        plan.first(),
        Some(&Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
    run_active_turn(&mut grid, &mut b).unwrap();
    assert!(b.unit(UnitId(2)).is_none_or(|u| u.hp() < 10));
}

/// Someone of this kind beside an agent, at the start of their turn.
fn beside_an_agent(kind: UnitKind) -> Battle {
    Battle::new(vec![
        unit(1, Side::Enemy, at(2, 2), 9).with_kind(kind),
        unit(2, Side::Squad, at(2, 3), 5),
    ])
}

fn blows(plan: &[Command]) -> usize {
    plan.iter()
        .filter(|c| matches!(c, Command::Attack { .. }))
        .count()
}

#[test]
fn a_person_beside_an_agent_strikes_while_the_ap_lasts() {
    let mut grid = arena(5, 5);
    let mut b = beside_an_agent(UnitKind::Standard);
    let plan = run_active_turn(&mut grid, &mut b).unwrap();
    assert_eq!(blows(&plan), usize::from(TURN_AP / ATTACK_AP));
    assert_eq!(b.ap(UnitId(1)), 0);
    assert_eq!(b.unit(UnitId(2)).unwrap().hp(), 10 - 2 * PERSON_DAMAGE);
}

#[test]
fn a_creature_beside_an_agent_strikes_once_a_turn() {
    let grid = arena(5, 5);
    for kind in [UnitKind::Window, UnitKind::Borer, UnitKind::Bulwark] {
        assert_eq!(
            blows(&plan_turn(&grid, &beside_an_agent(kind))),
            1,
            "{kind:?}"
        );
    }
}

#[test]
fn a_person_on_a_patrol_strikes_more_lightly_than_an_agent_or_a_creature() {
    let left = |state: SimState, attacker, target| {
        let blow = Command::Attack {
            unit: UnitId(attacker),
            target: UnitId(target),
        };
        let mut state = state;
        apply_with_events_decided(&mut state, &replay::Command::Battle(blow), true).unwrap();
        let b = state.battle().unwrap();
        b.unit(UnitId(target)).unwrap().hp()
    };
    let start = |b| SimState::mission(arena(5, 5), 1, b, 0);
    let person = start(beside_an_agent(UnitKind::Standard));
    assert_eq!(left(person.clone(), 1, 2), 10 - PERSON_DAMAGE);
    // A dispatch from before this rule keeps the old damage.
    let old = person.without_lighter_blows();
    let plan = plan_turn(old.grid(), old.battle().unwrap());
    assert_eq!(blows(&plan), 1, "and strikes once a turn");
    assert_eq!(left(old, 1, 2), 10 - ATTACK_DAMAGE);
    let creature = start(beside_an_agent(UnitKind::Window));
    assert_eq!(left(creature, 1, 2), 10 - ATTACK_DAMAGE);
    let agent = start(Battle::new(vec![
        unit(1, Side::Enemy, at(2, 2), 5),
        unit(2, Side::Squad, at(2, 3), 9),
    ]));
    assert_eq!(left(agent, 2, 1), 10 - ATTACK_DAMAGE);
}

#[test]
fn a_distant_enemy_is_approached_one_step_at_a_time() {
    let grid = arena(7, 1);
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(6, 0), 5),
    ]);
    let plan = plan_turn(&grid, &b);
    // Four AP: four single steps toward x = 6, then the turn ends (nothing left to do).
    let moves: Vec<GridPos> = plan
        .iter()
        .filter_map(|c| match c {
            Command::Move { to, .. } => Some(*to),
            _ => None,
        })
        .collect();
    assert_eq!(moves, vec![at(1, 0), at(2, 0), at(3, 0), at(4, 0)]);
}

#[test]
fn the_turn_ends_when_no_ap_is_left() {
    let grid = arena(7, 1);
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(6, 0), 5),
    ]);
    let plan = plan_turn(&grid, &b);
    assert_eq!(plan.last(), Some(&Command::EndTurn));
}

#[test]
fn the_plan_is_deterministic() {
    let grid = arena(6, 6);
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(5, 5), 5),
        unit(3, Side::Squad, at(5, 0), 4),
    ]);
    assert_eq!(plan_turn(&grid, &b), plan_turn(&grid, &b));
}

#[test]
fn ties_in_distance_pick_the_lower_id_target() {
    // Two squad units are equally far from the enemy; the AI goes for unit 2.
    let grid = arena(5, 5);
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(2, 2), 9),
        unit(2, Side::Squad, at(0, 2), 5),
        unit(3, Side::Squad, at(4, 2), 4),
    ]);
    let plan = plan_turn(&grid, &b);
    let first_move = plan.iter().find_map(|c| match c {
        Command::Move { to, .. } => Some(*to),
        _ => None,
    });
    assert_eq!(first_move, Some(at(1, 2)), "steps toward unit 2 (west)");
}

#[test]
fn a_decided_battle_plans_nothing() {
    // The only unit is an enemy, so the squad has already lost. `apply` refuses every
    // command once the battle is over, so the plan must be empty.
    let grid = arena(3, 3);
    let b = Battle::new(vec![unit(1, Side::Enemy, at(0, 0), 9)]);
    assert!(plan_turn(&grid, &b).is_empty());
}

#[test]
fn a_planned_attack_that_ends_the_battle_is_the_last_command() {
    // The squad's only other unit is one hit from death, so the enemy's attack wins the
    // battle. Nothing may be planned after the killing blow.
    let mut grid = arena(3, 3);
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(1, 1), 9),
        Unit::new(
            UnitId(2),
            Side::Squad,
            at(1, 0),
            sim::battle::ATTACK_DAMAGE,
            5,
        ),
        unit(3, Side::Enemy, at(0, 0), 1),
    ]);
    let plan = plan_turn(&grid, &b);
    let mut replay = b.clone();
    for (i, c) in plan.iter().enumerate() {
        replay.apply(&mut grid, *c).expect("legal");
        if replay.outcome().is_some() {
            assert_eq!(
                i,
                plan.len() - 1,
                "nothing may follow the battle-ending command"
            );
            return;
        }
    }
    panic!("this scenario must end the battle");
}

#[test]
fn the_ai_never_plans_an_illegal_command() {
    // Running a whole battle with the AI must never trip a rule: every planned command
    // is accepted by `apply` when played in order.
    let mut grid = arena(8, 8);
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(7, 7), 8),
        unit(3, Side::Enemy, at(7, 6), 6),
    ]);
    let mut commands_played = 0;
    for _ in 0..200 {
        if b.outcome().is_some() {
            break;
        }
        let plan = plan_turn(&grid, &b);
        for c in plan {
            b.apply(&mut grid, c).expect("planned commands are legal");
            commands_played += 1;
        }
    }
    // The check is only meaningful if the AI actually did something.
    assert!(
        commands_played > 0,
        "the AI must act, not just end every turn"
    );
}

#[test]
fn no_planned_command_follows_the_point_where_the_battle_is_decided() {
    // Replay each planned command on a copy and check the battle is undecided before
    // every command except possibly the last. A plan that kept going after a decision
    // would put a command after a decided battle, which `apply` refuses.
    let mut grid = arena(6, 6);
    let scenarios = [
        vec![
            unit(1, Side::Enemy, at(1, 1), 9),
            Unit::new(
                UnitId(2),
                Side::Squad,
                at(1, 0),
                sim::battle::ATTACK_DAMAGE,
                5,
            ),
            unit(3, Side::Enemy, at(5, 5), 1),
        ],
        vec![
            unit(1, Side::Enemy, at(0, 0), 9),
            Unit::new(
                UnitId(2),
                Side::Squad,
                at(0, 1),
                sim::battle::ATTACK_DAMAGE,
                5,
            ),
        ],
    ];
    for units in scenarios {
        let b = Battle::new(units);
        let plan = plan_turn(&grid, &b);
        let mut replay = b.clone();
        for (i, c) in plan.iter().enumerate() {
            assert!(
                replay.outcome().is_none(),
                "command {i} ({c:?}) is planned after the battle was decided"
            );
            replay.apply(&mut grid, *c).expect("legal");
        }
    }
}

/// Deterministic pseudo-random battles, so the sweep is reproducible without an RNG
/// crate: a small LCG over unit positions and initiatives.
fn sweep_battle(seed: u64) -> (TileGrid, Battle) {
    let mut s = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut next = |m: u64| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 33) % m
    };
    let grid = arena(6, 6);
    let mut used = std::collections::BTreeSet::new();
    let mut units = Vec::new();
    let count = 3 + next(3) as u16;
    for id in 1..=count {
        let (x, y) = loop {
            let p = (next(6) as u16, next(6) as u16);
            if used.insert(p) {
                break p;
            }
        };
        let side = if id % 2 == 0 {
            Side::Squad
        } else {
            Side::Enemy
        };
        units.push(Unit::new(
            UnitId(id),
            side,
            at(x, y),
            10,
            next(10) as u8 + 1,
        ));
    }
    (grid, Battle::new(units))
}

#[test]
fn every_planned_command_is_accepted_in_order_across_many_battles() {
    for seed in 0..200 {
        let (mut grid, mut b) = sweep_battle(seed);
        for _ in 0..60 {
            if b.outcome().is_some() {
                break;
            }
            let plan = plan_turn(&grid, &b);
            for c in plan {
                if let Err(e) = b.apply(&mut grid, c) {
                    panic!("seed {seed}: planned {c:?} was refused ({e:?})");
                }
            }
        }
    }
}

/// A w x h arena with walls on the given tiles.
fn walled(w: u16, h: u16, walls: &[(u16, u16)]) -> TileGrid {
    let mut g = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            let kind = if walls.contains(&(x, y)) {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            g.place(at(x, y), MapPart { kind, ..floor() });
        }
    }
    g.build()
}

#[test]
fn a_wall_in_the_way_is_stepped_around() {
    // A wall east of the enemy at (0,0). Going south (0,1) or diagonally to (1,1) both avoid
    // it. Costs to the target (5,5) with the rule (straight 4, diagonal 6, ADR 0011):
    //   south (0,1): step 4, then a lower bound of 28 to the goal, total 32;
    //   diagonal (1,1): step 6, then a lower bound of 24, total 30.
    // The diagonal is cheaper to the goal, so the enemy takes it: the step goes round the
    // wall and closer, not just round it.
    let mut grid = walled(6, 6, &[(1, 0)]);
    let mut b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(5, 5), 5),
    ]);
    let plan = run_active_turn(&mut grid, &mut b).unwrap();
    assert_eq!(
        plan.first(),
        Some(&Command::Move {
            unit: UnitId(1),
            to: at(1, 1)
        }),
        "the diagonal round the wall is cheaper to the goal than south"
    );
}

#[test]
fn a_walled_in_unit_ends_its_turn_and_keeps_its_ap() {
    let mut grid = walled(6, 6, &[(1, 0), (0, 1)]);
    let mut b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(5, 5), 5),
    ]);
    let plan = run_active_turn(&mut grid, &mut b).unwrap();
    assert_eq!(plan, vec![Command::EndTurn]);
    assert_eq!(b.ap(UnitId(1)), sim::ap::TURN_AP, "unspent AP carries over");
}

#[test]
fn prototype_units_start_on_floor_on_distinct_tiles() {
    use sim::prototype_map::{prototype_map, prototype_units};
    let grid = prototype_map();
    let units = prototype_units();
    let squad = units.iter().filter(|u| u.side() == Side::Squad).count();
    assert_eq!(squad, 4, "milestone: a squad of 4");
    for u in &units {
        assert_eq!(grid.get(u.pos()).map(|p| p.kind), Some(PartKind::Floor));
    }
    let mut tiles: Vec<_> = units.iter().map(|u| u.pos()).collect();
    tiles.sort();
    tiles.dedup();
    assert_eq!(tiles.len(), units.len());
}

/// The prototype mission with the squad only ending its turns and the AI playing the
/// enemy, all through the replay layer.
fn passive_squad_game() -> (u64, Option<sim::battle::Outcome>) {
    use sim::prototype_map::prototype_state;
    use sim::replay::{Command as Replay, apply, state_hash};
    let mut s = prototype_state();
    for _ in 0..500 {
        let Some(b) = s.battle() else { break };
        if b.outcome().is_some() {
            break;
        }
        let enemy_turn = b
            .active()
            .and_then(|id| b.unit(id))
            .is_some_and(|u| u.side() == Side::Enemy);
        let plan = if enemy_turn {
            plan_turn(s.grid(), b)
        } else {
            vec![Command::EndTurn]
        };
        for c in plan {
            let applied = apply(&mut s, &Replay::Battle(c));
            assert_eq!(applied, Ok(()), "{c:?}");
        }
    }
    let outcome = s.battle().and_then(Battle::outcome);
    (state_hash(&s), outcome)
}

#[test]
fn enemies_that_cannot_see_a_passive_squad_never_approach_it() {
    // ADR 0013: the prototype starts about 17 cells apart, beyond the 6-step sight radius,
    // so no enemy sees the squad and none approaches. The battle stalls rather than ending,
    // and it stalls the same way every time. This pins that consequence; the balance is open.
    let (hash, outcome) = passive_squad_game();
    assert_eq!(
        outcome, None,
        "no enemy sees the squad, so no fight happens"
    );
    assert_eq!(passive_squad_game().0, hash);
}

/// A wall across the direct line used to stop the greedy step: every closer cell was
/// blocked. Following a route, the enemy walks round the wall's end toward a squad unit it
/// can see (ADR 0013: the squad must be in sight). The wall is at (1,0); the squad at (2,2)
/// is in view and reached by stepping round the wall's corner, diagonally to (1,1).
#[test]
fn a_wall_across_the_way_is_walked_around() {
    let mut grid = walled(6, 6, &[(1, 0)]);
    let mut b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(2, 2), 5),
    ]);
    let plan = run_active_turn(&mut grid, &mut b).unwrap();
    assert_eq!(
        plan.first(),
        Some(&Command::Move {
            unit: UnitId(1),
            to: at(1, 1)
        }),
        "the route goes round the wall's corner, not into the wall: {plan:?}"
    );
}

fn gunman(id: u16, pos: GridPos) -> Unit {
    unit(id, Side::Enemy, pos, 9).with_weapon(sim::ranged::PISTOL)
}

/// An open floor with one crate at (4, 4). A crate gives cover without blocking sight.
fn crated() -> TileGrid {
    let mut b = TileGridBuilder::new(12, 9, 1);
    for y in 0..9 {
        for x in 0..12 {
            let kind = if (x, y) == (4, 4) {
                PartKind::Prop
            } else {
                PartKind::Floor
            };
            b.place(at(x, y), MapPart { kind, ..floor() });
        }
    }
    b.build()
}

#[test]
fn a_gunman_walks_behind_cover_and_shoots_from_it() {
    use sim::ranged::{Cover, cover_against};
    let target = at(8, 4);
    let mut grid = crated();
    let mut b = Battle::new(vec![gunman(1, at(3, 6)), unit(2, Side::Squad, target, 5)]);
    assert_eq!(cover_against(&grid, at(3, 6), target), Cover::None);
    let plan = run_active_turn(&mut grid, &mut b).unwrap();
    assert!(
        matches!(plan.first(), Some(Command::Move { .. })),
        "{plan:?}"
    );
    assert!(
        plan.iter().any(|c| matches!(c, Command::Shoot { .. })),
        "{plan:?}"
    );
    let stand = b.unit(UnitId(1)).unwrap().pos();
    assert_ne!(
        cover_against(&grid, stand, target),
        Cover::None,
        "{stand:?}"
    );
}

#[test]
fn a_gunman_already_well_placed_spends_the_turn_shooting() {
    for grid in [crated(), arena(12, 9)] {
        let b = Battle::new(vec![gunman(1, at(3, 4)), unit(2, Side::Squad, at(8, 4), 5)]);
        let shot = Command::Shoot {
            unit: UnitId(1),
            target: UnitId(2),
        };
        assert_eq!(plan_turn(&grid, &b), vec![shot, shot, Command::EndTurn]);
    }
}

#[test]
fn a_cornered_gunman_fights_hand_to_hand_and_an_unarmed_one_charges() {
    let grid = arena(12, 5);
    let b = Battle::new(vec![gunman(1, at(2, 2)), unit(2, Side::Squad, at(2, 3), 5)]);
    assert!(matches!(plan_turn(&grid, &b)[0], Command::Attack { .. }));
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(2, 2), 9),
        unit(2, Side::Squad, at(7, 2), 5),
    ]);
    assert!(
        plan_turn(&grid, &b)
            .iter()
            .all(|c| !matches!(c, Command::Shoot { .. }))
    );
}

#[test]
fn a_gunman_out_of_range_closes_in_before_shooting() {
    let mut grid = arena(14, 5);
    let mut b = Battle::new(vec![gunman(1, at(1, 2)), unit(2, Side::Squad, at(9, 2), 5)]);
    let plan = run_active_turn(&mut grid, &mut b).unwrap();
    assert!(
        matches!(plan.first(), Some(Command::Move { .. })),
        "{plan:?}"
    );
    assert!(
        plan.iter().any(|c| matches!(c, Command::Shoot { .. })),
        "{plan:?}"
    );
}
