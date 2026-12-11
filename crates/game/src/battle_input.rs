//! What a click on a grid cell means for the active squad unit.
//!
//! This is the pure half of battle input: no window, no Bevy types. The other half turns
//! the cursor into a cell. Keeping them apart lets the rule be tested headless.

use sim::battle::{Battle, Command, Side};
use sim::grid::{GridPos, TileGrid};

/// The command a click on `cell` issues for the active unit, or `None` if the click
/// means nothing. Only squad units take clicks; enemies act through the AI.
///
/// - An adjacent cell with an enemy: attack it.
/// - An adjacent empty cell on the map: move there.
/// - Anything else (far cells, friendly units, off the map, an enemy's turn): nothing.
pub fn command_for_click(grid: &TileGrid, battle: &Battle, cell: GridPos) -> Option<Command> {
    let me = battle.unit(battle.active()?)?;
    if me.side() != Side::Squad || !grid.in_bounds(cell) {
        return None;
    }
    if distance(me.pos(), cell) != 1 {
        return None;
    }
    let occupant = battle
        .unit_ids()
        .into_iter()
        .filter_map(|id| battle.unit(id))
        .find(|u| u.pos() == cell);
    match occupant {
        Some(u) if u.side() != me.side() => Some(Command::Attack {
            unit: me.id(),
            target: u.id(),
        }),
        Some(_) => None,
        None => Some(Command::Move {
            unit: me.id(),
            to: cell,
        }),
    }
}

fn distance(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) + u16::from(a.z.abs_diff(b.z))
}
