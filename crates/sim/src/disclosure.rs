//! Witness testimony, next-mission support and the standalone Glasshouse study (ADR 0035).
use crate::{
    battle::Outcome,
    city::{DAILY_GRANT, EXPOSE_FUNDING_CUT, current_fee},
    heat::{DistrictHeat, DistrictId, Fallout, HOURS_PER_DAY},
    objectives::Task,
    pressure::Pressure,
    results::{Disclosure, MissionReport, Settlement},
    scrutiny::{Band, cover_up_cost},
};

const DISTRICT: DistrictId = DistrictId(0);
const OPENING_HEAT: u32 = 7;
const OPENING_SECRECY: u8 = 48;
const OPENING_FUNDS: i32 = 65;
pub const SENATE_STIPEND: i32 = 10;
pub const SENATE_PROTECTION: i32 = 30;
pub const PANORAMA_CREDIT: i32 = 10;
pub const PAX_ASSISTANCE: u32 = 2;
// Successful investigations. (Horror witnesses, mission scrutiny before assistance.)
const REPORTS: [(u32, u32); 3] = [(3, 2), (5, 3), (2, 2)];
pub const FILES: usize = REPORTS.len();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Suppress,
    Pax,
    Panorama,
    Senate,
    Publish,
}

impl Route {
    pub const ALL: [Self; 5] = [
        Self::Suppress,
        Self::Pax,
        Self::Panorama,
        Self::Senate,
        Self::Publish,
    ];

    pub fn disclosure(self) -> Disclosure {
        match self {
            Self::Suppress => Disclosure::Suppress,
            Self::Publish => Disclosure::Publish,
            Self::Pax | Self::Panorama | Self::Senate => Disclosure::Selective,
        }
    }
}

/// Older journals and reports without testimony carry only the public policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filing {
    Account(Disclosure),
    Testimony(Route),
}

impl From<Disclosure> for Filing {
    fn from(policy: Disclosure) -> Self {
        Self::Account(policy)
    }
}

impl Filing {
    /// A witnessed selective account needs a recipient before it can be filed.
    pub fn from_policy(report: &MissionReport, policy: Disclosure) -> Option<Self> {
        if !report.has_testimony() {
            return (report.cover_up_cost > 0 || policy == Disclosure::Suppress)
                .then_some(Self::Account(policy));
        }
        match policy {
            Disclosure::Selective => None,
            Disclosure::Suppress => Some(Self::Testimony(Route::Suppress)),
            Disclosure::Publish => Some(Self::Testimony(Route::Publish)),
        }
    }

    pub fn policy(self) -> Disclosure {
        match self {
            Self::Account(policy) => policy,
            Self::Testimony(route) => route.disclosure(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    PaxLead,
    SourceProtection,
    SenateCover,
}

impl Support {
    /// Only the new mission's own heat or witness charge is eligible.
    /// An unused credit expires even when there is no eligible cost.
    pub(crate) fn settle(
        self,
        report: &MissionReport,
        policy: Disclosure,
        bill: &mut Settlement,
        cut: &mut i32,
    ) -> i32 {
        match self {
            Self::PaxLead => {
                let saved = report.heat_added.min(PAX_ASSISTANCE);
                bill.heat_added -= saved;
                saved as i32
            }
            Self::SourceProtection => {
                let injury = i32::try_from(policy.terms(report.injury_cost).0).unwrap_or(i32::MAX);
                let saved = (bill.cover_up_paid - injury).clamp(0, PANORAMA_CREDIT);
                bill.cover_up_paid -= saved;
                saved
            }
            Self::SenateCover => {
                let saved = (*cut).min(SENATE_PROTECTION);
                *cut -= saved;
                saved
            }
        }
    }
}

impl Route {
    pub const RECIPIENTS: [Self; 3] = [Self::Pax, Self::Panorama, Self::Senate];

    pub fn support(self) -> Option<Support> {
        match self {
            Self::Pax => Some(Support::PaxLead),
            Self::Panorama => Some(Support::SourceProtection),
            Self::Senate => Some(Support::SenateCover),
            Self::Suppress | Self::Publish => None,
        }
    }

    pub fn stipend(self) -> i32 {
        if self == Self::Senate {
            SENATE_STIPEND
        } else {
            0
        }
    }

    /// Net the host's response with any other role it plays on this filing.
    pub fn campaign_standing(self, host: crate::grid::FactionId) -> Standing {
        use crate::sites::{PANORAMA, PAX, SENATE};
        let mut d = self.standing();
        let other = match host {
            PAX => &mut d.pax,
            PANORAMA => &mut d.panorama,
            SENATE => &mut d.senate,
            _ => return d,
        };
        d.host += std::mem::take(other);
        d
    }

    pub fn standing(self) -> Standing {
        let mut delta = Standing::default();
        match self {
            Self::Suppress => delta.host = 1,
            Self::Pax => {
                delta.pax = 2;
                delta.host = -1;
            }
            Self::Panorama => {
                delta.panorama = 2;
                delta.host = -2;
            }
            Self::Senate => {
                delta.senate = 2;
                delta.panorama = -2;
            }
            Self::Publish => {
                delta.host = -3;
                delta.senate = -1;
            }
        }
        delta
    }
}

/// The public record is separate from who receives a confidential copy.
/// No route hands over private patient records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record {
    CoverStory,
    NamedReferral,
    RedactedStory,
    SealedBrief,
    PublicTestimony,
}

impl Route {
    pub fn record(self) -> Record {
        match self {
            Self::Suppress => Record::CoverStory,
            Self::Pax => Record::NamedReferral,
            Self::Panorama => Record::RedactedStory,
            Self::Senate => Record::SealedBrief,
            Self::Publish => Record::PublicTestimony,
        }
    }
}

/// Changes attributable to the filing alone, excluding the common mission result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub host: i32,
    pub pax: i32,
    pub panorama: i32,
    pub senate: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub route: Route,
    pub fee: i32,
    pub charge: i32,
    pub stipend: i32,
    pub cut: i32,
    pub inquiry: bool,
    pub assistance: u32,
    pub funds: i32,
    pub heat: u32,
    pub secrecy: u8,
    pub standing: Standing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trial {
    heat: DistrictHeat,
    pressure: Pressure,
    funds: i32,
    standing: Standing,
    history: Vec<Receipt>,
}

impl Default for Trial {
    fn default() -> Self {
        let mut heat = DistrictHeat::new();
        heat.record_mission(DISTRICT, OPENING_HEAT);
        Self {
            heat,
            pressure: Pressure::with_secrecy(OPENING_SECRECY),
            funds: OPENING_FUNDS,
            standing: Standing::default(),
            history: Vec::new(),
        }
    }
}

impl Trial {
    pub fn history(&self) -> &[Receipt] {
        &self.history
    }

    pub fn balances(&self) -> (i32, u32, u8) {
        (
            self.funds,
            self.heat.heat(DISTRICT),
            self.pressure.secrecy(),
        )
    }

    /// Witness count and actual mission scrutiny, after any previous Pax lead.
    pub fn report(&self) -> Option<(u32, u32)> {
        let &(witnesses, scrutiny) = REPORTS.get(self.history.len())?;
        let help = self.history.last().map_or(0, |r| r.assistance);
        Some((witnesses, scrutiny.saturating_sub(help)))
    }

    pub fn preview(&self, route: Route) -> Option<Receipt> {
        self.clone().file(route)
    }

    pub fn file(&mut self, route: Route) -> Option<Receipt> {
        let (witnesses, scrutiny) = self.report()?;
        let band = Band::of(self.heat.heat(DISTRICT) + scrutiny);
        let policy = route.disclosure();
        let (charge, extra) = policy.terms(cover_up_cost(witnesses, band));
        let charge = i32::try_from(charge).ok()?;
        let fee = self.pressure.resolve(
            current_fee(self.pressure.secrecy()),
            DISTRICT,
            Task::Investigation,
            Outcome::SquadWon,
            Some(policy),
        );
        let fallout = self.heat.record_mission(DISTRICT, scrutiny + extra);
        let mut cut = if fallout.contains(&Fallout::Expose) {
            EXPOSE_FUNDING_CUT
        } else {
            0
        };
        let stipend = route.stipend();
        let changes = route.standing();
        self.standing.host += changes.host;
        self.standing.pax += changes.pax;
        self.standing.panorama += changes.panorama;
        self.standing.senate += changes.senate;
        // The study has a fixed horizon and protects this report immediately.
        let assistance = if route == Route::Pax && self.history.len() + 1 < FILES {
            PAX_ASSISTANCE
        } else {
            0
        };
        if route == Route::Senate {
            cut = (cut - SENATE_PROTECTION).max(0);
        }
        self.funds += fee + DAILY_GRANT + stipend - charge - cut;
        self.heat.advance(HOURS_PER_DAY);
        let (funds, heat, secrecy) = self.balances();
        let receipt = Receipt {
            route,
            fee,
            charge,
            stipend,
            cut,
            inquiry: fallout.contains(&Fallout::Inquiry),
            assistance,
            funds,
            heat,
            secrecy,
            standing: self.standing,
        };
        self.history.push(receipt);
        Some(receipt)
    }
}
