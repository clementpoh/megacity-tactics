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

struct Memory {
    map: TileGrid,
    seen: BTreeSet<GridPos>,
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
    let blocked = |p| {
        b.units().any(|u| u.side() == Side::Squad && u.pos() == p)
            || (visible(p) && !b.grid_free(p))
    };
    memory.last.retain(|_, p| !visible(*p));
    for u in b
        .units()
        .filter(|u| u.side() == Side::Enemy && visible(u.pos()))
    {
        memory.last.insert(u.id(), u.pos());
    }
    let unit = actor.id();
    let from = actor.pos();
    let task = b.objective().task();
    let legal = |c| b.check(grid, c).is_ok();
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
    let enemies = || {
        b.units()
            .filter(|u| u.side() == Side::Enemy && visible(u.pos()))
    };
    let shoot = || {
        enemies()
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
    let lead = b
        .units()
        .find(|u| u.side() == Side::Squad && u.down().is_none())
        .map(Unit::id)
        == Some(unit);
    match task {
        Task::Combat => {
            if let Some(c) = shoot() {
                return c;
            }
            targets.extend(memory.last.values().copied());
        }
        Task::Investigation => targets.extend(b.objective().markers(b)),
        Task::Containment | Task::Infiltration if lead => targets.extend(b.objective().markers(b)),
        Task::Rescue if !lead => return Command::EndTurn,
        Task::Rescue | Task::Evacuation => {
            for person in b.crowd().present() {
                if !visible(person.pos())
                    || (task == Task::Rescue && person.id() != STAFF)
                    || person.role() == sim::civilians::Role::Press
                    || person.movement() != Movement::Staying
                {
                    continue;
                }
                let c = Command::Evacuate {
                    unit,
                    civilian: person.id(),
                };
                if legal(c) {
                    return c;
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
    let occupied: BTreeSet<_> = b
        .units()
        .map(Unit::pos)
        .chain(b.crowd().present().iter().map(|c| c.pos()))
        .filter(|&p| blocked(p))
        .collect();
    let route = |target| find_path(map, from, target, |p| p != target && occupied.contains(&p));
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
    let mut frontier = Vec::new();
    for p in memory
        .seen
        .iter()
        .copied()
        .filter(|&p| sim::path::is_standable(map, p) && (p == from || !occupied.contains(&p)))
    {
        if p.z + 1 < levels
            && stairs_link(map, p, GridPos { z: p.z + 1, ..p })
            && !memory.seen.contains(&GridPos { z: p.z + 1, ..p })
        {
            let top = GridPos { z: p.z + 1, ..p };
            let penalty = targets
                .first()
                .map_or(0, |&goal| if goal.z > p.z { 0 } else { 60 });
            frontier.push((distance(from, p) + penalty, p, top));
        }
        if let Some(q) =
            neighbours_on_level(p).find(|&q| grid.in_bounds(q) && !memory.seen.contains(&q))
        {
            let goal = targets.first().map_or(0, |&t| distance(p, t));
            frontier.push((distance(from, p) + 2 * goal, p, q));
        }
    }
    frontier.sort_unstable();
    for (_, p, q) in frontier {
        if p == from {
            let c = step(q);
            if legal(c) {
                return c;
            }
        } else if let Some(path) = route(p)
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
    Command::EndTurn
}

pub(super) fn run(plan: MissionPlan, loud: bool) -> Result<Option<MissionReport>, String> {
    let mut state = plan.start();
    let (w, h, l) = state.grid().dims();
    let mut memory = Memory {
        map: TileGrid::new(w, h, l),
        seen: BTreeSet::new(),
        last: BTreeMap::new(),
    };
    if let Some(b) = state.battle() {
        memory.seen = sim::fog::squad_view(state.grid(), b);
        memory
            .map
            .remember(state.grid(), memory.seen.iter().copied());
    }
    let mut sent = 0;
    loop {
        let b = state.battle().ok_or("missing battle")?;
        if b.outcome().is_some() {
            return Ok(Some(mission_report(&state, plan.context)));
        }
        if b.round_number() > 30 || sent >= 1000 {
            return Ok(None);
        }
        let actor = b
            .active()
            .and_then(|id| b.unit(id))
            .ok_or("no active unit")?;
        let (round, id) = (b.round_number(), actor.id());
        // Like the game, plan a complete enemy activation once. Asking for just
        // the first command repeatedly would let patrols take extra steps.
        let commands = match actor.side() {
            Side::Enemy => plan_turn(state.grid(), b),
            Side::Squad => vec![order(state.grid(), b, actor, loud, &mut memory)],
        };
        if commands.is_empty() {
            return Err("no orders".into());
        }
        for command in commands {
            if sent >= 1000
                || !state
                    .battle()
                    .is_some_and(|b| b.outcome().is_none() && b.same_turn(round, id))
            {
                break;
            }
            apply(&mut state, &replay::Command::Battle(command))
                .map_err(|err| format!("{plan:?} {command:?} {err:?}"))?;
            sent += 1;
        }
    }
}
