//! Line of sight: scenarios for each rule in ADR 0007, and properties that must hold on
//! any map.

use proptest::prelude::*;
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::los::has_line_of_sight;
use sim::prototype_map::prototype_map;

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 10,
        hp: 5,
        embedded: None,
    }
}

const fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

/// A `w` x `d` single-level floor with walls at `walls`.
fn room(w: u16, d: u16, walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, 2);
    for y in 0..d {
        for x in 0..w {
            b.place(at(x, y, 0), part(PartKind::Floor));
        }
    }
    for p in walls {
        b.place(*p, part(PartKind::Wall));
    }
    b.build()
}

fn sees(g: &TileGrid, a: GridPos, b: GridPos) -> bool {
    has_line_of_sight(g, a, b)
}

#[test]
fn open_floor_is_visible_in_every_direction() {
    let g = room(8, 8, &[]);
    assert!(sees(&g, at(0, 0, 0), at(7, 7, 0)));
    assert!(sees(&g, at(0, 7, 0), at(7, 0, 0)));
    assert!(sees(&g, at(3, 0, 0), at(3, 7, 0)));
    assert!(sees(&g, at(1, 1, 0), at(6, 3, 0)));
}

#[test]
fn a_wall_between_blocks_sight() {
    let g = room(8, 3, &[at(4, 1, 0)]);
    assert!(!sees(&g, at(1, 1, 0), at(7, 1, 0)));
    // The line along the next row passes beside the wall.
    assert!(sees(&g, at(1, 0, 0), at(7, 0, 0)));
}

#[test]
fn a_gap_in_a_wall_lets_sight_through() {
    let wall: Vec<GridPos> = (0..8).filter(|y| *y != 4).map(|y| at(4, y, 0)).collect();
    let g = room(9, 8, &wall);
    assert!(sees(&g, at(0, 4, 0), at(8, 4, 0)));
    assert!(!sees(&g, at(0, 1, 0), at(8, 1, 0)));
}

#[test]
fn two_walls_meeting_at_a_corner_seal_the_diagonal() {
    let g = room(3, 3, &[at(1, 0, 0), at(0, 1, 0)]);
    assert!(!sees(&g, at(0, 0, 0), at(1, 1, 0)));
    let one = room(3, 3, &[at(1, 0, 0)]);
    assert!(sees(&one, at(0, 0, 0), at(1, 1, 0)));
}

#[test]
fn props_and_rubble_do_not_block_sight_within_a_level() {
    let mut b = TileGridBuilder::new(6, 1, 1);
    for x in 0..6 {
        b.place(at(x, 0, 0), part(PartKind::Floor));
    }
    b.place(at(2, 0, 0), part(PartKind::Prop));
    b.place(at(3, 0, 0), part(PartKind::Wall));
    let mut g = b.build();
    // The prop alone does not block; the wall does, until it is rubble.
    assert!(sees(&g, at(0, 0, 0), at(3, 0, 0)));
    assert!(!sees(&g, at(0, 0, 0), at(5, 0, 0)));
    g.damage(at(3, 0, 0), 99);
    assert!(sees(&g, at(0, 0, 0), at(5, 0, 0)));
}

#[test]
fn destroying_a_wall_opens_the_sight_line() {
    let mut g = room(8, 3, &[at(4, 1, 0)]);
    assert!(!sees(&g, at(1, 1, 0), at(7, 1, 0)));
    g.damage(at(4, 1, 0), 99);
    assert!(sees(&g, at(1, 1, 0), at(7, 1, 0)));
}

#[test]
fn a_floor_blocks_sight_straight_down_and_a_destroyed_floor_opens_it() {
    let mut b = TileGridBuilder::new(3, 3, 2);
    b.place(at(1, 1, 0), part(PartKind::Floor));
    b.place(at(1, 1, 1), part(PartKind::Floor));
    let mut g = b.build();
    assert!(!sees(&g, at(1, 1, 0), at(1, 1, 1)));
    g.damage(at(1, 1, 1), 99);
    assert!(sees(&g, at(1, 1, 0), at(1, 1, 1)));
}

#[test]
fn stairs_are_open_between_levels() {
    let mut b = TileGridBuilder::new(3, 3, 2);
    b.place(at(1, 1, 0), part(PartKind::Floor));
    b.place(at(1, 1, 1), part(PartKind::Stairs));
    let g = b.build();
    assert!(sees(&g, at(1, 1, 0), at(1, 1, 1)));
}

#[test]
fn on_the_prototype_map_the_deck_hides_what_is_under_it() {
    let g = prototype_map();
    // Office deck: x 14..22, y 2..9 on level 1.
    let on_deck = at(18, 5, 1);
    let under_deck = at(18, 5, 0);
    assert!(!sees(&g, on_deck, under_deck));
    // Someone at the deck's edge sees the ground just beyond it.
    assert!(sees(&g, at(18, 8, 1), at(18, 9, 0)));
    // The utility spine (a wall along y = 11) blocks sight across it.
    assert!(!sees(&g, at(11, 9, 0), at(11, 13, 0)));
    // Two units on the open street along the north edge see each other.
    assert!(sees(&g, at(0, 0, 0), at(23, 0, 0)));
}

#[test]
fn off_map_positions_see_nothing() {
    let g = room(4, 4, &[]);
    assert!(!sees(&g, at(0, 0, 0), at(9, 0, 0)));
    assert!(!sees(&g, at(9, 0, 0), at(9, 0, 0)));
}

// Properties ----------------------------------------------------------------

const W: u16 = 8;
const D: u16 = 8;
const L: u8 = 3;

fn pos() -> impl Strategy<Value = GridPos> {
    (0..W, 0..D, 0..L).prop_map(|(x, y, z)| at(x, y, z))
}

fn kind() -> impl Strategy<Value = PartKind> {
    prop_oneof![
        Just(PartKind::Floor),
        Just(PartKind::Wall),
        Just(PartKind::Prop),
        Just(PartKind::Stairs),
    ]
}

fn map() -> impl Strategy<Value = TileGrid> {
    prop::collection::vec((pos(), kind()), 0..120).prop_map(|parts| {
        let mut b = TileGridBuilder::new(W, D, L);
        for (p, k) in parts {
            b.place(p, part(k));
        }
        b.build()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `a` sees `b` exactly when `b` sees `a`, so a witness and what it sees agree.
    #[test]
    fn sight_is_symmetric(g in map(), a in pos(), b in pos()) {
        prop_assert_eq!(sees(&g, a, b), sees(&g, b, a));
    }

    /// Every unit sees its own cell and its four neighbours on the same level: no cell
    /// lies between them.
    #[test]
    fn self_and_orthogonal_neighbours_are_visible(g in map(), a in pos()) {
        prop_assert!(sees(&g, a, a));
        for (dx, dy) in [(1i32, 0i32), (0, 1)] {
            let x = i32::from(a.x) + dx;
            let y = i32::from(a.y) + dy;
            if x < i32::from(W) && y < i32::from(D) {
                let b = at(x as u16, y as u16, a.z);
                prop_assert!(sees(&g, a, b));
            }
        }
    }

    /// With no parts at all, everything sees everything.
    #[test]
    fn an_empty_map_hides_nothing(a in pos(), b in pos()) {
        let g = TileGridBuilder::new(W, D, L).build();
        prop_assert!(sees(&g, a, b));
    }

    /// Destruction only ever opens sight lines: damaging any part never hides a pair
    /// that could see each other before.
    #[test]
    fn destruction_never_blocks_sight(
        g in map(),
        hits in prop::collection::vec((pos(), 1u16..10), 1..20),
        a in pos(),
        b in pos(),
    ) {
        let before = sees(&g, a, b);
        let mut after = g.clone();
        for (p, amount) in hits {
            after.damage(p, amount);
        }
        if before {
            prop_assert!(sees(&after, a, b));
        }
    }
}

#[test]
fn sight_reports_the_first_obstruction_from_each_end() {
    use sim::los::{Obstruction, trace};
    let (a, b) = (at(1, 1, 0), at(7, 1, 0));
    let (near, far) = (at(2, 1, 0), at(6, 1, 0));
    let grid = room(8, 3, &[near, far]);
    assert_eq!(trace(&grid, a, b), Err(Obstruction::Wall(near)));
    assert_eq!(trace(&grid, b, a), Err(Obstruction::Wall(far)));
    let grid = room(3, 3, &[at(0, 1, 0), at(1, 0, 0)]);
    assert!(matches!(
        trace(&grid, at(0, 0, 0), a),
        Err(Obstruction::Corner(..))
    ));
    let mut builder = TileGridBuilder::new(2, 2, 2);
    let upper = at(1, 1, 1);
    builder.place(upper, part(PartKind::Floor));
    let g = builder.build();
    for (from, to) in [(a, upper), (upper, a)] {
        assert_eq!(trace(&g, from, to), Err(Obstruction::Deck(upper)));
    }
}
