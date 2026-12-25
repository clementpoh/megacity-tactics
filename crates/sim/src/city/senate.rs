//! Quarterly Senate reviews (ADR 0038). Rebuilt by the campaign journal.
//! The last vote remains on file while the next quarter accumulates.
use super::{Campaign, CityEvent, HOSTILE};
use crate::{battle::Outcome, pressure, sites::SENATE};

pub const QUARTER_DAYS: u64 = 90;
pub const FORECAST_LEAD: u64 = 30;
pub const CASES_PER_WIN: u32 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quarter {
    pub days: u64,
    pub wins: u32,
    pub defeats: u32,
    pub expired: u32,
    pub debt_days: u64,
}

impl Quarter {
    pub fn closed(self) -> u32 {
        self.wins + self.defeats + self.expired
    }

    pub fn shortfall(self) -> bool {
        self.wins * CASES_PER_WIN < self.closed()
    }

    /// Wins needed if all further closures are wins. Each adds one to both
    /// the numerator and denominator of the Bureau's share.
    pub fn wins_needed(self) -> u32 {
        self.closed()
            .saturating_sub(self.wins * CASES_PER_WIN)
            .div_ceil(CASES_PER_WIN - 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SenateReview {
    pub vote_day: u64,
    pub quarter: Quarter,
    pub standing: i32,
    pub secrecy: u8,
    pub outbreaks: usize,
    pub districts: usize,
}

impl SenateReview {
    pub fn widespread(self) -> bool {
        self.outbreaks * 2 > self.districts
    }

    pub fn persistent_debt(self) -> bool {
        self.quarter.debt_days * 2 > self.quarter.days
    }

    pub fn neglect(self) -> bool {
        self.quarter.wins == 0 && self.quarter.expired > 0 && self.widespread()
    }

    pub fn adverse(self) -> bool {
        self.neglect()
            || (self.standing <= HOSTILE
                && self.quarter.shortfall()
                && (self.secrecy <= pressure::PANIC_LEVEL
                    || self.persistent_debt()
                    || self.widespread()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Approved,
    Probation,
    Extended,
    Cleared,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SenateVote {
    pub review: SenateReview,
    pub verdict: Verdict,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Senate {
    quarter: Quarter,
    last: Option<SenateVote>,
}

impl Campaign {
    pub fn senate_review(&self) -> SenateReview {
        SenateReview {
            vote_day: self.senate.last.map_or(0, |v| v.review.vote_day) + QUARTER_DAYS,
            quarter: self.senate.quarter,
            standing: self.standing(SENATE),
            secrecy: self.secrecy(),
            outbreaks: self
                .districts()
                .iter()
                .filter(|d| self.conditions(d.id).spread >= pressure::OUTBREAK)
                .count(),
            districts: self.districts().len(),
        }
    }

    pub fn last_vote(&self) -> Option<SenateVote> {
        self.senate.last
    }

    pub fn on_probation(&self) -> bool {
        self.last_vote()
            .is_some_and(|v| matches!(v.verdict, Verdict::Probation | Verdict::Extended))
    }

    /// Only answering a public call contributes a field result. Expiries and
    /// end-of-day balances count on every day, including raids and waits.
    pub(super) fn review_day(&mut self, case: Option<Outcome>, events: &mut Vec<CityEvent>) {
        let q = &mut self.senate.quarter;
        q.days += 1;
        q.debt_days += u64::from(self.funding < 0);
        q.expired += events
            .iter()
            .filter(|e| matches!(e, CityEvent::IncidentIgnored { .. }))
            .count() as u32;
        match case {
            Some(Outcome::SquadWon) => q.wins += 1,
            Some(Outcome::EnemyWon) => q.defeats += 1,
            None => {}
        }
        if q.days == QUARTER_DAYS - FORECAST_LEAD {
            events.push(CityEvent::SenateForecast(self.senate_review()));
        } else if q.days == QUARTER_DAYS {
            let review = self.senate_review();
            let verdict = match (self.on_probation(), review.adverse()) {
                (false, false) => Verdict::Approved,
                (false, true) => Verdict::Probation,
                (true, true) => Verdict::Extended,
                (true, false) => Verdict::Cleared,
            };
            let vote = SenateVote { review, verdict };
            self.senate.last = Some(vote);
            self.senate.quarter = Quarter::default();
            events.push(CityEvent::SenateVote(vote));
        }
    }
}
