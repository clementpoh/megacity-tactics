//! The first evidence-backed project. The sample keeps its provenance even
//! after the knowledge has spread to every field team.
use super::*;

pub const HEAT_ORGAN_COST: i32 = 10;
pub const HEAT_ORGAN_DAYS: u64 = 1;
pub const HEAT_ORGAN_SPREAD: u8 = 5;
pub const HEAT_ORGAN_EXPOSURE: u8 = 1;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HeatResearch {
    #[default]
    Missing,
    Recovered(DistrictId),
    Studying {
        source: DistrictId,
        ready_day: u64,
    },
    Complete(DistrictId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StokerIntel {
    Unstudied,
    Catalogued,
}

impl StokerIntel {
    /// Combat secures the remains. Investigation collects shed tissue at
    /// the evidence sites, even if the creature is still alive.
    pub fn eligible(task: Task, spread: u8) -> bool {
        matches!(task, Task::Combat | Task::Investigation) && spread >= pressure::INFILTRATED
    }
}

impl Campaign {
    pub fn heat_research(&self) -> HeatResearch {
        self.heat_research
    }

    pub fn researcher_exposure(&self) -> u8 {
        match self.heat_research {
            HeatResearch::Missing | HeatResearch::Recovered(_) => 0,
            HeatResearch::Studying { .. } | HeatResearch::Complete(_) => HEAT_ORGAN_EXPOSURE,
        }
    }

    pub fn stoker_intel(&self, district: DistrictId) -> Option<StokerIntel> {
        if !StokerIntel::eligible(
            self.incident(district)?.task,
            self.conditions(district).spread,
        ) {
            return None;
        }
        Some(if matches!(self.heat_research, HeatResearch::Complete(_)) {
            StokerIntel::Catalogued
        } else {
            StokerIntel::Unstudied
        })
    }

    pub fn study_heat_organ(&mut self) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        let HeatResearch::Recovered(source) = self.heat_research else {
            return Err(CityError::NoSample);
        };
        if self.headquarters.status(Room::Laboratory, self.day()) != RoomStatus::Open {
            return Err(CityError::LabClosed);
        }
        if self.funding < HEAT_ORGAN_COST {
            return Err(CityError::InsufficientFunds);
        }
        self.funding -= HEAT_ORGAN_COST;
        self.pressure.add_spread(source, HEAT_ORGAN_SPREAD);
        self.heat_research = HeatResearch::Studying {
            source,
            ready_day: self.day().saturating_add(HEAT_ORGAN_DAYS),
        };
        Ok(())
    }

    pub(super) fn advance_research(&mut self, events: &mut Vec<CityEvent>) {
        if let HeatResearch::Studying { source, ready_day } = self.heat_research
            && self.day() >= ready_day
        {
            self.heat_research = HeatResearch::Complete(source);
            events.push(CityEvent::HeatOrganCatalogued);
        }
    }
}
