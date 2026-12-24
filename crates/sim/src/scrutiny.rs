//! Mission scrutiny: how many eyes the mission's visible chaos draws (ADR 0012).
//!
//! Scrutiny counts up during a mission, from the heat its district already had
//! (`SimState::district_heat`, see `heat`), and ends in a band that multiplies the cost
//! of covering up its witnesses. At `SimState::press_threshold` a news crew is dispatched and
//! reaches the map `press_travel` rounds later (`civilians`, "The press"). All numbers are ADR 0012's placeholders or this module's
//! own, provisional until playtesting.
//!
//! - A city system bursting (any destroyed part that releases one): `BURST`.
//! - Each round that ends with fire on the map: `FIRE_ROUND`. ADR 0012 says "each round
//!   a fire burns"; this counts one per round however many cells burn, since spreading
//!   fire would otherwise count every cell it reaches.
//! - Each round past `GRACE_ROUNDS`: 1, worked out from the round number at the end.
//! - The loudest act counts once per round. A blast supersedes a shot.
//! - Every `FLED_PER_SCRUTINY` civilians who flee off the map add 1 (ADR 0028). People the
//!   squad evacuated add nothing.
//! - Each injured civilian counts once. Injury to the press counts double.

use crate::battle::Battle;
use crate::grid::DamageOutcome;
use crate::replay::SimState;

/// Scrutiny from a burst city system.
pub const BURST: u32 = 2;
/// Scrutiny from one round ending with fire on the map.
pub const FIRE_ROUND: u32 = 1;
/// Scrutiny from one round in which shots were fired (ADR 0023).
pub const GUNFIRE_ROUND: u32 = 1;
pub const EXPLOSION_ROUND: u32 = 2;
pub const INJURY: u32 = 1;
pub const DEATH: u32 = 3;
/// How many civilians must flee off the map to add 1 (ADR 0028, section 7).
pub const FLED_PER_SCRUTINY: u32 = 2;
pub const DEATH_COVER_UP: u32 = 40;
pub const INJURY_COVER_UP: u32 = 10;
/// Rounds a mission can run before each further round adds 1.
pub const GRACE_ROUNDS: u32 = 6;
/// Highest total in the low band, and in the medium band.
pub const LOW_MAX: u32 = 2;
pub const MEDIUM_MAX: u32 = 5;
/// Base cost of covering up one witness, before the band's multiplier.
pub const WITNESS_COVER_UP: u32 = 5;
/// Default press threshold before secrecy drops (ADR 0038). Start of the high band (ADR 0012,
/// review). It reaches the map `press_travel` rounds later. A district this hot before
/// the mission starts has the press on site from the first turn.
pub const PRESS_ARRIVES: u32 = MEDIUM_MAX + 1;
/// Rounds a dispatched crew takes to reach a cold district's map.
pub const PRESS_TRAVEL_ROUNDS: u32 = 3;
/// District heat that saves the crew one round of travel: a hotter district has the
/// press closer at hand.
pub const HEAT_PER_ROUND_SAVED: u32 = 2;
/// The shortest travel time, however hot the district.
pub const PRESS_MIN_TRAVEL: u32 = 1;

/// How much attention a mission drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    /// x1 on cover-up costs.
    Low,
    /// x1.5 on cover-up costs.
    Medium,
    /// x2 on cover-up costs.
    High,
}

impl Band {
    pub fn of(scrutiny: u32) -> Self {
        if scrutiny <= LOW_MAX {
            Band::Low
        } else if scrutiny <= MEDIUM_MAX {
            Band::Medium
        } else {
            Band::High
        }
    }

    /// The next band up, and how much more scrutiny reaches it from `scrutiny`.
    pub fn next(scrutiny: u32) -> Option<(Self, u32)> {
        let (band, last) = match Self::of(scrutiny) {
            Band::Low => (Band::Medium, LOW_MAX),
            Band::Medium => (Band::High, MEDIUM_MAX),
            Band::High => return None,
        };
        Some((band, (last + 1).saturating_sub(scrutiny)))
    }

    /// Apply the band's multiplier to `cost`, in integers (x1.5 is x3 / 2, rounded down).
    pub fn multiply(self, cost: u32) -> u32 {
        match self {
            Band::Low => cost,
            Band::Medium => cost.saturating_mul(3) / 2,
            Band::High => cost.saturating_mul(2),
        }
    }
}

/// Scrutiny a damage outcome draws: a burst system is seen from the street.
pub fn from_damage(outcome: &DamageOutcome) -> u32 {
    match outcome {
        DamageOutcome::Destroyed {
            released: Some(_), ..
        } => BURST,
        _ => 0,
    }
}

/// Scrutiny from `fled` civilians who have run off the map.
pub fn from_fled(fled: u32) -> u32 {
    fled / FLED_PER_SCRUTINY
}

/// Scrutiny for a long mission, from the round it has reached.
pub fn from_rounds(round_number: u32) -> u32 {
    round_number.saturating_sub(GRACE_ROUNDS)
}

/// What this mission has drawn so far: events plus rounds past the grace period,
/// without the heat the district started with. This is what the mission adds to the
/// district's heat afterwards.
pub fn drawn(state: &SimState) -> u32 {
    let rounds = state.battle().map_or(0, Battle::round_number);
    state.event_scrutiny().saturating_add(from_rounds(rounds))
}

/// The mission's scrutiny now: the district's heat at the start plus what the mission
/// has drawn. The press clock and the band both read this.
pub fn total(state: &SimState) -> u32 {
    state.district_heat().saturating_add(drawn(state))
}

/// Rounds from dispatch to arrival in a district that started the mission at
/// `district_heat`: `PRESS_TRAVEL_ROUNDS`, less one per `HEAT_PER_ROUND_SAVED` heat, and
/// never under `PRESS_MIN_TRAVEL`.
pub fn press_travel(district_heat: u32) -> u32 {
    PRESS_TRAVEL_ROUNDS
        .saturating_sub(district_heat / HEAT_PER_ROUND_SAVED)
        .max(PRESS_MIN_TRAVEL)
}

/// Rounds until a dispatched crew arrives, for the HUD's countdown: `None` before it is
/// dispatched and once it is on site.
pub fn press_rounds_left(state: &SimState) -> Option<u32> {
    let battle = state.battle()?;
    if battle.crowd().has_press() {
        return None;
    }
    state
        .press_due()
        .map(|due| due.saturating_sub(battle.round_number()))
}

/// What it costs to cover up `witnesses` under `band`.
pub fn cover_up_cost(witnesses: u32, band: Band) -> u32 {
    band.multiply(witnesses.saturating_mul(WITNESS_COVER_UP))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 0012 review: 3 rounds, one fewer per 2 heat, never under 1.
    #[test]
    fn hotter_districts_get_the_press_sooner() {
        let travel: Vec<u32> = (0..=7).map(press_travel).collect();
        assert_eq!(travel, vec![3, 3, 2, 2, 1, 1, 1, 1]);
        assert_eq!(PRESS_ARRIVES, 6, "dispatched at the start of the high band");
        assert_eq!(Band::of(PRESS_ARRIVES), Band::High);
        assert_eq!(Band::of(PRESS_ARRIVES - 1), Band::Medium);
    }

    #[test]
    fn bands_follow_adr_0012() {
        let bands: Vec<Band> = (0..=7).map(Band::of).collect();
        use Band::*;
        assert_eq!(
            bands,
            vec![Low, Low, Low, Medium, Medium, Medium, High, High]
        );
    }

    #[test]
    fn the_next_band_starts_after_the_rest_of_this_one() {
        for scrutiny in 0..=8 {
            match Band::next(scrutiny) {
                Some((band, more)) => {
                    assert_eq!(Band::of(scrutiny + more), band);
                    assert_eq!(Band::of(scrutiny + more - 1), Band::of(scrutiny));
                }
                None => assert_eq!(Band::of(scrutiny), Band::High),
            }
        }
    }

    /// ADR 0012's worked example: a burst (+2), a fire burning 3 rounds (+3) and an
    /// 8-round mission (+2) total 7, High; three witnesses cost 30 at Low, 60 at High.
    #[test]
    fn the_worked_example() {
        let total = BURST + 3 * FIRE_ROUND + from_rounds(8);
        assert_eq!(total, 7);
        assert_eq!(Band::of(total), Band::High);
        assert_eq!(cover_up_cost(3, Band::Low), 15);
        assert_eq!(cover_up_cost(3, Band::Medium), 22);
        assert_eq!(cover_up_cost(3, Band::High), 30);
    }

    #[test]
    fn only_a_released_system_counts_as_a_burst() {
        let plain = DamageOutcome::Destroyed {
            owner: None,
            value: 10,
            released: None,
        };
        assert_eq!(from_damage(&plain), 0);
        assert_eq!(from_damage(&DamageOutcome::NoPart), 0);
        assert_eq!(from_rounds(6), 0);
        assert_eq!(from_rounds(1), 0);
    }
}
