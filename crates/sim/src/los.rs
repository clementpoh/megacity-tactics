//! Line of sight on the tile grid (provisional rules, ADR 0007).
//!
//! A sight line runs from one unit's eye to the other's, both at `EYE` above their
//! level's base and centred in their cells. It is traced in integer sub-cell units, so
//! the result is exact and the same on every machine.
//!
//! - A wall in any cell the line passes through blocks it. The two end cells are not
//!   checked, so a unit's own cell never blocks its view.
//! - A line that slips diagonally between two cells is blocked only if both are walls,
//!   so two walls meeting at a corner seal it.
//! - A line that crosses between levels passes through the base of the upper cell. A
//!   floor, wall or prop there blocks it; stairs and rubble (a destroyed floor is a
//!   hole) do not.
//! - Props and rubble do not block sight within a level. They are cover, which comes
//!   later.
//! - Steam acts like smoke (ADR 0010): a line through any cell with steam is blocked,
//!   the two end cells included, so a unit standing in steam neither sees out nor is
//!   seen. Units in neighbouring cells on one level still see each other.
//!
//! Visibility is symmetric by construction: the line is always traced from the lower
//! of the two positions, so `a` sees `b` exactly when `b` sees `a`.

use crate::grid::{Cloud, GridPos, PartKind, TileGrid};

/// Sub-cell units per cell edge, and per level of height.
pub const CELL: i64 = 12;
/// Eye height above the base of a unit's level, in sub-cell units.
pub const EYE: i64 = 8;

type Point = [i64; 3];

/// Whether a unit at `from` can see a unit at `to`. False if either is off the map.
pub fn has_line_of_sight(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    if !grid.in_bounds(from) || !grid.in_bounds(to) {
        return false;
    }
    let (a, b) = if from <= to { (from, to) } else { (to, from) };
    let neighbours = a.z == b.z && a.x.abs_diff(b.x) + a.y.abs_diff(b.y) == 1;
    let start = eye(a);
    let end = eye(b);
    if !neighbours && has_steam(grid, cell_of(start)) {
        return false;
    }
    let delta = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let steps = delta.iter().map(|d| d.abs()).max().unwrap_or(0);
    let mut prev = cell_of(start);
    for i in 1..=steps {
        let point = [
            start[0] + div_round(delta[0] * i, steps),
            start[1] + div_round(delta[1] * i, steps),
            start[2] + div_round(delta[2] * i, steps),
        ];
        let next = cell_of(point);
        if next == prev {
            continue;
        }
        if !step_is_clear(grid, prev, next, cell_of(end)) {
            return false;
        }
        if !neighbours && has_steam(grid, next) {
            return false;
        }
        prev = next;
    }
    true
}

/// Whether the line may pass from cell `prev` into the neighbouring cell `next`. Each
/// coordinate differs by at most one, because the trace moves one sub-cell unit at a time
/// along its longest axis.
fn step_is_clear(grid: &TileGrid, prev: Point, next: Point, end: Point) -> bool {
    if next != end && is_kind(grid, next, PartKind::Wall) {
        return false;
    }
    // Diagonal slip between two cells on the same level: sealed if both are walls.
    if prev[0] != next[0] && prev[1] != next[1] {
        let side_a = [prev[0], next[1], prev[2]];
        let side_b = [next[0], prev[1], prev[2]];
        if is_kind(grid, side_a, PartKind::Wall) && is_kind(grid, side_b, PartKind::Wall) {
            return false;
        }
    }
    // Crossing a level boundary: the base of the upper cell. When the line also moves
    // sideways in the same step, the crossing point is on the edge between two columns,
    // so either column's base blocks it.
    if prev[2] != next[2] {
        let upper = prev[2].max(next[2]);
        let columns = [[prev[0], prev[1], upper], [next[0], next[1], upper]];
        if columns.iter().any(|c| blocks_between_levels(grid, *c)) {
            return false;
        }
    }
    true
}

fn has_steam(grid: &TileGrid, cell: Point) -> bool {
    let Some(p) = grid_pos(cell) else {
        return false;
    };
    matches!(grid.cloud(p), Some(Cloud::Steam { .. }))
}

fn grid_pos(cell: Point) -> Option<GridPos> {
    Some(GridPos {
        x: u16::try_from(cell[0]).ok()?,
        y: u16::try_from(cell[1]).ok()?,
        z: u8::try_from(cell[2]).ok()?,
    })
}

fn blocks_between_levels(grid: &TileGrid, cell: Point) -> bool {
    part_kind(grid, cell)
        .is_some_and(|k| matches!(k, PartKind::Floor | PartKind::Wall | PartKind::Prop))
}

fn is_kind(grid: &TileGrid, cell: Point, kind: PartKind) -> bool {
    part_kind(grid, cell) == Some(kind)
}

fn part_kind(grid: &TileGrid, cell: Point) -> Option<PartKind> {
    grid.get(grid_pos(cell)?).map(|part| part.kind)
}

fn eye(p: GridPos) -> Point {
    [
        i64::from(p.x) * CELL + CELL / 2,
        i64::from(p.y) * CELL + CELL / 2,
        i64::from(p.z) * CELL + EYE,
    ]
}

fn cell_of(point: Point) -> Point {
    [
        point[0].div_euclid(CELL),
        point[1].div_euclid(CELL),
        point[2].div_euclid(CELL),
    ]
}

/// `num / den` rounded to the nearest integer, halves rounding up. `den` is positive.
fn div_round(num: i64, den: i64) -> i64 {
    (2 * num + den).div_euclid(2 * den)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_is_to_nearest() {
        assert_eq!(div_round(5, 2), 3);
        assert_eq!(div_round(-5, 2), -2);
        assert_eq!(div_round(7, 3), 2);
        assert_eq!(div_round(-7, 3), -2);
        assert_eq!(div_round(0, 9), 0);
    }
}
