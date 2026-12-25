//! An Old Garrison sapper blows up whatever an agent is hiding behind (ADR 0053).
use super::gunner::walks;
use super::*;
use crate::battle::PLACE_AP;
use crate::grid::{CHARGE_BLAST, DamageOutcome};
use crate::turn::UnitId;
use std::collections::BTreeSet;

/// The longest walk to a wall worth starting, in path cost (24 AP on open floor).
const ERRAND: u32 = 96;

/// The next order for anyone near their own side's charge, and then for whoever still has
/// one. `None` leaves the turn to the usual rules.
pub(super) fn next_order(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Command> {
    let me = battle.unit(id)?;
    if battle.in_our_blast(me, me.pos()) {
        return get_clear(grid, battle, me);
    }
    if !battle.sapping(id) || adjacent_enemy(grid, battle, id, me.side()).is_some() {
        return None;
    }
    let near = |cost: u32| cost <= ERRAND;
    let (_, at, to) = walls(grid, battle, me)
        .into_iter()
        .filter_map(|wall| {
            let (cost, to) = approach(grid, battle, me, wall)?;
            near(cost).then_some((cost, wall, to))
        })
        .min_by_key(|&(cost, wall, _)| (cost, wall))?;
    Some(match to {
        None if battle.ap_units(id) < PLACE_AP * UNITS_PER_AP => Command::EndTurn,
        None => Command::PlaceCharge { unit: id, at },
        Some(to) => Command::Move { unit: id, to },
    })
}

/// Everything worth a charge: a wall or prop that would break and catch an agent this one
/// knows about, and no bystander.
fn walls(grid: &TileGrid, battle: &Battle, me: &Unit) -> BTreeSet<GridPos> {
    // Old soldiers keep each other informed, however far apart they are.
    let patrol = battle
        .units()
        .filter(|u| u.side() == me.side() && u.kind() == me.kind() && u.down().is_none());
    let mut agents: BTreeSet<GridPos> = patrol
        .flat_map(|u| visible_enemies(grid, battle, u.id(), u.side()))
        .map(Unit::pos)
        .collect();
    // Where one was seen or heard a moment ago.
    agents.extend(battle.lead(me.id()));
    agents
        .iter()
        .filter(|&&p| crate::path::is_standable(grid, p))
        .flat_map(|&p| crate::grid::neighbours_on_level(p))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|&wall| grid.get(wall).is_some_and(|part| part.blocks()))
        .filter(|&wall| {
            let blown = grid.clone().explode(wall, CHARGE_BLAST);
            let caught = |p: GridPos| blown.blasts.iter().any(|b| b.area.contains(&p));
            blown.outcomes.iter().any(|(at, outcome)| {
                *at == wall && matches!(outcome, DamageOutcome::Destroyed { .. })
            }) && agents.iter().any(|&p| caught(p))
                && !battle.crowd().present().iter().any(|c| caught(c.pos()))
        })
        .collect()
}

/// The cost of the way to stand beside `wall`, out of reach of every agent in sight, and its
/// first step. The step is `None` for someone already there.
fn approach(
    grid: &TileGrid,
    battle: &Battle,
    me: &Unit,
    wall: GridPos,
) -> Option<(u32, Option<GridPos>)> {
    let risky = |p: GridPos| {
        visible_enemies(grid, battle, me.id(), me.side())
            .any(|agent| in_melee_reach(grid, p, agent.pos()))
    };
    if in_melee_reach(grid, me.pos(), wall) {
        return Some((0, None));
    }
    let path = crate::path::route(
        grid,
        me.pos(),
        |p| in_melee_reach(grid, p, wall) && !risky(p),
        |_| 0,
        |p, q| {
            let free = battle.grid_free(q) && !is_hazard(grid, battle, me, q);
            free.then(|| battle.movement_cost(grid, me.id(), p, q))?
                .map(u32::from)
        },
    )?;
    Some((path.cost, Some(*path.steps.first()?)))
}

/// The first step of the shortest way out of the blast. With no way out, the usual rules.
fn get_clear(grid: &TileGrid, battle: &Battle, me: &Unit) -> Option<Command> {
    let paths = walks(grid, battle, me, battle.ap_units(me.id()));
    let (_, mut to) = paths
        .iter()
        .filter(|(p, _)| !battle.in_our_blast(me, **p))
        .map(|(p, (cost, _))| (*cost, *p))
        .min()?;
    while let Some((_, Some(from))) = paths.get(&to) {
        if *from == me.pos() {
            return Some(Command::Move { unit: me.id(), to });
        }
        to = *from;
    }
    None
}
