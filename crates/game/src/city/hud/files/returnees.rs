//! The same ward note stays on file when the day's correspondence changes.
use super::*;
use sim::{
    battle::shift::Roll,
    city::{
        PatientCare, Research, Returnees, STUDY_COST, STUDY_DAYS, Suppression, THERAPY_COST,
        THERAPY_DAYS,
    },
};

pub(super) fn observation(account: Returnees) -> &'static str {
    match account {
        Returnees::DasAndOkoro => {
            "At 06:42 P. Das got out of bed and waited at a blank wall. “I’ll let the others out first.” This wing has never had a lift. Across town, J. Okoro heard two taps and stepped aside for the crew."
        }
        Returnees::Das => {
            "At 06:42 P. Das got out of bed and waited at a blank wall. “I’ll let the others out first.” The orderly asked which lift. This wing has never had one."
        }
        Returnees::Okoro => {
            "At 06:42 J. Okoro heard two taps and held the front door for the inspection crew. The landing was empty. “I counted all four of them going past.”"
        }
        Returnees::Porter => {
            "A night porter came back from a different Caisson tunnel. At 06:42 the porter stood aside for passengers at a lift bricked up twelve years ago. The porter was never on the Orchard Row register."
        }
    }
}

pub(super) fn baseline(account: Returnees) -> &'static str {
    match account {
        Returnees::DasAndOkoro => {
            "At 06:42 Das stepped back from the wall. In a separate interview, Okoro stopped mid-sentence to let someone pass. Neither had been told the time."
        }
        Returnees::Das => {
            "We moved Das to another room overnight. At 06:42 Das crossed to the opposite wall and waited for the doors to open."
        }
        Returnees::Okoro => {
            "We met Okoro in the courtyard. At 06:42 Okoro paused for two taps and held an imaginary door open. The recorder picked up only birds."
        }
        Returnees::Porter => {
            "The porter spent the next morning above ground. At 06:42 the porter stepped aside again. The lift was twelve floors below."
        }
    }
}

pub(super) fn findings(c: &Campaign) -> Vec<String> {
    use sim::battle::early_ward::PATIENTS;
    PATIENTS
        .into_iter()
        .filter_map(|id| {
            let note = match c.patient_care(id)? {
                PatientCare::Ordinary => "Trauma · Receiving ordinary care.",
                PatientCare::Monitoring => "Exposure · Under observation. No active link detected.",
                PatientCare::Isolation(_) => "Active link · In isolation.",
            };
            Some(format!("C{} · {note}", id.0))
        })
        .collect()
}

impl Layout {
    fn therapy(&self, p: &mut ChildSpawnerCommands, c: &Campaign) {
        let Some(id) = c.linked_patient() else { return };
        let Some(PatientCare::Isolation(course)) = c.patient_care(id) else {
            return;
        };
        match course {
            Suppression::Awaiting => {
                p.spawn(self.label(
                    "Temporary relief. Isolation continues. A stable patient can give an account.",
                    15.,
                    INK,
                    false,
                ));
                let order = format!(
                    "Suppression therapy · C{}  /  {THERAPY_COST} funds  /  {THERAPY_DAYS}d",
                    id.0
                );
                match c.can_suppress_link() {
                    Ok(()) => self.button(p, Action::SuppressLink, order),
                    Err(e) => {
                        p.spawn(self.label(format!("{order} · {}", explain(e)), 15., SEAL, true));
                    }
                }
            }
            Suppression::Underway { ready_day } => {
                p.spawn(self.label(
                    format!("C{} · Suppression underway · Review day {ready_day}", id.0),
                    15.,
                    GREEN,
                    true,
                ));
            }
            Suppression::Stable => {
                p.spawn(self.label(
                    format!("C{} · Stable under suppression. Isolation continues.", id.0),
                    15.,
                    GREEN,
                    true,
                ));
                p.spawn(self.label(
                    board::evidence(sim::boards::Clue::WardAccount).1,
                    15.,
                    INK,
                    false,
                ));
            }
        }
    }

    fn screening(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        r: sim::battle::early_ward::Report,
    ) {
        use crate::battle_view::early_ward::{door_log, outcome, record};
        rule(p);
        p.spawn(self.label(
            format!("THE EARLY WARD   /   C20 {}", r.ward.returnee.name()),
            15.,
            GREEN,
            true,
        ));
        p.spawn(self.label(outcome(r), 15., INK, false));
        if matches!(c.screening(), Research::Complete(_)) {
            let custodian = if r.ward.transfer { "Amarant" } else { "Bureau" };
            let log = door_log(r);
            p.spawn(self.label(format!("{log} · {custodian} care"), 15., INK, false));
        } else {
            p.spawn(self.label(record(r), 15., INK, false));
        }
        match c.screening() {
            Research::Missing => {}
            Research::Recovered(_) if !matches!(c.assessment(), Research::Complete(_)) => {
                p.spawn(self.label(
                    "File the exposure baseline before screening.",
                    15.,
                    SEAL,
                    true,
                ));
            }
            Research::Recovered(source) => {
                let mut preview = c.clone();
                match preview.screen_patients() {
                    Ok(()) => {
                        if let Research::Studying { ready_day, .. } = preview.screening() {
                            let district = c.district(source).map_or("Ward", |d| d.name);
                            let before = c.conditions(source).spread;
                            let after = preview.conditions(source).spread;
                            let exposure = preview.researcher_exposure() - c.researcher_exposure();
                            p.spawn(self.label(format!("{district} spread {before} → {after} · Lab exposure +{exposure}"),15.,SEAL,true));
                            self.button(
                                p,
                                Action::ScreenPatients,
                                format!(
                                    "Screen patients  /  {STUDY_COST} funds  /  {}d",
                                    ready_day - c.day()
                                ),
                            );
                        }
                    }
                    Err(e) => {
                        p.spawn(self.label(
                            format!(
                                "Screen patients · {} · {STUDY_COST} funds required",
                                explain(e)
                            ),
                            15.,
                            SEAL,
                            true,
                        ));
                    }
                }
            }
            Research::Studying { ready_day, .. } => {
                p.spawn(self.label(
                    format!("Screening in progress · Report due day {ready_day}"),
                    15.,
                    GREEN,
                    true,
                ));
            }
            Research::Complete(_) => {
                for line in findings(c) {
                    p.spawn(self.label(line, 15., SEAL, true));
                }
                self.therapy(p, c);
            }
        }
    }

    pub(in crate::city::hud) fn returnees(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        account: Returnees,
    ) {
        // Leave room for the care order and Back on short windows.
        let reviewed = matches!(c.screening(), Research::Complete(_));
        self.wide_sheet(commands, if reviewed { 740. } else { 630. }, |p| {
            p.spawn(self.label("BUREAU CASE FILE    /    B42    ·    06:42", 14., GREEN, true));
            p.spawn(self.label("The Returnees", 25., INK, true));
            rule(p);
            p.spawn(self.label(observation(account), 18., INK, false));
            if let Some(r) = c.opening_file().and_then(|f| f.below) {
                let source: String = match r.shift.roll {
                    Roll::Bureau => "The original roll let us match the time a day early.".into(),
                    Roll::Taken => format!("{} left with the original roll.", r.shift.who.name()),
                    Roll::AtClock => "The original roll stayed at B42.".into(),
                };
                p.spawn(self.label(source, 15., GREEN, true));
                if r.shift.read {
                    p.spawn(self.label(crate::battle_view::shift::record(r.shift), 15., INK, false));
                }
            }
            if !reviewed {
                rule(p);
                p.spawn(self.label("EXPOSURE ASSESSMENT", 14., GREEN, true));
            }
            match c.assessment() {
                Research::Recovered(source) => {
                    p.spawn(self.label("Compare a second morning with the first. This establishes a baseline. The cause remains unknown.", 16., INK, false));
                    let mut preview = c.clone();
                    match preview.assess_exposure() {
                        Ok(()) => {
                            let before = c.conditions(source).spread;
                            let after = preview.conditions(source).spread;
                            let exposure = preview.researcher_exposure() - c.researcher_exposure();
                            p.spawn(self.label(format!("Market spread {before} → {after} · Lab exposure +{exposure}"), 15., SEAL, true));
                            self.button(p, Action::AssessExposure, format!("Assess exposure  /  {STUDY_COST} funds  /  {STUDY_DAYS}d"));
                        }
                        Err(e) => {
                            p.spawn(self.label(format!("Report on file · {} · {STUDY_COST} funds required", explain(e)), 15., SEAL, true));
                        }
                    }
                }
                Research::Studying { ready_day, .. } => {
                    p.spawn(self.label(format!("Observation in progress · Report due day {ready_day}"), 16., GREEN, true));
                }
                Research::Complete(_) => {
                    p.spawn(self.label("Baseline filed · Cause unknown", 16., SEAL, true));
                    p.spawn(self.label(baseline(account), 16., INK, false));
                }
                Research::Missing => {}
            }
            if let Some(r) = c.opening_file().and_then(|f| f.ward) {
                self.screening(p,c,r);
            }
            self.button(p, Action::Back, "Back to HQ");
        });
    }
}
