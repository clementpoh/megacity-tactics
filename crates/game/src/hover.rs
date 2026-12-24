//! The hover preview (docs/design/interface/tactical-ux.md): what the hovered cell would do if clicked. It is a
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
    let Some((steps, scratch, _)) = after_walk(grid, battle, cell) else {
        return HoverPreview::Unreachable;
    };
    let Some(actor) = battle.active() else {
        return HoverPreview::Unreachable;
    };
    HoverPreview::Move {
        steps,
        ap_left: scratch.ap(actor),
    }
}

/// Use the actual click sequence, including its final facing, quarter AP and
/// possible turn boundary. Discard the scratch state after reading the preview.
pub(crate) fn after_walk(
    grid: &TileGrid,
    battle: &Battle,
    cell: GridPos,
) -> Option<(Vec<GridPos>, Battle, TileGrid)> {
    let commands = crate::battle_input::commands_for_click(grid, battle, cell);
    if commands.is_empty() {
        return None;
    }
    let actor = battle.active()?;
    let mut scratch = battle.clone();
    let mut grid_copy = grid.clone();
    let mut steps = Vec::new();
    for command in commands {
        let Command::Move { to, .. } = command else {
            return None;
        };
        if !scratch.same_turn(battle.round_number(), actor) {
            return None;
        }
        // A Guard shot may miss, and a guard out of sight must not show here, so the walk is
        // previewed as if every such shot missed. The warning on the route is separate.
        scratch
            .apply_with_hit(&mut grid_copy, command, false)
            .ok()?;
        steps.push(to);
    }
    Some((steps, scratch, grid_copy))
}
