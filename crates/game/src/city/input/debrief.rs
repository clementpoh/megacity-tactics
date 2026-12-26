//! Filing the report on a finished mission.
use super::*;
use sim::city::SpecimenChoice;
use sim::disclosure::{Filing, Route};
use sim::results::Disclosure;

impl Input<'_, '_> {
    pub(super) fn debrief(&mut self, click: Option<Action>, plan: MissionPlan) {
        // Keep custody provisional until filing. Reopening a finished mission
        // asks again, so a restart cannot spend or duplicate the specimen.
        let report = self.results.0.as_ref();
        let recovered = report.is_some_and(|report| plan.recovers_vatborn(report));
        if recovered && self.selection.specimen.is_none() {
            let choice = match click {
                Some(Action::Specimen(choice)) => Some(choice),
                _ if self.pressed(DISTRICTS[0]) => Some(SpecimenChoice::Return),
                _ if self.pressed(DISTRICTS[1]) => Some(SpecimenChoice::Retain),
                _ => None,
            };
            if choice.is_some() {
                self.selection.specimen = choice;
            }
            return;
        }
        // The tactical pause menu also handles Escape later in Update.
        if self.selection.recipients && self.back(click) {
            self.keys.clear_just_pressed(BACK);
            self.selection.recipients = false;
            return;
        }
        if recovered && (click == Some(Action::ChangeSpecimen) || self.keys.just_pressed(BACK)) {
            self.keys.clear_just_pressed(BACK);
            self.selection.specimen = None;
            return;
        }
        if !recovered && self.selection.specimen.is_some() {
            self.selection.specimen = None;
        }
        if let Some(filing) = self.choose_filing(click, &plan) {
            self.file(plan, filing);
        }
    }

    fn choose_filing(&mut self, click: Option<Action>, plan: &MissionPlan) -> Option<Filing> {
        let Some(preview) = self.results.0.as_ref() else {
            if self.selection.recipients {
                self.selection.recipients = false;
            }
            return None;
        };
        if self.selection.recipients {
            let recipient = match click {
                Some(Action::Recipient(route)) => Some(route),
                _ => self
                    .number()
                    .and_then(|i| Route::RECIPIENTS.into_iter().nth(i)),
            };
            return recipient.map(Filing::Testimony);
        }
        let policy = match click {
            Some(Action::Debrief(policy)) => policy,
            _ if self.confirm() || self.pressed(DISTRICTS[0]) => Disclosure::Suppress,
            _ if self.pressed(DISTRICTS[1]) => Disclosure::Selective,
            _ if self.pressed(DISTRICTS[2]) => Disclosure::Publish,
            _ => return None,
        };
        // Nobody outside is told about a fight in our own office.
        let policy = if plan.raid.is_some() {
            Disclosure::Suppress
        } else {
            policy
        };
        if policy == Disclosure::Selective && preview.has_testimony() {
            self.selection.recipients = true;
            return None;
        }
        Filing::from_policy(preview, policy)
    }

    fn file(&mut self, plan: MissionPlan, filing: Filing) {
        let sim = self.sim.as_deref();
        let Some(dispatch) = sim.and_then(|battle| battle.dispatch(plan)) else {
            self.city.refusal = Some(sim::city::CityError::NoMission);
            return;
        };
        let Some(report) = dispatch.report() else {
            self.city.refusal = Some(sim::city::CityError::MissionUnfinished);
            return;
        };
        let specimen = self.selection.specimen;
        let outcome = self.city.campaign.file_report(&report, filing, specimen);
        let accepted = outcome.is_ok();
        self.city.record(outcome);
        if !accepted {
            return;
        }
        if let Some(slot) = &mut self.save {
            slot.complete(dispatch, filing, specimen);
        }
        self.results.0 = None;
        self.selection.recipients = false;
        self.selection.specimen = None;
        self.selection.reset_news();
        if plan.is_opening() {
            self.selection.screen = Screen::Office;
            self.selection.office = OfficePage::Roster;
        }
        let (used, places) = self.city.campaign.containment();
        if used > places {
            self.selection.screen = Screen::Office;
            self.selection.office = OfficePage::Captives(0);
        }
        self.commands.insert_resource(BattlePaused);
        if !self.roots.is_empty() {
            let mut flight = view::Flight::new(plan.location.building());
            if !self.still() && self.selection.screen == Screen::Map {
                flight.then = day::Passing::after_mission(&self.city.news);
            }
            self.commands.insert_resource(flight);
        }
    }
}
