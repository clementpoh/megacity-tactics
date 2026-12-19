//! Battle scenarios (AGENTS.md, "Testing": scenario tests over unit tests). Each test
//! sets up a small map and units, runs commands, and asserts the outcome.

use sim::battle::{Battle, BattleError, Command, Side, Unit};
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

/// A 5 x 5 single-level arena with floor everywhere.
fn arena() -> TileGrid {
    let mut g = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            g.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    g.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn unit(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

/// A unit one hit from death, built that way rather than by editing hp after the fact.
fn weak(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(
        UnitId(id),
        side,
        pos,
        sim::battle::ATTACK_DAMAGE,
        initiative,
    )
}

#[test]
fn a_new_battle_starts_with_the_highest_initiative_unit_to_act() {
    let b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 5),
        unit(2, Side::Enemy, at(4, 4), 9),
    ]);
    assert_eq!(b.active(), Some(UnitId(2)));
}

#[test]
fn the_active_unit_can_move_one_tile_for_one_ap() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    b.apply(
        &mut arena(),
        Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        },
    )
    .unwrap();
    assert_eq!(b.unit(UnitId(1)).unwrap().pos(), at(1, 0));
    assert_eq!(b.ap(UnitId(1)), 3);
}

#[test]
fn a_unit_cannot_move_once_its_ap_is_spent() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    // Four single steps spend the whole turn's 4 AP.
    for x in 1..=4 {
        b.apply(
            &mut arena(),
            Command::Move {
                unit: UnitId(1),
                to: at(x, 0),
            },
        )
        .unwrap();
    }
    assert_eq!(b.ap(UnitId(1)), 0);
    let result = b.apply(
        &mut arena(),
        Command::Move {
            unit: UnitId(1),
            to: at(4, 1),
        },
    );
    assert_eq!(result, Err(BattleError::NotEnoughAp));
    assert_eq!(b.unit(UnitId(1)).unwrap().pos(), at(4, 0));
}

#[test]
fn a_multi_tile_move_in_one_command_is_refused() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    let result = b.apply(
        &mut arena(),
        Command::Move {
            unit: UnitId(1),
            to: at(3, 0),
        },
    );
    assert_eq!(result, Err(BattleError::NotAdjacent));
    assert_eq!(b.ap(UnitId(1)), 4);
}

#[test]
fn a_unit_cannot_move_onto_an_occupied_tile() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(1, 0), 5),
    ]);
    let result = b.apply(
        &mut arena(),
        Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        },
    );
    assert_eq!(result, Err(BattleError::Occupied));
}

#[test]
fn only_the_active_unit_can_act() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    let result = b.apply(
        &mut arena(),
        Command::Move {
            unit: UnitId(2),
            to: at(4, 3),
        },
    );
    assert_eq!(result, Err(BattleError::NotActive));
}

#[test]
fn finishing_a_turn_gives_the_next_unit_its_turn_and_fresh_ap() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    b.apply(&mut arena(), Command::EndTurn).unwrap();
    assert_eq!(b.active(), Some(UnitId(2)));
    assert_eq!(b.ap(UnitId(2)), 4);
}

#[test]
fn attacking_an_adjacent_enemy_costs_ap_and_deals_damage() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(1, 0), 5),
    ]);
    b.apply(
        &mut arena(),
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .unwrap();
    assert_eq!(
        b.unit(UnitId(2)).unwrap().hp(),
        10 - sim::battle::ATTACK_DAMAGE
    );
    assert_eq!(b.ap(UnitId(1)), 4 - sim::battle::ATTACK_AP);
}

#[test]
fn attacking_from_too_far_away_is_refused() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(3, 0), 5),
    ]);
    let result = b.apply(
        &mut arena(),
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    );
    assert_eq!(result, Err(BattleError::OutOfRange));
}

#[test]
fn a_unit_cannot_attack_its_own_side() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Squad, at(1, 0), 5),
        unit(3, Side::Enemy, at(4, 4), 1),
    ]);
    let result = b.apply(
        &mut arena(),
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    );
    assert_eq!(result, Err(BattleError::FriendlyFire));
}

#[test]
fn a_unit_that_reaches_zero_hp_is_removed_from_the_battle() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        weak(2, Side::Enemy, at(1, 0), 5),
    ]);
    b.apply(
        &mut arena(),
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .unwrap();
    assert!(b.unit(UnitId(2)).is_none());
    assert_eq!(b.living(Side::Enemy), 0);
}

#[test]
fn delay_lets_a_unit_act_after_the_one_behind_it() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Squad, at(0, 1), 7),
        unit(3, Side::Enemy, at(4, 4), 5),
    ]);
    b.apply(&mut arena(), Command::Delay { unit: UnitId(1) })
        .unwrap();
    assert_eq!(b.active(), Some(UnitId(2)));
    b.apply(&mut arena(), Command::EndTurn).unwrap();
    assert_eq!(b.active(), Some(UnitId(3)));
    b.apply(&mut arena(), Command::EndTurn).unwrap();
    assert_eq!(b.active(), Some(UnitId(1)));
}

#[test]
fn a_round_ends_when_everyone_has_acted_and_a_new_round_begins_with_fresh_ap() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    b.apply(
        &mut arena(),
        Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        },
    )
    .unwrap(); // 3 AP left
    b.apply(&mut arena(), Command::EndTurn).unwrap();
    b.apply(&mut arena(), Command::EndTurn).unwrap(); // round over, new round
    assert_eq!(b.round_number(), 2);
    // 3 carried over + 4 new = 7, capped at AP_CAP (6).
    assert_eq!(3 + sim::ap::TURN_AP, 7);
    assert_eq!(b.ap(UnitId(1)), sim::ap::AP_CAP);
}

#[test]
fn the_battle_is_won_when_one_side_has_no_living_units() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        weak(2, Side::Enemy, at(1, 0), 5),
    ]);
    b.apply(
        &mut arena(),
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .unwrap();
    assert_eq!(b.outcome(), Some(sim::battle::Outcome::SquadWon));
}

#[test]
fn a_kill_mid_round_keeps_the_delay_record_of_units_that_already_delayed() {
    // Unit 1 delays (queue: 2, 3, 1). Unit 2 is now active and kills unit 3, which
    // removes unit 3 from the queue. Unit 1 has already delayed this round, so it must
    // not be allowed to delay again when its turn comes back.
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Squad, at(0, 1), 7),
        weak(3, Side::Enemy, at(1, 1), 5),
        unit(4, Side::Enemy, at(4, 4), 1),
    ]);
    b.apply(&mut arena(), Command::Delay { unit: UnitId(1) })
        .unwrap(); // queue: 2, 3, 4, 1
    b.apply(
        &mut arena(),
        Command::Attack {
            unit: UnitId(2),
            target: UnitId(3),
        },
    )
    .unwrap();
    assert!(b.unit(UnitId(3)).is_none());
    b.apply(&mut arena(), Command::EndTurn).unwrap(); // 4 acts
    b.apply(&mut arena(), Command::EndTurn).unwrap(); // unit 1's turn again
    assert_eq!(b.active(), Some(UnitId(1)));
    assert_eq!(
        b.apply(&mut arena(), Command::Delay { unit: UnitId(1) }),
        Err(BattleError::CannotDelay),
        "unit 1 delayed earlier this round, so a second delay must be refused"
    );
}

#[test]
fn after_a_delay_the_next_unit_starts_its_turn_with_ap() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Squad, at(0, 1), 7),
        unit(3, Side::Enemy, at(4, 4), 5),
    ]);
    assert_eq!(b.ap(UnitId(2)), 0, "unit 2 has not had a turn yet");
    b.apply(&mut arena(), Command::Delay { unit: UnitId(1) })
        .unwrap();
    assert_eq!(b.active(), Some(UnitId(2)));
    assert_eq!(b.ap(UnitId(2)), sim::ap::TURN_AP);
}

#[test]
fn a_dead_unit_does_not_act_later_in_the_round() {
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        weak(2, Side::Enemy, at(1, 0), 5),
        unit(3, Side::Enemy, at(4, 4), 1),
    ]);
    b.apply(
        &mut arena(),
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .unwrap();
    b.apply(&mut arena(), Command::EndTurn).unwrap();
    assert_eq!(b.active(), Some(UnitId(3)), "dead unit 2 must be skipped");
}

#[test]
fn a_battle_inside_the_replay_state_changes_its_hash_when_it_changes() {
    use sim::replay::{SimState, state_hash};
    let base = SimState::mission(
        arena(),
        1,
        Battle::new(vec![
            unit(1, Side::Squad, at(0, 0), 9),
            unit(2, Side::Enemy, at(4, 4), 5),
        ]),
        0,
    );
    let mut moved_battle = base.battle().unwrap().clone();
    let mut grid = base.grid().clone();
    moved_battle
        .apply(
            &mut grid,
            Command::Move {
                unit: UnitId(1),
                to: at(1, 0),
            },
        )
        .unwrap();
    assert_ne!(
        state_hash(&base),
        state_hash(&SimState::mission(grid, 1, moved_battle, 0)),
        "a unit move must change the state hash"
    );
}

fn battle_state() -> sim::replay::SimState {
    sim::replay::SimState::mission(
        arena(),
        7,
        Battle::new(vec![
            unit(1, Side::Squad, at(0, 0), 9),
            Unit::with_facing(
                UnitId(2),
                Side::Enemy,
                at(3, 0),
                10,
                5,
                sim::fog::Facing::East,
            ),
        ]),
        0,
    )
}

#[test]
fn a_battle_command_log_replays_to_the_same_state() {
    use sim::replay::{Command as Replay, replay, state_hash};
    let log = [
        Replay::Battle(Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        }),
        Replay::Battle(Command::Move {
            unit: UnitId(1),
            to: at(2, 0),
        }),
        Replay::Battle(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
        Replay::Battle(Command::EndTurn),
    ];
    let a = replay(battle_state(), &log);
    let b = replay(battle_state(), &log);
    assert_eq!(state_hash(&a), state_hash(&b));
    let battle = a.battle().unwrap();
    assert_eq!(
        battle.unit(UnitId(2)).unwrap().hp(),
        10 - sim::battle::ATTACK_DAMAGE
    );
    assert_eq!(battle.active(), Some(UnitId(2)));
}

#[test]
fn a_refused_battle_command_leaves_the_battle_unchanged_but_still_ticks() {
    use sim::replay::{Command as Replay, replay, state_hash};
    let refused = [Replay::Battle(Command::Move {
        unit: UnitId(2),
        to: at(3, 1),
    })]; // not active
    let end = replay(battle_state(), &refused);
    let before = battle_state();
    assert_eq!(end.tick(), 1);
    assert_eq!(
        end.battle().unwrap().unit(UnitId(2)).unwrap().pos(),
        before.battle().unwrap().unit(UnitId(2)).unwrap().pos()
    );
    assert_ne!(
        state_hash(&end),
        state_hash(&before),
        "the tick still advanced"
    );
}

#[test]
fn different_battle_logs_give_different_hashes() {
    use sim::replay::{Command as Replay, replay, state_hash};
    let a = replay(
        battle_state(),
        &[Replay::Battle(Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        })],
    );
    let b = replay(
        battle_state(),
        &[Replay::Battle(Command::Move {
            unit: UnitId(1),
            to: at(0, 1),
        })],
    );
    assert_ne!(state_hash(&a), state_hash(&b));
}

/// The arena with one wall at (1, 0) and no floor at (0, 1).
fn walled_arena() -> TileGrid {
    let mut g = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            if (x, y) == (0, 1) {
                continue;
            }
            let kind = if (x, y) == (1, 0) {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            g.place(GridPos { x, y, z: 0 }, MapPart { kind, ..floor() });
        }
    }
    g.build()
}

#[test]
fn a_unit_cannot_walk_into_a_wall_or_onto_a_missing_floor() {
    let mut grid = walled_arena();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    for to in [at(1, 0), at(0, 1)] {
        assert_eq!(
            b.apply(
                &mut grid,
                Command::Move {
                    unit: UnitId(1),
                    to
                }
            ),
            Err(BattleError::Blocked),
            "{to:?}"
        );
    }
    assert_eq!(b.ap(UnitId(1)), 4, "a blocked move spends nothing");
    assert_eq!(b.unit(UnitId(1)).unwrap().pos(), at(0, 0));
}

#[test]
fn check_reports_the_result_without_changing_the_battle() {
    let grid = walled_arena();
    let b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(4, 4), 5),
    ]);
    let blocked = Command::Move {
        unit: UnitId(1),
        to: at(1, 0),
    };
    assert_eq!(b.check(&grid, blocked), Err(BattleError::Blocked));
    assert_eq!(b.check(&grid, Command::EndTurn), Ok(()));
    assert_eq!(b.active(), Some(UnitId(1)), "check did not end the turn");
}

#[test]
fn replay_apply_reports_refusals_and_still_ticks() {
    use sim::replay::{Command as Replay, StepError, apply};
    let mut s = battle_state();
    let refused = Replay::Battle(Command::Move {
        unit: UnitId(2),
        to: at(3, 1),
    });
    assert_eq!(
        apply(&mut s, &refused),
        Err(StepError::Battle(BattleError::NotActive))
    );
    assert_eq!(s.tick(), 1);
    assert_eq!(apply(&mut s, &Replay::Battle(Command::EndTurn)), Ok(()));
    assert_eq!(s.tick(), 2);

    let mut no_battle = sim::replay::SimState::new(arena(), 7);
    assert_eq!(
        apply(&mut no_battle, &Replay::Battle(Command::EndTurn)),
        Err(StepError::NoBattle)
    );
}

#[test]
fn a_unit_cannot_step_into_a_wall() {
    // ADR 0007: the battle uses path::is_standable as its single walkability rule. A wall
    // fills its cell, so stepping into one is refused.
    use sim::grid::{MapPart, Material, PartKind};
    let mut b_grid = TileGridBuilder::new(3, 1, 1);
    b_grid.place(at(0, 0), floor());
    b_grid.place(
        at(1, 0),
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: None,
            value: 1,
            hp: 5,
            embedded: None,
        },
    );
    b_grid.place(at(2, 0), floor());
    let mut grid = b_grid.build();
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0), 9),
        unit(2, Side::Enemy, at(2, 0), 5),
    ]);
    assert_eq!(
        b.apply(
            &mut grid,
            Command::Move {
                unit: UnitId(1),
                to: at(1, 0)
            }
        ),
        Err(BattleError::Blocked)
    );
    assert_eq!(b.ap(UnitId(1)), 4, "a refused step costs nothing");
}

/// Two floored levels, 3 x 1, with stairs at (0, 0, 0) when `stairs` is set.
fn two_levels(stairs: bool) -> TileGrid {
    let mut g = TileGridBuilder::new(3, 1, 2);
    for z in 0..2 {
        for x in 0..3 {
            g.place(GridPos { x, y: 0, z }, floor());
        }
    }
    if stairs {
        g.place(
            GridPos { x: 0, y: 0, z: 0 },
            MapPart {
                kind: PartKind::Stairs,
                ..floor()
            },
        );
    }
    g.build()
}

#[test]
fn a_unit_cannot_walk_through_a_ceiling_or_floor_without_stairs() {
    // Clement found units stepping straight up and down through solid floors.
    let up = GridPos { x: 2, y: 0, z: 1 };
    let down = GridPos { x: 2, y: 0, z: 0 };
    for (from, to) in [(down, up), (up, down)] {
        let mut b = Battle::new(vec![
            unit(1, Side::Squad, from, 9),
            unit(2, Side::Enemy, GridPos { x: 1, y: 0, z: 0 }, 5),
        ]);
        let mut g = two_levels(true);
        assert!(
            b.apply(
                &mut g,
                Command::Move {
                    unit: UnitId(1),
                    to
                }
            )
            .is_err(),
            "stepped from {from:?} to {to:?} without stairs"
        );
        assert!(!b.reach(&g).contains_key(&to));
    }
}

#[test]
fn stairs_still_lead_up_and_down() {
    let stairs = GridPos { x: 0, y: 0, z: 0 };
    let above = GridPos { x: 0, y: 0, z: 1 };
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, stairs, 9),
        unit(2, Side::Enemy, GridPos { x: 2, y: 0, z: 0 }, 5),
    ]);
    let mut g = two_levels(true);
    assert!(b.reach(&g).contains_key(&above));
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: above,
        },
    )
    .unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: stairs,
        },
    )
    .unwrap();
    assert_eq!(b.unit(UnitId(1)).unwrap().pos(), stairs);
}

#[test]
fn a_unit_cannot_attack_through_a_floor_without_stairs() {
    // The same ceiling: no reaching through it, any more than walking through it.
    let below = GridPos { x: 2, y: 0, z: 0 };
    let above = GridPos { x: 2, y: 0, z: 1 };
    let mut g = two_levels(true);
    assert!(!sim::battle::in_melee_reach(&g, below, above));
    let mut b = Battle::new(vec![
        unit(1, Side::Squad, below, 9),
        unit(2, Side::Enemy, above, 5),
    ]);
    let attack = Command::Attack {
        unit: UnitId(1),
        target: UnitId(2),
    };
    assert_eq!(b.apply(&mut g, attack), Err(BattleError::OutOfRange));
    // Across stairs the two cells are neighbours, so the attack is in reach.
    let stairs = GridPos { x: 0, y: 0, z: 0 };
    assert!(sim::battle::in_melee_reach(
        &g,
        stairs,
        GridPos { z: 1, ..stairs }
    ));
}
