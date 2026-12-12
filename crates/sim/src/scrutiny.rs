//! Mission scrutiny: how many eyes the mission's visible chaos draws (ADR 0012).
//!
//! Scrutiny counts up during a mission, from the heat its district already had
//! (`SimState::district_heat`, see `heat`), and ends in a band that multiplies the cost
//! of covering up its witnesses. At `PRESS_ARRIVES` a news crew arrives
//! (`civilians`, "The press"). All numbers are ADR 0012's placeholders or this module's
//! own, provisional until playtesting.
//!
//! - A city system bursting (any destroyed part that releases one): `BURST`.
//! - Each round that ends with fire on the map: `FIRE_ROUND`. ADR 0012 says "each round
//!   a fire burns"; this counts one per round however many cells burn, since spreading
//!   fire would otherwise count every cell it reaches.
//! - Each round past `GRACE_ROUNDS`: 1, worked out from the round number at the end.

use crate::battle::Battle;
use crate::grid::DamageOutcome;
use crate::replay::SimState;

/// Scrutiny from a burst city system.
pub const BURST: u32 = 2;
/// Scrutiny from one round ending with fire on the map.
pub const FIRE_ROUND: u32 = 1;
/// Rounds a mission can run before each further round adds 1.
pub const GRACE_ROUNDS: u32 = 6;
/// Highest total in the low band, and in the medium band.
pub const LOW_MAX: u32 = 2;
pub const MEDIUM_MAX: u32 = 5;
/// Base cost of covering up one witness, before the band's multiplier.
pub const WITNESS_COVER_UP: u32 = 10;
/// The scrutiny at which a news crew arrives: the start of the medium band, so the press
/// shows up while there is still a mission left to play.
pub const PRESS_ARRIVES: u32 = LOW_MAX + 1;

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

/// Scrutiny for a long mission, from the round it has reached.
pub fn from_rounds(round_number: u32) -> u32 {
    round_number.saturating_sub(GRACE_ROUNDS)
}

/// What this mission has drawn so far: events plus rounds past the grace period,
/// without the heat the district started with. This is what the mission adds to the
/// district's heat afterwards.
pub fn drawn(state: &SimState) -> u32 {
    let rounds = state.battle.as_ref().map_or(0, Battle::round_number);
    state.scrutiny.saturating_add(from_rounds(rounds))
}

/// The mission's scrutiny now: the district's heat at the start plus what the mission
/// has drawn. The press clock and the band both read this.
pub fn total(state: &SimState) -> u32 {
    state.district_heat.saturating_add(drawn(state))
}

/// What it costs to cover up `witnesses` under `band`.
pub fn cover_up_cost(witnesses: u32, band: Band) -> u32 {
    band.multiply(witnesses.saturating_mul(WITNESS_COVER_UP))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_follow_adr_0012() {
        let bands: Vec<Band> = (0..=7).map(Band::of).collect();
        use Band::*;
        assert_eq!(
            bands,
            vec![Low, Low, Low, Medium, Medium, Medium, High, High]
        );
    }

    /// ADR 0012's worked example: a burst (+2), a fire burning 3 rounds (+3) and an
    /// 8-round mission (+2) total 7, High; three witnesses cost 30 at Low, 60 at High.
    #[test]
    fn the_worked_example() {
        let total = BURST + 3 * FIRE_ROUND + from_rounds(8);
        assert_eq!(total, 7);
        assert_eq!(Band::of(total), Band::High);
        assert_eq!(cover_up_cost(3, Band::Low), 30);
        assert_eq!(cover_up_cost(3, Band::Medium), 45);
        assert_eq!(cover_up_cost(3, Band::High), 60);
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
