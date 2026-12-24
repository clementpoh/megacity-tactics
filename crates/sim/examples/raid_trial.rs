//! Plays the raid on the office many times with simple scripted defenders, to see how hard it
//! is and what decides it. The scripts shoot at whoever they can see and never aim, kneel or
//! guard, so a player should do better.
//!   cargo run --release -p sim --example raid_trial -- [seeds]
use sim::{
    battle::{Battle, Command, Outcome, Side, raid::Custody},
    enemy_ai::plan_turn,
    grid::TileGrid,
    office,
    path::find_path,
    replay::apply,
    turn::UnitId,
};
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    /// Does nothing at all.
    Idle,
    /// Holds its post and shoots.
    Hold,
    /// Shoots, and otherwise goes to the prize or whoever has it.
    Chase,
}

fn order(grid: &TileGrid, b: &Battle, id: UnitId, policy: Policy) -> Command {
    let Some(me) = b.unit(id).filter(|_| policy != Policy::Idle) else {
        return Command::EndTurn;
    };
    let shot = b
        .units()
        .filter(|u| u.side() == Side::Enemy && u.down().is_none())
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

fn main() {
    let seeds = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200_u64);
    for policy in [Policy::Idle, Policy::Hold, Policy::Chase] {
        let mut won = 0;
        let mut taken = 0;
        let mut stalled = 0;
        let mut agents_down = 0;
        let mut staff_dead = 0;
        let mut rounds = Vec::new();
        for seed in 0..seeds {
            let mut state = office::mission(seed);
            let mut stolen = false;
            for _ in 0..4000 {
                let Some(b) = state.battle() else { break };
                stolen |= matches!(
                    b.raid().map(|r| r.custody()),
                    Some(Custody::Taken { .. } | Custody::Lost)
                );
                if b.outcome().is_some() || b.round_number() > 60 {
                    break;
                }
                let Some(id) = b.active() else { break };
                let orders = if b.unit(id).is_some_and(|u| u.side() == Side::Enemy) {
                    plan_turn(state.grid(), b)
                } else {
                    vec![order(state.grid(), b, id, policy)]
                };
                for order in orders {
                    if apply(&mut state, &sim::replay::Command::Battle(order)).is_err() {
                        break;
                    }
                }
            }
            let Some(b) = state.battle() else { continue };
            match b.outcome() {
                Some(Outcome::SquadWon) => won += 1,
                Some(Outcome::EnemyWon) => {}
                None => stalled += 1,
            }
            taken += u64::from(stolen);
            agents_down += 4 - b.living(Side::Squad);
            staff_dead += b.crowd().dead().len();
            rounds.push(Reverse(b.round_number()));
        }
        rounds.sort();
        println!(
            "{policy:?}: held {won}/{seeds}, captive taken at some point {taken}, unfinished {stalled}, \
             agents down {agents_down}, staff killed {staff_dead}, median round {}",
            rounds.get(rounds.len() / 2).map_or(0, |r| r.0)
        );
    }
}
