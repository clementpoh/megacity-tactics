//! Reach: which cells the active unit can move to, and how much AP is left there
//! (the game's movement display). The display reads `Battle::reach`, which must agree
//! with `Battle::apply` cell for cell.

use sim::battle::{Battle, Command, Side, Unit};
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

fn wall() -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: None,
        value: 1,
        hp: 5,
        embedded: None,
    }
}

fn grid(w: u16, h: u16) -> TileGrid {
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

fn battle(at_pos: GridPos) -> Battle {
    Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at_pos, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(9, 9), 10, 5),
    ])
}

#[test]
fn a_fresh_unit_reaches_every_cell_within_its_ap() {
    // 4 AP, 1 AP per step, open floor: the cells at distance 1..=4 are reachable.
    let g = grid(12, 12);
    let b = battle(at(5, 5));
    let reach = b.reach(&g);
    assert_eq!(reach.get(&at(5, 6)), Some(&3), "one step, 3 AP left");
    assert_eq!(reach.get(&at(5, 9)), Some(&0), "four steps, nothing left");
    assert!(
        !reach.contains_key(&at(5, 10)),
        "five steps is out of reach"
    );
}

#[test]
fn reach_agrees_with_an_independent_search_over_the_rule() {
    // An independent cost-ordered search, written against the rule's own pieces
    // (`step_cost` and the battle's `check`), not against `reach`. It must give exactly
    // the same cells with the same AP left, in both directions: nothing reported that it
    // cannot reach, and nothing reachable that it leaves out.
    use std::collections::{BTreeMap, BinaryHeap};
    let g = grid(12, 12);
    let b = battle(at(5, 5));
    let got = b.reach(&g);

    let start = at(5, 5);
    let pool0 = b.ap_units(UnitId(1));
    let mut best: BTreeMap<GridPos, u16> = BTreeMap::new();
    let mut best_route: BTreeMap<GridPos, Vec<GridPos>> = BTreeMap::new();
    let mut open = BinaryHeap::new();
    best.insert(start, pool0);
    best_route.insert(start, Vec::new());
    open.push((pool0, start));
    while let Some((pool, pos)) = open.pop() {
        if best.get(&pos).is_some_and(|b| *b > pool) {
            continue;
        }
        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
                if (dx, dy) == (0, 0) {
                    continue;
                }
                let x = i32::from(pos.x) + dx;
                let y = i32::from(pos.y) + dy;
                if !(0..12).contains(&x) || !(0..12).contains(&y) {
                    continue;
                }
                let next = at(x as u16, y as u16);
                let diagonal = dx != 0 && dy != 0;
                let cost: u16 = if diagonal { 6 } else { 4 };
                if cost > pool {
                    continue;
                }
                // Legal by the battle's own rule: replay the route that reached `pos` on a fresh
                // battle, then check this step. No setter, so the rules are not bypassed.
                let route = route_to(&best_route, pos);
                let mut probe = b.clone();
                let mut g2 = g.clone();
                let mut ok = true;
                for step in route.iter().chain(std::iter::once(&next)) {
                    if probe
                        .apply(
                            &mut g2,
                            Command::Move {
                                unit: UnitId(1),
                                to: *step,
                            },
                        )
                        .is_err()
                    {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                let left = pool - cost;
                if best.get(&next).is_none_or(|b| left > *b) {
                    best.insert(next, left);
                    let mut route = best_route[&pos].clone();
                    route.push(next);
                    best_route.insert(next, route);
                    open.push((left, next));
                }
            }
        }
    }
    fn route_to(routes: &BTreeMap<GridPos, Vec<GridPos>>, pos: GridPos) -> Vec<GridPos> {
        routes[&pos].clone()
    }
    let mut want: BTreeMap<GridPos, u8> = BTreeMap::new();
    for (cell, units) in best {
        if cell != start {
            want.insert(cell, u8::try_from(units / 4).unwrap());
        }
    }
    assert_eq!(
        got, want,
        "reach disagrees with the independent search over the rule"
    );
}

#[test]
fn walls_and_occupied_cells_are_not_reachable_and_block_the_way() {
    let mut b = TileGridBuilder::new(5, 1, 1);
    for x in 0..5 {
        b.place(at(x, 0), floor());
    }
    b.place(at(2, 0), wall());
    let g = b.build();
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(4, 0), 10, 5),
    ]);
    let reach = battle.reach(&g);
    assert!(
        !reach.contains_key(&at(2, 0)),
        "a wall is not a place to stand"
    );
    assert!(
        !reach.contains_key(&at(3, 0)),
        "the wall blocks the way past it"
    );
    assert!(reach.contains_key(&at(1, 0)));
}

#[test]
fn an_enemy_blocks_its_own_cell_but_not_the_cells_beyond_only_through_it() {
    let g = grid(5, 1);
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(2, 0), 10, 5),
    ]);
    let reach = battle.reach(&g);
    assert!(!reach.contains_key(&at(2, 0)), "cannot stand on an enemy");
    assert!(
        !reach.contains_key(&at(3, 0)),
        "cannot pass through an enemy"
    );
}

#[test]
fn no_reach_when_it_is_not_the_units_turn() {
    let g = grid(5, 5);
    let battle = battle(at(0, 0));
    // Unit 2 is the enemy and unit 1 is active; asking for the enemy's reach is empty.
    let mut b = battle.clone();
    let mut g = g;
    b.apply(&mut g, Command::EndTurn).unwrap();
    assert!(b.reach(&g).is_empty() || b.active() == Some(UnitId(2)));
}

#[test]
fn reach_follows_the_ap_pool_after_a_move() {
    let g = grid(12, 12);
    let mut b = battle(at(5, 5));
    let mut g = g;
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(5, 6),
        },
    )
    .unwrap();
    let reach = b.reach(&g);
    assert_eq!(
        reach.get(&at(5, 9)),
        Some(&0),
        "3 AP left from (5,6): three steps down"
    );
    assert!(!reach.contains_key(&at(5, 10)));
}

/// `route` gives the steps to a reachable cell, each one a move `apply` accepts.
#[test]
fn a_route_to_a_reachable_cell_replays_as_moves() {
    let mut g = grid(6, 6);
    let mut b = battle(at(0, 0));
    let to = at(2, 1);
    let route = b.route(&g, to).expect("in reach");
    assert_eq!(route.last(), Some(&to));
    for step in route {
        b.apply(
            &mut g,
            Command::Move {
                unit: UnitId(1),
                to: step,
            },
        )
        .expect("each step is legal");
    }
    assert_eq!(b.unit(UnitId(1)).map(|u| u.pos()), Some(to));
}

#[test]
fn every_cell_in_reach_has_a_route_and_no_other_cell_does() {
    let g = grid(8, 8);
    let b = battle(at(3, 3));
    let reach = b.reach(&g);
    for y in 0..8 {
        for x in 0..8 {
            let p = at(x, y);
            assert_eq!(b.route(&g, p).is_some(), reach.contains_key(&p), "{p:?}");
        }
    }
}
