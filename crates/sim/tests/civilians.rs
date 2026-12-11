//! Civilian and witness scenarios (design doc, "Witnesses, collateral and civilians").
//! Each test sets up a small map with units and civilians, runs commands, and asserts
//! what the civilians saw and did.

use proptest::prelude::*;
use sim::battle::{Battle, BattleError, Command, Side, Unit};
use sim::civilians::{Affiliation, Awareness, CIVILIAN_STEPS, Civilian, CivilianId, Movement};
use sim::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::turn::UnitId;

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 5,
        embedded: None,
    }
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// A `w` x `d` floor with walls at the given tiles.
fn map(w: u16, d: u16, walls: &[GridPos]) -> TileGrid {
    let mut g = TileGridBuilder::new(w, d, 1);
    for y in 0..d {
        for x in 0..w {
            g.place(at(x, y), part(PartKind::Floor));
        }
    }
    for p in walls {
        g.place(*p, part(PartKind::Wall));
    }
    g.build()
}

fn squad(id: u16, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), Side::Squad, pos, 10, initiative)
}

fn enemy(id: u16, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), Side::Enemy, pos, 10, initiative)
}

fn citizen(id: u16, pos: GridPos) -> Civilian {
    Civilian::new(CivilianId(id), pos, Affiliation::Public)
}

fn awareness(b: &Battle, id: u16) -> Option<Awareness> {
    b.crowd()
        .present()
        .iter()
        .chain(b.crowd().evacuated())
        .find(|c| c.id() == CivilianId(id))
        .map(|c| c.awareness())
}

/// End every remaining turn in the round, so the civilian phase runs once.
fn finish_round(b: &mut Battle, grid: &mut TileGrid) {
    let round = b.round_number();
    while b.round_number() == round {
        assert_eq!(b.apply(grid, Command::EndTurn), Ok(vec![]));
    }
}

#[test]
fn a_civilian_who_can_see_an_enemy_becomes_a_witness() {
    let mut g = map(7, 3, &[]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(0, 0), 9), enemy(2, at(6, 1), 5)],
        vec![citizen(10, at(2, 1))],
    );
    assert_eq!(
        awareness(&b, 10),
        Some(Awareness::Unaware),
        "nobody looks until a command"
    );
    b.apply(&mut g, Command::EndTurn).unwrap();
    assert_eq!(awareness(&b, 10), Some(Awareness::Witness));
}

#[test]
fn a_wall_between_them_keeps_the_civilian_unaware() {
    let mut g = map(7, 1, &[at(4, 0)]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(0, 0), 9), enemy(2, at(6, 0), 5)],
        vec![citizen(10, at(2, 0))],
    );
    b.apply(&mut g, Command::EndTurn).unwrap();
    assert_eq!(awareness(&b, 10), Some(Awareness::Unaware));
}

#[test]
fn ordinary_gunfire_makes_no_witness() {
    // The squad is in full view, but only an enemy is a horror event.
    let mut g = map(7, 1, &[at(5, 0)]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(2, 0), 9), enemy(2, at(6, 0), 5)],
        vec![citizen(10, at(0, 0))],
    );
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(3, 0),
        },
    )
    .unwrap();
    assert_eq!(awareness(&b, 10), Some(Awareness::Unaware));
}

#[test]
fn an_enemy_walking_into_view_makes_a_witness_and_it_stays_one() {
    // The wall at (3,0) hides the enemy at (4,0) from the civilian at (0,0). The enemy
    // steps to (4,1), where the line of sight passes south of the wall.
    let mut g = map(6, 2, &[at(3, 0)]);
    let mut b = Battle::with_civilians(
        vec![enemy(2, at(4, 0), 9), squad(1, at(5, 1), 5)],
        vec![citizen(10, at(0, 0))],
    );
    b.apply(&mut g, Command::Delay { unit: UnitId(2) }).unwrap(); // a no-op look
    assert_eq!(awareness(&b, 10), Some(Awareness::Unaware));
    // Squad unit 1 passes; enemy 2 (delayed) acts and steps out from behind the wall.
    b.apply(&mut g, Command::EndTurn).unwrap();
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(2),
            to: at(4, 1),
        },
    )
    .unwrap();
    assert_eq!(awareness(&b, 10), Some(Awareness::Witness));
    // Stepping back out of sight does not unsee it.
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(2),
            to: at(4, 0),
        },
    )
    .unwrap();
    assert_eq!(awareness(&b, 10), Some(Awareness::Witness));
}

#[test]
fn evacuating_costs_ap_and_needs_an_adjacent_squad_unit() {
    let mut g = map(7, 7, &[]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(3, 3), 9), enemy(2, at(6, 6), 5)],
        vec![citizen(10, at(3, 4)), citizen(11, at(0, 6))],
    );
    let far = Command::Evacuate {
        unit: UnitId(1),
        civilian: CivilianId(11),
    };
    assert_eq!(b.apply(&mut g, far), Err(BattleError::OutOfRange));
    let near = Command::Evacuate {
        unit: UnitId(1),
        civilian: CivilianId(10),
    };
    b.apply(&mut g, near).unwrap();
    assert_eq!(b.ap(UnitId(1)), 3);
    assert_eq!(b.apply(&mut g, near), Err(BattleError::AlreadyEvacuating));
    assert_eq!(b.ap(UnitId(1)), 3, "a refused order spends nothing");
    let unknown = Command::Evacuate {
        unit: UnitId(1),
        civilian: CivilianId(99),
    };
    assert_eq!(b.apply(&mut g, unknown), Err(BattleError::UnknownCivilian));
}

#[test]
fn enemies_cannot_order_an_evacuation() {
    let mut g = map(5, 5, &[]);
    let mut b = Battle::with_civilians(
        vec![enemy(2, at(2, 2), 9), squad(1, at(0, 0), 5)],
        vec![citizen(10, at(2, 3))],
    );
    let order = Command::Evacuate {
        unit: UnitId(2),
        civilian: CivilianId(10),
    };
    assert_eq!(b.apply(&mut g, order), Err(BattleError::NotSquad));
}

#[test]
fn evacuees_walk_only_in_the_civilian_phase_and_leave_from_the_edge() {
    // Civilian at (3,1) on a 7x7 map: nearest edge is north (y = 0), one step away.
    let mut g = map(7, 7, &[]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(3, 2), 9), enemy(2, at(6, 6), 5)],
        vec![citizen(10, at(3, 1))],
    );
    b.apply(
        &mut g,
        Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(10),
        },
    )
    .unwrap();
    b.apply(&mut g, Command::EndTurn).unwrap();
    // The round is not over yet, so the civilian has not moved.
    assert_eq!(
        b.crowd().get(CivilianId(10)).map(|c| c.pos()),
        Some(at(3, 1))
    );
    b.apply(&mut g, Command::EndTurn).unwrap();
    // Civilian phase: one step to the edge, then off the map.
    assert!(b.crowd().get(CivilianId(10)).is_none());
    assert_eq!(b.crowd().evacuated().len(), 1);
    assert_eq!(b.crowd().evacuated()[0].movement(), Movement::Evacuating);
}

#[test]
fn an_evacuee_walks_at_most_civilian_steps_tiles_a_round() {
    let mut g = map(11, 11, &[]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(4, 5), 9), enemy(2, at(10, 10), 5)],
        vec![citizen(10, at(5, 5))],
    );
    b.apply(
        &mut g,
        Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(10),
        },
    )
    .unwrap();
    finish_round(&mut b, &mut g);
    // Every edge is 5 away. The squad unit at (4,5) blocks the way west, so the route
    // goes to the lowest of the other nearest exits, (5,0) to the north, two steps a
    // round (ADR 0008, amended: routes, not straight lines).
    assert_eq!(
        b.crowd().get(CivilianId(10)).map(|c| c.pos()),
        Some(at(5, 3))
    );
    let mut b = Battle::with_civilians(
        vec![squad(1, at(5, 6), 9), enemy(2, at(10, 10), 5)],
        vec![citizen(10, at(5, 5))],
    );
    b.apply(
        &mut g,
        Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(10),
        },
    )
    .unwrap();
    finish_round(&mut b, &mut g);
    let walked = 5 - b.crowd().get(CivilianId(10)).map(|c| c.pos().y).unwrap();
    assert_eq!(walked, u16::from(CIVILIAN_STEPS));
}

#[test]
fn an_evacuee_routes_around_a_wall() {
    let mut g = map(5, 5, &[at(0, 2)]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(1, 3), 9), enemy(2, at(4, 4), 5)],
        vec![citizen(10, at(1, 2))],
    );
    b.apply(
        &mut g,
        Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(10),
        },
    )
    .unwrap();
    finish_round(&mut b, &mut g);
    // West is walled and south has the squad unit, so it goes round by (1,1) to the
    // nearest exit, (1,0), and leaves from there next round.
    assert_eq!(
        b.crowd().get(CivilianId(10)).map(|c| c.pos()),
        Some(at(1, 0))
    );
    finish_round(&mut b, &mut g);
    assert_eq!(b.crowd().get(CivilianId(10)), None);
    assert_eq!(b.crowd().evacuated().len(), 1);
}

#[test]
fn units_cannot_walk_onto_a_civilian() {
    let mut g = map(5, 5, &[]);
    let mut b = Battle::with_civilians(
        vec![squad(1, at(0, 0), 9), enemy(2, at(4, 4), 5)],
        vec![citizen(10, at(1, 0))],
    );
    let step = Command::Move {
        unit: UnitId(1),
        to: at(1, 0),
    };
    assert_eq!(b.apply(&mut g, step), Err(BattleError::Occupied));
}

#[test]
fn a_civilian_placed_on_a_unit_or_another_civilian_is_left_out() {
    let b = Battle::with_civilians(
        vec![squad(1, at(0, 0), 9), enemy(2, at(4, 4), 5)],
        vec![
            citizen(10, at(0, 0)),
            citizen(11, at(2, 2)),
            citizen(12, at(2, 2)),
            citizen(11, at(3, 3)),
        ],
    );
    let ids: Vec<u16> = b.crowd().present().iter().map(|c| c.id().0).collect();
    assert_eq!(ids, vec![11]);
}

#[test]
fn faction_personnel_keep_their_faction() {
    let c = Civilian::new(CivilianId(1), at(0, 0), Affiliation::Faction(FactionId(3)));
    assert_eq!(c.affiliation(), Affiliation::Faction(FactionId(3)));
    assert_eq!(c.awareness(), Awareness::Unaware);
    assert_eq!(c.movement(), Movement::Staying);
}

fn command_strategy() -> impl Strategy<Value = Command> {
    let pos = (0u16..6, 0u16..6).prop_map(|(x, y)| at(x, y));
    let unit = (1u16..=3).prop_map(UnitId);
    prop_oneof![
        (unit.clone(), pos).prop_map(|(unit, to)| Command::Move { unit, to }),
        (unit.clone(), (10u16..14).prop_map(CivilianId))
            .prop_map(|(unit, civilian)| Command::Evacuate { unit, civilian }),
        unit.prop_map(|unit| Command::Delay { unit }),
        Just(Command::EndTurn),
        Just(Command::EndTurn),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Over any command sequence: civilians are never lost or duplicated, witnesses
    /// never become unaware, and no tile ever holds two occupants.
    #[test]
    fn crowd_invariants_hold(log in prop::collection::vec(command_strategy(), 0..80)) {
        let mut g = map(6, 6, &[at(2, 2), at(3, 2)]);
        let mut b = Battle::with_civilians(
            vec![squad(1, at(0, 0), 9), squad(3, at(5, 0), 7), enemy(2, at(5, 5), 5)],
            vec![citizen(10, at(1, 3)), citizen(11, at(2, 4)), citizen(12, at(4, 1)),
                 Civilian::new(CivilianId(13), at(3, 3), Affiliation::Faction(FactionId(1)))],
        );
        let mut witnesses = 0;
        for c in log {
            let _ = b.apply(&mut g, c);
            let crowd = b.crowd();
            prop_assert_eq!(crowd.present().len() + crowd.evacuated().len(), 4);
            let now = crowd.witnesses().count();
            prop_assert!(now >= witnesses, "a witness became unaware");
            witnesses = now;
            let mut tiles: Vec<GridPos> = crowd.present().iter().map(|c| c.pos()).collect();
            tiles.extend(b.unit_ids().iter().filter_map(|id| b.unit(*id)).map(|u| u.pos()));
            let all = tiles.len();
            tiles.sort();
            tiles.dedup();
            prop_assert_eq!(tiles.len(), all, "two occupants on one tile");
        }
    }
}
