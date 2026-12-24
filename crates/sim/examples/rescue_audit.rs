//! Deployment snapshot. Each civilian is a separate hypothetical collapse.
//! Freeze all occupants, use the cheapest squad route to first-aid reach,
//! and include a lift from its pad or a neighbour. No fog or incoming fire.
use sim::{
    ap::UNITS_PER_AP,
    battle::{Side, in_melee_reach, trial::TrialKind},
    grid::{Fixture, GridPos},
    path::reachable,
    replay::SimState,
    soldiers::STABILISE_AP,
};

fn main() -> Result<(), &'static str> {
    for (name, state) in [
        (
            "Orchard Row",
            sim::orchard::mission(sim::orchard::Party::Four),
        ),
        (
            "East Ward",
            SimState::trial(TrialKind::EastWard)
                .ok_or("East Ward unavailable")?
                .1,
        ),
        (
            "Last Tram",
            SimState::trial(TrialKind::LastTram)
                .ok_or("Last Tram unavailable")?
                .1,
        ),
    ] {
        let b = state.battle().ok_or("missing battle")?;
        let g = state.grid();
        let mut best = std::collections::BTreeMap::new();
        for agent in b.units().filter(|u| u.side() == Side::Squad) {
            let blocked = |p| p != agent.pos() && !b.grid_free(p);
            let mut costs = reachable(g, agent.pos(), u32::MAX, blocked);
            costs.insert(agent.pos(), 0);
            // These cases each have one lift between the first two levels.
            for &(pad, fixture) in g.fixtures() {
                if fixture != Fixture::Lift || pad.z != 0 || blocked(pad) {
                    continue;
                }
                let top = GridPos { z: 1, ..pad };
                if blocked(top) || g.fixture(top) != Some(Fixture::Lift) {
                    continue;
                }
                let Some(cost) = costs
                    .iter()
                    .filter(|&(&p, _)| p.z == 0 && (p == pad || in_melee_reach(g, p, pad)))
                    .map(|(_, v)| *v)
                    .min()
                else {
                    continue;
                };
                let mut upstairs = reachable(g, top, u32::MAX, blocked);
                upstairs.insert(top, 0);
                for (p, extra) in upstairs {
                    let total = cost + u32::from(b.interaction_cost(agent.id(), fixture)) + extra;
                    let prior = costs.entry(p).or_insert(total);
                    *prior = (*prior).min(total);
                }
            }
            for c in b.crowd().present() {
                let cost = costs
                    .iter()
                    .filter(|&(&p, _)| in_melee_reach(g, p, c.pos()))
                    .map(|(_, v)| *v)
                    .min();
                if let Some(walk) = cost {
                    let total = walk + u32::from(STABILISE_AP * UNITS_PER_AP);
                    let prior = best.entry(c.id()).or_insert(total);
                    *prior = (*prior).min(total);
                }
            }
        }
        let budget = u32::from(sim::ap::TURN_AP)
            * u32::from(sim::soldiers::BLEED_OUT_TURNS)
            * u32::from(UNITS_PER_AP);
        let within = best.values().filter(|&&cost| cost <= budget).count();
        println!(
            "{name}  {within}/{} within {} AP",
            b.crowd().present().len(),
            budget / u32::from(UNITS_PER_AP)
        );
        for c in b.crowd().present() {
            let cost = best
                .get(&c.id())
                .map_or("unreachable".into(), |n| format!("{n}/{} AP", UNITS_PER_AP));
            println!("{name}  C{}  {cost}", c.id().0);
        }
    }
    Ok(())
}
