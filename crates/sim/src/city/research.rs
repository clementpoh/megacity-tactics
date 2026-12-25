//! Evidence-backed laboratory projects. The sample keeps its provenance even
//! after the knowledge has spread to every field team.
use super::*;

use crate::battle::{
    early_ward::{Disposition, PATIENTS},
    shift::Roll,
};
use crate::civilians::CivilianId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diagnosis {
    Trauma,
    Exposure,
    ActiveLink,
}

/// Care follows a confirmed finding. Suppression never changes the diagnosis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatientCare {
    Ordinary,
    Monitoring,
    Isolation(Suppression),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suppression {
    Awaiting,
    Underway { ready_day: u64 },
    Stable,
}

pub const THERAPY_COST: i32 = 10;
pub const THERAPY_DAYS: u64 = 1;

/// Further days after the B42 debrief has advanced the clock.
pub const REPORT_DAYS: u64 = 3;
pub const ROLL_REPORT_DAYS: u64 = 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Returnees {
    DasAndOkoro,
    Das,
    Okoro,
    Porter,
}

pub const STUDY_COST: i32 = 10;
pub const STUDY_DAYS: u64 = 1;
pub const STUDY_SPREAD: u8 = 5;
pub const STUDY_EXPOSURE: u8 = 1;

pub const ESCAPE_DAY: u64 = 4;
pub const RETURN_FEE: i32 = 15;
pub const RETURN_STANDING: i32 = 3;
/// Cancel the ordinary victory credit and leave a three-point dispute.
pub const RETAIN_STANDING: i32 = -crate::results::VICTORY_STANDING - 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpecimenChoice {
    Return,
    Retain,
}

impl SpecimenChoice {
    pub fn payment(self) -> i32 {
        match self {
            Self::Return => RETURN_FEE,
            Self::Retain => 0,
        }
    }
    pub fn standing(self) -> i32 {
        match self {
            Self::Return => RETURN_STANDING,
            Self::Retain => RETAIN_STANDING,
        }
    }
}
impl MissionPlan {
    pub fn recovers_vatborn(&self, report: &MissionReport) -> bool {
        self.graft == Some(Graft::Vatborn)
            && report.outcome == Some(crate::battle::Outcome::SquadWon)
    }
}

pub type HeatResearch = Research;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Research {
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

    /// The Catalogue cards this campaign has earned (ADR 0050).
    pub fn catalogue(&self) -> Vec<crate::catalogue::Entry> {
        use crate::catalogue::Card;
        let complete = |research| matches!(research, Research::Complete(_));
        let mut studied = std::collections::BTreeSet::new();
        if complete(self.heat_research) {
            studied.insert(Card::Stoker);
        }
        // U3 also explains the Bulwark's grafts (ADR 0046).
        if complete(self.vatborn_research) {
            studied.extend([Card::Vatborn, Card::Bulwark]);
        }
        crate::catalogue::entries(&self.creatures, &studied, |p| self.researched(p))
    }

    pub fn researcher_exposure(&self) -> u8 {
        let spared = |r, study| {
            if self.has_notes(study) {
                Research::Missing
            } else {
                r
            }
        };
        [
            spared(self.heat_research, Knowledge::HeatOrgan),
            spared(self.vatborn_research, Knowledge::VatbornTissue),
            self.assessment,
            self.screening,
        ]
        .into_iter()
        .map(|r| match r {
            Research::Missing | Research::Recovered(_) => 0,
            Research::Studying { .. } | Research::Complete(_) => STUDY_EXPOSURE,
        })
        .sum::<u8>()
        .saturating_add(self.held_exposure())
        .saturating_add(self.question_exposure())
        .saturating_add(self.web_exposure())
        .saturating_add(self.false_lead_exposure())
    }

    pub fn vatborn_research(&self) -> Research {
        self.vatborn_research
    }

    pub fn stoker_intel(&self, district: DistrictId) -> Option<StokerIntel> {
        let incident = self.incident(district)?;
        if incident.graft.is_some()
            || incident.location == Location::OFFICE
            || !StokerIntel::eligible(incident.task, self.conditions(district).spread)
        {
            return None;
        }
        Some(if matches!(self.heat_research, HeatResearch::Complete(_)) {
            StokerIntel::Catalogued
        } else {
            StokerIntel::Unstudied
        })
    }

    pub(super) fn schedule_returnees(&mut self, roll: Roll) {
        let delay = if roll == Roll::Bureau {
            ROLL_REPORT_DAYS
        } else {
            REPORT_DAYS
        };
        self.returnees_due = Some(self.day().saturating_add(1 + delay));
    }

    /// Only confirmed survivors can appear in the ward report. The separate
    /// Caisson incident never resolves anyone on the inspection register.
    pub fn returnees(&self) -> Option<Returnees> {
        if self.assessment == Research::Missing {
            return None;
        }
        let safe = |who| self.original_finding(who) == Some(Finding::Safe);
        Some(match (safe(Inspector::Das), safe(Inspector::Okoro)) {
            (true, true) => Returnees::DasAndOkoro,
            (true, false) => Returnees::Das,
            (false, true) => Returnees::Okoro,
            (false, false) => Returnees::Porter,
        })
    }

    pub fn screening(&self) -> Research {
        self.screening
    }

    /// Independent of who reached an exit first or when the order was placed.
    pub fn diagnosis(&self, patient: CivilianId) -> Option<Diagnosis> {
        if !matches!(self.screening, Research::Complete(_)) {
            return None;
        }
        let i = PATIENTS.iter().position(|&id| id == patient)?;
        if self.opening?.ward?.patients[i] != Disposition::Evacuated {
            return None;
        }
        let cases = [
            Diagnosis::Trauma,
            Diagnosis::Exposure,
            Diagnosis::ActiveLink,
        ];
        Some(cases[(i + (self.city_seed % 3) as usize) % cases.len()])
    }

    pub fn patient_care(&self, patient: CivilianId) -> Option<PatientCare> {
        Some(match self.diagnosis(patient)? {
            Diagnosis::Trauma => PatientCare::Ordinary,
            Diagnosis::Exposure => PatientCare::Monitoring,
            Diagnosis::ActiveLink => PatientCare::Isolation(self.suppression),
        })
    }

    // The three findings are a permutation, so at most one evacuee is linked.
    pub fn linked_patient(&self) -> Option<CivilianId> {
        PATIENTS
            .into_iter()
            .find(|&id| self.diagnosis(id) == Some(Diagnosis::ActiveLink))
    }

    pub fn can_suppress_link(&self) -> Result<(), CityError> {
        self.office_available()?;
        if self.suppression != Suppression::Awaiting || self.linked_patient().is_none() {
            return Err(CityError::NoLinkedPatient);
        }
        if self.funding < THERAPY_COST {
            return Err(CityError::InsufficientFunds);
        }
        Ok(())
    }

    /// The current custodian administers the course, independently of the lab.
    pub fn suppress_link(&mut self) -> Result<(), CityError> {
        self.can_suppress_link()?;
        self.funding -= THERAPY_COST;
        self.suppression = Suppression::Underway {
            ready_day: self.day().saturating_add(THERAPY_DAYS),
        };
        Ok(())
    }

    pub fn screen_patients(&mut self) -> Result<(), CityError> {
        let Some(report) = self.opening.and_then(|f| f.ward) else {
            return Err(CityError::NoSample);
        };
        if !matches!(self.assessment, Research::Complete(_)) {
            return Err(CityError::NoSample);
        }
        let mut order = self.commission(self.screening, STUDY_COST)?;
        // Without the door log, repeat the observation. The hospital needs a day to release records.
        if let Research::Studying { ready_day, .. } = &mut order {
            *ready_day = ready_day
                .saturating_add(u64::from(!report.ward.checked) + u64::from(report.ward.transfer));
        }
        self.screening = order;
        Ok(())
    }

    pub fn assessment(&self) -> Research {
        self.assessment
    }

    pub fn assess_exposure(&mut self) -> Result<(), CityError> {
        self.assessment = self.commission(self.assessment, STUDY_COST)?;
        Ok(())
    }

    pub fn study_heat_organ(&mut self) -> Result<(), CityError> {
        self.heat_research = self.commission(self.heat_research, self.study_cost())?;
        self.take_notes(Knowledge::HeatOrgan);
        Ok(())
    }

    pub fn study_vatborn(&mut self) -> Result<(), CityError> {
        self.vatborn_research = self.commission(self.vatborn_research, self.study_cost())?;
        self.take_notes(Knowledge::VatbornTissue);
        Ok(())
    }

    fn commission(&mut self, project: Research, cost: i32) -> Result<Research, CityError> {
        self.office_available()?;
        let Research::Recovered(source) = project else {
            return Err(CityError::NoSample);
        };
        if self.headquarters.status(Room::Laboratory, self.day()) != RoomStatus::Open {
            return Err(CityError::LabClosed);
        }
        if self.funding < cost {
            return Err(CityError::InsufficientFunds);
        }
        self.funding -= cost;
        self.pressure.add_spread(source, self.study_spread());
        Ok(Research::Studying {
            source,
            ready_day: self.day().saturating_add(STUDY_DAYS),
        })
    }

    pub(super) fn advance_research(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        if let Suppression::Underway { ready_day } = self.suppression
            && day >= ready_day
            && let Some(id) = self.linked_patient()
        {
            self.suppression = Suppression::Stable;
            events.push(CityEvent::PatientStabilised(id));
        }
        if self.returnees_due.is_some_and(|due| day >= due) {
            self.returnees_due = None;
            self.next_ward = self.next_ward.max(day.saturating_add(1));
            self.assessment = Research::Recovered(Building::Caisson.district());
            events.push(CityEvent::ReturneesObserved);
        }
        for (project, event) in [
            (&mut self.assessment, CityEvent::BaselineFiled),
            (&mut self.screening, CityEvent::ScreeningFiled),
            (&mut self.heat_research, CityEvent::HeatOrganCatalogued),
            (&mut self.vatborn_research, CityEvent::VatbornCatalogued),
        ] {
            if let Research::Studying { source, ready_day } = project {
                if self.headquarters.wrecked(Room::Laboratory) {
                    *ready_day = ready_day.saturating_add(1);
                } else if day >= *ready_day {
                    *project = Research::Complete(*source);
                    events.push(event);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evidence_studies_wait_through_lab_damage_and_repair() {
        let (mut c, _) = Campaign::prototype();
        c.funding = 500;
        for room in [Room::Quarters, Room::Laboratory, Room::Containment] {
            c.restore(room).unwrap();
            for _ in 0..room.days() {
                c.wait().unwrap();
            }
        }
        let source = Building::Caisson.district();
        let id = CaptiveId(1);
        c.vatborn_research = Research::Complete(source);
        c.captives.push(Held {
            id,
            kind: crate::battle::UnitKind::Vatborn,
            large: false,
            owner: None,
            crew: None,
            host: crate::sites::CAISSON,
            district: source,
            sample: false,
            day: c.day(),
            talked: false,
        });
        c.question(id).unwrap();
        c.assessment = Research::Recovered(source);
        c.assess_exposure().unwrap();
        c.headquarters.wreck(Room::Laboratory);
        c.wait().unwrap();
        c.restore(Room::Laboratory).unwrap();
        c.wait().unwrap();
        assert!(
            matches!(c.assessment(),Research::Studying {ready_day,..} if ready_day == c.day()+1)
        );
        assert_eq!(c.questioning(id), Some(1));
        c.wait().unwrap();
        assert!(c.learned(LiveFinding::Vatborn));
        assert_eq!(c.assessment(), Research::Complete(source));
    }
}
