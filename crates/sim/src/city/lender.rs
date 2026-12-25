//! Evenhand Household Credit, the Tallymen's respectable front (ADR 0053): what it lends the
//! Bureau, what ties it to the gang, and what the Bureau does once it knows.
use super::*;
use crate::crews::Backing;
use crate::sites::{CAISSON, PANORAMA, RESERVE, SENATE};
use std::collections::BTreeSet;

/// Evenhand offers a loan once the Bureau has less than this.
pub const SHORT_OF_FUNDS: i32 = 60;
pub const LOAN: i32 = 60;
pub const REPAYMENT: i32 = 75;
pub const LOAN_DAYS: u64 = 10;
/// Added to the debt each time a repayment day is missed.
pub const LATE_CHARGE: i32 = 15;
/// Days until the next try after a missed one.
pub const LATE_DAYS: u64 = 5;
/// Standing with the Senate, which pays the grant, each time Panorama hears of a missed day.
pub const LATE_STANDING: i32 = -2;
/// Leads that prove the link. There are three to find.
pub const PROOF: usize = 2;
/// Standing with Panorama and with Caisson for making it public.
pub const PUBLISHED_STANDING: i32 = 4;
/// Standing with the Reserve, which funds the lender, for the same.
pub const BLAMED_STANDING: i32 = -6;
/// What the Reserve pays to settle it quietly, and what it thinks of the Bureau for asking.
pub const HUSH_FUNDS: i32 = 30;
pub const HUSH_STANDING: i32 = 4;
/// Days for which the Tallymen take no work against a Bureau that keeps their secret.
pub const TRUCE_DAYS: u64 = 14;
/// Standing with Panorama and with Caisson when they learn that the Bureau knew.
pub const HIDDEN_STANDING: i32 = -4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loan {
    pub owed: i32,
    /// The day it is collected, if the Bureau has the money.
    pub due: u64,
}

/// Something that ties the lender to the gang.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trace {
    /// A Tallyman named the branch that sends the work.
    Statement,
    /// Account books with the same numbers as Evenhand's.
    Ledger,
    /// Somebody the Tallymen took had a loan falling due.
    Family,
}

impl Trace {
    pub const ALL: [Self; 3] = [Self::Statement, Self::Ledger, Self::Family];
}

/// What the Bureau did with the proof. It is final.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LenderVerdict {
    Publish,
    /// Let the Founders' Reserve close the collections desk quietly.
    Reserve,
    /// Tell nobody.
    Keep,
}

impl LenderVerdict {
    pub const ALL: [Self; 3] = [Self::Publish, Self::Reserve, Self::Keep];

    /// A fixed name for saves.
    pub fn key(self) -> &'static str {
        match self {
            Self::Publish => "publish",
            Self::Reserve => "reserve",
            Self::Keep => "keep",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.key() == key)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lender {
    loan: Option<Loan>,
    traces: BTreeSet<Trace>,
    verdict: Option<LenderVerdict>,
    /// Whether a kept secret has come out.
    out: bool,
    /// Whether the Tallymen are coming to the next case about a missed day.
    calling: bool,
    /// The day on which a truce ends.
    truce: u64,
}

impl Campaign {
    pub fn loan(&self) -> Option<Loan> {
        self.lender.loan
    }

    pub fn lender_traces(&self) -> impl Iterator<Item = Trace> + '_ {
        self.lender.traces.iter().copied()
    }

    /// Whether the Bureau can show that the lender and the Tallymen are one company.
    pub fn lender_proven(&self) -> bool {
        self.lender.traces.len() >= PROOF
    }

    pub fn lender_verdict(&self) -> Option<LenderVerdict> {
        self.lender.verdict
    }

    /// Whether a secret the Bureau kept has come out.
    pub fn lender_out(&self) -> bool {
        self.lender.out
    }

    /// Whether the Tallymen will be at the next case that somebody has hired gunmen for.
    pub fn debt_called_in(&self) -> bool {
        self.lender.calling
    }

    /// Days left of the Tallymen's truce with a Bureau that kept their secret.
    pub fn truce_days(&self) -> Option<u64> {
        if self.lender.out {
            return None;
        }
        let left = self.lender.truce.checked_sub(self.day())?;
        Some(left).filter(|&days| days > 0)
    }

    /// Whether Evenhand still does business with the Bureau.
    pub fn lender_open(&self) -> bool {
        matches!(self.lender.verdict, None | Some(LenderVerdict::Reserve))
    }

    pub fn can_borrow(&self) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        if !self.lender_open() || self.lender.loan.is_some() || self.funding >= SHORT_OF_FUNDS {
            return Err(CityError::NoLoan);
        }
        Ok(())
    }

    pub fn borrow(&mut self) -> Result<(), CityError> {
        self.can_borrow()?;
        self.funding = self.funding.saturating_add(LOAN);
        self.lender.loan = Some(Loan {
            owed: REPAYMENT,
            due: self.day().saturating_add(LOAN_DAYS),
        });
        Ok(())
    }

    /// Pay the loan off before its day.
    pub fn repay(&mut self) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        let loan = self.lender.loan.ok_or(CityError::NoLoan)?;
        if self.funding < loan.owed {
            return Err(CityError::InsufficientFunds);
        }
        self.funding -= loan.owed;
        self.lender.loan = None;
        self.lender.calling = false;
        Ok(())
    }

    /// Use the proof. It happens at once and cannot be undone.
    pub fn settle_lender(&mut self, verdict: LenderVerdict) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        if !self.lender_proven() || self.lender.verdict.is_some() {
            return Err(CityError::NoVerdict);
        }
        self.lender.verdict = Some(verdict);
        self.lender.calling = false;
        match verdict {
            LenderVerdict::Publish => {
                // The Reserve winds the lender up, and calls in what is owed to it.
                if let Some(loan) = self.lender.loan.take() {
                    self.funding = self.funding.saturating_sub(loan.owed);
                }
                self.add_standing(PANORAMA, PUBLISHED_STANDING);
                self.add_standing(CAISSON, PUBLISHED_STANDING);
                self.add_standing(RESERVE, BLAMED_STANDING);
            }
            LenderVerdict::Reserve => {
                self.funding = self.funding.saturating_add(HUSH_FUNDS);
                self.add_standing(RESERVE, HUSH_STANDING);
            }
            LenderVerdict::Keep => {
                self.lender.loan = None;
                self.lender.truce = self.day().saturating_add(TRUCE_DAYS);
            }
        }
        self.remember(&[]);
        Ok(())
    }

    /// Who pays the Tallymen today, which decides how often they turn up.
    pub(super) fn tallymen_backing(&self) -> Backing {
        match self.lender.verdict {
            Some(LenderVerdict::Publish) => Backing::Broke,
            Some(LenderVerdict::Keep) if self.lender.out => Backing::Broke,
            Some(LenderVerdict::Reserve) => Backing::Nobody,
            _ if self.truce_days().is_some() => Backing::Truce,
            _ => Backing::Lender,
        }
    }

    /// Who `client` hires for a job against `host`. A missed repayment brings the Tallymen,
    /// except to the Reserve, whose money they collect.
    pub(super) fn hire_against(
        &self,
        client: FactionId,
        host: FactionId,
        seed: u64,
    ) -> Option<Crew> {
        if self.lender.calling && host != Crew::Tallymen.usual_client() {
            return Some(Crew::Tallymen);
        }
        Crew::hired(client, host, self.day(), seed, self.tallymen_backing())
    }

    pub(super) fn lender_trace(&mut self, lead: Trace, events: &mut Vec<CityEvent>) {
        if self.lender.verdict.is_some() || !self.lender.traces.insert(lead) {
            return;
        }
        events.push(CityEvent::LenderTrace(lead));
        if self.lender.traces.len() == PROOF {
            events.push(CityEvent::LenderProven);
        }
    }

    /// What a finished mission shows about the lender.
    pub(super) fn read_lender(
        &mut self,
        plan: MissionPlan,
        report: &MissionReport,
        events: &mut Vec<CityEvent>,
    ) {
        let won = report.outcome == Some(crate::battle::Outcome::SquadWon);
        let seized = plan.context.stance.raid().is_some_and(|raid| {
            raid.goal == Goal::Evidence && plan.context.district_owner == RESERVE
        });
        let tallymen = plan.crew == Some(Crew::Tallymen);
        if won && (seized || (tallymen && plan.task == Task::Investigation)) {
            self.lender_trace(Trace::Ledger, events);
        }
        if tallymen {
            if report.civilians_taken > 0 {
                self.lender_trace(Trace::Family, events);
            }
            self.lender.calling = false;
        }
    }

    /// Collect a loan on its day, or note that the Bureau could not pay.
    pub(super) fn collect_loan(&mut self, events: &mut Vec<CityEvent>) {
        let day = self.day();
        let Some(loan) = self.lender.loan.filter(|l| day >= l.due) else {
            return;
        };
        if self.funding >= loan.owed {
            self.funding -= loan.owed;
            self.lender.loan = None;
            self.lender.calling = false;
            events.push(CityEvent::LoanRepaid { amount: loan.owed });
            return;
        }
        let late = Loan {
            owed: loan.owed.saturating_add(LATE_CHARGE),
            due: day.saturating_add(LATE_DAYS),
        };
        self.lender.loan = Some(late);
        self.add_standing(SENATE, LATE_STANDING);
        // Once the Reserve has closed the collections desk, nobody comes to the door.
        let collectors = self.lender.verdict.is_none();
        self.lender.calling = collectors;
        events.push(CityEvent::LoanMissed {
            loan: late,
            collectors,
        });
    }

    /// An exposé brings out what the Bureau kept to itself.
    pub(super) fn secret_out(&mut self, events: &mut Vec<CityEvent>) {
        if self.lender.verdict != Some(LenderVerdict::Keep) || self.lender.out {
            return;
        }
        self.lender.out = true;
        self.add_standing(PANORAMA, HIDDEN_STANDING);
        self.add_standing(CAISSON, HIDDEN_STANDING);
        events.push(CityEvent::LenderSecretOut);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sites::PAX;

    fn broke() -> Campaign {
        let (mut c, _) = Campaign::prototype();
        c.funding = 10;
        c
    }

    fn proven() -> Campaign {
        let mut c = broke();
        c.borrow().unwrap();
        let mut news = Vec::new();
        c.lender_trace(Trace::Ledger, &mut news);
        c.lender_trace(Trace::Ledger, &mut news);
        assert!(!c.lender_proven());
        assert_eq!(
            c.settle_lender(LenderVerdict::Keep),
            Err(CityError::NoVerdict)
        );
        c.lender_trace(Trace::Family, &mut news);
        assert_eq!(
            news,
            [
                CityEvent::LenderTrace(Trace::Ledger),
                CityEvent::LenderTrace(Trace::Family),
                CityEvent::LenderProven
            ]
        );
        c
    }

    /// Wait until the loan's day. Nobody answers any cases.
    fn wait_until_due(c: &mut Campaign) -> Vec<CityEvent> {
        let due = c.loan().unwrap().due;
        while c.day() + 1 < due {
            let events = c.wait().unwrap();
            assert!(!events.iter().any(|e| matches!(
                e,
                CityEvent::LoanRepaid { .. } | CityEvent::LoanMissed { .. }
            )));
        }
        c.wait().unwrap()
    }

    #[test]
    fn evenhand_lends_only_to_a_bureau_that_is_short_and_collects_on_the_day() {
        let (mut c, _) = Campaign::prototype();
        c.funding = SHORT_OF_FUNDS;
        assert_eq!(c.borrow(), Err(CityError::NoLoan));
        c.funding -= 1;
        c.borrow().unwrap();
        assert_eq!(c.funding(), SHORT_OF_FUNDS - 1 + LOAN);
        c.funding = 10;
        assert_eq!(c.borrow(), Err(CityError::NoLoan), "one loan at a time");
        assert_eq!(c.repay(), Err(CityError::InsufficientFunds));

        let mut early = c.clone();
        early.funding = REPAYMENT;
        early.repay().unwrap();
        assert_eq!((early.funding(), early.loan()), (0, None));

        c.funding = 200;
        let days = i32::try_from(LOAN_DAYS).unwrap();
        let events = wait_until_due(&mut c);
        assert!(events.contains(&CityEvent::LoanRepaid { amount: REPAYMENT }));
        assert_eq!(c.funding(), 200 + days * DAILY_GRANT - REPAYMENT);
        assert_eq!(c.loan(), None);
    }

    #[test]
    fn a_missed_day_costs_more_and_brings_the_tallymen_to_the_next_case() {
        let mut c = broke();
        c.borrow().unwrap();
        c.funding = -100;
        let before = c.standing(SENATE);
        let events = wait_until_due(&mut c);
        let loan = c.loan().unwrap();
        assert_eq!(loan.owed, REPAYMENT + LATE_CHARGE);
        assert_eq!(loan.due, c.day() + LATE_DAYS);
        assert!(events.contains(&CityEvent::LoanMissed {
            loan,
            collectors: true
        }));
        // The Senate also minds the cases in its own buildings that nobody answered.
        assert!(c.standing(SENATE) <= before + LATE_STANDING);
        for turn in 0..40 {
            assert_eq!(
                c.hire_against(SENATE, PAX, turn << 32),
                Some(Crew::Tallymen)
            );
            assert_ne!(
                c.hire_against(SENATE, RESERVE, turn << 32),
                Some(Crew::Tallymen)
            );
        }
        c.funding = 200;
        c.repay().unwrap();
        assert!(!c.debt_called_in());
    }

    #[test]
    fn each_use_of_the_proof_has_its_own_price() {
        let c = proven();
        let after = |verdict| {
            let mut after = c.clone();
            after.settle_lender(verdict).unwrap();
            assert_eq!(after.settle_lender(verdict), Err(CityError::NoVerdict));
            after
        };
        let moved = |a: &Campaign, f| a.standing(f) - c.standing(f);

        let published = after(LenderVerdict::Publish);
        assert_eq!(published.funding(), c.funding() - REPAYMENT);
        assert_eq!(published.loan(), None);
        assert_eq!(moved(&published, PANORAMA), PUBLISHED_STANDING);
        assert_eq!(moved(&published, CAISSON), PUBLISHED_STANDING);
        assert_eq!(moved(&published, RESERVE), BLAMED_STANDING);
        assert_eq!(published.tallymen_backing(), Backing::Broke);

        let quiet = after(LenderVerdict::Reserve);
        assert_eq!(quiet.funding(), c.funding() + HUSH_FUNDS);
        assert_eq!(quiet.loan(), c.loan(), "the loan still stands");
        assert_eq!(moved(&quiet, RESERVE), HUSH_STANDING);
        assert_eq!(quiet.tallymen_backing(), Backing::Nobody);
        let mut late = quiet;
        late.funding = -200;
        let events = wait_until_due(&mut late);
        assert!(events.iter().any(|e| matches!(
            e,
            CityEvent::LoanMissed {
                collectors: false,
                ..
            }
        )));
        assert!(!late.debt_called_in());

        let kept = after(LenderVerdict::Keep);
        assert_eq!((kept.funding(), kept.loan()), (c.funding(), None));
        assert_eq!(kept.truce_days(), Some(TRUCE_DAYS));
        assert_eq!(kept.tallymen_backing(), Backing::Truce);
        assert_eq!(kept.can_borrow(), Err(CityError::NoLoan));
    }

    #[test]
    fn a_kept_secret_comes_out_with_an_expose() {
        let mut news = Vec::new();
        let mut c = proven();
        c.secret_out(&mut news);
        assert!(news.is_empty(), "nothing was hidden");
        c.settle_lender(LenderVerdict::Keep).unwrap();
        let before = c.clone();
        c.secret_out(&mut news);
        c.secret_out(&mut news);
        assert_eq!(news, [CityEvent::LenderSecretOut]);
        for faction in [PANORAMA, CAISSON] {
            let change = c.standing(faction) - before.standing(faction);
            assert_eq!(change, HIDDEN_STANDING);
        }
        assert_eq!(c.truce_days(), None);
        assert_eq!(c.tallymen_backing(), Backing::Broke);
    }

    #[test]
    fn missions_against_the_tallymen_leave_evidence() {
        let (mut c, _) = Campaign::prototype();
        let district = c
            .districts()
            .iter()
            .map(|d| d.id)
            .find(|&d| c.incident(d).is_some())
            .unwrap();
        let mut plan = c.launch(district).unwrap();
        let state = plan.start();
        let mut report = crate::results::mission_report(&state, plan.context);
        let leads = |plan, report: &MissionReport| {
            let mut c = Campaign::prototype().0;
            c.read_lender(plan, report, &mut Vec::new());
            c.lender_traces().collect::<Vec<_>>()
        };
        plan.task = Task::Investigation;
        report.outcome = Some(crate::battle::Outcome::SquadWon);
        report.civilians_taken = 1;
        plan.crew = Some(Crew::Sumpers);
        assert_eq!(leads(plan, &report), []);
        plan.crew = Some(Crew::Tallymen);
        assert_eq!(leads(plan, &report), [Trace::Ledger, Trace::Family]);
        report.civilians_taken = 0;
        report.outcome = Some(crate::battle::Outcome::EnemyWon);
        assert_eq!(leads(plan, &report), []);

        // Papers from the Reserve's own building show the same accounts.
        report.outcome = Some(crate::battle::Outcome::SquadWon);
        plan.crew = None;
        plan.context.stance = Stance::Raid(Raid {
            goal: Goal::Evidence,
            justified: false,
        });
        plan.context.district_owner = PAX;
        assert_eq!(leads(plan, &report), []);
        plan.context.district_owner = RESERVE;
        assert_eq!(leads(plan, &report), [Trace::Ledger]);
    }
}
