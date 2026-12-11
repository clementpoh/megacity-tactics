//! Pathfinding: scenarios for each movement rule in ADR 0007, and properties that must
//! hold on any map.

use proptest::prelude::*;
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::path::{
    RUBBLE_COST, STEP_COST, entry_cost, find_path, is_standable, neighbours, reachable,
};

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

fn nobody(_: GridPos) -> bool {
    false
}

/// A `w` x `d` floor on level 0 of a 2-level map, with walls at `walls`.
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

#[test]
fn a_straight_route_on_open_floor() {
    let g = room(5, 5, &[]);
    let path = find_path(&g, at(0, 2, 0), at(4, 2, 0), nobody).unwrap();
    assert_eq!(path.cost, 4);
    assert_eq!(path.steps.last(), Some(&at(4, 2, 0)));
    assert_eq!(path.steps.len(), 4);
}

#[test]
fn the_route_goes_around_a_wall() {
    // A wall across x = 2 except at y = 4.
    let wall: Vec<GridPos> = (0..4).map(|y| at(2, y, 0)).collect();
    let g = room(5, 5, &wall);
    let path = find_path(&g, at(0, 0, 0), at(4, 0, 0), nobody).unwrap();
    assert!(path.steps.contains(&at(2, 4, 0)));
    assert_eq!(path.cost, 12);
}

#[test]
fn a_sealed_room_is_unreachable() {
    let wall: Vec<GridPos> = (0..5).map(|y| at(2, y, 0)).collect();
    let g = room(5, 5, &wall);
    assert_eq!(find_path(&g, at(0, 0, 0), at(4, 0, 0), nobody), None);
    assert!(!reachable(&g, at(0, 0, 0), 100, nobody).contains_key(&at(4, 0, 0)));
}

#[test]
fn destroying_a_wall_opens_a_shorter_route() {
    let wall: Vec<GridPos> = (0..4).map(|y| at(2, y, 0)).collect();
    let mut g = room(5, 5, &wall);
    g.damage(at(2, 0, 0), 99);
    let path = find_path(&g, at(0, 0, 0), at(4, 0, 0), nobody).unwrap();
    // Through the rubble: three floor steps and one rubble step.
    assert_eq!(path.cost, 3 * STEP_COST + RUBBLE_COST);
    assert!(path.steps.contains(&at(2, 0, 0)));
}

#[test]
fn crossing_rubble_costs_more_but_beats_a_longer_detour() {
    // Rubble directly between: 2 + 1 to cross it, against 4 to walk round it.
    let mut g = room(3, 3, &[at(1, 1, 0)]);
    g.damage(at(1, 1, 0), 99);
    let path = find_path(&g, at(0, 1, 0), at(2, 1, 0), nobody).unwrap();
    assert_eq!(path.cost, 3);
    assert_eq!(path.steps, vec![at(1, 1, 0), at(2, 1, 0)]);
}

#[test]
fn units_block_the_cells_they_stand_on() {
    // A one-tile-wide corridor with a unit in it.
    let mut b = TileGridBuilder::new(5, 1, 1);
    for x in 0..5 {
        b.place(at(x, 0, 0), part(PartKind::Floor));
    }
    let g = b.build();
    let unit = at(2, 0, 0);
    assert_eq!(find_path(&g, at(0, 0, 0), at(4, 0, 0), |p| p == unit), None);
    assert!(find_path(&g, at(0, 0, 0), at(4, 0, 0), nobody).is_some());
    assert_eq!(find_path(&g, at(0, 0, 0), unit, |p| p == unit), None);
}

#[test]
fn stairs_lead_up_and_down_a_level() {
    // Ground floor 4 x 1; an upper walkway 4 x 1; stairs at x = 0 on the ground.
    let mut b = TileGridBuilder::new(4, 1, 2);
    for x in 0..4 {
        b.place(at(x, 0, 0), part(PartKind::Floor));
        b.place(at(x, 0, 1), part(PartKind::Floor));
    }
    b.place(at(0, 0, 0), part(PartKind::Stairs));
    let g = b.build();
    let up = find_path(&g, at(3, 0, 0), at(3, 0, 1), nobody).unwrap();
    assert_eq!(
        up.steps,
        vec![
            at(2, 0, 0),
            at(1, 0, 0),
            at(0, 0, 0),
            at(0, 0, 1),
            at(1, 0, 1),
            at(2, 0, 1),
            at(3, 0, 1),
        ]
    );
    let down = find_path(&g, at(3, 0, 1), at(3, 0, 0), nobody).unwrap();
    assert_eq!(down.cost, up.cost);
}

#[test]
fn without_stairs_the_upper_level_is_out_of_reach() {
    let g = sim::prototype_map::prototype_map();
    assert_eq!(find_path(&g, at(0, 0, 0), at(10, 10, 1), nobody), None);
}

#[test]
fn walls_props_and_air_cannot_be_stood_on() {
    let mut b = TileGridBuilder::new(4, 1, 1);
    b.place(at(0, 0, 0), part(PartKind::Floor));
    b.place(at(1, 0, 0), part(PartKind::Wall));
    b.place(at(2, 0, 0), part(PartKind::Prop));
    let g = b.build();
    assert!(is_standable(&g, at(0, 0, 0)));
    assert!(!is_standable(&g, at(1, 0, 0)));
    assert!(!is_standable(&g, at(2, 0, 0)));
    assert!(!is_standable(&g, at(3, 0, 0)), "an empty cell is open air");
}

#[test]
fn reachable_respects_the_budget() {
    let g = room(7, 7, &[]);
    let r = reachable(&g, at(3, 3, 0), 2, nobody);
    // A diamond of radius 2 around the start, without the start: 4 + 8 cells.
    assert_eq!(r.len(), 12);
    assert!(r.values().all(|c| *c <= 2));
    assert!(!r.contains_key(&at(3, 3, 0)));
}

// Properties ----------------------------------------------------------------

const W: u16 = 7;
const D: u16 = 7;
const L: u8 = 2;

fn pos() -> impl Strategy<Value = GridPos> {
    (0..W, 0..D, 0..L).prop_map(|(x, y, z)| at(x, y, z))
}

fn kind() -> impl Strategy<Value = PartKind> {
    prop_oneof![
        4 => Just(PartKind::Floor),
        2 => Just(PartKind::Wall),
        1 => Just(PartKind::Prop),
        1 => Just(PartKind::Stairs),
    ]
}

/// A random map whose ground is mostly floor, with random parts on top, and some of
/// them damaged into rubble.
fn map() -> impl Strategy<Value = TileGrid> {
    (
        prop::collection::vec((pos(), kind()), 0..80),
        prop::collection::vec(pos(), 0..10),
    )
        .prop_map(|(parts, hits)| {
            let mut b = TileGridBuilder::new(W, D, L);
            for y in 0..D {
                for x in 0..W {
                    b.place(at(x, y, 0), part(PartKind::Floor));
                }
            }
            for (p, k) in parts {
                b.place(p, part(k));
            }
            let mut g = b.build();
            for p in hits {
                g.damage(p, 99);
            }
            g
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// A route is a chain of legal steps onto standable, unblocked cells, ends at the
    /// goal, and its cost is the sum of what each step costs.
    #[test]
    fn every_route_is_legal(g in map(), a in pos(), b in pos(), wall in pos()) {
        let blocked = |p: GridPos| p == wall && p != a;
        if let Some(path) = find_path(&g, a, b, blocked) {
            let mut at = a;
            let mut cost = 0;
            for step in &path.steps {
                prop_assert!(neighbours(&g, at).contains(step));
                prop_assert!(!blocked(*step));
                cost += entry_cost(&g, *step).unwrap();
                at = *step;
            }
            prop_assert_eq!(at, b);
            prop_assert_eq!(cost, path.cost);
        }
    }

    /// The A* route is as cheap as the exhaustive search finds, and exists exactly when
    /// the goal is reachable.
    #[test]
    fn routes_are_cheapest(g in map(), a in pos(), b in pos()) {
        let all = reachable(&g, a, u32::MAX, nobody);
        let path = find_path(&g, a, b, nobody);
        if a == b {
            prop_assert_eq!(path.map(|p| p.cost), Some(0));
        } else {
            prop_assert_eq!(path.map(|p| p.cost), all.get(&b).copied());
        }
    }

    /// Searching twice gives the same route: no hidden state or random ordering.
    #[test]
    fn routes_are_deterministic(g in map(), a in pos(), b in pos()) {
        prop_assert_eq!(find_path(&g, a, b, nobody), find_path(&g, a, b, nobody));
    }

    /// A unit changes level only by stairs.
    #[test]
    fn level_changes_only_by_stairs(g in map(), a in pos()) {
        for q in neighbours(&g, a) {
            if q.z != a.z {
                let lower = if q.z < a.z { q } else { a };
                prop_assert_eq!(g.get(lower).map(|p| p.kind), Some(PartKind::Stairs));
                prop_assert_eq!((q.x, q.y), (a.x, a.y));
            }
        }
    }
}
