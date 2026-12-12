//! Pathfinding: scenarios for each movement rule in ADR 0007, and properties that must
//! hold on any map.

use proptest::prelude::*;
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::path::{
    RUBBLE_FACTOR, STEP_COST, corner_blocked, find_path, is_standable, neighbours, reachable,
    step_cost,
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
    // Four straight steps at 4 quarter-points each (1 AP each).
    assert_eq!(path.cost, 4 * 4);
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
    // Four straight steps (4 each) and four diagonals (6 each): 16 + 24 = 40. The route
    // goes diagonally round the wall's end, so it is cheaper than eight straight steps.
    assert_eq!(path.cost, 4 * 4 + 4 * 6);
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
    // Through the rubble: three floor steps and one rubble step. Each step costs STEP_COST,
    // and a step onto rubble costs double: 3 * 4 + 4 * 2 = 20.
    assert_eq!(path.cost, 3 * STEP_COST + STEP_COST * RUBBLE_FACTOR);
    assert!(path.steps.contains(&at(2, 0, 0)));
}

#[test]
fn rubble_costs_more_than_floor() {
    // Rubble at (1,1) between (0,1) and (2,1). Crossing it: entering rubble costs 4 * 2 = 8,
    // then the step to (2,1) costs 4, total 12. The detour via (1,0) is two diagonals (6 +
    // 6 = 12), so the two routes tie. The search returns the cheaper cost either way; what
    // this pins is that rubble is charged more than floor, not that it is avoided.
    let mut g = room(3, 3, &[at(1, 1, 0)]);
    g.damage(at(1, 1, 0), 99);
    let path = find_path(&g, at(0, 1, 0), at(2, 1, 0), nobody).unwrap();
    assert_eq!(path.cost, 12);
    // Same two steps across open floor would cost 8, so rubble added 4.
    let open_route = find_path(&room(3, 3, &[]), at(0, 1, 0), at(2, 1, 0), nobody).unwrap();
    assert_eq!(open_route.cost, 2 * STEP_COST);
    assert_eq!(path.cost - open_route.cost, STEP_COST * (RUBBLE_FACTOR - 1));
}

#[test]
fn rubble_is_crossed_when_it_is_the_only_way() {
    // A one-cell-wide corridor: the rubble at (1,1) is the only way across, so the route
    // crosses it at its full cost: 4 * 2 + 4 = 12.
    let mut g = room(3, 3, &[at(1, 0, 0), at(1, 2, 0)]);
    g.damage(at(1, 1, 0), 99);
    let path = find_path(&g, at(0, 1, 0), at(2, 1, 0), nobody).unwrap();
    assert_eq!(path.cost, STEP_COST * RUBBLE_FACTOR + STEP_COST);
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
    // Budget 8 quarter-points is two straight steps (4 + 4): the radius-2 diamond, which
    // is 4 + 8 cells without the start. Diagonals cost 6, so a diagonal-cheap cell can still
    // fit, but the budget is never exceeded.
    let r = reachable(&g, at(3, 3, 0), 8, nobody);
    assert_eq!(r.len(), 12);
    assert!(r.values().all(|c| *c <= 8));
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
                prop_assert!(!corner_blocked(&g, at, *step));
                // Price each step as the search does: a diagonal costs more than a straight.
                cost += step_cost(&g, at, *step).unwrap();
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

// ADR 0011: routes move in eight directions and cost what the battle charges (a straight
// step 4 quarter-points, a diagonal 6). A diagonal between two walls is not taken.

#[test]
fn an_open_diagonal_costs_one_and_a_half_ap() {
    let g = room(5, 5, &[]);
    let path = find_path(&g, at(0, 0, 0), at(1, 1, 0), nobody).unwrap();
    assert_eq!(path.steps, vec![at(1, 1, 0)], "one diagonal step");
    assert_eq!(path.cost, 6, "a diagonal is 6 quarter-points (1.5 AP)");
}

#[test]
fn a_route_across_open_floor_prefers_diagonals_when_cheaper() {
    // (0,0) to (2,2): two diagonals (12) beat four straight steps (16).
    let g = room(5, 5, &[]);
    let path = find_path(&g, at(0, 0, 0), at(2, 2, 0), nobody).unwrap();
    assert_eq!(path.cost, 12);
    assert_eq!(path.steps.len(), 2);
}

#[test]
fn a_diagonal_between_two_walls_is_not_taken() {
    // The corner rule blocks a diagonal only when BOTH cells beside it are walls.
    // Walls at (1,0) and (0,1) seal the corner between (0,0) and (1,1): the start cannot
    // leave, so there is no route at all.
    let sealed = room(4, 4, &[at(1, 0, 0), at(0, 1, 0)]);
    assert!(
        find_path(&sealed, at(0, 0, 0), at(1, 1, 0), nobody).is_none(),
        "the sealed corner must not let the start out diagonally"
    );
    // With only one of the two cells walled, the diagonal is allowed (the rule is "both").
    let one_wall = room(4, 4, &[at(1, 0, 0)]);
    let path = find_path(&one_wall, at(0, 0, 0), at(1, 1, 0), nobody).unwrap();
    assert_eq!(
        path.steps,
        vec![at(1, 1, 0)],
        "one wall beside the diagonal does not block it"
    );
}

#[test]
fn a_diagonal_past_one_wall_is_still_taken() {
    let g = room(3, 3, &[at(1, 0, 0)]);
    let path = find_path(&g, at(0, 0, 0), at(1, 1, 0), nobody).unwrap();
    assert_eq!(path.steps, vec![at(1, 1, 0)]);
}

#[test]
fn neighbours_include_the_four_diagonals_on_a_level() {
    let g = room(3, 3, &[]);
    let n = neighbours(&g, at(1, 1, 0));
    for diag in [at(0, 0, 0), at(2, 0, 0), at(0, 2, 0), at(2, 2, 0)] {
        assert!(n.contains(&diag), "missing diagonal {diag:?}");
    }
    assert_eq!(n.len(), 8, "eight neighbours in the open");
}

#[test]
fn a_diagonal_step_onto_rubble_costs_double_a_diagonal() {
    // ADR 0007 review: rubble doubles the step, so a diagonal onto it is 6 * 2 = 12 (3 AP).
    let mut g = room(3, 3, &[at(1, 1, 0)]);
    g.damage(at(1, 1, 0), 99);
    assert_eq!(step_cost(&g, at(0, 0, 0), at(1, 1, 0)), Some(12));
    assert_eq!(step_cost(&g, at(0, 1, 0), at(1, 1, 0)), Some(8));
}
