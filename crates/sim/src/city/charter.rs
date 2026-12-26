//! The optional continuity charter. A journal order switches on the longer campaign.
//! All prices, prerequisites and order identities come from the same offers on replay.
mod district;
mod people;
mod politics;
mod studies;
use super::*;
use crate::{
    battle::Outcome,
    sites::{CAISSON, PANORAMA, PAX, RESERVE, SENATE},
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Sever,
    Blind,
    Draw,
    Wake,
}
impl Ending {
    pub fn account(self) -> &'static str {
        match self {
            Self::Sever => {
                "Sever the tap\nThe replacement plant takes the load. The gardens go dark one terrace at a time. For the first time in two hundred years, there is no morning call."
            }
            Self::Blind => {
                "Blind it\nAt the bell every eye in the city closes. The lamps come back. The Bureau opens a blank register. Nobody asks where the old one went."
            }
            Self::Draw => {
                "Keep drawing\nThe sun comes up on schedule. Every quarter a sealed envelope lists the cost. Someone at the Bureau has to sign it."
            }
            Self::Wake => {
                "Wake it\nThe last relay opens. Far above the Canopy, something blocks out the stars. All the lifts arrive together."
            }
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Case(politics::File),
    Hush,
    Clinic,
    Depths,
    Mine,
    Defence,
    Repair,
    Finale(Ending),
}
impl Operation {
    fn brief(self) -> (Building, Task, &'static str) {
        use Operation::*;
        match self {
            Case(file) => file.brief(),
            Hush => (
                Building::Reserve,
                Task::Evacuation,
                "Founding Day · The Hush",
            ),
            Clinic => (Building::Amarant, Task::Rescue, "Founding Day · Clinic"),
            Depths => (
                Building::Wellspring,
                Task::Investigation,
                "Dimming · Station Zero",
            ),
            Mine => (
                Building::Caisson,
                Task::Infiltration,
                "Outside · Silent mine",
            ),
            Defence => (
                Building::Wellspring,
                Task::Containment,
                "Lamplighter · Hold the tap",
            ),
            Repair => (
                Building::Wellspring,
                Task::Containment,
                "Emergency · Restore power",
            ),
            Finale(Ending::Sever) => (Building::Wellspring, Task::Infiltration, "Sever the tap"),
            Finale(Ending::Blind) => (Building::Senate, Task::Containment, "Blind it"),
            Finale(Ending::Draw) => (Building::Reserve, Task::Combat, "Keep drawing"),
            Finale(Ending::Wake) => (Building::Skyward, Task::Infiltration, "Open the Veil"),
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Charter {
    pub(super) posts: u16,
    pub(super) patients: Vec<SoldierId>,
    linked: BTreeSet<SoldierId>,
    cases: politics::Docket,
    streets: district::Streets,
    lab: studies::Lab,
    people: people::Careers,
    active: bool,
    booked: Option<Operation>,
    deployed: Option<Operation>,
    depths: bool,
    mine: bool,
    defended: bool,
    restore_by: Option<u64>,
    ending: Option<Ending>,
    watch: Option<FactionId>,
    bulletin: String,
    festival: Option<bool>,
    studies: BTreeSet<&'static str>,
}

#[derive(Clone, Debug)]
pub struct Offer {
    pub key: &'static str,
    pub subject: u64,
    pub title: String,
    pub note: String,
    pub price: i32,
    pub blocked: Option<String>,
    operation: Option<Operation>,
}
impl Offer {
    fn new(key: &'static str, title: impl Into<String>, note: impl Into<String>) -> Self {
        Self {
            key,
            subject: 0,
            title: title.into(),
            note: note.into(),
            price: 0,
            blocked: None,
            operation: None,
        }
    }
    fn for_id(mut self, id: u64) -> Self {
        self.subject = id;
        self
    }
    fn costs(mut self, price: i32) -> Self {
        self.price = price;
        self
    }
    fn needs(mut self, yes: bool, reason: impl Into<String>) -> Self {
        if !yes && self.blocked.is_none() {
            self.blocked = Some(reason.into());
        }
        self
    }
}
impl Campaign {
    pub fn ending(&self) -> Option<Ending> {
        self.charter.ending
    }
    pub fn signed(&self) -> bool {
        self.charter.active
    }
    pub fn charter_notice(&self) -> &str {
        &self.charter.bulletin
    }
    pub fn final_sighting(&self) -> Option<&'static str> {
        Self::free_worker(self.opening_file()?.encounter)
    }
    fn free_worker(encounter: Option<crate::battle::taps::Encounter>) -> Option<&'static str> {
        use crate::battle::shift::{Brief, Worker};
        let worker = encounter?;
        (Brief::from_case(encounter).worker() == Worker::Free).then(|| worker.who.name())
    }
    pub fn expedition(&self) -> Option<(DistrictId, &'static str)> {
        let (site, _, title) = self.charter.booked?.brief();
        Some((site.district(), title))
    }
    fn mission_offer(&self, key: &'static str, op: Operation, detail: &str) -> Offer {
        let (site, task, title) = op.brief();
        let mut action = Offer::new(
            key,
            title,
            format!("{} · {} · {detail}", site.name(), task.name()),
        )
        .needs(
            self.closed_for(site.district()).is_none(),
            "District closed",
        )
        .needs(
            self.roster.lineup(self.day()).is_some(),
            "Rest or recruit agents",
        );
        action.operation = Some(op);
        action
    }
    fn backer(&self, f: FactionId) -> bool {
        self.standing(f) >= FRIENDLY
            || (self.standing(f) >= 0 && self.findings().any(|k| k.is_horror() && self.knows(f, k)))
    }
    fn story_orders(&self) -> Vec<Offer> {
        use Operation::*;
        let c = &self.charter;
        let mut a = Vec::new();
        if c.booked.is_some() {
            return vec![Offer::new(
                "cancel",
                "Stand down",
                "Return to the district's ordinary call without spending a day.",
            )];
        }
        if let Some(day) = c.restore_by {
            return vec![
                self.mission_offer(
                    "repair",
                    Repair,
                    &format!("Win by day {day} or the Veil falls."),
                ),
                Offer::new(
                    "restart",
                    "Start the old plant",
                    "Restore the Veil without another deployment.",
                )
                .costs(40)
                .needs(c.studies.contains("A4"), "Finish Cipher IV"),
            ];
        }
        if self.day() <= 30 {
            a.push(
                self.mission_offer(
                    "hush",
                    Hush,
                    "Evacuate the ceremony. The clinic will be left to Amarant.",
                )
                .needs(self.day() == 30, "Day 30 only"),
            );
            a.push(
                self.mission_offer(
                    "clinic",
                    Clinic,
                    "Save a patient. The Hush will go ahead without you.",
                )
                .needs(self.day() == 30, "Day 30 only"),
            );
        }
        if !c.depths {
            a.push(
                self.mission_offer(
                    "depths",
                    Depths,
                    "Trace the power conduit during maintenance.",
                )
                .needs(self.revealed(Board::Source), "Solve the Within board")
                .needs(self.day() >= 30, "First maintenance window on day 30"),
            );
        } else if !c.defended {
            if c.watch.is_none() {
                let note = "Pax sends officers to the defence. Costs 2 Senate standing.";
                a.push(
                    Offer::new("pax", "Post Pax officers", note)
                        .needs(self.standing(PAX) >= 0, "Pax is hostile"),
                );
                a.push(
                    Offer::new(
                        "post",
                        "Post Bureau staff",
                        "Mark hidden Windows during the defence.",
                    )
                    .costs(20),
                );
            }
            if !c.mine {
                a.push(
                    self.mission_offer("mine", Mine, "Carry a record out with two civic rescuers.")
                        .needs(self.revealed(Board::Wellspring), "Solve the Below board"),
                );
            } else {
                a.push(
                    self.mission_offer(
                        "defend",
                        Defence,
                        "Two rescuers join. Failure gives three days to restore power.",
                    )
                    .needs(self.revealed(Board::Outside), "Solve the Outside board"),
                );
            }
        } else {
            a.push(
                self.mission_offer(
                    "sever",
                    Finale(Ending::Sever),
                    "Move the Veil to independent power.",
                )
                .needs(
                    c.studies.contains("A4") || c.studies.contains("H15"),
                    "Cipher IV or replacement source",
                )
                .needs(
                    self.backer(CAISSON) && self.backer(PANORAMA),
                    "Caisson and Panorama support",
                ),
            );
            a.push(
                self.mission_offer("blind", Finale(Ending::Blind), "Run the Hush citywide.")
                    .needs(c.studies.contains("H1"), "Memory dampening")
                    .needs(
                        self.backer(PAX) && self.backer(SENATE),
                        "Pax and Senate support",
                    )
                    .needs(self.secrecy() >= 25, "At least 25 secrecy"),
            );
            a.push(
                self.mission_offer(
                    "draw",
                    Finale(Ending::Draw),
                    "Protect the plant and renew the debt.",
                )
                .needs(
                    [RESERVE, BIOTECH_HOUSE, POWER_UTILITY]
                        .into_iter()
                        .any(|f| self.backer(f)),
                    "Reserve, Amarant or Wellspring support",
                ),
            );
            a.push(self.mission_offer(
                "wake",
                Finale(Ending::Wake),
                "Let Skyward open the Veil. A victory ends the campaign.",
            ));
        }
        a
    }
    pub fn charter_offers(&self, tab: u8) -> Vec<Offer> {
        if self.ending().is_some() || self.mission.is_some() {
            return Vec::new();
        }
        if !self.signed() {
            return vec![Offer::new(
                "sign",
                "Accept the charter",
                "Enable the long campaign in this save. The decision is permanent.",
            )];
        }
        let mut offers = match tab {
            0 => self.story_orders(),
            1 => self.career_orders(),
            2 => self.study_orders(),
            3 => self.production_orders(),
            4 => self.district_orders(),
            5 => self.support_orders(),
            6 => self.case_orders(),
            _ => vec![],
        };
        for o in &mut offers {
            if o.price > 0 && o.price > self.funding && o.blocked.is_none() {
                o.blocked = Some("Short of funds".into());
            }
        }
        offers
    }
    pub fn charter_order(&mut self, key: &str, subject: u64) -> Result<(), CityError> {
        self.office_available()?;
        let offer = (0..7)
            .flat_map(|tab| self.charter_offers(tab))
            .find(|o| o.key == key && o.subject == subject && o.blocked.is_none())
            .ok_or(CityError::NoUse)?;
        if let Some(op) = offer.operation {
            self.cells_ready()?;
            self.charter.booked = Some(op);
        } else {
            match key {
                "sign" => {
                    self.charter.active = true;
                    self.charter.bulletin =
                        "The charter is open. Solve the case boards to trace the tap.".into();
                }
                "cancel" => self.charter.booked = None,
                "pax" => {
                    self.charter.watch = Some(PAX);
                    self.add_standing(SENATE, -2);
                }
                "post" => self.charter.watch = Some(SENATE),
                "restart" => {
                    self.charter.restore_by = None;
                    self.charter.defended = true;
                }
                _ if self.political_order(offer.key, subject) => {}
                _ if self.study_order(offer.key, subject) => {}
                _ if self.district_order(offer.key, subject) => {}
                _ if self.career_order(key, SoldierId(subject)) => {}
                _ => return Err(CityError::NoUse),
            }
        }
        self.funding = self.funding.saturating_sub(offer.price);
        Ok(())
    }
    pub(super) fn charter_incident(&self, d: DistrictId) -> Option<Incident> {
        if self.raid_today().is_some() {
            return None;
        }
        let (site, task, _) = self.charter.booked?.brief();
        if site.district() != d {
            return None;
        }
        Some(Incident {
            early_ward: None,
            third_shift: None,
            two_taps: None,
            graft: None,
            contact: None,
            task,
            team: None,
            location: match self.charter.booked? {
                Operation::Case(politics::File::Ward) => Location::EAST_WARD,
                _ => site.locations().next()?,
            },
            stance: Stance::Requested,
            days_left: 1,
        })
    }
    pub(super) fn brief_charter(&mut self, plan: &mut MissionPlan, expedition: bool) {
        if !self.signed() {
            return;
        }
        if expedition {
            self.charter.deployed = self.charter.booked.take();
            if self.charter.deployed == Some(Operation::Defence) {
                plan.aid.officers = self.charter.watch == Some(PAX);
                plan.aid.marked = self.charter.watch == Some(SENATE);
                plan.aid.dry = self.charter.watch.is_none() && self.backer(POWER_UTILITY);
            }
            if self.charter.deployed == Some(Operation::Hush) {
                plan.aid.marked = self.researched(Project::WindowAutopsy);
            }
        }
        if plan.is_scripted() || plan.is_opening() || plan.context.stance.raid().is_some() {
            return;
        }
        self.policy_brief(plan);
        self.street_brief(plan);
        self.field_tech(plan);
    }

    pub(super) fn file_charter(
        &mut self,
        plan: MissionPlan,
        r: &MissionReport,
        disclosure: Disclosure,
    ) {
        if !self.signed() {
            return;
        }
        if let Some((id, fate)) = r.field.as_ref().and_then(|field| field.survivor) {
            use crate::battle::withdrawal::Fate;
            if fate == Fate::Missing {
                self.charter.linked.insert(id);
            } else if self.charter.linked.remove(&id) && fate != Fate::Dead {
                self.isolate_returnee(id);
            }
        }
        self.record_streets(plan, r);
        self.returned_agents(r);
        self.recover_samples(plan, r);
        let won = r.outcome == Some(Outcome::SquadWon);
        let Some(op) = self.charter.deployed.take() else {
            return;
        };
        use Operation::*;
        self.charter.bulletin = format!(
            "{} · {}",
            op.brief().2,
            if won { "secured" } else { "lost" }
        );
        match op {
            Case(file) => self.close_file(file, plan, r, disclosure),
            Hush | Clinic => self.charter.festival = Some(op == Hush),
            Depths if won => self.charter.depths = true,
            Mine if won => self.charter.mine = true,
            Defence | Repair if won => {
                self.charter.defended = true;
                self.charter.restore_by = None;
            }
            Defence | Finale(_) if !won => {
                self.charter.defended = false;
                self.charter.restore_by = Some(self.day().saturating_add(3));
            }
            Finale(e) if won => self.charter.ending = Some(e),
            _ => {}
        }
    }
    pub(super) fn advance_charter(&mut self) {
        if !self.signed() {
            return;
        }
        self.advance_streets();
        self.advance_lab();
        self.advance_careers();
        self.charter.booked = None;
        if self.charter.restore_by.is_some_and(|day| self.day() > day) {
            self.charter.ending = Some(Ending::Wake);
        }
        let bulletin = match self.day() {
            29 | 30 => {
                "Founding Day · On day 30 choose the Hush or the clinic. Both calls expire that night."
            }
            31 => {
                let calls = [
                    (true, Building::Reserve, RESERVE),
                    (false, Building::Amarant, BIOTECH_HOUSE),
                ];
                for (hush, site, f) in calls {
                    if self.charter.festival != Some(hush) {
                        self.add_standing(f, -3);
                        self.pressure.add_spread(site.district(), 5);
                    }
                }
                "The delegation never landed. Each unattended call cost 3 standing and added 5 spread."
            }
            60 if self.standing(CAISSON) < 0 => {
                self.pressure.add_spread(Building::Caisson.district(), 10);
                "The maintenance contract expired. The strike added 10 spread at Caisson."
            }
            _ => return,
        };
        self.charter.bulletin = bulletin.into();
    }

    pub fn charter_status(&self, tab: u8) -> String {
        let c = &self.charter;
        let watch = match c.watch {
            Some(PAX) => "Pax",
            Some(_) => "Bureau",
            None => "Grid wardens",
        };
        let rule = match tab {
            6 => return self.policy_status(),
            2 | 3 => return self.lab_status(tab),
            4 | 5 => return self.street_status(tab),
            1 => "Stress fades with rest. Screen at 3 exposure. Courses take agents off duty.",
            0 if c.restore_by.is_some() => "Restore power by the deadline or the Veil falls.",
            0 if c.defended => {
                "Six rescuers join. Backers need +6 or nonnegative standing and a shared horror finding. Defeat starts a three-day emergency."
            }
            0 if c.depths => {
                return format!("Station Zero · {watch} on watch. Check the next board.");
            }
            _ => "Other calls still expire when you accept a special assignment.",
        };
        rule.into()
    }
}

#[cfg(test)]
mod tests;
