//! The Morning Shift precedes the ordinary day clock (ADR 0039).
use super::*;
use crate::{orchard, soldiers::TOMAS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpeningFile {
    pub search: orchard::Search,
    pub disclosure: Disclosure,
}

impl MissionPlan {
    /// Only this operation keeps the empty second badge. A later deployment
    /// of the same people is an ordinary, consecutively numbered squad.
    pub fn is_opening(self) -> bool {
        self.lineup.is_some_and(Lineup::is_opening)
    }
}

impl Campaign {
    /// The opening mission and founders are authored. `seed` decides the calls and
    /// applicants that follow.
    pub fn opening(seed: u64) -> Self {
        let mut city = Self::empty(
            prototype_districts(),
            seed,
            Pacing::CurrentFrom(1),
            Roster::founders(seed),
        );
        city.casebook.lift_case();
        let location = Location::ORCHARD;
        let district = location.building().district();
        city.mission = Some(MissionPlan {
            response: crate::city::ResponseRules::Original,
            contact: None,
            stoker: None,
            large_stoker: false,
            conditions: Some(city.conditions(district)),
            lineup: Some(Lineup::founders()),
            city_seed: city.city_seed,
            task: Task::Evacuation,
            team: None,
            location,
            district,
            context: MissionContext {
                district_owner: BIOTECH_HOUSE,
                stance: Stance::Requested,
            },
            heat: 0,
            seed: orchard::SEED,
        });
        city
    }

    /// Tomas remains a separate case, outside the district recovery queue.
    pub fn opening_file(&self) -> Option<OpeningFile> {
        self.opening
    }

    pub fn inspector_disposition(&self) -> Option<Disposition> {
        self.history(TOMAS).rev().find_map(|e| match e.event {
            ServiceEvent::Contact {
                contact,
                disposition,
                ..
            } if contact.connection == Connection::InspectionCrew => Some(disposition),
            _ => None,
        })
    }
}
