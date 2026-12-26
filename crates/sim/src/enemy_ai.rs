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
//! 18. Stop planning as soon as the battle is decided, and end the turn otherwise.
//!
//! No randomness and no clock, so the same battle always gets the same plan.

mod breaker;
mod collector;
mod digger;
mod ferry;
mod flock;
mod friend;
mod guards;
mod gunner;
mod large;
mod sapper;
mod stalker;
mod wrecker;
use crate::ap::UNITS_PER_AP;
use crate::battle::{
    ATTACK_AP, Battle, Command, MOVE_AP, STRAIGHT_STEP_UNITS, Side, Unit, UnitKind, in_melee_reach,
};
use crate::grid::Surface;
use crate::grid::{GridPos, TileGrid};
use crate::path::find_path_weighted;
pub use guards::{REACH, ROOM};
pub use gunner::MIN_SHOT;
pub(crate) use gunner::heading;

/// Extra route-search cost of entering a hazard cell, in quarter-points (10 AP). Larger than
/// any short detour, so enemies go round; finite, so they still cross when they must.
pub const HAZARD_DETOUR: u32 = 40;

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

/// Directions tried for a step, in a fixed order. Earlier directions win ties.
const STEPS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Plan the active unit's turn. Empty when there is no active unit or the battle is
/// already decided.
pub fn plan_turn(grid: &TileGrid, battle: &Battle) -> Vec<Command> {
    let mut plan = Vec::new();
    let Some(me_id) = battle.active() else {
        return plan;
    };
    let belief = battle.as_believed_by(me_id);
    let battle = belief.as_ref().unwrap_or(battle);
    let me = battle.unit(me_id);
    if me.is_some_and(|u| u.footprint() == crate::battle::Footprint::Square) {
        return breaker::plan(grid, battle, me_id, large::route);
    }
    if me.is_some_and(|u| u.kind() == UnitKind::Borer) {
        return breaker::plan(grid, battle, me_id, digger::route);
    }
    if me.is_some_and(Unit::flies) {
        return flock::plan(grid, battle, me_id);
    }
    let mut work = battle.clone();
    // `apply` takes the grid mutably (a part attack damages it). The plan never attacks
    // parts, but it plays on a scratch copy so the caller's grid is never touched.
    let mut scratch = grid.clone();
    let Some(me_side) = work.unit(me_id).map(Unit::side) else {
        return plan;
    };

    // Play each choice on the working copy; stop as soon as the battle is decided.
    let mut take = |work: &mut Battle, plan: &mut Vec<Command>, c: Command| -> bool {
        if work.apply(&mut scratch, c).is_err() {
            return false;
        }
        plan.push(c);
        work.outcome().is_none() && work.same_turn(battle.round_number(), me_id)
    };

    if work.outcome().is_some() {
        return plan;
    }

    if battle.walking_out(me_id)
        && let Some(steps) = guards::way_out(grid, battle, me_id)
    {
        for to in steps {
            if work.check(grid, Command::Move { unit: me_id, to }).is_err() {
                break;
            }
            if !take(&mut work, &mut plan, Command::Move { unit: me_id, to }) {
                return plan;
            }
        }
        if !take(&mut work, &mut plan, Command::Extract { unit: me_id })
            && work.same_turn(battle.round_number(), me_id)
        {
            take(&mut work, &mut plan, Command::EndTurn);
        }
        return plan;
    }

    while let Some(order) = collector::next_order(grid, &work, me_id)
        .or_else(|| wrecker::next_order(grid, &work, me_id))
        .or_else(|| ferry::next_order(grid, &work, me_id))
        .or_else(|| sapper::next_order(grid, &work, me_id))
    {
        if !take(&mut work, &mut plan, order) {
            if work.outcome().is_none() && work.same_turn(battle.round_number(), me_id) {
                take(&mut work, &mut plan, Command::EndTurn);
            }
            return plan;
        }
    }

    // A committed swing cannot track a dodge or turn into a pursuit.
    if let Some(cell) = work.unit(me_id).and_then(Unit::haymaker_target) {
        let victim = visible_enemies(grid, &work, me_id, me_side)
            .find(|u| u.occupies(cell))
            .map(Unit::id);
        if let Some(target) = victim {
            take(
                &mut work,
                &mut plan,
                Command::Attack {
                    unit: me_id,
                    target,
                },
            );
        }
        if work.outcome().is_none() && work.same_turn(battle.round_number(), me_id) {
            take(&mut work, &mut plan, Command::EndTurn);
        }
        return plan;
    }

    // A thirsty Silt gets one chance to rehydrate. Once back, allow an
    // adjacent attack but don't chase back onto land in this activation.
    let amphibious = battle.amphibious_silt
        && battle
            .unit(me_id)
            .is_some_and(|u| u.kind() == UnitKind::Silt);
    let mut returning = false;
    if amphibious
        && let Some(me) = battle.unit(me_id)
        && !crate::silt::is_water(grid, me.pos())
        && (me.dry_turns() > 0
            || (nearest_enemy(grid, battle, me_id, me_side).is_none()
                && battle.lead(me_id).is_none()))
        && let Some(path) = silt_route(grid, battle, me, |p| crate::silt::is_water(grid, p))
    {
        returning = true;
        for to in path.steps {
            if work.check(grid, Command::Move { unit: me_id, to }).is_err() {
                break;
            }
            if !take(&mut work, &mut plan, Command::Move { unit: me_id, to }) {
                return plan;
            }
        }
    }

    // 1. Attack an adjacent enemy while there is AP for it.
    if let Some(target) = adjacent_enemy(grid, &work, me_id, me_side)
        && work.ap_units(me_id) >= u16::from(ATTACK_AP) * UNITS_PER_AP
        && !take(
            &mut work,
            &mut plan,
            Command::Attack {
                unit: me_id,
                target,
            },
        )
    {
        return plan;
    }

    // 2. Prefer sight over a remembered location. Patrol only when both are absent.
    while !returning
        && work.ap_units(me_id) >= STRAIGHT_STEP_UNITS.max(u16::from(MOVE_AP) * UNITS_PER_AP)
    {
        let Some(pos) = work.unit(me_id).map(Unit::pos) else {
            break;
        };
        // Someone still beside an agent keeps striking. Creatures strike once a turn, and so
        // does everyone in a dispatch from before blows got lighter.
        if work.lighter_blows()
            && work
                .unit(me_id)
                .is_some_and(|u| u.kind() == UnitKind::Standard)
            && work.ap_units(me_id) >= u16::from(ATTACK_AP) * UNITS_PER_AP
            && let Some(target) = adjacent_enemy(grid, &work, me_id, me_side)
        {
            let blow = Command::Attack {
                unit: me_id,
                target,
            };
            if !take(&mut work, &mut plan, blow) {
                return plan;
            }
            continue;
        }
        let errand = work.errand(me_id);
        let hurrying = errand.is_some_and(|(_, hurry)| hurry);
        // An armed enemy that can see a target settles the rest of its turn at once.
        if !hurrying && let Some(orders) = gunner::orders(grid, &work, me_id) {
            for order in orders {
                if !take(&mut work, &mut plan, order) {
                    return plan;
                }
            }
            break;
        }
        // Someone without a gun comes on from cover to cover, and stops there unless it has
        // reached somebody.
        if !hurrying && let Some(steps) = stalker::orders(grid, &work, me_id) {
            for to in steps {
                if !take(&mut work, &mut plan, to) {
                    return plan;
                }
            }
            if adjacent_enemy(grid, &work, me_id, me_side).is_some()
                && work.ap_units(me_id) >= u16::from(ATTACK_AP) * UNITS_PER_AP
            {
                continue;
            }
            break;
        }
        let seen = nearest_enemy(grid, &work, me_id, me_side).filter(|_| !hurrying);
        let calm = work.minds_its_business(me_id);
        let lead = work.lead(me_id).filter(|_| errand.is_none() && !calm);
        if seen.is_none()
            && !calm
            && !hurrying
            && let Some(order) = gunner::swat(grid, &work, me_id)
        {
            if !take(&mut work, &mut plan, order) {
                return plan;
            }
            continue;
        }
        if let Some(post) = work.guard_post(me_id)
            && !seen.is_some_and(|at| guards::within_reach(post, at))
        {
            for order in guards::keep(grid, &work, me_id, post) {
                if !take(&mut work, &mut plan, order) {
                    return plan;
                }
            }
            break;
        }
        if seen.is_none()
            && !calm
            && let Some(orders) = gunner::hold(&work, me_id)
        {
            for order in orders {
                if !take(&mut work, &mut plan, order) {
                    return plan;
                }
            }
        }
        if seen.is_none() && lead.is_some_and(|p| p == pos || in_melee_reach(grid, pos, p)) {
            let facing = work.facing(me_id).turned_right().turned_right();
            if !take(
                &mut work,
                &mut plan,
                Command::Turn {
                    unit: me_id,
                    facing,
                },
            ) {
                return plan;
            }
            if nearest_enemy(grid, &work, me_id, me_side).is_some() {
                continue;
            }
            break;
        }
        let goal = seen.or(lead).or(errand.map(|(p, _)| p));
        let Some(goal) = goal.or_else(|| friend::goal(grid, &work, me_id)) else {
            if let Some(to) = patrol_step(grid, &work, me_id)
                && !take(&mut work, &mut plan, Command::Move { unit: me_id, to })
            {
                return plan;
            }
            break;
        };
        // Already within reach but short of AP for an attack: stepping closer gains
        // nothing, so it keeps the AP for its next turn.
        let leaving = seen.is_none() && work.raid().is_some_and(|raid| goal == raid.way_out());
        if pos == goal || (in_melee_reach(grid, pos, goal) && !leaving) {
            break;
        }
        let Some(to) = step_toward(grid, &work, me_id, pos, goal) else {
            break;
        };
        // Wait for the bang before going through.
        if work.unit(me_id).is_some_and(|me| work.in_our_blast(me, to)) {
            break;
        }
        if !take(&mut work, &mut plan, Command::Move { unit: me_id, to }) {
            return plan;
        }
        // A step that lands next to an enemy is followed by an attack if AP allows.
        if work.ap_units(me_id) >= u16::from(ATTACK_AP) * UNITS_PER_AP
            && let Some(target) = adjacent_enemy(grid, &work, me_id, me_side)
            && !take(
                &mut work,
                &mut plan,
                Command::Attack {
                    unit: me_id,
                    target,
                },
            )
        {
            return plan;
        }
    }

    // 3. Nothing else to do: end the turn.
    take(&mut work, &mut plan, Command::EndTurn);
    plan
}

/// Pursuit and close combat share one awareness rule.
fn visible_enemies<'a>(
    grid: &'a TileGrid,
    battle: &'a Battle,
    me: crate::turn::UnitId,
    me_side: Side,
) -> impl Iterator<Item = &'a Unit> {
    let observer = battle.unit(me);
    battle.units().filter(move |u| {
        // The adversary's objective is the Bureau, and whatever fights beside it. Independent
        // responders can be caught in the incident without drawing a patrol off its beat.
        u.side().hostile_to(me_side)
            && (!matches!(u.side(), Side::Faction(_)) || battle.is_lent(u.id()))
            && u.down().is_none()
            && !observer
                .is_some_and(|actor| ferry::ignores(battle, actor, u) || battle.is_lulled(actor))
            && observer.is_some_and(|actor| {
                actor.sees_unit(grid, u) || crate::windows::window_notices(grid, battle, u)
            })
    })
}

/// The lowest-id enemy within melee reach: an orthogonal neighbour, or a diagonal one
/// past an open corner (`battle::in_melee_reach`, ADR 0011).
pub(crate) fn adjacent_enemy(
    grid: &TileGrid,
    battle: &Battle,
    me: crate::turn::UnitId,
    me_side: Side,
) -> Option<crate::turn::UnitId> {
    let actor = battle.unit(me)?;
    visible_enemies(grid, battle, me, me_side)
        .filter(|u| actor.contact(grid, u).is_some())
        .min_by_key(|u| u.id())
        .map(|u| u.id())
}

/// The nearest squad unit this enemy can see (ADR 0013), by distance, ties to the lower id.
/// A reported location is never a visible target.
pub(crate) fn nearest_enemy(
    grid: &TileGrid,
    battle: &Battle,
    me: crate::turn::UnitId,
    me_side: Side,
) -> Option<GridPos> {
    let actor = battle.unit(me)?;
    visible_enemies(grid, battle, me, me_side)
        .min_by_key(|u| (actor.cells().map(|p| distance(u.pos(), p)).min(), u.id()))
        .map(|u| u.pos())
}

/// Route to a safe pool or a cell in reach of prey. Use actual movement
/// costs, preferring water on ties. Never deliberately enter a live pool.
pub(crate) fn silt_route(
    grid: &TileGrid,
    battle: &Battle,
    me: &Unit,
    arrived: impl Fn(GridPos) -> bool,
) -> Option<crate::path::Path> {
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
            let hazard = if is_hazard(grid, battle, me, q) {
                HAZARD_DETOUR
            } else {
                0
            };
            Some(cost + hazard + u32::from(!crate::silt::is_water(grid, q)))
        },
    )
}

/// The next step toward `goal`: the first step of a shortest route to it, or, with no
/// route, the first step (in `STEPS` order) that reduces distance to it. Either way the
/// step must be legal, and legality is whatever `Battle::check` says, so the AI never
/// disagrees with the rules (walls, missing floor, occupied tiles, the map edge).
fn step_toward(
    grid: &TileGrid,
    battle: &Battle,
    me: crate::turn::UnitId,
    from: GridPos,
    goal: GridPos,
) -> Option<GridPos> {
    let actor = battle.unit(me)?;
    let silt = actor.kind() == UnitKind::Silt;
    if silt && battle.amphibious_silt {
        let route = silt_route(grid, battle, actor, |p| in_melee_reach(grid, p, goal))?;
        let to = *route.steps.first()?;
        return battle
            .check(grid, Command::Move { unit: me, to })
            .ok()
            .map(|()| to);
    }
    // Original recordings keep the water-only route and fallback.
    let routed = find_path_weighted(
        grid,
        from,
        goal,
        |p| {
            battle.bars(actor, p)
                || (p != goal
                    && (!battle.grid_free(p) || (silt && !crate::silt::is_water(grid, p))))
        },
        |p| {
            if is_hazard(grid, battle, actor, p) {
                HAZARD_DETOUR
            } else {
                0
            }
        },
    )
    .and_then(|path| path.steps.first().copied())
    .filter(|next| *next != goal)
    .filter(|next| {
        battle
            .check(
                grid,
                Command::Move {
                    unit: me,
                    to: *next,
                },
            )
            .is_ok()
    });
    if routed.is_some() {
        return routed;
    }
    let here = distance(from, goal);
    STEPS.iter().find_map(|(dx, dy)| {
        let to = offset(from, *dx, *dy)?;
        let legal = battle.check(grid, Command::Move { unit: me, to }).is_ok();
        (legal && distance(to, goal) < here).then_some(to)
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
fn patrol_step(grid: &TileGrid, battle: &Battle, me: crate::turn::UnitId) -> Option<GridPos> {
    let target = battle.patrol_of(me)?.target()?;
    let pos = battle.unit(me)?.pos();
    if battle.pressure.is_some() && (pos.z != target.z || distance(pos, target) > 1) {
        return step_toward(grid, battle, me, pos, target);
    }
    if pos == target || distance(pos, target) != 1 {
        return None;
    }
    battle
        .check(
            grid,
            Command::Move {
                unit: me,
                to: target,
            },
        )
        .ok()
        .map(|()| target)
}
