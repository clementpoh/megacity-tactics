//! Strategic consequences that outlast district scrutiny (ADR 0038).
use crate::{battle::Outcome, heat::DistrictId, objectives::Task, results::Disclosure};
use std::collections::BTreeMap;

pub const MAX_LEVEL: u8 = 100;
pub const SELECTIVE_LOSS: u8 = 3;
pub const PUBLISH_LOSS: u8 = 9;
pub const PRESS_LEVEL: u8 = 70;
pub const EARLY_PRESS: u32 = 4;
pub const PANIC_LEVEL: u8 = 40;
pub const PANIC_BONUS: u16 = 2;
pub const HEARING_LEVEL: u8 = 20;
pub const SENATE_HOLDBACK: i32 = 5;
pub const IGNORED_SPREAD: u8 = 5;
pub const DEFEAT_SPREAD: u8 = 10;
pub const CONTAINMENT_REDUCTION: u8 = 10;
pub const INVESTIGATION_REDUCTION: u8 = 5;
pub const INFILTRATED: u8 = 10;
pub const FLOODED: u8 = 20;
pub const OUTBREAK: u8 = 30;
pub const OUTBREAK_INTERVAL: u64 = 2;
pub const AID_STANDING: i32 = -3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conditions {
    pub secrecy: u8,
    pub spread: u8,
}
impl Default for Conditions {
    fn default() -> Self {
        Self {
            secrecy: MAX_LEVEL,
            spread: 0,
        }
    }
}
impl Conditions {
    pub fn press_at(self) -> u32 {
        match self.secrecy {
            0 => 0,
            1..=PRESS_LEVEL => EARLY_PRESS,
            _ => crate::scrutiny::PRESS_ARRIVES,
        }
    }
    pub fn public_status(self) -> &'static str {
        match self.secrecy {
            0 => "Public knowledge · press on site",
            1..=HEARING_LEVEL => "Senate hearings",
            n if n <= PANIC_LEVEL => "Public alarm",
            n if n <= PRESS_LEVEL => "Press attention",
            _ => "Confidential",
        }
    }
    pub fn district_status(self) -> &'static str {
        match self.spread {
            OUTBREAK.. => "Outbreak · containment likely",
            FLOODED.. => "Flooding · Silt",
            INFILTRATED.. => "Window risk",
            _ => "Localised",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pressure {
    secrecy: u8,
    spread: BTreeMap<DistrictId, u8>,
    pub aid_due: bool,
}
impl Default for Pressure {
    fn default() -> Self {
        Self {
            secrecy: MAX_LEVEL,
            spread: BTreeMap::new(),
            aid_due: false,
        }
    }
}
impl Pressure {
    pub(crate) fn with_secrecy(secrecy: u8) -> Self {
        Self {
            secrecy: secrecy.min(MAX_LEVEL),
            ..Self::default()
        }
    }

    pub fn secrecy(&self) -> u8 {
        self.secrecy
    }
    pub fn conditions(&self, id: DistrictId) -> Conditions {
        Conditions {
            secrecy: self.secrecy,
            spread: self.spread.get(&id).copied().unwrap_or(0),
        }
    }
    pub fn ignore(&mut self, id: DistrictId) {
        self.add_spread(id, IGNORED_SPREAD);
    }
    pub(crate) fn add_spread(&mut self, id: DistrictId, amount: u8) {
        let spread = self.spread.entry(id).or_default();
        *spread = spread.saturating_add(amount).min(MAX_LEVEL);
    }
    pub(crate) fn clear_spread(&mut self, id: DistrictId, amount: u8) {
        let spread = self.spread.entry(id).or_default();
        *spread = spread.saturating_sub(amount);
    }
    pub(crate) fn leak(&mut self, amount: u8) {
        self.secrecy = self.secrecy.saturating_sub(amount);
    }
    /// What an account of the mission tells the city.
    pub(crate) fn testify(&mut self, filing: Option<Disclosure>) {
        self.leak(match filing {
            Some(Disclosure::Publish) => PUBLISH_LOSS,
            Some(Disclosure::Selective) => SELECTIVE_LOSS,
            Some(Disclosure::Suppress) | None => 0,
        });
    }
    pub fn resolve(
        &mut self,
        fee: i32,
        id: DistrictId,
        task: Task,
        outcome: Outcome,
        filing: Option<Disclosure>,
    ) -> i32 {
        let hearings = self.secrecy <= HEARING_LEVEL;
        self.testify(filing);
        let spread = self.spread.entry(id).or_default();
        if outcome == Outcome::EnemyWon {
            *spread = spread.saturating_add(DEFEAT_SPREAD).min(MAX_LEVEL);
            return 0;
        }
        *spread = spread.saturating_sub(match task {
            Task::Containment => CONTAINMENT_REDUCTION,
            Task::Investigation => INVESTIGATION_REDUCTION,
            _ => 0,
        });
        if std::mem::take(&mut self.aid_due) {
            return 0;
        }
        let withheld = hearings && matches!(filing, Some(Disclosure::Suppress));
        if withheld {
            (fee - SENATE_HOLDBACK).max(0)
        } else {
            fee
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn investigation_and_containment_recover_different_amounts() {
        let mut p = Pressure::default();
        let d = DistrictId(1);
        for _ in 0..4 {
            p.ignore(d)
        }
        for (task, expected) in [
            (Task::Rescue, 20),
            (Task::Investigation, 15),
            (Task::Containment, 5),
            (Task::Containment, 0),
        ] {
            assert_eq!(
                p.resolve(
                    crate::city::VICTORY_PAYMENT,
                    d,
                    task,
                    Outcome::SquadWon,
                    None
                ),
                20
            );
            assert_eq!(p.conditions(d).spread, expected);
        }
    }
}
