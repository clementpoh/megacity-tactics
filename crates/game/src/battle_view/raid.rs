//! A raid on the office (ADR 0017) in words: the order of the moment, and how it ended.
use sim::battle::{
    Battle, Outcome, Side,
    raid::{Custody, Prize, Raid},
};
use sim::office::STREET;

/// The house's own floors. The street is at the top.
pub(crate) fn floor(z: u8) -> String {
    match STREET.checked_sub(z) {
        Some(depth @ 1..) => format!("Basement {depth}"),
        _ => "Street floor".into(),
    }
}

pub(crate) fn prize(prize: Prize) -> &'static str {
    match prize {
        Prize::Captive => "the captive",
        Prize::Papers => "the copied papers",
    }
}

/// What the squad has to do now, and what the raiders are up to.
pub(super) fn orders(b: &Battle, raid: Raid) -> [String; 3] {
    let name = prize(raid.prize());
    let (order, hint) = match raid.custody() {
        Custody::Kept(at) => (
            format!("Keep the raiders away from {name}."),
            format!("{} · Taken if a raider ends a turn there", floor(at.z)),
        ),
        Custody::Taken { by, at } => (
            format!("Stop E{} before the street door.", by.0),
            format!("{} · Has {name}", floor(at.z)),
        ),
        Custody::Dropped(at) => (
            format!("Get an agent beside {name}."),
            format!("{} · A raider can pick it up again", floor(at.z)),
        ),
        Custody::Recovered => (
            format!("You have {name}. See the raiders off."),
            "They are making for the street".into(),
        ),
        Custody::Lost => (
            format!("They got away with {name}."),
            "The raid is over".into(),
        ),
    };
    let left = format!("Raiders left  {}", b.living(Side::Enemy));
    [order, hint, left]
}

/// The line under the results heading.
pub(crate) fn outcome(raid: Raid, outcome: Option<Outcome>) -> String {
    let name = prize(raid.prize());
    match (raid.custody(), outcome) {
        (Custody::Lost, _) => format!("The raiders left with {name}."),
        (_, Some(Outcome::SquadWon)) => format!("The office held. You still have {name}."),
        _ => format!("Nobody was left to defend the office. The raiders have {name}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{battle_view::BattleSim, fog::FogMemory, playtest::Study};

    #[test]
    fn the_squad_knows_its_own_office_from_the_start() {
        let mut sim = BattleSim::new(sim::prototype_map::prototype_state());
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        sim.launch_study(Study::Office);
        memory.refresh(&sim);
        let grid = sim.state().grid();
        assert!(grid.iter().all(|(p, _)| memory.knows(p)));
        assert!(
            memory.visible.len() < memory.snapshot().len(),
            "knowing the rooms is not the same as seeing who is in them"
        );
    }

    #[test]
    fn the_orders_name_the_prize_and_the_floor() {
        let mut sim = BattleSim::new(sim::prototype_map::prototype_state());
        sim.launch_study(Study::Office);
        let b = sim.battle().unwrap();
        let raid = b.raid().unwrap();
        let [order, hint, left] = orders(b, raid);
        assert_eq!(order, "Keep the raiders away from the captive.");
        assert!(hint.starts_with("Basement 2"), "{hint}");
        assert_eq!(left, "Raiders left  4");
        assert_eq!(
            outcome(raid, Some(Outcome::SquadWon)),
            "The office held. You still have the captive."
        );
    }
}
