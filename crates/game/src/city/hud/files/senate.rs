//! A live forecast and the last settled vote, both read from the campaign.
use super::*;
use sim::city::{CASES_PER_WIN, HOSTILE, SenateReview, SenateVote, Verdict};

pub(in crate::city) fn result(vote: SenateVote) -> &'static str {
    match vote.verdict {
        Verdict::Approved => "Charter in good standing",
        Verdict::Probation => "Bureau placed on probation",
        Verdict::Extended => "Probation extended",
        Verdict::Cleared => "Probation lifted",
    }
}

pub(in crate::city) fn outlook(r: SenateReview) -> &'static str {
    if r.adverse() {
        "At risk"
    } else if r.quarter.closed() == 0 {
        "Awaiting cases"
    } else {
        "On course to pass"
    }
}

fn reason(r: SenateReview) -> String {
    if r.neglect() {
        return "No wins, unanswered calls and outbreaks across most districts.".into();
    }
    if !r.quarter.shortfall() {
        return if r.quarter.closed() == 0 {
            "No cases closed this quarter.".into()
        } else {
            "The Bureau met its service target.".into()
        };
    }
    if r.standing > HOSTILE {
        return "Senate support protects the Bureau despite the shortfall.".into();
    }
    let mut concerns = Vec::new();
    if r.secrecy <= sim::pressure::PANIC_LEVEL {
        concerns.push("public alarm");
    }
    if r.persistent_debt() {
        concerns.push("persistent debt");
    }
    if r.widespread() {
        concerns.push("widespread outbreaks");
    }
    if concerns.is_empty() {
        "The Senate is hostile, but no further concerns apply.".into()
    } else {
        format!("Hostile Senate, too few wins and {}.", concerns.join(", "))
    }
}

pub(super) fn letter(r: SenateReview, heading: &str) -> String {
    format!(
        "{heading} · Day {}. {} The Bureau won {} of {} closed cases. Open the review for the current forecast.",
        r.vote_day,
        reason(r),
        r.quarter.wins,
        r.quarter.closed()
    )
}

fn target(r: SenateReview, remaining: u64) -> String {
    let goal = format!("Win at least 1 in {CASES_PER_WIN} closed cases.");
    let needed = r.quarter.wins_needed();
    if u64::from(needed) > remaining {
        let advice = if r.neglect() {
            "Win a case to end neglect and seek Senate support."
        } else {
            "Senate support can still protect the Bureau."
        };
        format!("{goal} The target is out of reach this quarter. {advice}")
    } else if needed > 0 {
        format!(
            "{goal} Win the next {needed} without further defeats or expiries to reach the target."
        )
    } else {
        goal
    }
}

impl Layout {
    pub(in crate::city::hud) fn senate(&self, commands: &mut Commands, c: &Campaign) {
        let r = c.senate_review();
        let q = r.quarter;
        let risk = if r.adverse() { SEAL } else { GREEN };
        self.sheet(commands, |p| {
            self.noted(
                p,
                Some(Mark::Crest(Crest::Senate)),
                "CITY SENATE    /    QUARTERLY REVIEW",
                16.,
                GREEN,
                true,
            );
            let (status, ink) = if c.on_probation() {
                ("ON PROBATION", SEAL)
            } else {
                ("ACTIVE", GREEN)
            };
            p.spawn(row(12.)).with_children(|p| {
                p.spawn(self.label(format!("Vote on day {}", r.vote_day), 24., INK, true));
                p.spawn(self.label(status, 15., ink, true));
            });
            if let Some(v) = c.last_vote() {
                let last = format!(
                    "Day {} · {}. {}",
                    v.review.vote_day, result(v), reason(v.review)
                );
                p.spawn(self.label(last, 15., INK, false));
            }
            rule(p);
            let remaining = r.vote_day - c.day() + 1;
            let deadline = if remaining == 1 {
                "Vote tonight".to_string()
            } else {
                format!("{} left including today", days_text(remaining))
            };
            p.spawn(self.label(format!("{}    /    {deadline}", outlook(r)), 19., risk, true));
            p.spawn(self.label(reason(r), 16., INK, false));
            p.spawn((Node { padding: UiRect::all(px(10)), ..column(5.) }, BackgroundColor(CARD)))
                .with_children(|p| {
                    let counts = format!(
                        "{} wins   ·   {} defeats   ·   {} expired   /   {} closed",
                        q.wins, q.defeats, q.expired, q.closed()
                    );
                    p.spawn(self.label(counts, 17., INK, true));
                    p.spawn(self.label(target(r, remaining), 15., INK, false));
                });
            for (symbol, label, value, flagged) in [
                (Symbol::Standing, "Senate standing", format!("{}   /   hostile at {HOSTILE}", signed(r.standing)), r.standing <= HOSTILE),
                (Symbol::Secrecy, "Secrecy", format!("{}   /   alarm at {}", r.secrecy, sim::pressure::PANIC_LEVEL), r.secrecy <= sim::pressure::PANIC_LEVEL),
                (Symbol::Funds, "Days in debt", format!("{} of {} days", q.debt_days, q.days), r.persistent_debt()),
                (Symbol::Spread, "Outbreaks", format!("{} of {} districts", r.outbreaks, r.districts), r.widespread()),
            ] {
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(5.) }).with_children(|p| {
                    self.tally(p, symbol, label, 16., INK, false);
                    p.spawn(self.label(value, 16., if flagged { SEAL } else { GREEN }, true));
                });
            }
            rule(p);
            let rules = "Below target, a hostile Senate votes against you over public alarm, debt on most days or outbreaks in most districts. Zero wins with expired calls and widespread outbreaks always triggers probation.";
            p.spawn(self.label(rules, 15., INK, false));
            let terms = if c.on_probation() {
                "Pass to lift probation. Another failed vote extends it. Funding and operations continue."
            } else {
                "A failed vote starts probation. Pass the next vote to clear it. Funding and operations continue."
            };
            p.spawn(self.label(terms, 15., ink, true));
            self.button(p, Action::Back, "Back to HQ");
        });
    }
}
