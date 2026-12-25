//! The gangs and private forces that factions hire (ADR 0053). The player sees which
//! group a patrol belongs to. Who paid for it has to be found out from a captive.
use crate::{
    grid::FactionId,
    issue::FULL_DAY,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY},
    sites::{PAX, RESERVE, SKYWARD},
};

/// How much likelier a group is to work for its usual client than for anyone else.
/// Low enough that seeing the group is a hint and never proof.
pub const USUAL_WEIGHT: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Crew {
    Tallymen,
    Sumpers,
    Ferrymen,
    QuietHours,
    OldGarrison,
}

impl Crew {
    pub const ALL: [Self; 5] = [
        Self::Tallymen,
        Self::Sumpers,
        Self::Ferrymen,
        Self::QuietHours,
        Self::OldGarrison,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tallymen => "the Tallymen",
            Self::Sumpers => "the Sumpers",
            Self::Ferrymen => "the Ferrymen",
            Self::QuietHours => "Quiet Hours",
            Self::OldGarrison => "the Old Garrison",
        }
    }

    /// What one of them is called.
    pub fn member(self) -> &'static str {
        match self {
            Self::Tallymen => "Tallyman",
            Self::Sumpers => "Sumper",
            Self::Ferrymen => "Ferryman",
            Self::QuietHours => "Quiet Hours guard",
            Self::OldGarrison => "Old Garrison soldier",
        }
    }

    /// A fixed name for recordings.
    pub fn key(self) -> &'static str {
        match self {
            Self::Tallymen => "tallymen",
            Self::Sumpers => "sumpers",
            Self::Ferrymen => "ferrymen",
            Self::QuietHours => "quiet-hours",
            Self::OldGarrison => "old-garrison",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }

    pub fn usual_client(self) -> FactionId {
        match self {
            Self::Tallymen => RESERVE,
            Self::Sumpers => POWER_UTILITY,
            Self::Ferrymen => SKYWARD,
            Self::QuietHours => BIOTECH_HOUSE,
            Self::OldGarrison => PAX,
        }
    }

    /// The first campaign day on which anyone can hire them.
    pub fn first_day(self) -> u64 {
        match self {
            Self::OldGarrison => FULL_DAY,
            _ => 1,
        }
    }

    /// Guards are paid to keep a place, so they never go hunting. They leave once the
    /// contract costs more than it pays.
    pub fn holds_ground(self) -> bool {
        self == Self::QuietHours
    }

    /// Collectors take someone who owes, or someone their debtor will pay for.
    pub fn takes_people(self) -> bool {
        self == Self::Tallymen
    }

    /// Water thieves open the pipes wherever they work.
    pub fn breaks_mains(self) -> bool {
        self == Self::Sumpers
    }

    /// Who `client` sends to raid `host`. Nobody raids their own usual client.
    pub fn hired(client: FactionId, host: FactionId, day: u64, seed: u64) -> Option<Self> {
        let free = Self::ALL
            .into_iter()
            .filter(|c| day >= c.first_day() && c.usual_client() != host);
        let hat: Vec<Self> = free
            .flat_map(|c| {
                let usual = c.usual_client() == client;
                (0..if usual { USUAL_WEIGHT } else { 1 }).map(move |_| c)
            })
            .collect();
        // The low bits already decide who pays, and the middle ones which clue turns up.
        let pick = (seed >> 32).checked_rem(hat.len() as u64)?;
        hat.get(usize::try_from(pick).ok()?).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factions::TEAMS;
    use std::collections::BTreeMap;

    fn counts(client: FactionId, host: FactionId, day: u64) -> BTreeMap<Crew, u64> {
        let mut counts = BTreeMap::new();
        for n in 0..840_u64 {
            let crew = Crew::hired(client, host, day, n << 32).unwrap();
            *counts.entry(crew).or_default() += 1;
        }
        counts
    }

    #[test]
    fn a_group_hints_at_its_usual_client_and_proves_nothing() {
        for client in TEAMS {
            for host in TEAMS.into_iter().filter(|&h| h != client) {
                let seen = counts(client, host, FULL_DAY);
                let free = Crew::ALL.into_iter().filter(|c| c.usual_client() != host);
                assert!(seen.keys().copied().eq(free), "{client:?} against {host:?}");
                let fewest = seen.values().min().unwrap();
                for (crew, times) in &seen {
                    let usual = crew.usual_client() == client;
                    let weight = if usual { USUAL_WEIGHT } else { 1 };
                    assert_eq!(*times, fewest * weight, "{crew:?} for {client:?}");
                }
            }
        }
    }

    #[test]
    fn the_old_garrison_comes_late() {
        let host = crate::sites::SENATE;
        let early = counts(PAX, host, FULL_DAY - 1);
        assert_eq!(early.len(), 4);
        assert!(!early.contains_key(&Crew::OldGarrison));
        assert!(counts(PAX, host, FULL_DAY).contains_key(&Crew::OldGarrison));
    }

    #[test]
    fn recorded_names_read_back() {
        for crew in Crew::ALL {
            assert_eq!(Crew::from_key(crew.key()), Some(crew));
        }
        assert_eq!(Crew::from_key("pax"), None);
    }
}
