//! The first time each kind of thing happens to a campaign (ADR 0050). The Catalogue adds
//! a page or a quote for each. Derived from replayed commands, so neither hashed nor saved.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Milestone {
    /// A case went to its owner because the Bureau never answered it.
    MissedCall,
    Published,
    /// A witness statement went to a faction.
    Testimony,
    Expose,
    Inquiry,
    /// Any office room was restored.
    RoomRestored,
    LaboratoryOpen,
    Returnees,
    Baseline,
    HeatOrganStudied,
    /// The Bureau decided who keeps the Vatborn's body.
    BodyClaimed,
    VatbornStudied,
    /// A team saw people of this gang or private force, or the Bureau bought from it.
    Met(Crew),
    /// A captive from this group talked.
    Talked(Crew),
    /// Evenhand first offered the Bureau a loan.
    LoanOffered,
    LenderProven,
    /// City secrecy fell far enough to alarm the Senate.
    Alarm,
}

impl Milestone {
    fn of(event: &CityEvent) -> Option<Self> {
        Some(match event {
            CityEvent::IncidentIgnored { .. } => Self::MissedCall,
            CityEvent::MissionDebriefed {
                disclosure: Disclosure::Publish,
                ..
            } => Self::Published,
            CityEvent::Testimony { .. } => Self::Testimony,
            CityEvent::Expose { .. } => Self::Expose,
            CityEvent::InquiryOpened { .. } => Self::Inquiry,
            CityEvent::RoomOpened(_) => Self::RoomRestored,
            CityEvent::ReturneesObserved => Self::Returnees,
            CityEvent::BaselineFiled => Self::Baseline,
            CityEvent::HeatOrganCatalogued => Self::HeatOrganStudied,
            CityEvent::SpecimenFiled(_) => Self::BodyClaimed,
            CityEvent::VatbornCatalogued => Self::VatbornStudied,
            CityEvent::LenderProven => Self::LenderProven,
            CityEvent::MissionDebriefed { .. }
            | CityEvent::ScreeningFiled
            | CityEvent::PatientStabilised(_)
            | CityEvent::PatrolsEquipped(_)
            | CityEvent::RaidWarning(_)
            | CityEvent::TipOff { .. }
            | CityEvent::RaidCalledOff
            | CityEvent::RaidersArrived(_)
            | CityEvent::RaidOver { .. }
            | CityEvent::StaffKilled(_)
            | CityEvent::StaffWounded(_)
            | CityEvent::RoomWrecked(_)
            | CityEvent::GearLost { .. }
            | CityEvent::LoanLost { .. }
            | CityEvent::VatbornLost { .. }
            | CityEvent::LoanReturned(_)
            | CityEvent::GearRecovered { .. }
            | CityEvent::Reissued { .. }
            | CityEvent::CaptivesTaken { .. }
            | CityEvent::PapersSeized { .. }
            | CityEvent::LoanRepaid { .. }
            | CityEvent::LoanMissed { .. }
            | CityEvent::LenderTrace(_)
            | CityEvent::LenderSecretOut
            | CityEvent::CaptiveTalked { .. }
            | CityEvent::LiveFindingFiled(_)
            | CityEvent::HeatOrganRecovered(_)
            | CityEvent::GoodsSold(_)
            | CityEvent::ChalkSpread { .. }
            | CityEvent::SecretSpread { .. }
            | CityEvent::SampleRecovered { .. }
            | CityEvent::ResearchFiled(_)
            | CityEvent::FindingLeaked { .. }
            | CityEvent::ClinicTreated { .. }
            | CityEvent::Payday { .. }
            | CityEvent::Evicted { .. }
            | CityEvent::FindingSoldOn { .. }
            | CityEvent::LicencePaid { .. }
            | CityEvent::LicenceEnded { .. }
            | CityEvent::GraftsKnown { .. }
            | CityEvent::FriendMade(_)
            | CityEvent::FriendLost(_)
            | CityEvent::RequestMade(_)
            | CityEvent::RequestDone(_)
            | CityEvent::RequestBroken { .. }
            | CityEvent::RequestWithdrawn(_)
            | CityEvent::AllianceMade(_)
            | CityEvent::AllianceEnded { .. }
            | CityEvent::FavourUsed { .. }
            | CityEvent::PatternWithdrawn { .. }
            | CityEvent::ClueFiled { .. }
            | CityEvent::QuestionAnswered(_)
            | CityEvent::FalseLead { .. }
            | CityEvent::BoardFinished(_)
            | CityEvent::TeamSent(_)
            | CityEvent::IncidentOpened { .. }
            | CityEvent::SupportSettled { .. }
            | CityEvent::InquiryClosed { .. }
            | CityEvent::LevelDug(_)
            | CityEvent::BayBuilt { .. }
            | CityEvent::SenateForecast(_)
            | CityEvent::SenateVote(_)
            | CityEvent::GrantPaid { .. } => return None,
        })
    }
}

impl Campaign {
    /// The day the campaign reached `milestone`, if it has.
    pub fn reached(&self, milestone: Milestone) -> Option<u64> {
        self.milestones.get(&milestone).copied()
    }

    pub(super) fn remember(&mut self, events: &[CityEvent]) {
        let laboratory = events
            .contains(&CityEvent::RoomOpened(Room::Laboratory))
            .then_some(Milestone::LaboratoryOpen);
        let alarm = (self.secrecy() <= pressure::PANIC_LEVEL).then_some(Milestone::Alarm);
        let offered = self.loan().is_some() || self.can_borrow().is_ok();
        let loan = offered.then_some(Milestone::LoanOffered);
        let first = events.iter().filter_map(Milestone::of);
        for milestone in first.chain(laboratory).chain(alarm).chain(loan) {
            self.mark(milestone);
        }
    }

    pub(super) fn mark(&mut self, milestone: Milestone) {
        let day = self.day();
        self.milestones.entry(milestone).or_insert(day);
    }
}
