//! A simple, deterministic enemy AI (ADR 0003, provisional).
//!
//! `plan_turn` is a pure function: it reads the battle and the grid and returns the
//! commands the active unit should take this turn. It never changes the caller's battle.
//! It works on a private copy, and each command is applied to that copy as it is chosen,
//! so every planned command is one `Battle::apply` accepts at that point in the plan.
//!
//! Policy, in order:
//! 1. If a visible enemy is within melee reach (an orthogonal neighbour, or a diagonal one past
//!    an open corner) and there is AP for an attack, attack the lowest-id one. A person
//!    keeps striking while there is AP for it, and a creature strikes once a turn.
//! 2. Otherwise walk toward the nearest enemy while AP lasts, one step at a time along a
//!    shortest route (`path::find_path_weighted`) around walls, units and civilians, so a wall
//!    between it and its target does not stop it. With no route, it takes the first
//!    step in `STEPS` order that brings it closer, if any. Ties in distance go to the
//!    lower id.
//! 3. Fire and electrified water (the surfaces that set Burning or Knocked down, ADR 0010)
//!    cost `HAZARD_DETOUR` more in that route search, so an enemy goes round them when a
//!    way round is not much longer, and still walks in when nothing else reaches its
//!    target. The surcharge steers the search only; each step still costs ordinary AP.
//! 4. Silt prefer water, crawl across dry gaps and seek water before drying out (ADR 0020).
//! 5. What a Window sees, every enemy knows (ADR 0021): a squad unit a Window sees counts
//!    as seen for approach and melee.
//! 6. With no visible target, investigate a recent location and search on arrival (ADR 0038).
//!    With no lead, patrol or wait.
//! 7. Someone with a gun who sees a target walks to the best position in reach, preferring
//!    cover, and shoots from there (`gunner`). They fight hand to hand only when cornered.
//!    A drilled one keeps its last shot for Guard, and holds its lane when it only hears
//!    the squad (ADR 0022). A Window with a gun fires from where it stands (ADR 0021).
//! 8. A hired guard stays near its post and never chases, and walks out when its group has
//!    lost half its people (`guards`, ADR 0053).
//! 9. A raider with nobody in sight goes after what the raid came for, and whoever has it
//!    runs for the street (`battle/raid.rs`, ADR 0017).
//! 10. A collector takes hold of the nearest member of the public, unless an
//!     agent is beside it, and walks them to an exit (`collector`, ADR 0053).
//! 11. A Sumper without a gun walks to the nearest water main and breaks it, unless an agent
//!     is beside it (`wrecker`, ADR 0053).
//! 12. A Ferryman fetches the crate and leaves with it. Until the squad attacks them or takes
//!     it, the group ignores any agent who keeps their distance (`ferry`, ADR 0053).
//! 13. An Old Garrison sapper sets a charge on what an agent is hiding behind, and the whole
//!     patrol keeps clear of it (`sapper`, ADR 0053).
//! 14. A Borer bites through a wall or the floor under it when that is quicker than walking
//!     round (`digger`, ADR 0059).
//! 15. The shell of a Husk takes the shortest way, through fire and live water (ADR 0060).
//! 16. A Murmuration flies over walls and floors to the nearest agent, and keeps away from
//!     fire (`flock`, ADR 0061).
//! 17. A person without a gun who sees the squad goes from cover to cover, and waits a turn
//!     rather than walk into a Guard it can see. It strikes as soon as it can reach someone
//!     (`stalker`, ADR 0003).
//! 18. Somebody with a breaching hammer goes through a wall or prop when that is the shorter
//!     way, and somebody with a tonic drinks it when it brings an agent within reach
//!     (`signature`, ADR 0022). A gunman with a shotgun prefers to shoot from close by.
//! 19. Stop planning as soon as the battle is decided, and end the turn otherwise.
//!
//! No randomness and no clock, so the same battle always gets the same plan.

mod breaker;
mod collector;
mod digger;
mod draft;
mod ferry;
mod flock;
mod friend;
mod guards;
mod gunner;
mod large;
mod sapper;
mod signature;
mod stalker;
mod wrecker;
use crate::ap::UNITS_PER_AP;
use crate::battle::{
    ATTACK_AP, Battle, Command, Footprint, MOVE_AP, STRAIGHT_STEP_UNITS, Side, Unit, UnitKind,
    in_melee_reach,
};
use crate::grid::Surface;
use crate::grid::{GridPos, TileGrid};
use crate::path::{Path, find_path_weighted};
use crate::turn::UnitId;
use draft::Draft;
pub use guards::{REACH, ROOM};
pub use gunner::MIN_SHOT;
pub(crate) use gunner::heading;

/// Extra route-search cost of entering a hazard cell, in quarter-points (10 AP). Larger than
/// any short detour, so enemies go round; finite, so they still cross when they must.
pub const HAZARD_DETOUR: u32 = 40;

/// The longest walk worth starting to do a job (a person to take, a main to break, a wall to
/// blow up), in path cost (24 AP on open floor).
const ERRAND: u32 = 96;

/// What a blow costs, in quarter-points.
const BLOW_UNITS: u16 = ATTACK_AP as u16 * UNITS_PER_AP;

/// Directions tried for a step, in a fixed order. Earlier directions win ties.
const STEPS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Whether `p` holds a surface that hurts `me` (ADR 0010). A sealed suit walks through
/// live water (ADR 0022).
fn is_hazard(grid: &TileGrid, battle: &Battle, me: &Unit, p: GridPos) -> bool {
    if battle.in_our_blast(me, p) {
        return true;
    }
    if me.is_shell() {
        return false;
    }
    match grid.surface(p) {
        Some(Surface::Fire { .. } | Surface::BurningOil { .. }) => me.kind() != UnitKind::Borer,
        Some(Surface::ElectrifiedWater { .. }) => !me.is_insulated(),
        Some(Surface::Water | Surface::Oil | Surface::Foam { .. }) | None => false,
    }
}

/// What a route search adds for entering `p`: `HAZARD_DETOUR` when it would hurt `me`.
fn detour(grid: &TileGrid, battle: &Battle, me: &Unit, p: GridPos) -> u32 {
    if is_hazard(grid, battle, me, p) {
        HAZARD_DETOUR
    } else {
        0
    }
}

/// The cheapest way to `goal` past everyone else, going round hazards. Someone may be
/// standing on the goal itself.
fn walk_to(grid: &TileGrid, battle: &Battle, me: &Unit, goal: GridPos) -> Option<Path> {
    find_path_weighted(
        grid,
        me.pos(),
        goal,
        |p| p != goal && !battle.grid_free(p),
        |p| detour(grid, battle, me, p),
    )
}

/// Plan the active unit's turn. Empty when there is no active unit or the battle is
/// already decided.
pub fn plan_turn(grid: &TileGrid, battle: &Battle) -> Vec<Command> {
    let Some(id) = battle.active() else {
        return Vec::new();
    };
    let belief = battle.as_believed_by(id);
    let battle = belief.as_ref().unwrap_or(battle);
    let Some(me) = battle.unit(id).filter(|_| battle.outcome().is_none()) else {
        return Vec::new();
    };
    let mut draft = Draft::new(grid, battle, id);
    if me.footprint() == Footprint::Square {
        return breaker::plan(draft, large::route);
    }
    if me.kind() == UnitKind::Borer {
        return breaker::plan(draft, digger::route);
    }
    if me.flies() {
        return flock::plan(draft);
    }
    if battle.walking_out(id)
        && let Some(steps) = guards::way_out(grid, battle, id)
    {
        if draft.walk(steps).is_some() {
            draft.take(Command::Extract { unit: id });
        }
        return draft.finish();
    }
    while let Some(order) = job(&draft) {
        if draft.take(order).is_none() {
            return draft.finish();
        }
    }
    // A committed swing cannot track a dodge or turn into a pursuit.
    if let Some(cell) = draft.work.unit(id).and_then(Unit::haymaker_target) {
        let victim = visible_enemies(grid, &draft.work, id)
            .find(|u| u.occupies(cell))
            .map(Unit::id);
        if let Some(target) = victim {
            draft.take(Command::Attack { unit: id, target });
        }
        return draft.finish();
    }
    match close_in(&mut draft) {
        Some(()) => draft.finish(),
        None => draft.orders,
    }
}

/// The next order for someone who came to do something other than fight, and for anyone
/// standing near their own side's charge.
fn job(draft: &Draft) -> Option<Command> {
    let (grid, work, id) = (draft.grid, &draft.work, draft.id);
    collector::next_order(grid, work, id)
        .or_else(|| wrecker::next_order(grid, work, id))
        .or_else(|| ferry::next_order(grid, work, id))
        .or_else(|| sapper::next_order(grid, work, id))
        .or_else(|| signature::next_order(draft))
}

/// What to do once some orders are in: look at the battle again, or end the turn.
#[derive(PartialEq, Eq)]
enum Then {
    GoOn,
    Stop,
}

/// Policy 1 to 8: strike whoever is in reach, then go for the nearest target or lead. `None`
/// once an order was the last this turn.
fn close_in(draft: &mut Draft) -> Option<()> {
    let bathing = back_to_water(draft)?;
    strike(draft)?;
    while !bathing && draft.ap_units() >= STRAIGHT_STEP_UNITS.max(u16::from(MOVE_AP) * UNITS_PER_AP)
    {
        if approach(draft)? == Then::Stop {
            break;
        }
    }
    Some(())
}

/// A thirsty Silt gets one chance to rehydrate, and `true` says it took it. Once back, allow
/// an adjacent attack but don't chase back onto land in this activation.
fn back_to_water(draft: &mut Draft) -> Option<bool> {
    let (grid, work, id) = (draft.grid, &draft.work, draft.id);
    let path = work
        .unit(id)
        .filter(|me| work.amphibious_silt && me.kind() == UnitKind::Silt)
        .filter(|me| !crate::silt::is_water(grid, me.pos()))
        .filter(|me| {
            me.dry_turns() > 0
                || (nearest_enemy(grid, work, id).is_none() && work.lead(id).is_none())
        })
        .and_then(|me| silt_route(grid, work, me, |p| crate::silt::is_water(grid, p)));
    let Some(path) = path else {
        return Some(false);
    };
    draft.walk(path.steps)?;
    Some(true)
}

/// Who the unit can strike now, if it has the AP for a blow.
fn in_reach(draft: &Draft) -> Option<UnitId> {
    adjacent_enemy(draft.grid, &draft.work, draft.id).filter(|_| draft.ap_units() >= BLOW_UNITS)
}

fn strike(draft: &mut Draft) -> Option<()> {
    match in_reach(draft) {
        Some(target) => draft.take(Command::Attack {
            unit: draft.id,
            target,
        }),
        None => Some(()),
    }
}

/// One decision on the way to a target. Prefer sight over a remembered location. Patrol only
/// when both are absent.
fn approach(draft: &mut Draft) -> Option<Then> {
    let (grid, id) = (draft.grid, draft.id);
    let Some(me) = draft.work.unit(id) else {
        return Some(Then::Stop);
    };
    let pos = me.pos();
    // Someone still beside an agent keeps striking. Creatures strike once a turn, and so
    // does everyone in a dispatch from before blows got lighter.
    if draft.work.lighter_blows()
        && me.kind() == UnitKind::Standard
        && let Some(target) = in_reach(draft)
    {
        draft.take(Command::Attack { unit: id, target })?;
        return Some(Then::GoOn);
    }
    let errand = draft.work.errand(id);
    let hurrying = errand.is_some_and(|(_, hurry)| hurry);
    if !hurrying {
        // An armed enemy that can see a target settles the rest of its turn at once.
        if let Some(orders) = gunner::orders(grid, &draft.work, id) {
            draft.take_all(orders)?;
            return Some(Then::Stop);
        }
        // Someone without a gun comes on from cover to cover, and stops there unless it has
        // reached somebody.
        if let Some(steps) = stalker::orders(grid, &draft.work, id) {
            draft.take_all(steps)?;
            return Some(match in_reach(draft) {
                Some(_) => Then::GoOn,
                None => Then::Stop,
            });
        }
    }
    let seen = nearest_enemy(grid, &draft.work, id).filter(|_| !hurrying);
    let calm = draft.work.minds_its_business(id);
    if seen.is_none()
        && !calm
        && !hurrying
        && let Some(order) = gunner::swat(grid, &draft.work, id)
    {
        draft.take(order)?;
        return Some(Then::GoOn);
    }
    if let Some(post) = draft.work.guard_post(id)
        && !seen.is_some_and(|at| guards::within_reach(post, at))
    {
        draft.take_all(guards::keep(grid, &draft.work, id, post))?;
        return Some(Then::Stop);
    }
    let lead = draft
        .work
        .lead(id)
        .filter(|_| seen.is_none() && errand.is_none() && !calm);
    if seen.is_none()
        && !calm
        && let Some(orders) = gunner::hold(&draft.work, id)
    {
        draft.take_all(orders)?;
    }
    if lead.is_some_and(|p| p == pos || in_melee_reach(grid, pos, p)) {
        return look_behind(draft);
    }
    let goal = seen
        .or(lead)
        .or(errand.map(|(p, _)| p))
        .or_else(|| friend::goal(grid, &draft.work, id));
    let Some(goal) = goal else {
        if let Some(to) = patrol_step(grid, &draft.work, id) {
            draft.take(Command::Move { unit: id, to })?;
        }
        return Some(Then::Stop);
    };
    // Already within reach but short of AP for an attack: stepping closer gains
    // nothing, so it keeps the AP for its next turn.
    let leaving = seen.is_none() && draft.work.raid().is_some_and(|raid| goal == raid.way_out());
    if pos == goal || (in_melee_reach(grid, pos, goal) && !leaving) {
        return Some(Then::Stop);
    }
    // Wait for the bang before going through.
    let Some(to) = step_toward(grid, &draft.work, id, goal).filter(|&to| {
        !draft
            .work
            .unit(id)
            .is_some_and(|me| draft.work.in_our_blast(me, to))
    }) else {
        return Some(Then::Stop);
    };
    draft.take(Command::Move { unit: id, to })?;
    // A step that lands next to an enemy is followed by an attack if AP allows.
    strike(draft)?;
    Some(Then::GoOn)
}

/// Turn round where the lead ran out, and go on if someone is there.
fn look_behind(draft: &mut Draft) -> Option<Then> {
    let id = draft.id;
    let facing = draft.work.facing(id).turned_right().turned_right();
    draft.take(Command::Turn { unit: id, facing })?;
    Some(match nearest_enemy(draft.grid, &draft.work, id) {
        Some(_) => Then::GoOn,
        None => Then::Stop,
    })
}

/// Pursuit and close combat share one awareness rule.
fn visible_enemies<'a>(
    grid: &'a TileGrid,
    battle: &'a Battle,
    id: UnitId,
) -> impl Iterator<Item = &'a Unit> {
    battle.unit(id).into_iter().flat_map(move |me| {
        battle.units().filter(move |u| {
            // The adversary's objective is the Bureau, and whatever fights beside it. Independent
            // responders can be caught in the incident without drawing a patrol off its beat.
            u.side().hostile_to(me.side())
                && (!matches!(u.side(), Side::Faction(_)) || battle.is_lent(u.id()))
                && u.down().is_none()
                && !ferry::ignores(battle, me, u)
                && !battle.is_lulled(me)
                && (me.sees_unit(grid, u) || crate::windows::window_notices(grid, battle, u))
        })
    })
}

/// The lowest-id enemy within melee reach: an orthogonal neighbour, or a diagonal one
/// past an open corner (`battle::in_melee_reach`, ADR 0011).
pub(crate) fn adjacent_enemy(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<UnitId> {
    let me = battle.unit(id)?;
    visible_enemies(grid, battle, id)
        .filter(|u| me.contact(grid, u).is_some())
        .map(Unit::id)
        .min()
}

/// The nearest squad unit this enemy can see (ADR 0013), by distance, ties to the lower id.
/// A reported location is never a visible target.
pub(crate) fn nearest_enemy(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<GridPos> {
    let me = battle.unit(id)?;
    visible_enemies(grid, battle, id)
        .min_by_key(|u| (me.cells().map(|p| distance(u.pos(), p)).min(), u.id()))
        .map(Unit::pos)
}

/// Route to a safe pool or a cell in reach of prey. Use actual movement
/// costs, preferring water on ties. Never deliberately enter a live pool.
pub(crate) fn silt_route(
    grid: &TileGrid,
    battle: &Battle,
    me: &Unit,
    arrived: impl Fn(GridPos) -> bool,
) -> Option<Path> {
    crate::path::route(
        grid,
        me.pos(),
        arrived,
        |_| 0,
        |p, q| {
            if !battle.grid_free(q) || crate::silt::is_live(grid, q) {
                return None;
            }
            let cost = u32::from(battle.movement_cost(grid, me.id(), p, q)?);
            Some(cost + detour(grid, battle, me, q) + u32::from(!crate::silt::is_water(grid, q)))
        },
    )
}

fn can_step(grid: &TileGrid, battle: &Battle, id: UnitId, to: GridPos) -> bool {
    battle.check(grid, Command::Move { unit: id, to }).is_ok()
}

/// The next step toward `goal`: the first step of a shortest route to it, or, with no
/// route, the first step (in `STEPS` order) that reduces distance to it. Either way the
/// step must be legal, and legality is whatever `Battle::check` says, so the AI never
/// disagrees with the rules (walls, missing floor, occupied tiles, the map edge).
fn step_toward(grid: &TileGrid, battle: &Battle, id: UnitId, goal: GridPos) -> Option<GridPos> {
    let me = battle.unit(id)?;
    let from = me.pos();
    let legal = |to: &GridPos| can_step(grid, battle, id, *to);
    let silt = me.kind() == UnitKind::Silt;
    if silt && battle.amphibious_silt {
        let route = silt_route(grid, battle, me, |p| in_melee_reach(grid, p, goal))?;
        return route.steps.first().copied().filter(legal);
    }
    // Original recordings keep the water-only route and fallback.
    let route = find_path_weighted(
        grid,
        from,
        goal,
        |p| {
            battle.bars(me, p)
                || (p != goal
                    && (!battle.grid_free(p) || (silt && !crate::silt::is_water(grid, p))))
        },
        |p| detour(grid, battle, me, p),
    );
    route
        .and_then(|path| path.steps.first().copied())
        .filter(|next| *next != goal && legal(next))
        .or_else(|| {
            STEPS
                .iter()
                .filter_map(|&(dx, dy)| offset(from, dx, dy))
                .find(|to| legal(to) && distance(*to, goal) < distance(from, goal))
        })
}

fn offset(p: GridPos, dx: i32, dy: i32) -> Option<GridPos> {
    let x = u16::try_from(i32::from(p.x) + dx).ok()?;
    let y = u16::try_from(i32::from(p.y) + dy).ok()?;
    Some(GridPos { x, y, z: p.z })
}

fn distance(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

/// Patrol one step per activation. An enemy returning from an investigation can route
/// back toward its beat. When the next beat cell is adjacent and blocked it waits.
fn patrol_step(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<GridPos> {
    let target = battle.patrol_of(id)?.target()?;
    let pos = battle.unit(id)?.pos();
    if battle.pressure.is_some() && (pos.z != target.z || distance(pos, target) > 1) {
        return step_toward(grid, battle, id, target);
    }
    (distance(pos, target) == 1 && can_step(grid, battle, id, target)).then_some(target)
}
