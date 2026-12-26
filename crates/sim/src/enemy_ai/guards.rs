//! Hired guards hold a place and leave when it stops paying (ADR 0053). They make the squad
//! come to them, so they never follow anyone out of the room.
use super::gunner::{Walks, heading, hold, walks, way};
use super::*;
use crate::battle::TURN_UNITS;
use crate::fog::in_front_arc;
use crate::ranged::{Cover, cover_against};
use std::cmp::Reverse;

/// How far from its post a guard moves to shoot or hide.
pub const ROOM: u16 = 3;
/// How close to the post someone must come before a guard goes for them.
pub const REACH: u16 = 5;
/// How near a squad unit a leaving guard would rather not pass, and what it pays to avoid it.
const WIDE_BERTH: u16 = 2;

pub(super) fn in_the_room(post: GridPos, at: GridPos) -> bool {
    post.z == at.z && distance(post, at) <= ROOM
}

pub(super) fn within_reach(post: GridPos, at: GridPos) -> bool {
    post.z == at.z && distance(post, at) <= REACH
}

/// The rest of the turn for a guard with nobody in reach. Take up the post first. Then hide
/// from anyone in sight, listen towards a sound, and otherwise stay there.
pub(super) fn keep(grid: &TileGrid, battle: &Battle, id: UnitId, post: GridPos) -> Vec<Command> {
    let Some(me) = battle.unit(id) else {
        return Vec::new();
    };
    let seen: Vec<GridPos> = visible_enemies(grid, battle, id).map(Unit::pos).collect();
    if in_the_room(post, me.pos()) {
        if !seen.is_empty() {
            let paths = walks(grid, battle, me, battle.ap_units(id));
            let at = shelter(grid, me, post, &seen, &paths);
            return way(&paths, at)
                .into_iter()
                .map(|to| Command::Move { unit: id, to })
                .collect();
        }
        if let Some(lead) = battle.lead(id) {
            return hold(battle, id).unwrap_or_else(|| listen(battle, me, lead));
        }
    }
    to_post(grid, battle, me, post)
}

/// Face a sound, if it came from behind and there is AP to turn.
fn listen(battle: &Battle, me: &Unit, lead: GridPos) -> Vec<Command> {
    let unit = me.id();
    heading(me.pos(), lead)
        .filter(|_| {
            !in_front_arc(me.pos(), lead, me.facing()) && battle.ap_units(unit) >= TURN_UNITS
        })
        .map(|facing| Command::Turn { unit, facing })
        .into_iter()
        .collect()
}

/// As far towards the post as this turn's AP goes. Someone may be standing on it, and then
/// any place beside it will do.
fn to_post(grid: &TileGrid, battle: &Battle, me: &Unit, post: GridPos) -> Vec<Command> {
    let Some(path) = walk_to(grid, battle, me, post) else {
        return Vec::new();
    };
    let mut left = battle.ap_units(me.id());
    let mut from = me.pos();
    let mut steps = Vec::new();
    for to in path.steps {
        let Some(rest) = battle
            .movement_cost(grid, me.id(), from, to)
            .and_then(|cost| left.checked_sub(cost))
            .filter(|_| battle.grid_free(to))
        else {
            break;
        };
        left = rest;
        from = to;
        steps.push(Command::Move { unit: me.id(), to });
    }
    steps
}

/// The best cell in the room against everyone in sight: out of their view if there is one,
/// and otherwise behind the best cover.
fn shelter(grid: &TileGrid, me: &Unit, post: GridPos, seen: &[GridPos], paths: &Walks) -> GridPos {
    paths
        .iter()
        .map(|(&at, &(cost, _))| (at, cost))
        .filter(|&(at, _)| at == me.pos() || in_the_room(post, at))
        .max_by_key(|&(at, cost)| {
            let hidden = seen
                .iter()
                .all(|&from| !crate::los::has_line_of_sight(grid, from, at));
            let cover = seen
                .iter()
                .map(|&from| cover_against(grid, at, from).penalty())
                .min()
                .unwrap_or(Cover::None.penalty());
            (hidden, cover, Reverse(cost), Reverse(at))
        })
        .map_or(me.pos(), |(at, _)| at)
}

/// The way to the easiest exit, keeping clear of the squad where there is room. `None` when
/// every way is shut, and then a guard fights on.
pub(super) fn way_out(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Vec<GridPos>> {
    let me = battle.unit(id)?;
    let seen: Vec<GridPos> = visible_enemies(grid, battle, id).map(Unit::pos).collect();
    let near = |p: GridPos| {
        seen.iter()
            .any(|&at| at.z == p.z && distance(at, p) <= WIDE_BERTH)
    };
    grid.exits()
        .iter()
        .filter_map(|&exit| {
            find_path_weighted(
                grid,
                me.pos(),
                exit,
                |p| !battle.grid_free(p),
                |p| {
                    if near(p) {
                        HAZARD_DETOUR
                    } else {
                        detour(grid, battle, me, p)
                    }
                },
            )
            .map(|path| (path.cost, exit, path.steps))
        })
        .min_by_key(|(cost, exit, _)| (*cost, *exit))
        .map(|(_, _, steps)| steps)
}

/// The next order for someone going straight out with what they came for.
pub(super) fn leave(grid: &TileGrid, battle: &Battle, id: UnitId) -> Command {
    match way_out(grid, battle, id).as_deref() {
        None => Command::EndTurn,
        Some([]) => Command::Extract { unit: id },
        Some(&[to, ..]) => Command::Move { unit: id, to },
    }
}
