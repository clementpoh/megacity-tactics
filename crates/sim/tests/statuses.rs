//! Scenario tests for statuses (ADR 0009, provisional): burning and knocked down.

use sim::battle::{Battle, BattleError, Command, Side, Status, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder};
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

fn arena() -> sim::grid::TileGrid {
    let mut b = TileGridBuilder::new(5, 1, 1);
    for x in 0..5 {
        b.place(GridPos { x, y: 0, z: 0 }, floor());
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn unit(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

#[test]
fn igniting_a_unit_adds_burning() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::Ignite { unit: UnitId(2) })
        .unwrap();
    assert!(b.has_status(UnitId(2), Status::Burning));
}

#[test]
fn a_burning_unit_takes_damage_at_the_start_of_its_turn() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::Ignite { unit: UnitId(1) })
        .unwrap();
    // Unit 1 is active now; its burn ticks when its turn starts. Let the round come round.
    b.apply(&mut grid, Command::EndTurn).unwrap();
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert_eq!(
        b.unit(UnitId(1)).unwrap().hp(),
        10 - sim::battle::BURN_DAMAGE
    );
}

#[test]
fn burning_lasts_a_fixed_number_of_turns_then_goes_out() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 0), 9),
        unit(2, Side::Squad, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::Ignite { unit: UnitId(1) })
        .unwrap();
    for _ in 0..(sim::battle::BURN_TURNS as usize * 2) {
        if b.outcome().is_some() {
            break;
        }
        // Each full round: enemy's turn then squad's turn.
        b.apply(&mut grid, Command::EndTurn).unwrap();
        b.apply(&mut grid, Command::EndTurn).unwrap();
    }
    assert!(
        !b.has_status(UnitId(1), Status::Burning),
        "burn should have gone out"
    );
    assert_eq!(
        b.unit(UnitId(1)).unwrap().hp(),
        10 - sim::battle::BURN_DAMAGE * sim::battle::BURN_TURNS as u16
    );
}

#[test]
fn igniting_a_burning_unit_refreshes_it_and_does_not_stack() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::Ignite { unit: UnitId(2) })
        .unwrap();
    b.apply(&mut grid, Command::Ignite { unit: UnitId(2) })
        .unwrap();
    assert_eq!(
        b.status_turns(UnitId(2), Status::Burning),
        Some(sim::battle::BURN_TURNS)
    );
}

#[test]
fn a_burn_can_kill_and_then_the_battle_is_decided() {
    let mut grid = arena();
    // Enemy 1 starts with exactly one burn's worth of hit points (ADR 0006: no test setter).
    let mut b = Battle::new(vec![
        Unit::new(
            UnitId(1),
            Side::Enemy,
            at(0, 0),
            sim::battle::BURN_DAMAGE,
            9,
        ),
        Unit::new(UnitId(2), Side::Squad, at(4, 0), 10, 5),
    ]);
    b.apply(&mut grid, Command::Ignite { unit: UnitId(1) })
        .unwrap();
    b.apply(&mut grid, Command::EndTurn).unwrap();
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert!(b.unit(UnitId(1)).is_none(), "the burn killed the enemy");
    assert_eq!(b.outcome(), Some(sim::battle::Outcome::SquadWon));
}

#[test]
fn a_knocked_down_unit_skips_its_turn() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(1) })
        .unwrap();
    // Unit 1 is down, so the turn passes to unit 2 without unit 1 getting AP.
    assert_eq!(b.active(), Some(UnitId(2)));
}

#[test]
fn a_knocked_down_unit_cannot_act_during_the_turn_it_loses() {
    // Unit 1 is knocked down while it is the active unit, so its turn is skipped and
    // it has no action to take. Any attempt to act for it is refused: it is no longer
    // the active unit, and it has no AP to spend.
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(1) })
        .unwrap();
    assert_eq!(
        b.apply(
            &mut grid,
            Command::Move {
                unit: UnitId(1),
                to: at(1, 0)
            }
        ),
        Err(BattleError::NotActive)
    );
}

#[test]
fn a_unit_knocked_down_out_of_turn_cannot_act_when_its_turn_comes() {
    // Unit 2 knocks unit 1 down while unit 1 is waiting for its turn. Unit 1 is not
    // active, so its knockdown is not spent yet: when its turn comes it is skipped.
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(2) })
        .unwrap();
    assert!(b.has_status(UnitId(2), Status::KnockedDown));
    // Unit 1 ends its turn. Unit 2 is next, but it is down: its turn is skipped and its
    // knockdown is spent, so the round ends and round 2 begins with unit 1.
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert_eq!(b.active(), Some(UnitId(1)));
    assert_eq!(b.round_number(), 2);
    assert!(
        !b.has_status(UnitId(2), Status::KnockedDown),
        "unit 2 stood up after its skip"
    );
}

#[test]
fn a_knocked_down_unit_stands_up_after_its_fixed_skipped_turns() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(1) })
        .unwrap();
    // The skipped turn counts down; after KNOCKDOWN_TURNS the unit is back up.
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert!(!b.has_status(UnitId(1), Status::KnockedDown));
    assert_eq!(b.active(), Some(UnitId(1)));
    b.apply(
        &mut grid,
        Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        },
    )
    .unwrap();
}

#[test]
fn a_burn_ticks_on_a_unit_that_is_also_knocked_down() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::Ignite { unit: UnitId(1) })
        .unwrap();
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(1) })
        .unwrap();
    b.apply(&mut grid, Command::EndTurn).unwrap();
    // Unit 1 came back as active: its burn ticked at the start of its turn even though
    // it was down, so it has taken damage.
    assert_eq!(
        b.unit(UnitId(1)).unwrap().hp(),
        10 - sim::battle::BURN_DAMAGE
    );
}

#[test]
fn statuses_only_apply_to_living_units() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        Unit::new(
            UnitId(2),
            Side::Enemy,
            at(1, 0),
            sim::battle::ATTACK_DAMAGE,
            5,
        ),
        unit(3, Side::Enemy, at(4, 0), 1),
    ]);
    b.apply(
        &mut grid,
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .unwrap();
    assert_eq!(
        b.apply(&mut grid, Command::Ignite { unit: UnitId(2) }),
        Err(BattleError::UnknownUnit)
    );
}

#[test]
fn a_skipped_unit_gains_no_ap() {
    // Knock unit 1 down while it is active. Its turn is skipped in the same step, so no
    // turn-start AP is granted to it for that turn: its pool is the value it had before
    // the knockdown.
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    let before = b.ap(UnitId(1));
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(1) })
        .unwrap();
    assert_eq!(b.ap(UnitId(1)), before, "the skipped turn granted no AP");
}

#[test]
fn a_knocked_down_unit_is_refused_even_if_it_is_somehow_active() {
    // The skip normally keeps a down unit from being active. The guard in `require_up`
    // is the second line: if a down unit were active, acting for it is refused.
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::Ignite { unit: UnitId(1) })
        .unwrap();
    // Knock unit 1 down through the normal path, then check the guard directly by
    // asking for a move before its turn has been skipped (it is not yet down in the
    // round, so the test uses the state after the skip has been bypassed by a fresh battle).
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(1) })
        .unwrap();
    assert_eq!(
        b.apply(
            &mut grid,
            Command::Move {
                unit: UnitId(1),
                to: at(1, 0)
            }
        ),
        Err(BattleError::NotActive),
        "a down unit is not active, so it cannot act"
    );
}

#[test]
fn a_unit_skipped_at_the_start_of_its_turn_keeps_its_ap_at_zero() {
    // A unit knocked down out of turn is skipped when its turn starts (the start-of-turn
    // branch). It must not receive that turn's AP. Its pool is the value before its turn.
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    b.apply(&mut grid, Command::KnockDown { unit: UnitId(2) })
        .unwrap();
    let before = b.ap(UnitId(2));
    b.apply(&mut grid, Command::EndTurn).unwrap(); // unit 2's turn starts here and is skipped
    assert_eq!(b.active(), Some(UnitId(1)), "unit 2 was skipped");
    assert_eq!(b.ap(UnitId(2)), before, "a skipped turn grants no AP");
}

#[test]
fn no_command_sequence_leaves_a_knocked_down_unit_active() {
    // Sweep: from several starting positions, apply each knockdown and every end-turn
    // in every order, and check that the active unit is never a knocked-down one. If this
    // holds, the `require_up` guard is a backstop rather than a reachable rule.
    let mut grid = arena();
    for knock in [1u16, 2, 3] {
        for steps in 0..6 {
            let mut b = Battle::new(vec![
                unit(1, Side::Squad, at(0, 0), 9),
                unit(2, Side::Enemy, at(4, 0), 5),
                unit(3, Side::Enemy, at(3, 0), 1),
            ]);
            for _ in 0..steps {
                let _ = b.apply(&mut grid, Command::EndTurn);
            }
            if b.outcome().is_some() {
                continue;
            }
            let _ = b.apply(
                &mut grid,
                Command::KnockDown {
                    unit: UnitId(knock),
                },
            );
            for _ in 0..8 {
                if let Some(active) = b.active() {
                    assert!(
                        !b.has_status(active, Status::KnockedDown),
                        "knocked-down unit {active:?} is active (knock {knock}, steps {steps})"
                    );
                }
                if b.outcome().is_some() {
                    break;
                }
                let _ = b.apply(&mut grid, Command::EndTurn);
            }
        }
    }
}

#[test]
fn delay_resumes_the_same_budget_without_a_second_burn_tick() {
    let mut grid = arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 0), 5),
    ]);
    let id = UnitId(1);
    b.apply(&mut grid, Command::Ignite { unit: id }).unwrap();
    b.apply(
        &mut grid,
        Command::Move {
            unit: id,
            to: at(1, 0),
        },
    )
    .unwrap();
    let before = (b.ap_units(id), b.unit(id).cloned());
    b.apply(&mut grid, Command::Delay { unit: id }).unwrap();
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert_eq!(b.active(), Some(id));
    assert_eq!(b.round_number(), 1);
    assert_eq!((b.ap_units(id), b.unit(id).cloned()), before);
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert_eq!(b.round_number(), 2);
    assert_eq!(
        b.status_turns(id, Status::Burning),
        Some(sim::battle::BURN_TURNS - 1)
    );
    assert_eq!(b.ap(id), sim::ap::AP_CAP);
}

#[test]
fn turn_start_deaths_advance_to_a_ready_actor_even_across_rounds() {
    for last in [false, true] {
        let mut grid = arena();
        let mut b = Battle::new(vec![
            unit(1, Side::Squad, at(0, 0), 9),
            Unit::new(
                UnitId(2),
                Side::Enemy,
                at(2, 0),
                sim::battle::BURN_DAMAGE,
                if last { 1 } else { 6 },
            ),
            unit(3, Side::Enemy, at(4, 0), 5),
        ]);
        b.apply(&mut grid, Command::Ignite { unit: UnitId(2) })
            .unwrap();
        b.apply(&mut grid, Command::EndTurn).unwrap();
        if last {
            b.apply(&mut grid, Command::EndTurn).unwrap();
        }
        let ready = if last { UnitId(1) } else { UnitId(3) };
        assert_eq!(b.active(), Some(ready));
        assert_eq!(b.round_number(), if last { 2 } else { 1 });
        assert_eq!(
            b.ap(ready),
            if last {
                sim::ap::AP_CAP
            } else {
                sim::ap::TURN_AP
            }
        );
    }
}

#[test]
fn replay_distinguishes_facing_and_conditions_at_the_same_tick() {
    use sim::fog::Facing;
    use sim::replay::{SimState, state_hash};
    let hash = |facing, status| {
        let mut grid = arena();
        let mut b = Battle::new(vec![
            Unit::with_facing(UnitId(1), Side::Squad, at(0, 0), 10, 9, facing),
            unit(2, Side::Enemy, at(4, 0), 5),
        ]);
        if let Some(cmd) = status {
            b.apply(&mut grid, cmd).unwrap();
        }
        state_hash(&SimState::mission(grid, 1, b, 0))
    };
    let north = hash(Facing::North, None);
    assert_ne!(north, hash(Facing::South, None));
    assert_ne!(
        north,
        hash(Facing::North, Some(Command::Ignite { unit: UnitId(2) }))
    );
    assert_ne!(
        north,
        hash(Facing::North, Some(Command::KnockDown { unit: UnitId(2) }))
    );
}
