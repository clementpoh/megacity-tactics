//! Plays the raid on the office many times with simple scripted defenders, to see how hard it
//! is and what decides it. The scripts shoot at whoever they can see and never aim, kneel or
//! guard, so a player should do better.
//! Raiders carry what their client issues on that day of the campaign (ADR 0022).
//!   cargo run --release -p sim --example raid_trial -- [seeds]
#[path = "support/defence.rs"]
mod defence;
use defence::{Policy, play};
use sim::{
    battle::{Outcome, Side, raid::Custody},
    issue::Grade,
    office,
};
use std::cmp::Reverse;

fn main() {
    let seeds = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200_u64);
    for (grade, policy) in [Grade::House, Grade::Full]
        .into_iter()
        .flat_map(|g| [Policy::Idle, Policy::Hold, Policy::Chase].map(|p| (g, p)))
    {
        let mut won = 0;
        let mut taken = 0;
        let mut stalled = 0;
        let mut agents_down = 0;
        let mut staff_dead = 0;
        let mut wrecked = 0;
        let mut broken = 0;
        let mut rounds = Vec::new();
        for seed in 0..seeds {
            let mut state = office::raid(seed, grade);
            let mut stolen = false;
            play(&mut state, policy, |b| {
                stolen |= matches!(
                    b.raid().map(|r| r.custody()),
                    Some(Custody::Taken { .. } | Custody::Lost)
                );
            });
            let Some(b) = state.battle() else { continue };
            match b.outcome() {
                Some(Outcome::SquadWon) => won += 1,
                Some(Outcome::EnemyWon) => {}
                None => stalled += 1,
            }
            taken += u64::from(stolen);
            agents_down += 4 - b.living(Side::Squad);
            staff_dead += b.crowd().dead().len();
            broken += state
                .grid()
                .iter()
                .filter(|(_, p)| p.is_some_and(|p| p.kind == sim::grid::PartKind::Rubble))
                .count();
            let context = sim::results::MissionContext {
                district_owner: sim::sites::SENATE,
                stance: sim::results::Stance::Requested,
            };
            let raid = sim::results::mission_report(&state, context).raid;
            wrecked += raid.map_or(0, |after| after.wrecked.len());
            rounds.push(Reverse(b.round_number()));
        }
        rounds.sort();
        println!(
            "{grade:?} kit, {policy:?}: held {won}/{seeds}, captive taken at some point {taken}, unfinished {stalled}, \
             agents down {agents_down}, staff killed {staff_dead}, rooms wrecked {wrecked}, parts broken {broken}, median round {}",
            rounds.get(rounds.len() / 2).map_or(0, |r| r.0)
        );
    }
}
