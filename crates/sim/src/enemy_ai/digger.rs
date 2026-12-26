//! The way a Borer goes (ADR 0059): whichever is quickest once the biting is counted, so it
//! uses an open door beside it and comes through the wall when the door is far.
use super::*;
use crate::battle::DIG_DAMAGE;
use crate::equipment::HAMMER_DAMAGE;
use crate::path::{Path, RUBBLE_FACTOR, STEP_COST, corner_blocked, is_standable, search};

/// What somebody breaks through with, and how much way round they would walk to save a blow.
#[derive(Clone, Copy)]
pub(super) struct Tool {
    damage: u16,
    worth: u32,
}

/// Counted at its AP, so a Borer takes whichever way is quickest.
const TEETH: Tool = Tool {
    damage: DIG_DAMAGE,
    worth: ATTACK_AP as u32 * UNITS_PER_AP as u32,
};

/// Counted as one step, so a hammer takes whichever way is shortest. Whoever has one came to
/// use it.
pub(super) const HAMMER: Tool = Tool {
    damage: HAMMER_DAMAGE,
    worth: STEP_COST,
};

/// The next bite or step toward `goal`, or `None` if there is no AP for it or no way there.
pub(super) fn route(
    grid: &TileGrid,
    battle: &Battle,
    actor: &Unit,
    goal: GridPos,
    pursue: bool,
) -> Option<Command> {
    let (unit, from) = (actor.id(), actor.pos());
    let tool = pursue.then_some(TEETH);
    let to = *way(grid, battle, actor, goal, tool)?.steps.first()?;
    let order = if to.z < from.z && !crate::path::stairs_link(grid, from, to) {
        Command::AttackPart { unit, at: from }
    } else if closed(grid, to) {
        Command::AttackPart { unit, at: to }
    } else {
        Command::Move { unit, to }
    };
    battle.check(grid, order).ok().map(|()| order)
}

/// The best way to `goal`, breaking walls and props with this tool. Without one it only walks.
/// Nobody but a Borer goes through a floor.
pub(super) fn way(
    grid: &TileGrid,
    battle: &Battle,
    actor: &Unit,
    goal: GridPos,
    tool: Option<Tool>,
) -> Option<Path> {
    let digs = actor.kind() == UnitKind::Borer;
    search(
        actor.pos(),
        |p| p == goal || (tool.is_some() && in_melee_reach(grid, p, goal)),
        |_| 0,
        |p| {
            let mut ways: Vec<(GridPos, u32)> = crate::path::neighbours(grid, p)
                .into_iter()
                .filter(|&q| !corner_blocked(grid, p, q) && free(battle, actor, q))
                .filter_map(|q| {
                    let cost = u32::from(battle.movement_cost(grid, actor.id(), p, q)?);
                    Some((q, cost + detour(grid, battle, actor, q)))
                })
                .collect();
            let Some(tool) = tool else {
                return ways;
            };
            ways.extend(
                crate::grid::neighbours_on_level(p)
                    .filter(|&q| closed(grid, q) && free(battle, actor, q))
                    .filter(|&q| digs || grid.get(q).is_some_and(|part| part.embedded.is_none()))
                    .map(|q| (q, blows(grid, q, tool) + STEP_COST * RUBBLE_FACTOR)),
            );
            let below = p.z.checked_sub(1).map(|z| GridPos { z, ..p });
            ways.extend(
                below
                    .filter(|&q| digs && grid.breaks_through(p) && is_standable(grid, q))
                    .map(|q| (q, blows(grid, p, tool))),
            );
            ways
        },
    )
}

fn free(battle: &Battle, actor: &Unit, p: GridPos) -> bool {
    battle.grid_free(p) && !battle.bars(actor, p)
}

/// A wall or prop it can bite through. A door that opens for anyone is not one.
pub(super) fn closed(grid: &TileGrid, p: GridPos) -> bool {
    grid.targetable(p) && !grid.walk_door(p) && grid.get(p).is_some_and(|part| part.blocks())
}

fn blows(grid: &TileGrid, p: GridPos, tool: Tool) -> u32 {
    grid.get(p).map_or(0, |part| {
        u32::from(part.hp.div_ceil(tool.damage)) * tool.worth
    })
}
