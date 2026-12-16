//! What a click on a grid cell means for the active squad unit.
//!
//! This is the pure half of battle input: no window, no Bevy types. The other half turns
//! the cursor into a cell. Keeping them apart lets the rule be tested headless.

use sim::battle::{Battle, Command, Side, in_melee_reach};
use sim::grid::{GridPos, TileGrid};

/// The single command a click on `cell` issues for the active unit, or `None` if the
/// click is not a one-command action. Only squad units take clicks; enemies act through
/// the AI.
///
/// - An enemy within melee reach (an orthogonal neighbour, or a diagonal one past an open
///   corner, ADR 0011): attack it.
/// - A wall or prop within melee reach: attack it (it may carry a city system).
/// - An orthogonal neighbour with a civilian: tell them to evacuate.
/// - An adjacent empty cell on the map: move there.
/// - Anything else (far cells, friendly units, off the map, an enemy's turn): nothing.
///   `commands_for_click` turns a far click into a walk.
pub fn command_for_click(grid: &TileGrid, battle: &Battle, cell: GridPos) -> Option<Command> {
    let me = battle.unit(battle.active()?)?;
    if me.side() != Side::Squad || !grid.in_bounds(cell) {
        return None;
    }
    // A click on an enemy the unit can shoot, but cannot reach in melee, fires its gun
    // (ADR 0023). Melee is checked first: next to an enemy the sure option stays melee.
    if !in_melee_reach(grid, me.pos(), cell) {
        return shot_at(grid, battle, me, cell);
    }
    let orthogonal = distance(me.pos(), cell) == 1;
    let occupant = battle
        .unit_ids()
        .into_iter()
        .filter_map(|id| battle.unit(id))
        .find(|u| u.pos() == cell);
    if let Some(u) = occupant {
        return (u.side() != me.side()).then_some(Command::Attack {
            unit: me.id(),
            target: u.id(),
        });
    }
    if let Some(c) = battle.crowd().present().iter().find(|c| c.pos() == cell) {
        // Evacuation orders still need an orthogonal neighbour.
        return orthogonal.then_some(Command::Evacuate {
            unit: me.id(),
            civilian: c.id(),
        });
    }
    if grid.get(cell).is_some_and(|part| part.blocks()) {
        return Some(Command::AttackPart {
            unit: me.id(),
            at: cell,
        });
    }
    Some(Command::Move {
        unit: me.id(),
        to: cell,
    })
}

/// The shot a click on `cell` means for an armed unit: the enemy standing there, if the unit
/// can see it and it is within the weapon's range. Anything else is not a shot.
fn shot_at(
    grid: &TileGrid,
    battle: &Battle,
    me: &sim::battle::Unit,
    cell: GridPos,
) -> Option<Command> {
    let weapon = me.weapon()?;
    let target = battle
        .unit_ids()
        .into_iter()
        .filter_map(|id| battle.unit(id))
        .find(|u| u.pos() == cell && u.side() != me.side())?;
    let range = me.pos().x.abs_diff(cell.x).max(me.pos().y.abs_diff(cell.y));
    if range > weapon.max_range || !sim::fog::sees_from_facing(grid, me.pos(), cell, me.facing()) {
        return None;
    }
    let shot = Command::Shoot {
        unit: me.id(),
        target: target.id(),
    };
    // Ask the battle, which runs the same checks `apply` does: AP, knockdown, range and
    // sight. A click offers only a shot the battle would accept, so it can never send one
    // that comes back refused.
    battle.check(grid, shot).is_ok().then_some(shot)
}

/// Every command a click on `cell` issues, in order: the single command from
/// `command_for_click` if there is one, otherwise one `Move` per step of the cheapest
/// route to a cell in the unit's reach (`Battle::route`). Empty if the click means
/// nothing.
pub fn commands_for_click(grid: &TileGrid, battle: &Battle, cell: GridPos) -> Vec<Command> {
    if let Some(c) = command_for_click(grid, battle, cell) {
        return vec![c];
    }
    let Some(me) = battle.active().and_then(|id| battle.unit(id)) else {
        return Vec::new();
    };
    if me.side() != Side::Squad {
        return Vec::new();
    }
    battle
        .route(grid, cell)
        .unwrap_or_default()
        .into_iter()
        .map(|to| Command::Move { unit: me.id(), to })
        .collect()
}

fn distance(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) + u16::from(a.z.abs_diff(b.z))
}
