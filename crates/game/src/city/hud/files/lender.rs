//! Evenhand Household Credit (ADR 0053): the loan, what points from it to the Tallymen, and
//! what to do with the proof. Its letters are here too.
use super::captives::{changes, paired};
use super::*;
use sim::city::{
    CityEvent, HIDDEN_STANDING, LATE_CHARGE, LATE_DAYS, LATE_STANDING, LOAN, LOAN_DAYS,
    LenderVerdict, PROOF, REPAYMENT, SHORT_OF_FUNDS, TRUCE_DAYS, Trace,
};
use sim::crews::Crew;
use sim::sites::{CAISSON, PANORAMA, RESERVE, SENATE};

/// What the ledger button says, or `None` while there is nothing to open the page for.
pub(super) fn offer(c: &Campaign) -> Option<String> {
    if c.lender_proven() && c.lender_verdict().is_none() {
        return Some("Evenhand · proof on file".into());
    }
    if let Some(loan) = c.loan() {
        return Some(format!("Evenhand · {} due day {}", loan.owed, loan.due));
    }
    if c.can_borrow().is_ok() {
        return Some(format!("Evenhand · borrow {LOAN}"));
    }
    (c.lender_traces().next().is_some()).then(|| "Evenhand".into())
}

/// What each piece of evidence is.
fn trace_line(trace: Trace) -> &'static str {
    match trace {
        Trace::Statement => "A captured Tallyman named the Evenhand branch that sends them out.",
        Trace::Ledger => "A ledger we recovered has the same account numbers as Evenhand’s.",
        Trace::Family => {
            "A family says the Tallymen took someone the week their Evenhand loan fell due."
        }
    }
}

/// What the map and the correspondence list say.
pub(in crate::city) fn news(event: &CityEvent) -> Option<String> {
    Some(match *event {
        CityEvent::LoanRepaid { amount } => format!("Evenhand collected {amount}. Loan repaid."),
        CityEvent::LoanMissed { loan, .. } => format!(
            "We could not repay Evenhand. We now owe {}, due day {}. Senate standing {}.",
            loan.owed,
            loan.due,
            signed(LATE_STANDING)
        ),
        CityEvent::LenderTrace(trace) => trace_line(trace).into(),
        CityEvent::LenderProven => {
            "Evenhand and the Tallymen are one company. Decide what to do at HQ.".into()
        }
        CityEvent::LenderSecretOut => format!(
            "The city knows we hid Evenhand’s link to the Tallymen. Panorama and Caisson standing {}.",
            signed(HIDDEN_STANDING)
        ),
        _ => return None,
    })
}

/// The letter itself, where it says more than the headline.
pub(super) fn letter(event: &CityEvent) -> Option<String> {
    Some(match *event {
        CityEvent::LoanRepaid { amount } => format!(
            "Thank you for your payment of {amount}. Your account is closed and in good order. A little ahead, whenever you need it."
        ),
        CityEvent::LoanMissed { loan, collectors } => {
            let visit = if collectors {
                " Your account has been passed to field reconciliation, who will call on you at work."
            } else {
                ""
            };
            format!(
                "We were sorry not to receive your payment. A charge of {LATE_CHARGE} has been added, and {} is now due on day {}.{visit} Panorama has asked us about the Bureau’s credit. Senate standing {}.",
                loan.owed,
                loan.due,
                signed(LATE_STANDING)
            )
        }
        CityEvent::LenderTrace(trace) => format!(
            "{} We have put it with the Evenhand file at HQ. Any two of these would prove a link.",
            trace_line(trace)
        ),
        CityEvent::LenderProven => {
            "The branches lend the money and the Tallymen collect it. Most of the clerks do not know. Open Evenhand at HQ to decide who else should.".into()
        }
        CityEvent::LenderSecretOut => format!(
            "Our exposé found your Evenhand file. You knew whose collectors the Tallymen were and told nobody. Caisson has asked for a copy. Standing with both of us {}.",
            signed(HIDDEN_STANDING)
        ),
        _ => return None,
    })
}

impl Layout {
    pub(in crate::city::hud) fn lender(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
    ) {
        let c = &city.campaign;
        self.wide_sheet(commands, 760., |p| {
            p.spawn(row(10.)).with_children(|p| {
                if c.lender_proven() {
                    self.mark(p, Mark::Patch(Crew::Tallymen), 40., WHITE);
                }
                p.spawn(column(2.)).with_children(|p| {
                    p.spawn(self.label("Evenhand Household Credit", 22., INK, true));
                    let motto = "“A little ahead, whenever you need it.”";
                    p.spawn(self.label(motto, 15., GREEN, false));
                });
            });
            let account = format!("Day {}    ·    {} funds", c.day(), c.funding());
            p.spawn(self.label(account, 15., INK, true));
            rule(p);
            self.terms(p, c, names);
            let found: Vec<_> = c.lender_traces().collect();
            if !found.is_empty() {
                rule(p);
                let title = if c.lender_proven() {
                    "PROVEN: EVENHAND’S COLLECTORS ARE THE TALLYMEN".into()
                } else {
                    format!(
                        "LINKS TO THE TALLYMEN    ·    {} of {PROOF} needed",
                        found.len()
                    )
                };
                p.spawn(self.label(title, 14., SEAL, true));
                for trace in found {
                    p.spawn(self.label(trace_line(trace), 15., INK, false));
                }
            }
            if c.lender_proven() {
                rule(p);
                match c.lender_verdict() {
                    None => self.verdicts(p, c, names),
                    Some(verdict) => {
                        let line = settled(c, names, verdict);
                        p.spawn(self.label(line, 15., GREEN, true));
                    }
                }
            }
            if let Some(refusal) = city.refusal {
                p.spawn(self.label(explain(refusal), 14., SEAL, true));
            }
            p.spawn(row(6.)).with_children(|p| {
                self.button(p, Action::Back, "Ledger");
            });
        });
    }

    /// The loan the Bureau has, or could have, with everything it costs.
    fn terms(&self, p: &mut ChildSpawnerCommands, c: &Campaign, names: &FactionNames) {
        let late = |due: u64| {
            let mut lines = vec![format!(
                "If we are short that day: +{LATE_CHARGE} and {LATE_DAYS} more days. {} standing {}",
                names.name(SENATE),
                signed(LATE_STANDING)
            )];
            if c.lender_verdict().is_none() {
                lines.push(
                    if c.lender_proven() {
                        "The Tallymen would also come to our next case"
                    } else {
                        "“Field reconciliation” would also call at our next case"
                    }
                    .into(),
                );
            }
            (
                format!("Collected on day {due} if we have the money"),
                lines,
            )
        };
        if let Some(loan) = c.loan() {
            let (when, lines) = late(loan.due);
            let owed = format!("We owe {}. {when}.", loan.owed);
            p.spawn(self.label(owed, 17., INK, true));
            for line in lines {
                p.spawn(self.label(line, 14., INK, false));
            }
            if c.debt_called_in() {
                let line = "They are coming to our next case about a missed payment.";
                p.spawn(self.label(line, 14., SEAL, true));
            }
            if c.funding() >= loan.owed {
                p.spawn(row(0.)).with_children(|p| {
                    self.button(p, Action::Repay, format!("Repay {} now", loan.owed));
                });
            } else {
                let line = "We do not have enough to repay it today.";
                p.spawn(self.label(line, 14., SEAL, false));
            }
        } else if c.can_borrow().is_ok() {
            let (when, mut lines) = late(c.day() + LOAN_DAYS);
            lines.insert(0, format!("+{LOAN} funds today. {REPAYMENT} to pay back"));
            lines.insert(1, when);
            self.alternative(
                p,
                Action::Borrow,
                format!("Borrow {LOAN}, repay {REPAYMENT}"),
                None,
                &lines,
                &[],
            );
        } else {
            let line = if c.lender_open() {
                format!("Evenhand offers us a loan when we have less than {SHORT_OF_FUNDS} funds.")
            } else {
                "Evenhand no longer lends to us.".into()
            };
            p.spawn(self.label(line, 15., INK, false));
        }
    }

    fn verdicts(&self, p: &mut ChildSpawnerCommands, c: &Campaign, names: &FactionNames) {
        for verdict in LenderVerdict::ALL {
            let mut after = c.clone();
            if after.settle_lender(verdict).is_err() {
                continue;
            }
            let reserve = names.name(RESERVE);
            let (label, mark, note) = match verdict {
                LenderVerdict::Publish => (
                    "Publish it".into(),
                    Mark::of(PANORAMA),
                    "Evenhand closes. We meet the Tallymen half as often",
                ),
                LenderVerdict::Reserve => (
                    format!("Take it to {reserve}"),
                    Mark::of(RESERVE),
                    "Evenhand still lends, but nobody collects. The Tallymen look for other clients",
                ),
                LenderVerdict::Keep => (
                    "Keep it to ourselves".into(),
                    None,
                    "An exposé would show that we knew",
                ),
            };
            let mut effects = changes(c, &after, names, &[PANORAMA, CAISSON, RESERVE]);
            match verdict {
                LenderVerdict::Keep => {
                    if c.loan().is_some() {
                        effects.push("Our loan is forgiven".into());
                    }
                    effects.push(format!("No Tallymen for {TRUCE_DAYS} days"));
                }
                LenderVerdict::Publish if c.loan().is_some() => {
                    effects.push("Our loan is called in".into());
                }
                LenderVerdict::Publish | LenderVerdict::Reserve => {}
            }
            let mut lines = paired(&effects);
            lines.push(note.into());
            self.alternative(p, Action::Expose(verdict), label, mark, &lines, &[]);
        }
        let line = "Do nothing to decide later. Any choice is final.";
        p.spawn(self.label(line, 14., INK, false));
    }
}

fn settled(c: &Campaign, names: &FactionNames, verdict: LenderVerdict) -> String {
    match verdict {
        LenderVerdict::Publish => {
            "We published it. Evenhand has closed, and the Tallymen find less work.".into()
        }
        LenderVerdict::Reserve => format!(
            "{} closed the collections desk. The Tallymen now work for anyone.",
            names.name(RESERVE)
        ),
        LenderVerdict::Keep if c.lender_out() => {
            "We kept it to ourselves, and an exposé found out. Evenhand has closed.".into()
        }
        LenderVerdict::Keep => match c.truce_days() {
            Some(days) => format!(
                "We kept it to ourselves. The Tallymen leave us alone for {}.",
                days_text(days)
            ),
            None => "We kept it to ourselves. The Tallymen take work against us again.".into(),
        },
    }
}
