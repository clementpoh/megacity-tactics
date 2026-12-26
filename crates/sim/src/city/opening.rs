//! The Morning Shift precedes the ordinary day clock (ADR 0039).
use super::*;
use crate::{
    battle::taps::{Ledger, Passage},
    orchard,
    soldiers::TOMAS,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpeningFile {
    pub ward: Option<crate::battle::early_ward::Report>,
    pub below: Option<crate::battle::shift::Report>,
    pub encounter: Option<crate::battle::taps::Encounter>,
    pub search: orchard::Search,
    pub disclosure: Disclosure,
}

impl MissionPlan {
    /// A later deployment of the same people is an ordinary squad.
    pub fn is_opening(self) -> bool {
        self.opening.is_some()
    }
}

/// Who comes back from below with a habit or two, and never says why (ADR 0054). They tap
/// twice, hold doors open and clock in at 06:42.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Changed {
    /// Campaigns begun before ADR 0054 lost Tomas in the lift.
    Tomas,
    Silva,
    Yip,
    Bell,
}

impl Changed {
    /// Fixed by the campaign seed. It draws nothing from the campaign's own dice, and never
    /// picks Okoro or Das, who can both be rescued.
    pub fn cast(seed: u64) -> Self {
        // An arbitrary constant keeps this apart from the other streams.
        match Rng::new(seed ^ 0x0642).next_u64() % 3 {
            0 => Self::Silva,
            1 => Self::Yip,
            _ => Self::Bell,
        }
    }
    pub fn inspector(self) -> Option<Inspector> {
        match self {
            Self::Tomas => None,
            Self::Silva => Some(Inspector::Silva),
            Self::Yip => Some(Inspector::Yip),
            Self::Bell => Some(Inspector::Bell),
        }
    }
    pub fn name(self) -> &'static str {
        self.inspector().map_or("Tomas", Inspector::name)
    }
    /// Stable wire values. Recordings from before ADR 0054 have none.
    pub fn code(self) -> Option<u8> {
        match self {
            Self::Tomas => None,
            Self::Silva => Some(1),
            Self::Yip => Some(2),
            Self::Bell => Some(3),
        }
    }
    pub fn decode(code: Option<u8>) -> Option<Self> {
        [Self::Tomas, Self::Silva, Self::Yip, Self::Bell]
            .into_iter()
            .find(|who| who.code() == code)
    }
}

impl Campaign {
    /// The opening mission and founders are authored. `seed` decides the calls and
    /// applicants that follow.
    pub fn opening(seed: u64) -> Self {
        Self::open_with(seed, Party::Four)
    }

    /// Continue a campaign begun before ADR 0054, in which the lift takes Tomas.
    pub fn opening_without_tomas(seed: u64) -> Self {
        Self::open_with(seed, Party::Six)
    }

    fn open_with(seed: u64, party: Party) -> Self {
        let mut city = Self::empty(
            prototype_districts(),
            seed,
            Pacing::CurrentFrom(1),
            Roster::founders(seed, party),
        );
        city.casebook.lift_case(party);
        let location = Location::ORCHARD;
        let district = location.building().district();
        city.mission = Some(MissionPlan {
            opening: Some(party),
            changed: city.changed(),
            response: crate::city::ResponseRules::Original,
            early_ward: None,
            third_shift: None,
            two_taps: None,
            contact: None,
            graft: None,
            raid: None,
            stoker: None,
            large_stoker: false,
            issue: None,
            crew: None,
            salvage: false,
            spread: false,
            goods: false,
            aid: Aid::default(),
            breach: false,
            borer: false,
            husk: false,
            murmuration: false,
            conditions: Some(city.conditions(district)),
            lineup: Some(Lineup::founders(party)),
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

    /// Who works below in this campaign (ADR 0054).
    pub fn changed(&self) -> Changed {
        if self.casebook.lost_at_lift() {
            Changed::Tomas
        } else {
            Changed::cast(self.city_seed)
        }
    }

    /// The five inspectors remain a separate case, outside the district recovery queue.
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

pub const EMERGENCY_DAY: u64 = 8;
pub const FIRST_LEAD_DAY: u64 = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inspector {
    Silva,
    Okoro,
    Das,
    Yip,
    Bell,
}
pub const INSPECTORS: [Inspector; 5] = [
    Inspector::Silva,
    Inspector::Okoro,
    Inspector::Das,
    Inspector::Yip,
    Inspector::Bell,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    Missing,
    MealSlip,
    Unconfirmed,
    LocalSearch,
    Safe,
    Deceased,
    LowerRegister,
    /// Walking, and gone again. Only the changed worker (ADR 0054).
    Sighted,
    InCustody,
}

impl Inspector {
    pub fn name(self) -> &'static str {
        match self {
            Self::Silva => "A. Silva",
            Self::Okoro => "J. Okoro",
            Self::Das => "P. Das",
            Self::Yip => "L. Yip",
            Self::Bell => "M. Bell",
        }
    }
}
impl Campaign {
    /// The opening report and service history are the authoritative case records.
    pub fn inspector_file(&self, who: Inspector) -> Option<Finding> {
        use crate::battle::early_ward::{Disposition as Fate, Returnee};
        if let Some(r) = self.opening?.ward
            && matches!(
                (r.ward.returnee, who),
                (Returnee::Das, Inspector::Das) | (Returnee::Okoro, Inspector::Okoro)
            )
        {
            return Some(match r.patients[0] {
                Fate::Died => Finding::Deceased,
                Fate::LeftBehind => Finding::Unconfirmed,
                Fate::Evacuated => Finding::Safe,
            });
        }
        self.original_finding(who)
    }

    pub(super) fn original_finding(&self, who: Inspector) -> Option<Finding> {
        let file = self.opening?;
        Some(match who {
            Inspector::Okoro => match self.inspector_disposition() {
                None => Finding::MealSlip,
                Some(Disposition::Rescued) => Finding::Safe,
                Some(Disposition::HandledLocally) => Finding::LocalSearch,
                Some(_) => Finding::Unconfirmed,
            },
            Inspector::Das
                if file
                    .below
                    .is_some_and(|r| r.das == crate::battle::shift::Das::Rescued) =>
            {
                Finding::Safe
            }
            Inspector::Das
                if file
                    .below
                    .is_some_and(|r| r.das == crate::battle::shift::Das::Dead) =>
            {
                Finding::Deceased
            }
            Inspector::Das if file.encounter.is_some_and(|e| e.ledger == Ledger::Secured) => {
                Finding::LowerRegister
            }
            _ => match file.encounter.filter(|e| e.identified.is_some()) {
                Some(e) if self.changed().inspector() == Some(who) => match e.passage {
                    Passage::Custody => Finding::InCustody,
                    _ => Finding::Sighted,
                },
                _ => Finding::Missing,
            },
        })
    }
    /// Older journals must generate their original incidents before the first new call.
    pub fn defer_passage_until(&mut self, day: u64) {
        self.next_lead = day.max(FIRST_LEAD_DAY);
    }
    pub fn defer_shift_until(&mut self, day: u64) {
        self.next_shift = day;
    }
    pub fn defer_ward_until(&mut self, day: u64) {
        self.next_ward = day;
    }

    pub(super) fn offer_ward(&mut self, free: &[DistrictId], events: &mut Vec<CityEvent>) -> bool {
        use crate::battle::early_ward::Returnee;
        let location = Location::EAST_WARD;
        let district = location.building().district();
        if self.day() < self.next_ward
            || !free.contains(&district)
            || self.opening.is_none_or(|f| f.ward.is_some())
        {
            return false;
        }
        let person = match self.returnees() {
            Some(Returnees::DasAndOkoro | Returnees::Das) => Returnee::Das,
            Some(Returnees::Okoro) => Returnee::Okoro,
            Some(Returnees::Porter) => Returnee::Porter,
            None => return false,
        };
        let stance = invitation(self.standing(BIOTECH_HOUSE)).unwrap_or(Stance::Requested);
        self.incidents.insert(
            district,
            Incident {
                location,
                stance,
                task: Task::Evacuation,
                early_ward: Some(person),
                two_taps: None,
                third_shift: None,
                team: None,
                contact: None,
                graft: None,
                days_left: self.case_days_in(district),
            },
        );
        events.push(CityEvent::IncidentOpened {
            location,
            district,
            stance,
        });
        true
    }

    pub(super) fn offer_passage(
        &mut self,
        free: &[DistrictId],
        events: &mut Vec<CityEvent>,
    ) -> bool {
        let Some(file) = self.opening else {
            return false;
        };
        let district = Building::Caisson.district();
        if !free.contains(&district) {
            return false;
        }
        let seen = file
            .encounter
            .is_some_and(|t| t.passage != Passage::Waiting);
        let below = file.below.is_none()
            && self.day() >= self.next_shift
            && if seen {
                self.day() >= self.next_lead
            } else {
                self.day() >= EMERGENCY_DAY
            };
        let (location, task, two_taps, third_shift) = if below {
            (
                Location::B42,
                Task::Rescue,
                None,
                Some(crate::battle::shift::Brief::from_case(file.encounter)),
            )
        } else if !seen && self.day() >= self.next_lead {
            let lead = if self.inspector_disposition() == Some(Disposition::Rescued) {
                Lead::Okoro
            } else {
                Lead::Manifest
            };
            (Location::CONCOURSE, Task::Evacuation, Some(lead), None)
        } else {
            return false;
        };
        let stance = invitation(self.standing(crate::sites::CAISSON)).unwrap_or(Stance::Requested);
        self.incidents.insert(
            district,
            Incident {
                task,
                two_taps,
                early_ward: None,
                third_shift,
                graft: None,
                location,
                stance,
                contact: None,
                team: None,
                days_left: self.case_days_in(district),
            },
        );
        events.push(CityEvent::IncidentOpened {
            location,
            district,
            stance,
        });
        true
    }
}
