//! Movement on the tile grid: which cells a unit can stand on, which steps it can take,
//! and the cheapest route between two cells (provisional rules, ADR 0007).
//!
//! - A unit can stand on a floor, rubble or stairs. Walls and props fill their cell,
//!   and an empty cell is open air.
//! - A step goes to one of the four neighbours on the same level, or straight up from
//!   stairs to the cell above, or straight down onto stairs from the cell above them.
//! - Entering a cell costs `STEP_COST`, or `RUBBLE_COST` for rubble (rough terrain).
//!
//! The search is A* with a Manhattan heuristic, which never overestimates because every
//! step moves one cell and costs at least 1. Ties break on position, so the same map
//! always gives the same path.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use crate::grid::{GridPos, PartKind, TileGrid};

/// Cost of entering an ordinary cell.
pub const STEP_COST: u32 = 1;
/// Cost of entering rubble.
pub const RUBBLE_COST: u32 = 2;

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

/// The cost of entering `p`, if a unit can stand there.
pub fn entry_cost(grid: &TileGrid, p: GridPos) -> Option<u32> {
    let kind = grid.get(p)?.kind;
    match kind {
        PartKind::Floor | PartKind::Stairs => Some(STEP_COST),
        PartKind::Rubble => Some(RUBBLE_COST),
        PartKind::Wall | PartKind::Prop => None,
    }
}

/// The cells a unit at `p` can step to, in a fixed order, ignoring other units.
pub fn neighbours(grid: &TileGrid, p: GridPos) -> Vec<GridPos> {
    let mut out = Vec::with_capacity(6);
    let mut push = |q: Option<GridPos>| {
        if let Some(q) = q.filter(|q| is_standable(grid, *q)) {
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
    if !grid.in_bounds(from) || !grid.in_bounds(to) {
        return None;
    }
    if from == to {
        return Some(Path {
            steps: Vec::new(),
            cost: 0,
        });
    }
    if blocked(to) || !is_standable(grid, to) {
        return None;
    }
    let mut best: BTreeMap<GridPos, u32> = BTreeMap::new();
    let mut came_from: BTreeMap<GridPos, GridPos> = BTreeMap::new();
    let mut open = BinaryHeap::new();
    best.insert(from, 0);
    open.push(Reverse((heuristic(from, to), 0u32, from)));
    while let Some(Reverse((_, cost, p))) = open.pop() {
        if best.get(&p).is_some_and(|b| *b < cost) {
            continue; // A cheaper route to `p` was already expanded.
        }
        if p == to {
            return Some(Path {
                steps: rebuild(&came_from, from, to),
                cost,
            });
        }
        for q in neighbours(grid, p) {
            if blocked(q) {
                continue;
            }
            let Some(step) = entry_cost(grid, q) else {
                continue;
            };
            let next = cost.saturating_add(step);
            if best.get(&q).is_none_or(|b| next < *b) {
                best.insert(q, next);
                came_from.insert(q, p);
                open.push(Reverse((next.saturating_add(heuristic(q, to)), next, q)));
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
            if blocked(q) {
                continue;
            }
            let Some(step) = entry_cost(grid, q) else {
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

fn heuristic(a: GridPos, b: GridPos) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y)) + u32::from(a.z.abs_diff(b.z))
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
