//! Scenario tests for the enemy AI (ADR 0003, provisional). The AI is a pure function
//! from battle state and grid to the commands the active unit takes this turn.

use sim::battle::{Battle, Command, Side, Unit};
use sim::enemy_ai::plan_turn;
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::turn::UnitId;

fn floor() -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 1,
        embedded: None,
    }
}

fn arena(w: u16, h: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn unit(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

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
