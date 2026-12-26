//! Armed people fight from cover (ADR 0003, amended 2026-12-23). Creatures have no gun
//! and never come here, so they keep charging.
use super::*;
use crate::battle::TURN_UNITS;
use crate::fog::{Facing, in_front_arc};
use crate::ranged::{Cover, ShotMode, chance_from, cover_against, sight, terrain_chance};
use std::collections::{BTreeMap, BinaryHeap};

/// The lowest chance worth a bullet. Below this it looks for another position.
pub const MIN_SHOT: u8 = 20;

/// Points of aim or cover that a quarter-point of AP must buy, so a small gain is not worth
/// giving up a shot for.
const STEP_WORTH: i32 = 2;
/// What being close enough for a shotgun's full force is worth, on the same scale.
const CLOSE_WORTH: i32 = 40;

/// The rest of this turn for an armed enemy who can see a target: at most one walk to a
/// better position, a turn to face, then as many shots as the AP allows. An empty list
/// holds the position. `None` leaves the turn to the ordinary approach, because it is
/// unarmed, sees nobody, has someone in reach, or has nowhere in range to shoot from.
///
/// A position is worth its hit chance plus the cover it gives against the most exposed
/// angle, less the AP to reach it. So a point of cover counts as much as a point of aim,
/// and an enemy already behind something good stays there.
pub(super) fn orders(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Vec<Command>> {
    let me = battle.unit(id)?;
    let mut weapon = me.weapon()?;
    weapon.accuracy = weapon.accuracy.saturating_sub(me.aim_penalty());
    if adjacent_enemy(grid, battle, id).is_some() {
        return None;
    }
    let targets: Vec<&Unit> = visible_enemies(grid, battle, id).collect();
    let shot = ShotMode::Standard.ap_units(weapon);
    let budget = battle.ap_units(id);
    let mut best: Option<(i32, GridPos, UnitId, GridPos)> = None;
    // A Window has no idea what cover is. It fires from wherever it has got to.
    let reach = if me.kind() == UnitKind::Window {
        0
    } else {
        budget
    };
    let post = battle.guard_post(id);
    let paths = walks(grid, battle, me, reach);
    // Lowest cost first, then the lowest cell, so equal positions never cause a move.
    let mut cells: Vec<(u16, GridPos)> = paths.iter().map(|(p, (cost, _))| (*cost, *p)).collect();
    cells.sort_unstable();
    for (cost, at) in cells {
        let moved = at != me.pos();
        if moved && post.is_some_and(|post| !super::guards::in_the_room(post, at)) {
            continue;
        }
        // Facing after a walk is wherever the last step pointed. Budget the turn as well.
        if moved
            && (cost + TURN_UNITS + shot > budget
                || targets.iter().any(|t| in_melee_reach(grid, at, t.pos())))
        {
            continue;
        }
        let Some((chance, target, to)) = targets
            .iter()
            .filter_map(|t| Some((chance_from(grid, &weapon, at, t)?, t.id(), t.pos())))
            .filter(|(chance, _, _)| *chance >= MIN_SHOT)
            .max_by_key(|&(chance, t, _)| (chance, std::cmp::Reverse(t)))
        else {
            continue;
        };
        let cover = targets
            .iter()
            .map(|t| cover_against(grid, at, t.pos()).penalty())
            .min()
            .unwrap_or(Cover::None.penalty());
        let near = weapon.push_at(crate::ranged::distance(at, to)) > 0;
        let close = if near { CLOSE_WORTH } else { 0 };
        let worth = i32::from(chance) + i32::from(cover) + close - i32::from(cost) * STEP_WORTH;
        if best.is_none_or(|(score, _, _, _)| worth > score) {
            best = Some((worth, at, target, to));
        }
    }
    let (_, at, target, to) = best?;
    let mut orders = Vec::new();
    let mut facing = me.facing();
    let mut from = me.pos();
    for to in way(&paths, at) {
        orders.push(Command::Move { unit: id, to });
        facing = heading(from, to).unwrap_or(facing);
        from = to;
    }
    let mut left = budget - paths.get(&at).map_or(0, |(cost, _)| *cost);
    if !in_front_arc(at, to, facing)
        && let Some(facing) = heading(at, to)
    {
        orders.push(Command::Turn { unit: id, facing });
        left = left.saturating_sub(TURN_UNITS);
    }
    // A drilled gunman or a hired guard always keeps the last shot for whoever moves next,
    // even when it is the only one. So planning again after a shot gives the rest of the same plan.
    let shots = left / shot.max(1);
    let kept = u16::from((me.is_drilled() || post.is_some()) && shots > 0);
    for _ in kept..shots {
        orders.push(Command::Shoot { unit: id, target });
    }
    if kept > 0 {
        orders.push(Command::Watch { unit: id });
    }
    Some(orders)
}

/// A shot at a drone it sees, by an armed person who sees no agent. It fires from where it
/// stands, at the likeliest one. Creatures do not know what a drone is, and a Window is one.
///
/// A plan takes every shot as a hit, so it holds one for each drone.
pub(super) fn swat(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Command> {
    let me = battle.unit(id).filter(|me| !me.kind().is_horror())?;
    if visible_enemies(grid, battle, id).next().is_some() {
        return None;
    }
    if battle.ap_units(id) < ShotMode::Standard.ap_units(me.weapon()?) {
        return None;
    }
    let (_, owner) = battle
        .drones()
        .filter(|&(_, at)| sight(grid, me, at).is_ok())
        .filter_map(|(owner, at)| Some((terrain_chance(me, at)?, owner)))
        .filter(|&(chance, _)| chance >= MIN_SHOT)
        .max_by_key(|&(chance, owner)| (chance, std::cmp::Reverse(owner)))?;
    Some(Command::ShootDrone { unit: id, owner })
}

/// A drilled gunman or a hired guard who has only heard about the squad faces that way and
/// holds its lane instead of going to look. `None` for everyone else.
pub(super) fn hold(battle: &Battle, id: UnitId) -> Option<Vec<Command>> {
    let me = battle
        .unit(id)
        .filter(|me| me.is_drilled() || battle.guard_post(id).is_some())?;
    let lead = battle.lead(id)?;
    let shot = ShotMode::Standard.ap_units(me.weapon()?);
    let mut orders = Vec::new();
    let mut cost = shot;
    if !in_front_arc(me.pos(), lead, me.facing())
        && let Some(facing) = heading(me.pos(), lead)
    {
        orders.push(Command::Turn { unit: id, facing });
        cost += TURN_UNITS;
    }
    orders.push(Command::Watch { unit: id });
    (battle.ap_units(id) >= cost).then_some(orders)
}

/// The nearest of the eight facings from one cell to another. A climb keeps the old one.
pub(crate) fn heading(from: GridPos, to: GridPos) -> Option<Facing> {
    let step = |a: u16, b: u16| (i32::from(b) - i32::from(a)).signum();
    Facing::from_step(step(from.x, to.x), step(from.y, to.y))
}

/// Each cell in reach, with the cheapest cost to it and where it was walked from.
pub(super) type Walks = BTreeMap<GridPos, (u16, Option<GridPos>)>;

/// Every cell in reach of a walk that costs at most `budget`. Never steps
/// into fire, live water or an occupied cell.
pub(super) fn walks(grid: &TileGrid, battle: &Battle, me: &Unit, budget: u16) -> Walks {
    let mut best = BTreeMap::from([(me.pos(), (0, None))]);
    let mut open = BinaryHeap::from([std::cmp::Reverse((0u16, me.pos()))]);
    while let Some(std::cmp::Reverse((cost, from))) = open.pop() {
        if best.get(&from).is_some_and(|(c, _)| *c < cost) {
            continue;
        }
        for to in crate::path::neighbours(grid, from) {
            if crate::path::corner_blocked(grid, from, to)
                || !battle.grid_free(to)
                || is_hazard(grid, battle, me, to)
            {
                continue;
            }
            let Some(next) = battle
                .movement_cost(grid, me.id(), from, to)
                .map(|step| cost + step)
                .filter(|next| *next <= budget)
            else {
                continue;
            };
            if best.get(&to).is_none_or(|(c, _)| next < *c) {
                best.insert(to, (next, Some(from)));
                open.push(std::cmp::Reverse((next, to)));
            }
        }
    }
    best
}

/// The steps to `at`, which is in reach. Empty for the cell the walk starts from.
pub(super) fn way(paths: &Walks, at: GridPos) -> Vec<GridPos> {
    let mut steps = Vec::new();
    let mut cell = at;
    while let Some((_, Some(previous))) = paths.get(&cell) {
        steps.push(cell);
        cell = *previous;
    }
    steps.reverse();
    steps
}
