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
//! - Props and rubble do not block sight within a level. Directional cover is
//!   computed separately by ranged.
//! - Steam acts like smoke (ADR 0010): a line through any cell with steam is blocked,
//!   the two end cells included, so a unit standing in steam neither sees out nor is
//!   seen. Units in neighbouring cells on one level still see each other.
//!
//! Visibility is symmetric by construction: the line is always traced from the lower
//! of the two positions, so `a` sees `b` exactly when `b` sees `a`.

use crate::grid::{Cloud, GridPos, PartKind, Surface, TileGrid};

/// Sub-cell units per cell edge, and per level of height.
pub const CELL: i64 = 12;
/// Eye height above the base of a unit's level, in sub-cell units.
pub const EYE: i64 = 8;

type Point = [i64; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstruction {
    OutsideMap,
    Wall(GridPos),
    Corner(GridPos, GridPos),
    Deck(GridPos),
    Steam(GridPos),
    /// The smoke over burning oil (ADR 0010).
    Smoke(GridPos),
}

/// Whether a unit at `from` can see a unit at `to`. False if either is off the map.
pub fn has_line_of_sight(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    trace(grid, from, to).is_ok()
}

/// Visit the same rounded samples in either direction, reporting the first
/// obstruction from the viewer. Keep corner and deck tests in canonical order.
pub fn trace(grid: &TileGrid, from: GridPos, to: GridPos) -> Result<(), Obstruction> {
    trace_through(grid, from, to, |_| false)
}

/// The path of a bullet: like `trace`, but steam and smoke hide a target without stopping a shot.
pub fn trace_shot(grid: &TileGrid, from: GridPos, to: GridPos) -> Result<(), Obstruction> {
    trace_through(grid, from, to, |_| true)
}

/// The path of a shot from the Garrison rifle: like `trace_shot`, through one tile of wall.
pub(crate) fn trace_boring(grid: &TileGrid, from: GridPos, to: GridPos) -> Result<(), Obstruction> {
    let mut spent = false;
    walk(grid, from, to, |at| {
        let shut = grid.screened(at) || grid.get(at).is_some_and(|p| p.kind == PartKind::Wall);
        if at != to && shut && std::mem::replace(&mut spent, true) {
            return Err(Obstruction::Wall(at));
        }
        Ok(())
    })
}

pub(crate) fn trace_through(
    grid: &TileGrid,
    from: GridPos,
    to: GridPos,
    ignore_haze: impl Fn(Obstruction) -> bool,
) -> Result<(), Obstruction> {
    let clear = from.z == to.z && from.x.abs_diff(to.x).saturating_add(from.y.abs_diff(to.y)) == 1;
    if let Some(haze) = haze(grid, from).filter(|&o| !clear && !ignore_haze(o)) {
        return Err(haze);
    }
    walk(grid, from, to, |at| {
        if at != to && (grid.screened(at) || grid.get(at).is_some_and(|p| p.kind == PartKind::Wall))
        {
            return Err(Obstruction::Wall(at));
        }
        if let Some(haze) = haze(grid, at).filter(|&o| !clear && !ignore_haze(o)) {
            return Err(haze);
        }
        Ok(())
    })
}

/// Traverse in viewer order. Sight and stray impacts share sealed corners,
/// vertical crossings and rounding. The caller decides what stops each ray.
pub(crate) fn walk<E: From<Obstruction>>(
    grid: &TileGrid,
    from: GridPos,
    to: GridPos,
    mut visit: impl FnMut(GridPos) -> Result<(), E>,
) -> Result<(), E> {
    if !grid.in_bounds(from) || !grid.in_bounds(to) {
        return Err(Obstruction::OutsideMap.into());
    }
    let (a, b) = if from <= to { (from, to) } else { (to, from) };
    let start = eye(a);
    let end = eye(b);
    let delta = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let steps = delta.iter().map(|d| d.abs()).max().unwrap_or(0);
    let mut prev = cell_of(eye(from));
    for step in 1..=steps {
        let i = if from == a { step } else { steps - step };
        let point = [
            start[0] + div_round(delta[0] * i, steps),
            start[1] + div_round(delta[1] * i, steps),
            start[2] + div_round(delta[2] * i, steps),
        ];
        let next = cell_of(point);
        if next == prev {
            continue;
        }
        if from == a {
            check_crossing(grid, prev, next)?;
        } else {
            check_crossing(grid, next, prev)?;
        }
        let at = grid_pos(next).ok_or(Obstruction::OutsideMap)?;
        visit(at)?;
        prev = next;
    }
    Ok(())
}

fn check_crossing(grid: &TileGrid, prev: Point, next: Point) -> Result<(), Obstruction> {
    // Diagonal slip between two cells on the same level: sealed if both are walls.
    if prev[0] != next[0] && prev[1] != next[1] {
        let side_a = [prev[0], next[1], prev[2]];
        let side_b = [next[0], prev[1], prev[2]];
        if is_kind(grid, side_a, PartKind::Wall) && is_kind(grid, side_b, PartKind::Wall) {
            return Err(Obstruction::Corner(
                grid_pos(side_a).ok_or(Obstruction::OutsideMap)?,
                grid_pos(side_b).ok_or(Obstruction::OutsideMap)?,
            ));
        }
    }
    // Crossing a level boundary: the base of the upper cell. When the line also moves
    // sideways in the same step, the crossing point is on the edge between two columns,
    // so either column's base blocks it.
    if prev[2] != next[2] {
        let upper = prev[2].max(next[2]);
        let columns = [[prev[0], prev[1], upper], [next[0], next[1], upper]];
        if let Some(cell) = columns
            .into_iter()
            .find(|c| blocks_between_levels(grid, *c))
        {
            return Err(Obstruction::Deck(
                grid_pos(cell).ok_or(Obstruction::OutsideMap)?,
            ));
        }
    }
    Ok(())
}

/// What hides a cell from everyone who is not beside it.
fn haze(grid: &TileGrid, p: GridPos) -> Option<Obstruction> {
    if matches!(grid.cloud(p), Some(Cloud::Steam { .. })) {
        Some(Obstruction::Steam(p))
    } else if matches!(grid.surface(p), Some(Surface::BurningOil { .. })) {
        Some(Obstruction::Smoke(p))
    } else {
        None
    }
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
