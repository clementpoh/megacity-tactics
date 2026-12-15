//! The hover preview (docs/design/ux.md): what the hovered cell would do if clicked. It is a
//! pure function of the battle, built from the sim's own `route` and `check`, so it cannot
//! disagree with the click. Presentation only; it never changes the battle.

use sim::battle::{Battle, Command};
use sim::grid::{GridPos, TileGrid};

/// What a click on a hovered cell would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoverPreview {
    /// A move: the steps the unit would take, ending on the hovered cell, and the AP left.
    Move { steps: Vec<GridPos>, ap_left: u8 },
    /// Not a cell the unit can reach this turn.
    Unreachable,
}

/// The preview for the hovered `cell`. A move is previewed only when the sim accepts every
/// step of its route, so the preview agrees with `Battle::check` cell for cell.
pub fn preview_for_cell(grid: &TileGrid, battle: &Battle, cell: GridPos) -> HoverPreview {
    let Some(steps) = battle.route(grid, cell) else {
        return HoverPreview::Unreachable;
    };
    // Each step must be one the sim accepts in turn, from the state after the previous step.
    let Some(actor) = battle.active() else {
        return HoverPreview::Unreachable;
    };
    let mut scratch = battle.clone();
    let mut grid_copy = grid.clone();
    for step in &steps {
        let command = Command::Move {
            unit: actor,
            to: *step,
        };
        if scratch.apply(&mut grid_copy, command).is_err() {
            return HoverPreview::Unreachable;
        }
    }
    let ap_left = scratch.ap(actor);
    HoverPreview::Move { steps, ap_left }
}
