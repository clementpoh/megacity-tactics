//! The way a Borer goes (ADR 0059): whichever is quickest once the biting is counted, so it
//! uses an open door beside it and comes through the wall when the door is far.
use super::*;
use crate::battle::DIG_DAMAGE;
use crate::path::{Path, RUBBLE_FACTOR, STEP_COST, corner_blocked, is_standable, search};

const BITE: u32 = ATTACK_AP as u32 * UNITS_PER_AP as u32;

/// The next bite or step toward `goal`, or `None` if there is no AP for it or no way there.
pub(super) fn route(
    grid: &TileGrid,
    battle: &Battle,
    actor: &Unit,
    goal: GridPos,
    pursue: bool,
) -> Option<Command> {
    let (unit, from) = (actor.id(), actor.pos());
    let to = *way(grid, battle, actor, goal, pursue)?.steps.first()?;
    let order = if to.z < from.z && !crate::path::stairs_link(grid, from, to) {
        Command::AttackPart { unit, at: from }
    } else if closed(grid, to) {
        Command::AttackPart { unit, at: to }
    } else {
        Command::Move { unit, to }
    };
    battle.check(grid, order).ok().map(|()| order)
}

fn way(
    grid: &TileGrid,
    battle: &Battle,
    actor: &Unit,
    goal: GridPos,
    pursue: bool,
) -> Option<Path> {
    search(
        actor.pos(),
        |p| p == goal || (pursue && in_melee_reach(grid, p, goal)),
        |_| 0,
        |p| {
            let mut ways: Vec<(GridPos, u32)> = crate::path::neighbours(grid, p)
                .into_iter()
                .filter(|&q| !corner_blocked(grid, p, q) && free(battle, actor, q))
                .filter_map(|q| {
                    let cost = u32::from(battle.movement_cost(grid, actor.id(), p, q)?);
                    let detour = if is_hazard(grid, battle, actor, q) {
                        HAZARD_DETOUR
                    } else {
                        0
                    };
                    Some((q, cost + detour))
                })
                .collect();
            if !pursue {
                return ways;
            }
            ways.extend(
                crate::grid::neighbours_on_level(p)
                    .filter(|&q| closed(grid, q) && free(battle, actor, q))
                    .map(|q| (q, bites(grid, q) + STEP_COST * RUBBLE_FACTOR)),
            );
            let below = p.z.checked_sub(1).map(|z| GridPos { z, ..p });
            ways.extend(
                below
                    .filter(|&q| grid.breaks_through(p) && is_standable(grid, q))
                    .map(|q| (q, bites(grid, p))),
            );
            ways
        },
    )
}

fn free(battle: &Battle, actor: &Unit, p: GridPos) -> bool {
    battle.grid_free(p) && !battle.bars(actor, p)
}

/// A wall or prop it can bite through. A door that opens for anyone is not one.
fn closed(grid: &TileGrid, p: GridPos) -> bool {
    grid.targetable(p) && !grid.walk_door(p) && grid.get(p).is_some_and(|part| part.blocks())
}

fn bites(grid: &TileGrid, p: GridPos) -> u32 {
    grid.get(p)
        .map_or(0, |part| u32::from(part.hp.div_ceil(DIG_DAMAGE)) * BITE)
}
