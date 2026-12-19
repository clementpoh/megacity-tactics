//! Unanswered cases draw outside interest on the daily clock.
use crate::{
    grid::FactionId,
    objectives::Task,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
    sites::*,
};
use std::collections::BTreeMap;

pub const TEAMS: [FactionId; 9] = [
    SENATE,
    POWER_UTILITY,
    RESERVE,
    WATER_MONOPOLY,
    BIOTECH_HOUSE,
    PAX,
    PANORAMA,
    SKYWARD,
    CAISSON,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deployment {
    pub faction: FactionId,
    pub host: FactionId,
    pub location: Location,
    pub relation: i8,
}
pub fn assignment(f: FactionId) -> &'static str {
    match f {
        SENATE => "inspectors reviewing the response",
        POWER_UTILITY => "engineers checking the grid",
        RESERVE => "auditors assessing claims",
        WATER_MONOPOLY => "bailiffs inspecting supply",
        BIOTECH_HOUSE => "medics collecting samples",
        PAX => "marshals establishing a cordon",
        PANORAMA => "correspondents interviewing witnesses",
        SKYWARD => "volunteers recruiting residents",
        CAISSON => "stewards escorting workers",
        _ => "local staff",
    }
}
fn interest(f: FactionId) -> Task {
    match f {
        SENATE | RESERVE => Task::Investigation,
        POWER_UTILITY | WATER_MONOPOLY => Task::Containment,
        BIOTECH_HOUSE => Task::Rescue,
        PAX => Task::Combat,
        PANORAMA => Task::Infiltration,
        _ => Task::Evacuation,
    }
}
fn pair(a: FactionId, b: FactionId) -> (FactionId, FactionId) {
    (a.min(b), a.max(b))
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Politics {
    ties: BTreeMap<(FactionId, FactionId), i8>,
    available: BTreeMap<FactionId, u64>,
}
impl Politics {
    pub fn relation(&self, a: FactionId, b: FactionId) -> i8 {
        self.ties.get(&pair(a, b)).copied().unwrap_or(0)
    }
    // Teams choose cases by remit and proximity. Only one crew per faction,
    // one outside team per case. A crew needs a day to return to base.
    pub fn respond(
        &mut self,
        day: u64,
        location: Location,
        host: FactionId,
        task: Task,
        heat: u32,
    ) -> Option<Deployment> {
        let faction = TEAMS
            .into_iter()
            .filter(|&f| f != host && self.available.get(&f).copied().unwrap_or(0) <= day)
            .max_by_key(|&f| {
                let local = Building::LANDMARKS
                    .iter()
                    .any(|b| b.owner(host) == f && b.district() == location.building().district());
                let publicity =
                    heat >= crate::scrutiny::PRESS_ARRIVES && matches!(f, PANORAMA | PAX);
                let score = 8 * i16::from(interest(f) == task)
                    + 4 * i16::from(local)
                    + 7 * i16::from(publicity)
                    + i16::from(self.relation(f, host));
                (score, (day + u64::from(f.0)) % 10)
            })?;
        self.available.insert(faction, day.saturating_add(2));
        let change = if matches!(faction, PANORAMA | RESERVE | SKYWARD) {
            -1
        } else {
            1
        };
        let tie = self.ties.entry(pair(faction, host)).or_default();
        *tie = (*tie + change).clamp(-4, 4);
        Some(Deployment {
            faction,
            host,
            location,
            relation: *tie,
        })
    }
}
