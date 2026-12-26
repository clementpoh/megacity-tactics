//! The turn of a Murmuration (ADR 0061): peck whoever is in reach, or fly to the nearest agent,
//! wherever the walls are. It leaves the neighbourhood of a fire before anything else.
use super::*;
use crate::battle::{SWOOP_AP, SWOOP_LEVEL, SWOOP_RANGE, flight, near_fire};

pub(super) fn plan(mut draft: Draft) -> Vec<Command> {
    while let Some(order) = next(&draft.board, &draft.work, draft.id) {
        if draft.take(order).is_none() || matches!(order, Command::Attack { .. }) {
            break;
        }
    }
    draft.finish()
}

fn next(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Command> {
    let flock = battle.unit(id)?;
    let here = flock.pos();
    let frightened = near_fire(grid, here);
    if !frightened && let Some(target) = adjacent_enemy(grid, battle, id) {
        return Some(Command::Attack { unit: id, target });
    }
    if battle.ap_units(id) < u16::from(SWOOP_AP) * UNITS_PER_AP {
        return None;
    }
    let goal = nearest_enemy(grid, battle, id)
        .or_else(|| battle.lead(id))
        .or_else(|| battle.patrol_of(id)?.target());
    // In reach of the goal first, then as near to it as the flight goes.
    let rank = |p: GridPos| {
        let goal = goal.unwrap_or(here);
        let beside = p == goal || in_melee_reach(grid, p, goal);
        (!beside, flight(p, goal), flight(here, p), p)
    };
    let (_, to) = landings(here)
        .filter(|&p| battle.can_land(grid, flock, p).is_ok())
        .map(|p| (rank(p), p))
        .min()?;
    let gains = |(beside, left, ..): (bool, u16, u16, GridPos)| (beside, left);
    (frightened || (goal.is_some() && gains(rank(to)) < gains(rank(here))))
        .then_some(Command::Swoop { unit: id, to })
}

/// Every tile inside the range of one flight.
fn landings(from: GridPos) -> impl Iterator<Item = GridPos> {
    let span = |v: u16| v.saturating_sub(SWOOP_RANGE)..=v.saturating_add(SWOOP_RANGE);
    let levels = u8::try_from(SWOOP_RANGE / SWOOP_LEVEL).unwrap_or(u8::MAX);
    (from.z.saturating_sub(levels)..=from.z.saturating_add(levels)).flat_map(move |z| {
        span(from.y).flat_map(move |y| span(from.x).map(move |x| GridPos { x, y, z }))
    })
}
