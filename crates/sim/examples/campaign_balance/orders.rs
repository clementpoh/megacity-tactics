//! Route over remembered terrain and search unresolved frontiers. Only visible
//! actors and the same public objective markers as the HUD guide orders.
use sim::{
    battle::{Battle, Command, Side, Unit},
    city::MissionPlan,
    civilians::Movement,
    enemy_ai::plan_turn,
    grid::{GridPos, TileGrid, neighbours_on_level},
    objectives::{STAFF, Task},
    path::{find_path, stairs_link},
    replay::{self, apply},
    results::{MissionReport, mission_report},
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "../support/route.rs"]
mod route;

// Only the authored investigation uses the full-map walkthrough shared with
// the game tests. Ordinary cases keep the historical fog-limited policy.
fn story(grid: &TileGrid, b: &Battle, unit: sim::turn::UnitId) -> Command {
    use sim::battle::{
        shift::{CLOCK, Roll},
        taps::{ARCHIVE, LAST, LIFT, Ledger, Passage, bay},
    };
    let target = if let Some(t) = b.two_taps() {
        match t.passage {
            Passage::Waiting => Some(bay(LIFT)),
            Passage::Walking(x) if !t.traced => Some(bay(x)),
            Passage::Walking(_) if t.ledger == Ledger::Archive => Some(bay(ARCHIVE)),
            Passage::Walking(_) => Some(bay(LAST)),
            _ => None,
        }
    } else if let Some(ward) = b.early_ward() {
        // The desk transfers custody. Send one agent to the door log
        // while the rest evacuate, even if the lead cannot reach it.
        (!ward.checked && unit == sim::turn::UnitId(1) && !b.primary_complete())
            .then_some(sim::battle::early_ward::ENTRANCE)
    } else {
        b.third_shift()
            .filter(|s| s.roll == Roll::AtClock)
            .map(|_| CLOCK)
    };
    let Some(goal) = target else {
        return route::order(grid, b, unit);
    };
    let Some(actor) = b.unit(unit).filter(|_| unit == sim::turn::UnitId(1)) else {
        return Command::EndTurn;
    };
    let from = actor.pos();
    let order = if from == goal {
        b.two_taps()
            .and_then(|t| t.actions(from).next())
            .map(|order| Command::Passage { unit, order })
    } else {
        find_path(grid, from, goal, |p| !b.grid_free(p))
            .and_then(|path| path.steps.first().copied())
            .map(|to| Command::Move { unit, to })
    };
    if let Some(c) = order.filter(|&c| b.check(grid, c).is_ok()) {
        c
    } else if b.early_ward().is_some() {
        route::order(grid, b, unit)
    } else {
        Command::EndTurn
    }
}

struct Memory {
    capture: bool,
    first_out: bool,
    map: TileGrid,
    seen: BTreeSet<GridPos>,
    escort_sent: bool,
    cleared_landings: BTreeSet<GridPos>,
    waited_for: Option<GridPos>,
    used_lift: [bool; 2],
    searches: BTreeMap<(GridPos, GridPos), u32>,
    occupied: BTreeSet<GridPos>,
    revisit: Option<GridPos>,
    surveyed: Vec<GridPos>,
    explored_height: u8,
    observed_round: u32,
    last: BTreeMap<sim::turn::UnitId, GridPos>,
}

fn distance(a: GridPos, b: GridPos) -> u32 {
    u32::from(a.x.abs_diff(b.x)) + u32::from(a.y.abs_diff(b.y)) + 10 * u32::from(a.z.abs_diff(b.z))
}

fn order(grid: &TileGrid, b: &Battle, actor: &Unit, loud: bool, memory: &mut Memory) -> Command {
    let visible = |p| {
        b.units().any(|u| {
            u.side() == Side::Squad
                && u.down().is_none()
                && sim::fog::sees_from_facing(grid, u.pos(), p, u.facing())
        })
    };
    // A turn away from a bystander must not immediately reopen the same
    // blocked route. Forget the obstruction once the cell looks clear.
    memory.explored_height = memory.explored_height.max(actor.pos().z);
    if memory.observed_round != b.round_number() {
        // Visitors move between rounds. Recheck landings above us before
        // writing off an entire floor on the strength of an old sighting.
        memory.occupied.retain(|p| p.z <= memory.explored_height);
        memory.observed_round = b.round_number();
        // During the diagnostic extension, revisit distant parts of the entrance
        // floor. Patrols can return to rooms we already searched.
        if b.objective().task() == Task::Combat
            && b.round_number() > MAX_ROUNDS
            && memory.last.is_empty()
            && memory.revisit.is_none()
        {
            memory.revisit = memory
                .seen
                .iter()
                .copied()
                .filter(|p| {
                    p.z == 0
                        && sim::path::is_standable(&memory.map, *p)
                        && !memory.occupied.contains(p)
                })
                .max_by_key(|p| {
                    memory
                        .surveyed
                        .iter()
                        .map(|q| distance(*q, *p))
                        .fold(distance(*p, actor.pos()), u32::min)
                });
            if let Some(p) = memory.revisit {
                memory.surveyed.push(p);
            }
        }
    }
    memory.occupied.retain(|&p| !visible(p));
    memory.occupied.extend(
        b.units()
            .filter(|u| u.side() != Side::Squad)
            .map(Unit::pos)
            .chain(b.crowd().present().iter().map(|c| c.pos()))
            .filter(|&p| visible(p)),
    );
    let mut occupied = memory.occupied.clone();
    occupied.extend(b.units().filter(|u| u.side() == Side::Squad).map(Unit::pos));
    let blocked = |p| occupied.contains(&p);
    memory.last.retain(|_, p| !visible(*p));
    for u in b
        .units()
        .filter(|u| u.side() == Side::Enemy && !u.is_shell() && visible(u.pos()))
    {
        // A captive still occupies its cell. Chasing that cell as a destination
        // can make the squad turn back on every step of its search.
        if u.down().is_none() {
            memory.last.insert(u.id(), u.pos());
        } else {
            memory.last.remove(&u.id());
        }
    }
    let unit = actor.id();
    let from = actor.pos();
    let task = b.objective().task();
    let legal = |c| b.check(grid, c).is_ok();
    if memory.capture && actor.has_baton() {
        // Only attempt detention when the agent can act on a visible enemy.
        for enemy in b
            .units()
            .filter(|u| u.side() == Side::Enemy && visible(u.pos()))
        {
            let target = enemy.id();
            let cmd = if enemy.down().is_some() {
                Command::Restrain { unit, target }
            } else {
                Command::Subdue { unit, target }
            };
            if legal(cmd) {
                return cmd;
            }
        }
    }
    let returning =
        b.extraction_enabled() && (b.primary_complete() || b.objective().unattainable(b));
    if returning {
        if b.holds_field() {
            return Command::Secure { unit };
        }
        if memory.first_out && b.safe_count() > 0 {
            return Command::Abandon { unit };
        }
    }
    if let Some(command) = b
        .units()
        .filter(|u| matches!(u.down(), Some(sim::soldiers::Down::Bleeding(_))))
        .map(|u| Command::Stabilise {
            unit,
            target: u.id(),
        })
        .find(|&c| legal(c))
    {
        return command;
    }
    // Only a full treatment is worth the AP. Without a pack no order is legal.
    if let Some(command) = b
        .units()
        .filter(|u| u.full_hp() >= u.hp() + sim::battle::HEAL_HP)
        .map(|u| Command::Heal {
            unit,
            target: u.id(),
        })
        .find(|&c| legal(c))
    {
        return command;
    }
    // A located colleague is a public marker, just like a downed squadmate.
    // Send the nearest free agent. Others can keep clearing the exits.
    let pickup = b
        .units()
        .filter(|u| {
            returning
                && !memory.first_out
                && u.side() == Side::Squad
                && u.down().is_some()
                && u.carrier().is_none()
        })
        .filter(|patient| {
            b.units()
                .filter(|u| u.side() == Side::Squad && u.down().is_none() && !b.carrying(u.id()))
                .min_by_key(|u| (distance(u.pos(), patient.pos()), u.id()))
                .is_some_and(|u| u.id() == unit)
        })
        .min_by_key(|u| (distance(from, u.pos()), u.id()));
    if let Some(patient) = pickup {
        let carry = Command::CarryAgent {
            unit,
            target: patient.id(),
        };
        match b.check(grid, carry) {
            Ok(()) => return carry,
            Err(sim::battle::BattleError::NotEnoughAp) => return Command::EndTurn,
            _ => {}
        }
    } else if returning && grid.is_exit(from) {
        return Command::Extract { unit };
    }
    let enemies = || {
        b.units().filter(|u| {
            // Nothing the squad carries hurts the shell of a Husk.
            u.side() == Side::Enemy
                && !u.is_shell()
                && visible(u.pos())
                && (!memory.capture || u.down().is_none())
        })
    };
    let shoot = || {
        enemies()
            // Even the loud scout should withhold a shot when the player's
            // miss forecast puts the marked rescue worker in danger.
            .filter(|u| {
                task != Task::Rescue
                    || !b.crowd().get(STAFF).is_some_and(|staff| {
                        visible(staff.pos())
                            && sim::ranged::strays(grid, b, from, u.pos(), visible)
                                .contains(&sim::ranged::Stray::Civilian(staff.pos()))
                    })
            })
            .map(|u| Command::Shoot {
                unit,
                target: u.id(),
            })
            .find(|&c| legal(c))
    };
    if loud && let Some(c) = shoot() {
        return c;
    }
    if let Some(c) = enemies()
        .map(|u| Command::Attack {
            unit,
            target: u.id(),
        })
        .find(|&c| legal(c))
    {
        return c;
    }
    if b.ap(unit) == 0 {
        return Command::EndTurn;
    }
    let mut targets = Vec::new();
    let lead = b.objective().courier().or_else(|| {
        b.units()
            .find(|u| u.side() == Side::Squad && u.down().is_none())
            .map(Unit::id)
    }) == Some(unit);
    match task {
        _ if returning => {
            if let Some(patient) = pickup {
                targets.extend(
                    neighbours_on_level(patient.pos()).filter(|&p| p == from || !blocked(p)),
                );
            } else {
                targets.extend(b.objective().markers(b));
            }
        }
        Task::Combat => {
            if let Some(c) = shoot() {
                return c;
            }
            if !memory.last.is_empty() || memory.revisit.is_some_and(visible) {
                memory.revisit = None;
            }
            targets.extend(memory.last.values().copied());
            targets.extend(memory.revisit);
        }
        Task::Investigation => targets.extend(b.objective().markers(b)),
        Task::Containment | Task::Infiltration if lead => targets.extend(b.objective().markers(b)),
        Task::Rescue if !lead => return Command::EndTurn,
        Task::Rescue if memory.escort_sent => {
            // Leave narrow upper decks and stair landings clear for the escort.
            if from.z == 0 && !stairs_link(grid, from, GridPos { z: 1, ..from }) {
                return Command::EndTurn;
            }
            targets.extend(sim::prototype_map::EXITS);
        }
        Task::Rescue | Task::Evacuation => {
            for person in b.crowd().present() {
                if !visible(person.pos())
                    || (task == Task::Rescue && person.id() != STAFF)
                    || person.role() == sim::civilians::Role::Press
                    || person.movement() == Movement::Evacuating
                    || (task != Task::Rescue && person.movement() != Movement::Staying)
                {
                    continue;
                }
                let c = Command::Evacuate {
                    unit,
                    civilian: person.id(),
                };
                if legal(c) {
                    memory.escort_sent = task == Task::Rescue;
                    return c;
                }
                // A fleeing worker spotted across floors may be coming
                // down the same stairs. Wait a phase at a new sighting
                // instead of chasing them across the landing.
                if task == Task::Rescue
                    && person.movement() == Movement::Fleeing
                    && memory.waited_for != Some(person.pos())
                    && from.z != person.pos().z
                {
                    memory.waited_for = Some(person.pos());
                    return Command::EndTurn;
                }
                // A diagonal approach ends out of reach. Find an actual place
                // to give the order and keep the civilian's tile blocked.
                targets.extend(neighbours_on_level(person.pos()).filter(|&p| !blocked(p)));
            }
            if task == Task::Rescue && targets.is_empty() {
                for p in b.objective().markers(b) {
                    if !visible(p) {
                        targets.extend(neighbours_on_level(p).filter(|&q| !blocked(q)));
                    } else {
                        memory.escort_sent = b
                            .crowd()
                            .get(STAFF)
                            .is_some_and(|c| c.movement() == Movement::Evacuating);
                        return Command::EndTurn;
                    }
                }
            }
            if targets.is_empty()
                && from.z > 0
                && stairs_link(
                    grid,
                    from,
                    GridPos {
                        z: from.z - 1,
                        ..from
                    },
                )
                // Give way once. On returning to this landing, let the
                // frontier search continue through the stair.
                && memory.cleared_landings.insert(from)
            {
                targets.extend(neighbours_on_level(from).filter(|&p| !blocked(p)));
            }
        }
        _ => return Command::EndTurn,
    }
    // Each scout contributes its own cone. A flight can be climbed before the landing is visible.
    let (w, h, levels) = grid.dims();
    let r = sim::fog::SIGHT_RADIUS;
    let mut view = Vec::new();
    for x in from.x.saturating_sub(r)..=from.x.saturating_add(r).min(w - 1) {
        for y in from.y.saturating_sub(r)..=from.y.saturating_add(r).min(h - 1) {
            let p = GridPos { x, y, z: from.z };
            if sim::fog::sees_from_facing(grid, from, p, actor.facing()) {
                view.push(p);
                if p.z + 1 < levels && stairs_link(grid, p, GridPos { z: p.z + 1, ..p }) {
                    let top = GridPos { z: p.z + 1, ..p };
                    if visible(top) {
                        view.push(top)
                    }
                }
            }
        }
    }
    memory.seen.extend(view.iter().copied());
    memory.map.remember(grid, view);
    // A flight of stairs itself is a frontier until its landing is known.
    let map = &memory.map;
    let route = |target| {
        find_path(map, from, target, |p| {
            (p != target || task != Task::Combat) && blocked(p)
        })
    };
    let step = |to: GridPos| {
        if !sim::fog::in_front_arc(from, to, actor.facing())
            && to.z == from.z
            && let Some(facing) = sim::fog::Facing::from_step(
                i32::from(to.x) - i32::from(from.x),
                i32::from(to.y) - i32::from(from.y),
            )
        {
            return Command::Turn { unit, facing };
        }
        Command::Move { unit, to }
    };
    // Use a remembered lift only in passing, towards the marked floor.
    // Try each direction once so a search cannot cycle through the lift.
    if task == Task::Infiltration
        && let Some(goal) = targets.first()
        && matches!((from.z, goal.z), (0, 1..) | (1, 0))
        && !memory.used_lift[usize::from(from.z)]
    {
        for &(at, fixture) in map.fixtures() {
            if fixture != sim::grid::Fixture::Lift || at.z != from.z {
                continue;
            }
            let ride = Command::Interact { unit, at };
            if legal(ride) {
                memory.used_lift[usize::from(from.z)] = true;
                return ride;
            }
        }
    }
    // Like the player's cross-floor action, a return trip can take
    // stairs underfoot without having seen the floor below.
    if from.z > 0 && targets.iter().any(|p| p.z < from.z) {
        let to = GridPos {
            z: from.z - 1,
            ..from
        };
        let descend = Command::Move { unit, to };
        if !memory.seen.contains(&to) && legal(descend) {
            return descend;
        }
    }
    targets.sort_by_key(|p| distance(*p, from));
    for &target in &targets {
        if from == target {
            return Command::EndTurn;
        }
        if let Some(path) = route(target)
            && let Some(&to) = path.steps.first()
        {
            let c = step(to);
            if legal(c) {
                return c;
            }
            if b.check(grid, c) == Err(sim::battle::BattleError::NotEnoughAp) {
                return Command::EndTurn;
            }
        }
    }
    // Seek the nearest edge of known terrain, biased toward the objective.
    // Prefer a flight toward the objective over exploring unrelated rooms.
    // A floor switch should outweigh crossing this 24-by-24 section.
    const LEVEL_PENALTY: u32 = 80;
    let mut frontier = Vec::new();
    for p in memory
        .seen
        .iter()
        .copied()
        .filter(|&p| sim::path::is_standable(map, p) && (p == from || !blocked(p)))
    {
        if p.z + 1 < levels
            && stairs_link(map, p, GridPos { z: p.z + 1, ..p })
            && (!memory.seen.contains(&GridPos { z: p.z + 1, ..p })
                || (targets.first().is_some_and(|goal| goal.z > p.z)
                    && p.z >= memory.explored_height
                    && !blocked(GridPos { z: p.z + 1, ..p })))
        {
            let top = GridPos { z: p.z + 1, ..p };
            let penalty = targets
                .first()
                .map_or(0, |&goal| if goal.z > p.z { 0 } else { 2 * LEVEL_PENALTY });
            frontier.push((distance(from, p) + penalty, p, top));
        }
        if let Some(q) =
            neighbours_on_level(p).find(|&q| grid.in_bounds(q) && !memory.seen.contains(&q))
        {
            let goal = targets.first().map_or(0, |&t| distance(p, t));
            frontier.push((
                distance(from, p)
                    + 2 * goal
                    + targets
                        .first()
                        .map_or(0, |t| LEVEL_PENALTY * u32::from(t.z.abs_diff(p.z))),
                p,
                q,
            ));
        }
    }
    // An unseen target can pull scouts back and forth across an aisle.
    // If a search brings us back to the same cell, try a different frontier.
    for (score, _, goal) in &mut frontier {
        *score += memory.searches.get(&(from, *goal)).copied().unwrap_or(0) * LEVEL_PENALTY;
    }
    frontier.sort_unstable();
    // Many upper galleries have frontiers in disconnected rooms.
    // After the first failed searches, reject unreachable candidates in bulk.
    let mut reachable = None;
    for (index, (_, p, q)) in frontier.into_iter().enumerate() {
        if index == 3 {
            reachable = Some(sim::path::reachable(map, from, u32::MAX, blocked));
        }
        if p != from
            && reachable
                .as_ref()
                .is_some_and(|costs| !costs.contains_key(&p))
        {
            continue;
        }
        let to = if p == from {
            q
        } else if let Some(to) = route(p).and_then(|path| path.steps.first().copied()) {
            to
        } else {
            continue;
        };
        let c = step(to);
        match b.check(grid, c) {
            Ok(()) => {
                if matches!(c, Command::Move { .. }) {
                    *memory.searches.entry((from, q)).or_default() += 1;
                }
                return c;
            }
            Err(sim::battle::BattleError::NotEnoughAp) if p != from => return Command::EndTurn,
            _ => {}
        }
    }
    // A visitor can be standing in the only way out of a narrow
    // gallery. Ask them to leave using the ordinary evacuation order.
    if returning || b.objective().courier() == Some(unit) {
        for person in b.crowd().present().iter().filter(|c| visible(c.pos())) {
            let command = Command::Evacuate {
                unit,
                civilian: person.id(),
            };
            if legal(command) {
                return command;
            }
        }
    }
    // A remembered blocker can move while out of sight. If the search
    // runs dry, recheck the route on the next activation.
    memory.occupied.clear();
    Command::EndTurn
}

const MAX_ORDERS: usize = 1000;
const MAX_ROUNDS: u32 = 30;

// Only inspect the full map after the attempt has stopped. This is a static
// route check, not a claim that the mission is winnable or impossible.
fn describe_stall(
    plan: MissionPlan,
    rebuilt: &replay::SimState,
    log: &[replay::Command],
    memory: &Memory,
) -> Result<String, String> {
    let hash = replay::state_hash(rebuilt);
    let b = rebuilt.battle().ok_or("missing replay battle")?;
    let objective = b.objective();
    let markers = objective.markers(b);
    let routes: Vec<_> = b
        .units()
        .filter(|u| {
            u.side() == Side::Squad
                && u.down().is_none()
                && (b.primary_complete()
                    || objective.unattainable(b)
                    || objective.courier().is_none_or(|id| id == u.id()))
        })
        .map(|u| {
            let paths: Vec<_> = markers
                .iter()
                .map(|&goal| {
                    let reachable =
                        |map: &TileGrid| find_path(map, u.pos(), goal, |_| false).is_some();
                    if !reachable(rebuilt.grid()) {
                        "no terrain path"
                    } else if !b.grid_free(goal) && u.pos() != goal {
                        "marker occupied"
                    } else if find_path(rebuilt.grid(), u.pos(), goal, |p| !b.grid_free(p))
                        .is_none()
                    {
                        "route occupied"
                    } else if !reachable(&memory.map) {
                        "unexplored"
                    } else {
                        "open"
                    }
                })
                .collect();
            (u.id(), u.pos(), paths)
        })
        .collect();
    Ok(format!(
        "site={} mission={} task={:?} complete={} objective={} markers={markers:?} routes={routes:?} round={} orders={} hash={hash:016x} log={log:?}",
        plan.location.key(),
        plan.seed,
        plan.task,
        b.primary_complete(),
        objective.status(b),
        b.round_number(),
        log.len()
    ))
}

#[derive(Default)]
pub(super) struct Strategy {
    pub loud: bool,
    pub first_out: bool,
    /// Play the extension for real, then withdraw instead of scoring a wait.
    pub continuous: bool,
    pub capture: bool,
}

pub(super) fn run(
    plan: MissionPlan,
    initial: replay::SimState,
    strategy: Strategy,
    context: impl std::fmt::Display,
) -> Result<Option<(MissionReport, bool)>, String> {
    Ok(run_with_rounds(plan, initial, strategy, context)?
        .map(|(report, withdrew, _)| (report, withdrew)))
}

/// Include the terminal round for comparisons of matched deployments.
pub(super) fn run_with_rounds(
    plan: MissionPlan,
    initial: replay::SimState,
    strategy: Strategy,
    context: impl std::fmt::Display,
) -> Result<Option<(MissionReport, bool, u32)>, String> {
    let Strategy {
        loud,
        first_out,
        continuous,
        capture,
    } = strategy;
    let mut withdrew = false;
    let mut state = initial.clone();

    let mut memory = Memory {
        capture,
        first_out,
        map: state.grid().observed_terrain([]),
        seen: BTreeSet::new(),
        escort_sent: false,
        cleared_landings: BTreeSet::new(),
        waited_for: None,
        used_lift: [false; 2],
        searches: BTreeMap::new(),
        occupied: BTreeSet::new(),
        revisit: None,
        surveyed: Vec::new(),
        explored_height: 0,
        observed_round: 0,
        last: BTreeMap::new(),
    };
    if let Some(b) = state.battle() {
        memory.seen = sim::fog::squad_view(state.grid(), b);
        memory
            .map
            .remember(state.grid(), memory.seen.iter().copied());
    }
    let mut log = Vec::new();
    let mut stall = None;
    loop {
        let b = state.battle().ok_or("missing battle")?;
        // The historical benchmark scores the first deadline. Its extension
        // is diagnostic only. Connected play instead settles the real outcome
        // and can only abandon on a squad activation.
        let overdue = b.round_number() > 2 * MAX_ROUNDS || log.len() >= 2 * MAX_ORDERS;
        if continuous && overdue && b.outcome().is_none() {
            if withdrew || log.len() > 2 * MAX_ORDERS + 100 {
                return Err(format!("could not withdraw: {plan:?}"));
            }
            if let Some(unit) = b
                .active()
                .filter(|&id| b.unit(id).is_some_and(|u| u.side() == Side::Squad))
            {
                // A captured last enemy can leave an unfinished objective on
                // a held map. The UI closes that site with Secure, not Abandon.
                let close = if b.holds_field() {
                    Command::Secure { unit }
                } else {
                    Command::Abandon { unit }
                };
                let command = replay::Command::Battle(close);
                apply(&mut state, &command).map_err(|e| {
                    format!("{context} {} closure refused: {e:?}", plan.location.key())
                })?;
                log.push(command);
                withdrew = true;
                continue;
            }
        }
        if let Some(record) = &stall {
            if b.outcome().is_some()
                || b.round_number() > 2 * MAX_ROUNDS
                || log.len() >= 2 * MAX_ORDERS
            {
                eprintln!(
                    "stall seed={} {context} continuation={:?} {record}",
                    plan.city_seed,
                    b.outcome()
                );
                return Ok(None);
            }
        } else if b.outcome().is_some()
            || (!continuous && (b.round_number() > MAX_ROUNDS || log.len() >= MAX_ORDERS))
        {
            let rebuilt = replay::replay(initial.clone(), &log);
            if replay::state_hash(&rebuilt) != replay::state_hash(&state) {
                return Err(format!("mission diverged on replay: {plan:?}"));
            }
            if b.outcome().is_some() {
                let report = mission_report(&state, plan.context);
                if report != mission_report(&rebuilt, plan.context) {
                    return Err(format!("report diverged on replay: {plan:?}"));
                }
                return Ok(Some((report, withdrew, b.round_number())));
            }
            stall = Some(describe_stall(plan, &rebuilt, &log, &memory)?);
        }
        let actor = b
            .active()
            .and_then(|id| b.unit(id))
            .ok_or("no active unit")?;
        let (round, id) = (b.round_number(), actor.id());
        // Like the game, plan a complete enemy activation once. Asking for just
        // the first command repeatedly would let patrols take extra steps.
        let commands = match actor.side() {
            Side::Faction(_) => return Err("unresolved automatic turn".into()),
            Side::Enemy => plan_turn(state.grid(), b),
            Side::Squad
                if plan.is_opening()
                    || plan.two_taps.is_some()
                    || plan.third_shift.is_some()
                    || plan.early_ward.is_some() =>
            {
                vec![story(state.grid(), b, id)]
            }
            Side::Squad => vec![order(state.grid(), b, actor, loud, &mut memory)],
        };
        if commands.is_empty() {
            return Err("no orders".into());
        }
        let limit = if continuous {
            2 * MAX_ORDERS + 101
        } else if stall.is_some() {
            2 * MAX_ORDERS
        } else {
            MAX_ORDERS
        };
        for command in commands {
            if log.len() >= limit
                || !state
                    .battle()
                    .is_some_and(|b| b.outcome().is_none() && b.same_turn(round, id))
            {
                break;
            }
            apply(&mut state, &replay::Command::Battle(command))
                .map_err(|err| format!("{plan:?} {command:?} {err:?}"))?;
            log.push(replay::Command::Battle(command));
        }
    }
}
