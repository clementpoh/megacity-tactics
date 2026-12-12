//! Fog of war and enemy sight (ADR 0013, provisional).
//!
//! A unit sees a cell when the cell is within `SIGHT_RADIUS` steps on the same level (the
//! greater of the x and y distance, so a diagonal counts as one step) and the sight line is
//! clear (`los::has_line_of_sight`, ADR 0007 and ADR 0010). The squad's view is the union of
//! its units' views. Civilians witness by the same rule (ADR 0008, review). Visibility is derived from positions and walls, so it is not part of
//! the replay state and never changes the state hash.

use std::collections::BTreeSet;

use crate::battle::{Battle, Side};
use crate::grid::{GridPos, TileGrid};
use crate::los::has_line_of_sight;

/// How far anyone sees, in steps: squad, enemies and civilians alike (ADR 0013,
/// provisional; 8 for the first playtest).
pub const SIGHT_RADIUS: u16 = 8;

/// Whether a unit standing at `from` sees the cell `to`.
pub fn sees(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    from.z == to.z
        && from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) <= SIGHT_RADIUS
        && has_line_of_sight(grid, from, to)
}

/// Every cell the squad can see: the union of what each living squad unit sees.
pub fn squad_view(grid: &TileGrid, battle: &Battle) -> BTreeSet<GridPos> {
    let mut seen = BTreeSet::new();
    let squad: Vec<GridPos> = battle
        .unit_ids()
        .into_iter()
        .filter_map(|id| battle.unit(id))
        .filter(|u| u.side() == Side::Squad)
        .map(|u| u.pos())
        .collect();
    for origin in squad {
        for (cell, _) in grid.iter() {
            if sees(grid, origin, cell) {
                seen.insert(cell);
            }
        }
    }
    seen
}
