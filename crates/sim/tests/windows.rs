//! Window scenarios (ADR 0021, provisional): a hidden Window turns into an enemy after
//! it first witnesses a horror, and what a Window sees, every enemy knows.

use sim::battle::{Battle, Command, Side, Unit, UnitKind};
use sim::civilians::{Affiliation, Awareness, Civilian, CivilianId, Nature};
use sim::enemy_ai::plan_turn;
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::replay::{SimState, state_hash};
use sim::turn::UnitId;
use sim::windows::{WINDOW_HP, WINDOW_UNIT_BASE};

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    }
}

/// A `w` x `d` floor with walls at `walls`.
fn map(w: u16, d: u16, walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, 1);
    for y in 0..d {
        for x in 0..w {
            b.place(at(x, y), part(PartKind::Floor));
        }
    }
    for p in walls {
        b.place(*p, part(PartKind::Wall));
    }
    b.build()
}

fn unit(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

fn window(id: u16, pos: GridPos) -> Civilian {
    Civilian::new(CivilianId(id), pos, Affiliation::Public).with_nature(Nature::Window)
}

fn end_round(b: &mut Battle, grid: &mut TileGrid) {
    let round = b.round_number();
    while b.round_number() == round && b.outcome().is_none() {
        assert!(b.apply(grid, Command::EndTurn).is_ok());
    }
}

const TURNED: UnitId = UnitId(WINDOW_UNIT_BASE + 1);

#[test]
fn a_window_that_witnesses_turns_into_an_enemy_at_the_end_of_the_round() {
    let mut grid = map(9, 1, &[]);
    let mut b = Battle::with_civilians(
        vec![
            unit(1, Side::Squad, at(0, 0), 9),
            unit(2, Side::Enemy, at(8, 0), 1).with_kind(sim::battle::UnitKind::Window),
        ],
        vec![window(1, at(4, 0))],
    );
    b.apply(&mut grid, Command::EndTurn).unwrap();
    // It has seen the enemy, but it looks like anyone else until the round ends.
    let c = b.crowd().get(CivilianId(1)).unwrap();
    assert_eq!(c.awareness(), Awareness::Witness);
    assert!(b.unit(TURNED).is_none());

    b.apply(&mut grid, Command::EndTurn).unwrap();
    let turned = b.unit(TURNED).expect("the Window turned");
    assert_eq!(turned.side(), Side::Enemy);
    assert_eq!(turned.kind(), UnitKind::Window);
    assert_eq!(turned.pos(), at(4, 0), "it turns where it stood");
    assert_eq!(turned.hp(), WINDOW_HP);
    assert!(b.crowd().get(CivilianId(1)).is_none());
    assert_eq!(
        b.crowd().witnesses().count(),
        0,
        "it is no longer a witness"
    );
    assert!(b.queue_ids().any(|id| id == TURNED), "it acts this round");
}

#[test]
fn a_window_that_sees_nothing_stays_a_civilian() {
    let mut grid = map(20, 1, &[]);
    let mut b = Battle::with_civilians(
        vec![
            unit(1, Side::Squad, at(1, 0), 9),
            unit(2, Side::Enemy, at(19, 0), 1),
        ],
        vec![window(1, at(0, 0))],
    );
    for _ in 0..3 {
        end_round(&mut b, &mut grid);
    }
    assert!(b.unit(TURNED).is_none());
    assert_eq!(
        b.crowd().get(CivilianId(1)).map(Civilian::nature),
        Some(Nature::Window)
    );
}

#[test]
fn an_ordinary_witness_never_turns() {
    let mut grid = map(9, 1, &[]);
    let mut b = Battle::with_civilians(
        vec![
            unit(1, Side::Squad, at(0, 0), 9),
            unit(2, Side::Enemy, at(8, 0), 1).with_kind(sim::battle::UnitKind::Window),
        ],
        vec![Civilian::new(CivilianId(1), at(4, 0), Affiliation::Public)],
    );
    end_round(&mut b, &mut grid);
    assert!(b.unit(TURNED).is_none());
    assert_eq!(b.crowd().witnesses().count(), 1);
}

/// A 12 x 3 street with a wall at (6, 0) and (6, 1). The squad unit at (2, 0) is hidden
/// from the enemy at (10, 0) by the wall.
fn blind_corner(window_at: Option<GridPos>) -> (TileGrid, Battle) {
    let grid = map(12, 3, &[at(6, 0), at(6, 1)]);
    let mut units = vec![
        unit(1, Side::Enemy, at(10, 0), 9),
        unit(2, Side::Squad, at(2, 0), 1),
    ];
    if let Some(p) = window_at {
        units.push(Unit::new(UnitId(3), Side::Enemy, p, WINDOW_HP, 5).with_kind(UnitKind::Window));
    }
    (grid, Battle::new(units))
}

#[test]
fn an_enemy_that_sees_no_one_does_not_approach() {
    let (grid, b) = blind_corner(None);
    assert!(!sim::fog::sees(&grid, at(10, 0), at(2, 0)));
    assert_eq!(plan_turn(&grid, &b), vec![Command::EndTurn]);
}

#[test]
fn what_a_window_sees_every_enemy_knows() {
    let (grid, b) = blind_corner(Some(at(4, 0)));
    let plan = plan_turn(&grid, &b);
    assert!(
        plan.iter().any(|c| matches!(
            c,
            Command::Move {
                unit: UnitId(1),
                ..
            }
        )),
        "the enemy approaches the unit only the Window sees: {plan:?}"
    );
}

#[test]
fn a_hidden_window_hashes_differently_from_a_person() {
    let state = |nature: Nature| {
        SimState::mission(
            map(20, 1, &[]),
            7,
            Battle::with_civilians(
                vec![
                    unit(1, Side::Squad, at(0, 0), 9),
                    unit(2, Side::Enemy, at(19, 0), 1),
                ],
                vec![
                    Civilian::new(CivilianId(1), at(4, 0), Affiliation::Public).with_nature(nature),
                ],
            ),
            0,
        )
    };
    assert_ne!(
        state_hash(&state(Nature::Human)),
        state_hash(&state(Nature::Window))
    );
}
