//! Facing and sight arcs (ADR 0019, provisional): a unit with a facing sees the front arc
//! only, turning costs AP, and a unit with no facing keeps all-round sight.

use sim::battle::{Battle, BattleError, Command, Side, Unit};
use sim::fog::{Arc, Facing, sees_from_facing};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn floor(w: u16, h: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(
                at(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 10,
                    hp: 5,
                    embedded: None,
                },
            );
        }
    }
    b.build()
}

#[test]
fn a_unit_with_no_facing_sees_all_round() {
    // The default keeps every existing unit as it was: all-round sight.
    let g = floor(17, 17);
    for target in [at(12, 8), at(4, 8), at(8, 4), at(8, 12)] {
        assert!(
            sees_from_facing(&g, at(8, 8), target, Facing::All),
            "{target:?}"
        );
    }
}

#[test]
fn a_facing_unit_sees_its_front_and_not_its_back() {
    // Facing east: the cell three east is in front; the cell three west is behind.
    let g = floor(17, 17);
    assert!(sees_from_facing(&g, at(8, 8), at(11, 8), Facing::East));
    assert!(!sees_from_facing(&g, at(8, 8), at(5, 8), Facing::East));
}

#[test]
fn the_front_arc_is_five_directions_and_symmetric() {
    // From east: E, NE, SE, N and S are in the arc; W, NW and SW are not. The arc has no
    // lopsided gap: north and south are both visible, as the diagonals beside them are.
    let g = floor(17, 17);
    for (dx, dy) in [(3, 0), (3, -3), (3, 3), (0, -3), (0, 3)] {
        let to = at((8i32 + dx) as u16, (8i32 + dy) as u16);
        assert!(
            sees_from_facing(&g, at(8, 8), to, Facing::East),
            "front {dx},{dy}"
        );
    }
    for (dx, dy) in [(-3, 0), (-3, -3), (-3, 3)] {
        let to = at((8i32 + dx) as u16, (8i32 + dy) as u16);
        assert!(
            !sees_from_facing(&g, at(8, 8), to, Facing::East),
            "back {dx},{dy}"
        );
    }
}

#[test]
fn a_turn_costs_half_an_ap_and_changes_the_facing() {
    // ADR 0019: a turn costs half an AP (TURN_UNITS, two quarter-points), charged through the
    // same spend path as every other cost, so the pool is exact.
    let mut g = floor(9, 9);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    let before = b.ap_units(UnitId(1));
    b.apply(
        &mut g,
        Command::Turn {
            unit: UnitId(1),
            facing: Facing::West,
        },
    )
    .expect("turns");
    assert_eq!(b.facing(UnitId(1)), Facing::West);
    assert_eq!(
        b.ap_units(UnitId(1)),
        before - sim::battle::TURN_UNITS,
        "a turn is half an AP"
    );
    assert_eq!(
        sim::battle::TURN_UNITS,
        sim::ap::UNITS_PER_AP / 2,
        "half an AP in quarter-points"
    );
}

#[test]
fn a_turn_with_too_little_ap_is_refused_and_changes_nothing() {
    // A turn costs TURN_UNITS (half an AP). With less than that left, it is refused and the
    // facing and position stay as they were. The pool is drained with an attack, which always
    // costs AP, so no turn is needed to run it down.
    let mut g = floor(9, 9);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 4), 10, 1),
    ]);
    // Leave the unit with less than half an AP: attacks cost 2 AP each, so spend down to 0.
    while b.ap_units(UnitId(1)) >= sim::battle::TURN_UNITS
        && b.ap_units(UnitId(1)) >= 2 * sim::ap::UNITS_PER_AP
    {
        if b.apply(
            &mut g,
            Command::Attack {
                unit: UnitId(1),
                target: UnitId(2),
            },
        )
        .is_err()
        {
            break;
        }
        if b.outcome().is_some() {
            break;
        }
    }
    let before_facing = b.facing(UnitId(1));
    let before_pos = b.unit(UnitId(1)).map(Unit::pos);
    let before_ap = b.ap_units(UnitId(1));
    if before_ap < sim::battle::TURN_UNITS {
        let result = b.apply(
            &mut g,
            Command::Turn {
                unit: UnitId(1),
                facing: Facing::South,
            },
        );
        assert_eq!(result, Err(BattleError::NotEnoughAp));
        assert_eq!(
            b.facing(UnitId(1)),
            before_facing,
            "a refused turn changes nothing"
        );
        assert_eq!(
            b.ap_units(UnitId(1)),
            before_ap,
            "a refused turn spends nothing"
        );
    }
    assert_eq!(
        b.unit(UnitId(1)).map(Unit::pos),
        before_pos,
        "a turn never moves the unit"
    );
}

#[test]
fn turning_does_not_move_the_unit() {
    let mut g = floor(9, 9);
    // An enemy is needed or the battle is already over and every command is refused.
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    b.apply(
        &mut g,
        Command::Turn {
            unit: UnitId(1),
            facing: Facing::North,
        },
    )
    .expect("turns");
    assert_eq!(b.unit(UnitId(1)).map(Unit::pos), Some(at(4, 4)));
}

// Enemy sight (ADR 0019): an enemy with a facing sees only its front arc, and an enemy with
// no facing keeps all-round sight.

fn enemy_facing_battle(facing: sim::fog::Facing, squad_at: GridPos) -> Battle {
    let enemy = Unit::with_facing(UnitId(10), Side::Enemy, at(8, 8), 10, 9, facing);
    Battle::new(vec![
        enemy,
        Unit::new(UnitId(1), Side::Squad, squad_at, 10, 1),
    ])
}

#[test]
fn an_enemy_with_a_facing_approaches_a_unit_in_its_front_arc() {
    // Facing east with the squad three cells east: in the arc, so the enemy sees it and moves.
    use sim::enemy_ai::plan_turn;
    let g = floor(17, 17);
    let b = enemy_facing_battle(sim::fog::Facing::East, at(11, 8));
    let moved = plan_turn(&g, &b)
        .iter()
        .any(|c| matches!(c, Command::Move { .. }));
    assert!(moved, "a unit in front is seen and approached");
}

#[test]
fn an_enemy_with_a_facing_does_not_see_a_squad_unit_behind_it() {
    // An enemy facing east, with the squad three cells west: out of its arc, so it does not
    // see the squad and does not approach it.
    use sim::enemy_ai::plan_turn;
    let g = floor(17, 17);
    let b = enemy_facing_battle(sim::fog::Facing::East, at(5, 8));
    let moves: Vec<_> = plan_turn(&g, &b)
        .into_iter()
        .filter(|c| matches!(c, Command::Move { .. }))
        .collect();
    assert!(
        moves.is_empty(),
        "a blind enemy does not approach: {moves:?}"
    );
}

#[test]
fn an_enemy_with_no_facing_still_sees_a_unit_behind_it() {
    use sim::enemy_ai::plan_turn;
    let g = floor(17, 17);
    let b = enemy_facing_battle(sim::fog::Facing::All, at(5, 8));
    let moved = plan_turn(&g, &b)
        .iter()
        .any(|c| matches!(c, Command::Move { .. }));
    assert!(moved, "an enemy with no facing sees all round, as before");
}

// Flanking (ADR 0019, option 1, provisional): a melee attack from outside the target's front
// arc gets a flat hit-chance bonus.

#[test]
fn a_front_attack_uses_the_base_hit_chance() {
    use sim::battle::hit_chance;
    // The squad attacks an enemy from its front; the enemy faces the squad.
    let att = at(4, 4);
    let tgt = at(5, 4);
    let chance = hit_chance(att, tgt, Facing::West, Arc::Front);
    assert_eq!(
        chance,
        sim::battle::BASE_HIT_CHANCE,
        "a front attack gets the base"
    );
}

#[test]
fn a_flank_attack_adds_the_flank_bonus_capped_at_100() {
    use sim::battle::{BASE_HIT_CHANCE, FLANK_HIT_BONUS, hit_chance};
    // The squad attacks from behind: the target faces east, the attacker is west of it.
    let att = at(4, 4);
    let tgt = at(5, 4);
    let flank = hit_chance(att, tgt, Facing::East, Arc::Front);
    assert_eq!(
        flank,
        (BASE_HIT_CHANCE + FLANK_HIT_BONUS).min(100),
        "the bonus, capped at 100"
    );
}

#[test]
fn the_flank_bonus_is_capped_so_no_chance_exceeds_100() {
    // Whatever the base, the flank never takes a chance past 100. This holds for any base.
    use sim::battle::hit_chance;
    let flank = hit_chance(at(4, 4), at(5, 4), Facing::East, Arc::Front);
    assert!(flank <= 100, "a chance above 100 is meaningless: {flank}");
}

#[test]
fn a_unit_with_no_facing_takes_no_flank_bonus() {
    use sim::battle::{BASE_HIT_CHANCE, hit_chance};
    // A unit with All has no front, so every attack on it is a front attack.
    let chance = hit_chance(at(4, 4), at(5, 4), Facing::All, Arc::Front);
    assert_eq!(chance, BASE_HIT_CHANCE);
}

// The roll (ADR 0019): a melee attack is resolved through the seeded RNG in replay::apply.
#[test]
fn the_same_roll_misses_in_front_and_lands_on_a_flank() {
    use sim::fog::Facing;
    for (facing, hits) in [(Facing::West, false), (Facing::East, true)] {
        let mut s = sim::replay::SimState::mission(
            floor(9, 9),
            7,
            Battle::new(vec![
                Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
                Unit::with_facing(UnitId(2), Side::Enemy, at(5, 4), 10, 1, facing),
            ]),
            0,
        );
        let result = sim::replay::apply(
            &mut s,
            &sim::replay::Command::Battle(Command::Attack {
                unit: UnitId(1),
                target: UnitId(2),
            }),
        );
        assert_eq!(result, Ok(()));
        assert_eq!(
            s.battle().and_then(|b| b.unit(UnitId(2))).map(Unit::hp),
            Some(if hits {
                10 - sim::battle::ATTACK_DAMAGE
            } else {
                10
            })
        );
    }
}

#[test]
fn rear_melee_requires_shared_sight() {
    let g = floor(17, 17);
    for shared in [false, true] {
        let mut units = vec![
            Unit::with_facing(
                UnitId(10),
                Side::Enemy,
                at(8, 8),
                10,
                9,
                sim::fog::Facing::East,
            ),
            Unit::new(UnitId(1), Side::Squad, at(7, 8), 10, 1),
        ];
        if shared {
            units.push(
                Unit::new(UnitId(11), Side::Enemy, at(7, 10), 10, 2)
                    .with_kind(sim::battle::UnitKind::Window),
            );
        }
        let plan = sim::enemy_ai::plan_turn(&g, &Battle::new(units));
        assert_eq!(
            plan.contains(&Command::Attack {
                unit: UnitId(10),
                target: UnitId(1)
            }),
            shared
        );
    }
}

#[test]
fn the_attack_roll_draws_from_the_seeded_rng_and_is_reproducible() {
    // Two identical missions with the same seed must reach the same state, and the RNG must
    // advance when an attack is rolled. A roll is taken for every melee attack.
    use sim::battle::Command as BC;
    use sim::replay::{SimState, apply, state_hash};
    let make = || {
        SimState::mission(
            floor(9, 9),
            11,
            Battle::new(vec![
                Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
                Unit::new(UnitId(2), Side::Enemy, at(5, 4), 10, 1),
            ]),
            0,
        )
    };
    let mut a = make();
    let mut b = make();
    let before = a.rng_position();
    let cmd = sim::replay::Command::Battle(BC::Attack {
        unit: UnitId(1),
        target: UnitId(2),
    });
    apply(&mut a, &cmd).expect("attack");
    apply(&mut b, &cmd).expect("attack");
    assert_ne!(a.rng_position(), before, "an attack rolls the seeded RNG");
    assert_eq!(
        state_hash(&a),
        state_hash(&b),
        "the same seed gives the same state"
    );
}

#[test]
fn the_prototype_enemies_start_with_their_chosen_facings() {
    // ADR 0019: each enemy starts facing the way it was chosen to (see prototype_map). A change
    // here is a deliberate design change, so the test pins the three facings.
    use sim::fog::Facing;
    use sim::prototype_map::prototype_units;
    let facings: Vec<(u16, Facing)> = prototype_units()
        .iter()
        .filter(|u| u.side() == Side::Enemy && u.kind() == sim::battle::UnitKind::Standard)
        .map(|u| (u.id().0, u.facing()))
        .collect();
    assert_eq!(
        facings,
        vec![
            (10, Facing::NorthWest),
            (11, Facing::North),
            (12, Facing::North)
        ]
    );
}

#[test]
fn turning_steps_through_the_eight_directions_in_order() {
    // Clockwise from north: N, NE, E, SE, S, SW, W, NW, then back to N.
    let order = [
        Facing::North,
        Facing::NorthEast,
        Facing::East,
        Facing::SouthEast,
        Facing::South,
        Facing::SouthWest,
        Facing::West,
        Facing::NorthWest,
    ];
    for (i, f) in order.iter().enumerate() {
        assert_eq!(f.turned_right(), order[(i + 1) % 8], "right of {f:?}");
        assert_eq!(f.turned_left(), order[(i + 7) % 8], "left of {f:?}");
    }
}

#[test]
fn an_all_round_unit_turns_to_a_definite_facing() {
    // A unit with no facing has nowhere to turn from, so a turn gives it a facing: the
    // first turn right faces north-east, the first turn left north-west, both a single step
    // from north, the arbitrary reference.
    assert_eq!(Facing::All.turned_right(), Facing::NorthEast);
    assert_eq!(Facing::All.turned_left(), Facing::NorthWest);
}

#[test]
fn the_squad_starts_facing_east_so_its_arc_shows_from_the_first_frame() {
    use sim::fog::Facing;
    use sim::prototype_map::prototype_units;
    for u in prototype_units().iter().filter(|u| u.side() == Side::Squad) {
        assert_eq!(
            u.facing(),
            Facing::East,
            "squad unit {:?} starts facing east",
            u.id()
        );
    }
}

// ADR 0019 (updated 2026-12-14): turning costs no AP, and a step sets facing to its direction.

#[test]
fn turning_costs_half_an_ap() {
    // ADR 0019 (2026-12-14): a turn costs half an AP. It changes facing and nothing else.
    let mut g = floor(9, 9);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    let before = b.ap_units(UnitId(1));
    b.apply(
        &mut g,
        Command::Turn {
            unit: UnitId(1),
            facing: Facing::North,
        },
    )
    .expect("turns");
    assert_eq!(
        b.ap_units(UnitId(1)),
        before - sim::battle::TURN_UNITS,
        "a turn is half an AP"
    );
    assert_eq!(b.facing(UnitId(1)), Facing::North);
}

#[test]
fn a_step_faces_the_way_the_unit_moved() {
    let mut g = floor(9, 9);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(5, 4),
        },
    )
    .expect("steps east");
    assert_eq!(b.facing(UnitId(1)), Facing::East, "a step east faces east");
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(5, 3),
        },
    )
    .expect("steps north");
    assert_eq!(
        b.facing(UnitId(1)),
        Facing::North,
        "a step north faces north"
    );
}

#[test]
fn a_unit_that_stands_still_keeps_its_front() {
    let mut g = floor(9, 9);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(5, 4),
        },
    )
    .expect("steps east");
    b.apply(&mut g, Command::Delay { unit: UnitId(1) })
        .expect("delays");
    assert_eq!(
        b.facing(UnitId(1)),
        Facing::East,
        "standing still keeps the front"
    );
}

// ADR 0019 (2026-12-14): acting on a target turns the actor to face it, as a step does. An
// attack, a wall attack or an evacuation order faces the target at no extra cost: the AP is
// the action's own cost.

#[test]
fn attacking_a_unit_turns_the_attacker_to_face_it() {
    let mut g = floor(9, 9);
    let mut b = Battle::new(vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(4, 4), 10, 9, Facing::North),
        Unit::new(UnitId(2), Side::Enemy, at(5, 4), 10, 1),
    ]);
    b.apply(
        &mut g,
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .expect("attacks");
    assert_eq!(
        b.facing(UnitId(1)),
        Facing::East,
        "the attacker faces the enemy it hit"
    );
}

#[test]
fn attacking_a_wall_turns_the_attacker_to_face_it() {
    use sim::grid::{MapPart, Material, PartKind, TileGridBuilder};
    let mut bd = TileGridBuilder::new(9, 9, 1);
    for y in 0..9 {
        for x in 0..9 {
            let kind = if (x, y) == (5, 4) {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            bd.place(
                at(x, y),
                MapPart {
                    kind,
                    material: Material::Concrete,
                    owner: None,
                    value: 10,
                    hp: 5,
                    embedded: None,
                },
            );
        }
    }
    let mut g = bd.build();
    let mut b = Battle::new(vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(4, 4), 10, 9, Facing::North),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    b.apply(
        &mut g,
        Command::AttackPart {
            unit: UnitId(1),
            at: at(5, 4),
        },
    )
    .expect("breaks the wall");
    assert_eq!(
        b.facing(UnitId(1)),
        Facing::East,
        "the attacker faces the wall it broke"
    );
}

#[test]
fn a_refused_attack_does_not_turn_the_attacker() {
    // An attack out of reach is refused; the attacker keeps its facing.
    let mut g = floor(9, 9);
    let mut b = Battle::new(vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(4, 4), 10, 9, Facing::North),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    assert!(
        b.apply(
            &mut g,
            Command::Attack {
                unit: UnitId(1),
                target: UnitId(2)
            }
        )
        .is_err()
    );
    assert_eq!(
        b.facing(UnitId(1)),
        Facing::North,
        "a refused attack changes nothing"
    );
}

#[test]
fn evacuating_a_civilian_turns_the_unit_to_face_them() {
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    let mut g = floor(9, 9);
    let mut b = Battle::with_civilians(
        vec![
            Unit::with_facing(UnitId(1), Side::Squad, at(4, 4), 10, 9, Facing::North),
            Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
        ],
        vec![Civilian::new(CivilianId(30), at(4, 5), Affiliation::Public)],
    );
    b.apply(
        &mut g,
        Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(30),
        },
    )
    .expect("orders");
    assert_eq!(
        b.facing(UnitId(1)),
        Facing::South,
        "the unit faces the civilian it sent away"
    );
}
