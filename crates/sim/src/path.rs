//! Movement on the tile grid: which cells a unit can stand on, which steps it can take,
//! and the cheapest route between two cells (provisional rules, ADR 0007).
//!
//! - A unit can stand on a floor, rubble or stairs. Walls and props fill their cell,
//!   and an empty cell is open air.
//! - A step goes to one of the eight neighbours on the same level (ADR 0011), or straight
//!   up from stairs to the cell above, or straight down onto stairs from the cell above.
//! - Costs are in quarter-points, the battle's unit (ADR 0011): a straight step is 4, a
//!   diagonal 6, and a step onto rubble or oil costs double (ADR 0007, 0010): 8 straight, 12 diagonal. A diagonal is refused when both
//!   cells beside it are walls, the same corner rule the battle uses.
//!
//! The search is A* with a Manhattan heuristic, which never overestimates because every
//! step moves one cell and costs at least 1. Ties break on position, so the same map
//! always gives the same path.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use crate::grid::{GridPos, OIL_FACTOR, PartKind, Surface, TileGrid};

/// Cost of a straight step, in quarter-points (ADR 0011): 1 AP.
pub const STEP_COST: u32 = 4;
/// Cost of a diagonal step, in quarter-points (ADR 0011): 1.5 AP.
pub const DIAGONAL_COST: u32 = 6;
/// How many times the usual cost a step onto rubble costs (rough terrain, ADR 0007).
pub const RUBBLE_FACTOR: u32 = 2;

/// A route found by `find_path`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    /// Every cell entered, in order. The start is not included; the last is the goal.
    pub steps: Vec<GridPos>,
    /// Total cost of entering every cell in `steps`.
    pub cost: u32,
}

/// Whether a unit can stand at `p`.
pub fn is_standable(grid: &TileGrid, p: GridPos) -> bool {
    grid.get(p).is_some_and(|part| {
        matches!(
            part.kind,
            PartKind::Floor | PartKind::Rubble | PartKind::Stairs
        )
    })
}

/// The cost of entering `p` on a straight step, if a unit can stand there.
pub fn entry_cost(grid: &TileGrid, p: GridPos) -> Option<u32> {
    if grid.walk_door(p) {
        return Some(STEP_COST + crate::grid::DOOR_STEP_UNITS);
    }
    let kind = grid.get(p)?.kind;
    match kind {
        PartKind::Floor | PartKind::Stairs => Some(STEP_COST * slick(grid, p)),
        PartKind::Rubble => Some(STEP_COST * RUBBLE_FACTOR),
        PartKind::Wall | PartKind::Prop => None,
    }
}

/// Oil is as slow as rubble, and no slower on top of it.
fn slick(grid: &TileGrid, p: GridPos) -> u32 {
    match grid.surface(p) {
        Some(Surface::Oil | Surface::BurningOil { .. }) => OIL_FACTOR,
        _ => 1,
    }
}

/// Whether `a` and `b` are one above the other and joined by stairs in the lower cell
/// (ADR 0007). Only stairs join levels: anything else between two stacked cells is a floor
/// or ceiling, which a unit can neither walk nor reach through.
pub fn stairs_link(grid: &TileGrid, a: GridPos, b: GridPos) -> bool {
    if a.x != b.x || a.y != b.y || a.z.abs_diff(b.z) != 1 {
        return false;
    }
    let lower = if a.z < b.z { a } else { b };
    grid.get(lower)
        .is_some_and(|part| part.kind == PartKind::Stairs)
}

/// The cost of stepping from `from` to the adjacent cell `to`, entering `to`, in
/// quarter-points. A diagonal costs `DIAGONAL_COST`, and a step onto rubble costs
/// `RUBBLE_FACTOR` times as much, straight or diagonal. A step between levels needs stairs
/// in the lower cell. `None` if the cells are not adjacent, the step changes level without
/// stairs, or `to` cannot be entered.
pub fn step_cost(grid: &TileGrid, from: GridPos, to: GridPos) -> Option<u32> {
    let base = if from.z != to.z {
        if !stairs_link(grid, from, to) {
            return None;
        }
        STEP_COST
    } else {
        match (from.x.abs_diff(to.x), from.y.abs_diff(to.y)) {
            (1, 0) | (0, 1) => STEP_COST,
            (1, 1) => DIAGONAL_COST,
            _ => return None,
        }
    };
    if grid.walk_door(to) {
        return Some(base + crate::grid::DOOR_STEP_UNITS);
    }
    let factor = match grid.get(to)?.kind {
        PartKind::Rubble => RUBBLE_FACTOR,
        PartKind::Floor | PartKind::Stairs => slick(grid, to),
        PartKind::Wall | PartKind::Prop => return None,
    };
    Some(base * factor)
}

/// A diagonal step passes between two cells. It is blocked when both of them are walls,
/// the same corner rule the battle and sight use (ADR 0011, ADR 0007).
pub fn corner_blocked(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    if from.z != to.z || from.x == to.x || from.y == to.y {
        return false;
    }
    let a = GridPos {
        x: to.x,
        y: from.y,
        z: from.z,
    };
    let b = GridPos {
        x: from.x,
        y: to.y,
        z: from.z,
    };
    let walled = |p: GridPos| grid.get(p).is_some_and(|part| part.blocks());
    walled(a) && walled(b)
}

/// The cells a unit at `p` can step to, in a fixed order, ignoring other units.
pub fn neighbours(grid: &TileGrid, p: GridPos) -> Vec<GridPos> {
    let mut out = Vec::with_capacity(10);
    let mut push = |q: Option<GridPos>| {
        if let Some(q) = q.filter(|q| is_standable(grid, *q) || grid.walk_door(*q)) {
            out.push(q);
        }
    };
    let shift = |dx: i32, dy: i32, dz: i32| -> Option<GridPos> {
        let q = GridPos {
            x: u16::try_from(i32::from(p.x) + dx).ok()?,
            y: u16::try_from(i32::from(p.y) + dy).ok()?,
            z: u8::try_from(i32::from(p.z) + dz).ok()?,
        };
        grid.in_bounds(q).then_some(q)
    };
    push(shift(0, -1, 0));
    push(shift(-1, 0, 0));
    push(shift(1, 0, 0));
    push(shift(0, 1, 0));
    push(shift(-1, -1, 0));
    push(shift(1, -1, 0));
    push(shift(-1, 1, 0));
    push(shift(1, 1, 0));
    let on_stairs = grid
        .get(p)
        .is_some_and(|part| part.kind == PartKind::Stairs);
    if on_stairs {
        push(shift(0, 0, 1));
    }
    let below = shift(0, 0, -1);
    let stairs_below = below
        .and_then(|b| grid.get(b))
        .is_some_and(|part| part.kind == PartKind::Stairs);
    if stairs_below {
        push(below);
    }
    out
}

/// The cheapest route from `from` to `to`, avoiding cells where `blocked` is true (for
/// example, cells other units stand on). `None` if `to` cannot be reached, is blocked,
/// or either end is off the map. A route from a cell to itself is empty and costs 0.
pub fn find_path(
    grid: &TileGrid,
    from: GridPos,
    to: GridPos,
    blocked: impl Fn(GridPos) -> bool,
) -> Option<Path> {
    find_path_weighted(grid, from, to, blocked, |_| 0)
}

/// `find_path`, with `extra(p)` added to the cost of entering `p`. The extra cost steers the
/// search (an enemy prefers to go round a hazard) but is not part of what a move costs:
/// `Path::cost` includes it, so callers that need AP should price the steps themselves.
pub fn find_path_weighted(
    grid: &TileGrid,
    from: GridPos,
    to: GridPos,
    blocked: impl Fn(GridPos) -> bool,
    extra: impl Fn(GridPos) -> u32,
) -> Option<Path> {
    if !grid.in_bounds(from) || !grid.in_bounds(to) {
        return None;
    }
    if from == to {
        return Some(Path {
            steps: Vec::new(),
            cost: 0,
        });
    }
    if blocked(to) || (!is_standable(grid, to) && !grid.walk_door(to)) {
        return None;
    }
    route(
        grid,
        from,
        |p| p == to,
        |p| heuristic(p, to),
        |p, q| {
            if blocked(q) {
                return None;
            }
            Some(step_cost(grid, p, q)?.saturating_add(extra(q)))
        },
    )
}

/// `search` over the steps a walker can take. All of them share the corner rule.
pub(crate) fn route(
    grid: &TileGrid,
    from: GridPos,
    arrived: impl Fn(GridPos) -> bool,
    estimate: impl Fn(GridPos) -> u32,
    cost_of: impl Fn(GridPos, GridPos) -> Option<u32>,
) -> Option<Path> {
    search(from, arrived, estimate, |p| {
        neighbours(grid, p)
            .into_iter()
            .filter(|&q| !corner_blocked(grid, p, q))
            .filter_map(|q| Some((q, cost_of(p, q)?)))
            .collect()
    })
}

/// A* for a particular cell, or Dijkstra with zero heuristic for the nearest acceptable
/// destination. `ways` lists the cells next to one, with the cost of each.
pub(crate) fn search(
    from: GridPos,
    arrived: impl Fn(GridPos) -> bool,
    estimate: impl Fn(GridPos) -> u32,
    ways: impl Fn(GridPos) -> Vec<(GridPos, u32)>,
) -> Option<Path> {
    let mut best: BTreeMap<GridPos, u32> = BTreeMap::new();
    let mut came_from: BTreeMap<GridPos, GridPos> = BTreeMap::new();
    let mut open = BinaryHeap::new();
    best.insert(from, 0);
    open.push(Reverse((estimate(from), 0u32, from)));
    while let Some(Reverse((_, cost, p))) = open.pop() {
        if best.get(&p).is_some_and(|b| *b < cost) {
            continue; // A cheaper route to `p` was already expanded.
        }
        if arrived(p) {
            return Some(Path {
                steps: rebuild(&came_from, from, p),
                cost,
            });
        }
        for (q, step) in ways(p) {
            let next = cost.saturating_add(step);
            if best.get(&q).is_none_or(|b| next < *b) {
                best.insert(q, next);
                came_from.insert(q, p);
                open.push(Reverse((next.saturating_add(estimate(q)), next, q)));
            }
        }
    }
    None
}

/// Every cell a unit at `from` can reach for at most `budget`, with the cheapest cost to
/// reach it, avoiding cells where `blocked` is true. The start itself is not included.
pub fn reachable(
    grid: &TileGrid,
    from: GridPos,
    budget: u32,
    blocked: impl Fn(GridPos) -> bool,
) -> BTreeMap<GridPos, u32> {
    let mut best: BTreeMap<GridPos, u32> = BTreeMap::new();
    if !grid.in_bounds(from) {
        return best;
    }
    let mut open = BinaryHeap::new();
    best.insert(from, 0);
    open.push(Reverse((0u32, from)));
    while let Some(Reverse((cost, p))) = open.pop() {
        if best.get(&p).is_some_and(|b| *b < cost) {
            continue;
        }
        for q in neighbours(grid, p) {
            if blocked(q) || corner_blocked(grid, p, q) {
                continue;
            }
            let Some(step) = step_cost(grid, p, q) else {
                continue;
            };
            let next = cost.saturating_add(step);
            if next <= budget && best.get(&q).is_none_or(|b| next < *b) {
                best.insert(q, next);
                open.push(Reverse((next, q)));
            }
        }
    }
    best.remove(&from);
    best
}

/// Lower bound on the cost from `a` to `b`: a diagonal covers one x and one y for
/// `DIAGONAL_COST`, so the cheapest cost per unit of distance is `DIAGONAL_COST / 2`.
/// Using Chebyshev steps (max of x and y) times that bound never overestimates.
fn heuristic(a: GridPos, b: GridPos) -> u32 {
    let dx = u32::from(a.x.abs_diff(b.x));
    let dy = u32::from(a.y.abs_diff(b.y));
    let dz = u32::from(a.z.abs_diff(b.z));
    dx.max(dy) * DIAGONAL_COST / 2 + dz * STEP_COST
}

fn rebuild(came_from: &BTreeMap<GridPos, GridPos>, from: GridPos, to: GridPos) -> Vec<GridPos> {
    let mut steps = vec![to];
    let mut at = to;
    while let Some(prev) = came_from.get(&at).copied() {
        if prev == from {
            break;
        }
        steps.push(prev);
        at = prev;
    }
    steps.reverse();
    steps
}
