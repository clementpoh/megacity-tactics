//! The Bureau beyond its field team: professionals on the payroll (ADR 0048) and rooms
//! leased from factions (ADR 0017). Wages and rent build up by the day and are paid once
//! a week.
use super::*;
use crate::outposts::*;
use crate::projects::Track;
use crate::soldiers::{Biography, RECOVERY_DAYS};
use crate::staff::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Bureau {
    staff: Vec<Employee>,
    /// Everyone who has left. Their applications do not come round again.
    former: Vec<Employee>,
    leases: BTreeSet<Outpost>,
    /// Projects being done in a leased room.
    placed: BTreeMap<Project, Outpost>,
    /// Built up since the last payday, in shares of one `WEEK`th.
    wages_due: i32,
    rent_due: i32,
}

impl Bureau {
    pub(super) fn has_placed(&self, project: Project) -> bool {
        self.placed.contains_key(&project)
    }
}

/// Where a project would be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bench {
    House,
    Leased(Outpost),
}

const fn week() -> i32 {
    WEEK as i32
}

impl Campaign {
    /// Everyone on the payroll, longest serving first.
    pub fn staff(&self) -> &[Employee] {
        &self.bureau.staff
    }

    pub fn employed(&self, profession: Profession) -> usize {
        let staff = self.bureau.staff.iter().filter(|e| self.at_work(e.id));
        staff.filter(|e| e.profession == profession).count()
    }

    /// Whether someone on the payroll is fit to work today.
    pub fn at_work(&self, id: SoldierId) -> bool {
        self.staff_rest(id).is_none() && !self.on_medical_hold(id)
    }

    /// Places for professionals. Every Quarters adds some.
    pub fn posts(&self) -> usize {
        let quarters = self.headquarters.count(Room::Quarters);
        usize::try_from(quarters.saturating_mul(POSTS_PER_QUARTERS)).unwrap_or(usize::MAX)
    }

    /// Who is applying for a post today, unless they have already been taken on.
    pub fn staff_offer(&self, profession: Profession) -> Option<Employee> {
        let offer = applicant(profession, self.day());
        let met = self.bureau.staff.iter().chain(&self.bureau.former);
        (!self.on_secondment(offer.id) && met.into_iter().all(|e| e.id != offer.id))
            .then_some(offer)
    }

    /// Days until other people apply.
    pub fn next_offers(&self) -> u64 {
        OFFER_DAYS - self.day().saturating_sub(1) % OFFER_DAYS
    }

    pub fn staff_file(&self, id: SoldierId) -> Biography {
        self.roster.biography(id)
    }

    pub fn can_employ(&self, profession: Profession) -> Result<Employee, CityError> {
        self.office_available()?;
        let offer = self.staff_offer(profession).ok_or(CityError::NoApplicant)?;
        if self.bureau.staff.len() >= self.posts() {
            return Err(CityError::NoPost);
        }
        if self.funding < profession.fee() {
            return Err(CityError::InsufficientFunds);
        }
        Ok(offer)
    }

    /// Sign today's applicant. Work already under way keeps its date.
    pub fn employ(&mut self, profession: Profession) -> Result<Employee, CityError> {
        let employee = self.can_employ(profession)?;
        self.funding -= profession.fee();
        self.bureau.staff.push(employee);
        Ok(employee)
    }

    pub(super) fn send_to_field(&mut self, id: SoldierId) -> Option<Employee> {
        let i = self.bureau.staff.iter().position(|e| e.id == id)?;
        Some(self.bureau.staff.remove(i))
    }
    pub(super) fn resume_post(&mut self, e: Employee) {
        self.bureau.staff.push(e);
    }
    /// End someone's employment. Pay they have earned is still due.
    pub fn let_go(&mut self, id: SoldierId) -> Result<(), CityError> {
        self.office_available()?;
        if self.dismiss(id) {
            Ok(())
        } else {
            Err(CityError::NoApplicant)
        }
    }

    /// Take someone off the payroll for good. False if they were not on it.
    pub(super) fn dismiss(&mut self, id: SoldierId) -> bool {
        let staff = &mut self.bureau.staff;
        let place = staff.iter().position(|e| e.id == id);
        let gone = place.map(|i| staff.remove(i));
        self.bureau.former.extend(gone);
        gone.is_some()
    }

    pub fn leases(&self) -> impl Iterator<Item = Outpost> + '_ {
        self.bureau.leases.iter().copied()
    }

    pub fn leased(&self, outpost: Outpost) -> bool {
        self.bureau.leases.contains(&outpost)
    }

    /// The project being done in a leased room.
    pub fn outpost_work(&self, outpost: Outpost) -> Option<Project> {
        let mut placed = self.bureau.placed.iter();
        placed.find(|(_, o)| **o == outpost).map(|(&p, _)| p)
    }

    /// Whether the landlord is close to ending the lease.
    pub fn on_notice(&self, outpost: Outpost) -> bool {
        self.leased(outpost) && self.standing(outpost.landlord()) <= NOTICE
    }

    pub fn can_lease(&self, outpost: Outpost) -> Result<(), CityError> {
        self.office_available()?;
        if self.leased(outpost) || self.bureau.leases.len() >= LEASE_LIMIT {
            return Err(CityError::NoLease);
        }
        if self.standing(outpost.landlord()) < 0 {
            return Err(CityError::LandlordRefuses);
        }
        if self.funding < self.deposit(outpost) {
            return Err(CityError::InsufficientFunds);
        }
        Ok(())
    }

    pub fn lease(&mut self, outpost: Outpost) -> Result<(), CityError> {
        self.can_lease(outpost)?;
        self.funding -= self.deposit(outpost);
        self.bureau.leases.insert(outpost);
        Ok(())
    }

    /// Give a leased room back. Rent up to today is still due.
    pub fn end_lease(&mut self, outpost: Outpost) -> Result<(), CityError> {
        self.office_available()?;
        if !self.leased(outpost) {
            return Err(CityError::NoLease);
        }
        if self.outpost_work(outpost).is_some() {
            return Err(CityError::OutpostBusy);
        }
        self.bureau.leases.remove(&outpost);
        Ok(())
    }

    /// Wages and rent for a full week at today's numbers.
    pub fn weekly_bill(&self) -> i32 {
        let pay: i32 = self.staff().iter().map(|e| e.profession.weekly_pay()).sum();
        let rent: i32 = self.leases().map(|o| self.weekly_rent(o)).sum();
        pay.saturating_add(rent)
    }

    /// The next payday, and what it will take if nobody comes or goes before then.
    pub fn payday(&self) -> (u64, i32) {
        let left = WEEK - self.day().saturating_sub(1) % WEEK;
        let pay: i32 = self.staff().iter().map(|e| e.profession.weekly_pay()).sum();
        let rent: i32 = self.leases().map(|o| self.weekly_rent(o)).sum();
        let days = i32::try_from(left).unwrap_or(week());
        let due = |owed: i32, weekly: i32| (owed + weekly * days) / week();
        let bill = due(self.bureau.wages_due, pay) + due(self.bureau.rent_due, rent);
        (self.day().saturating_add(left), bill)
    }

    /// Days a project started today would take. Each person who works on that kind of
    /// project takes a day off it.
    pub fn project_days(&self, project: Project) -> u64 {
        let track = project.track();
        let hands = self
            .staff()
            .iter()
            .filter(|e| e.profession.works_on(track) && self.at_work(e.id));
        let saved = u64::try_from(hands.count()).unwrap_or(u64::MAX);
        let saved = saved.saturating_add(self.university_help(project));
        project.days().saturating_sub(saved).max(1)
    }

    /// Spread that laboratory work on horror matter causes where the sample was found.
    pub fn study_spread(&self) -> u8 {
        let care = u8::try_from(self.employed(Profession::Scientist)).unwrap_or(u8::MAX);
        STUDY_SPREAD
            .saturating_sub(care.saturating_mul(CAREFUL_WORK))
            .max(1)
    }

    /// Where a project would be done today: at home if there is room, and otherwise in a
    /// leased room that takes that kind of work.
    pub fn bench(&self, project: Project) -> Result<Bench, CityError> {
        let track = project.track();
        let closed = track
            .room()
            .filter(|&room| self.headquarters.status(room, self.day()) != RoomStatus::Open);
        let busy = track != Track::Unknown && self.workbench().is_some();
        if closed.is_none() && !busy {
            return Ok(Bench::House);
        }
        let mut rooms = self.leases();
        if let Some(outpost) = rooms.find(|&o| o.takes(track) && self.outpost_work(o).is_none()) {
            return Ok(Bench::Leased(outpost));
        }
        Err(match closed {
            Some(Room::Workshop) => CityError::WorkshopClosed,
            Some(_) => CityError::LabClosed,
            None => CityError::EngineersBusy,
        })
    }

    pub(super) fn is_placed(&self, project: Project) -> bool {
        self.bureau.has_placed(project)
    }

    pub(super) fn place(&mut self, project: Project, bench: Bench) {
        if let Bench::Leased(outpost) = bench {
            self.bureau.placed.insert(project, outpost);
        }
    }

    /// Whoever owns the room reads the results of a project finished in it, with the same
    /// consequences as a trade. A landlord that finds its own design copied minds as much as
    /// if someone else had been given it.
    pub(super) fn leak(&mut self, project: Project, events: &mut Vec<CityEvent>) {
        let Some(outpost) = self.bureau.placed.remove(&project) else {
            return;
        };
        let landlord = outpost.landlord();
        let finding = Knowledge::Project(project);
        if finding.owner() == Some(landlord) {
            self.add_standing(landlord, EXPOSED_OWNER_STANDING);
        } else {
            self.learns(landlord, finding);
        }
        let secrecy = if finding.is_horror() { SALE_SECRECY } else { 0 };
        events.push(CityEvent::FindingLeaked {
            project,
            outpost,
            secrecy,
        });
    }

    /// Days a new case in `district` waits for the Bureau.
    pub fn case_days_in(&self, district: DistrictId) -> u32 {
        let near = self.leases().any(|o| o.district() == district);
        self.case_days() + if near { NEARBY_DAYS } else { 0 }
    }

    /// Bring agents wounded on the case just filed back sooner. The clinic takes them all.
    /// Each medic looks after one more day for one of them.
    pub(super) fn treat_wounded(&mut self, events: &mut Vec<CityEvent>) {
        let full = self.day().saturating_add(1 + RECOVERY_DAYS);
        let patients = self.roster.recovering_until(full);
        if patients.is_empty() {
            return;
        }
        let clinic = self.leased(Outpost::Clinic);
        let medics = self.employed(Profession::Medic);
        for (i, &id) in patients.iter().enumerate() {
            let days = if clinic { CLINIC_DAYS } else { 0 } + u64::from(i < medics);
            self.roster.hasten(id, days.min(RECOVERY_DAYS));
        }
        if clinic {
            let count = u8::try_from(patients.len()).unwrap_or(u8::MAX);
            let secrecy = count.saturating_mul(PATIENT_SECRECY);
            self.pressure.leak(secrecy);
            events.push(CityEvent::ClinicTreated {
                count: u32::from(count),
                secrecy,
            });
        }
    }

    /// Build up a day's wages and rent, pay them on payday, and lose any room whose
    /// landlord has had enough.
    pub(super) fn settle_accounts(&mut self, events: &mut Vec<CityEvent>) {
        let pay: i32 = self.staff().iter().map(|e| e.profession.weekly_pay()).sum();
        let rent: i32 = self.leases().map(|o| self.weekly_rent(o)).sum();
        self.bureau.wages_due += pay;
        self.bureau.rent_due += rent;
        if self.day().saturating_sub(1).is_multiple_of(WEEK) {
            let wages = self.bureau.wages_due / week();
            let rent = self.bureau.rent_due / week();
            self.bureau.wages_due %= week();
            self.bureau.rent_due %= week();
            if wages > 0 || rent > 0 {
                self.funding = self.funding.saturating_sub(wages).saturating_sub(rent);
                let late = rent > 0 && self.funding < 0;
                if late {
                    let landlords: Vec<_> = self.leases().map(Outpost::landlord).collect();
                    for landlord in landlords {
                        self.add_standing(landlord, LATE_RENT);
                    }
                }
                events.push(CityEvent::Payday { wages, rent, late });
            }
        }
        let lost: Vec<_> = self
            .leases()
            .filter(|o| self.standing(o.landlord()) <= HOSTILE)
            .collect();
        for outpost in lost {
            let work = self.outpost_work(outpost);
            if let Some(project) = work {
                self.bureau.placed.remove(&project);
                self.abandon(project);
            }
            self.bureau.leases.remove(&outpost);
            events.push(CityEvent::Evicted { outpost, work });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sites::{CAISSON, SENATE};

    fn finish(outpost: Outpost, project: Project) -> (Campaign, Campaign, Vec<CityEvent>) {
        let (before, _) = Campaign::new(prototype_districts(), 1);
        let mut after = before.clone();
        after.place(project, Bench::Leased(outpost));
        let mut news = Vec::new();
        after.leak(project, &mut news);
        (before, after, news)
    }

    #[test]
    fn a_leak_costs_what_a_trade_would() {
        // The Senate's University reads about the horror.
        let hybrid = Project::ALL
            .into_iter()
            .find(|p| Outpost::Annex.takes(p.track()) && p.track().is_exposed())
            .unwrap();
        let (before, after, news) = finish(Outpost::Annex, hybrid);
        assert_eq!(after.secrecy(), before.secrecy() - SALE_SECRECY);
        assert!(after.knows(SENATE, Knowledge::Project(hybrid)));
        assert!(!after.takers(Knowledge::Project(hybrid)).contains(&SENATE));
        assert!(!after.traded(Knowledge::Project(hybrid)));
        assert!(matches!(
            news[..],
            [CityEvent::FindingLeaked {
                secrecy: SALE_SECRECY,
                ..
            }]
        ));
    }

    #[test]
    fn a_landlord_minds_its_own_design_being_copied_under_its_roof() {
        let plate = Project::PlatePattern;
        assert_eq!(Knowledge::Project(plate).owner(), Some(CAISSON));
        let (before, after, _) = finish(Outpost::Workshop, plate);
        assert_eq!(
            after.standing(CAISSON),
            before.standing(CAISSON) + EXPOSED_OWNER_STANDING
        );
        assert_eq!(after.secrecy(), before.secrecy());
    }

    #[test]
    fn clinic_treatment_cannot_cut_the_dispatched_fee_or_trigger_early_hearings() {
        use crate::{battle::Outcome, results::mission_report, soldiers::Service};
        for (start, fee) in [(41, 20), (21, 10)] {
            let (mut c, _) = Campaign::prototype();
            c.lease(Outpost::Clinic).unwrap();
            c.pressure.leak(100 - start);
            let d = c
                .districts()
                .iter()
                .find(|d| c.incident(d.id).is_some())
                .unwrap()
                .id;
            let plan = c.launch(d).unwrap();
            let mut report = mission_report(&c.start_operation(plan), plan.context);
            report.field = None;
            report.outcome = Some(Outcome::SquadWon);
            report.public_witnesses = 1;
            report.soldiers = plan
                .lineup
                .unwrap()
                .members()
                .enumerate()
                .map(|(i, s)| Service::returned(s, 0, i == 0))
                .collect();
            let news = c.debrief(&report).unwrap();
            assert_eq!(c.secrecy(), start - 1);
            assert!(
                news.iter()
                    .any(|e| matches!(e,CityEvent::MissionDebriefed{payment,..} if *payment==fee))
            );
        }
    }
}
