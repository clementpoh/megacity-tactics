//! Simple scripted defenders for a raid on the office. They shoot at whoever they can see and
//! never aim, kneel or guard, so a player should do better.
use sim::{
    battle::{Battle, Command, Side},
    enemy_ai::plan_turn,
    grid::TileGrid,
    path::find_path,
    replay::{SimState, apply},
    turn::UnitId,
};

/// Rounds after which a raid that nobody settles is given up as a stall.
const MAX_ROUNDS: u32 = 60;
const MAX_TURNS: u32 = 4000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// Does nothing at all.
    #[allow(dead_code)]
    Idle,
    /// Holds its post and shoots.
    Hold,
    /// Shoots, and otherwise goes to the prize or whoever has it.
    #[allow(dead_code)]
    Chase,
}

fn order(grid: &TileGrid, b: &Battle, id: UnitId, policy: Policy) -> Command {
    let Some(me) = b.unit(id).filter(|_| policy != Policy::Idle) else {
        return Command::EndTurn;
    };
    let shot = b
        .units()
        .filter(|u| u.side() == Side::Enemy && !u.is_shell() && u.down().is_none())
        .map(|u| (u.hp(), u.id()))
        .filter_map(|(hp, target)| {
            let shot = Command::Shoot { unit: id, target };
            b.check(grid, shot).ok().map(|_| (hp, shot))
        })
        .min_by_key(|(hp, _)| *hp);
    if let Some((_, shot)) = shot {
        return shot;
    }
    if policy == Policy::Hold {
        return Command::EndTurn;
    }
    let from = me.pos();
    b.objective()
        .markers(b)
        .into_iter()
        .take(1)
        .flat_map(|goal| sim::grid::neighbours_on_level(goal).chain([goal]))
        .filter_map(|to| find_path(grid, from, to, |p| p != from && !b.grid_free(p)))
        .min_by_key(|path| path.cost)
        .and_then(|path| path.steps.first().copied())
        .map(|to| Command::Move { unit: id, to })
        .filter(|&c| b.check(grid, c).is_ok())
        .unwrap_or(Command::EndTurn)
}

/// Play the raid to its end, or until it stalls. `watch` sees the battle before every turn.
pub fn play(state: &mut SimState, policy: Policy, mut watch: impl FnMut(&Battle)) {
    for _ in 0..MAX_TURNS {
        let Some(b) = state.battle() else { break };
        watch(b);
        if b.outcome().is_some() || b.round_number() > MAX_ROUNDS {
            break;
        }
        let Some(id) = b.active() else { break };
        let orders = if b.unit(id).is_some_and(|u| u.side() == Side::Enemy) {
            plan_turn(state.grid(), b)
        } else {
            vec![order(state.grid(), b, id, policy)]
        };
        for order in orders {
            if apply(state, &sim::replay::Command::Battle(order)).is_err() {
                break;
            }
        }
    }
}
