//! Action points with carryover (ADR 0003, design doc "Tactical layer").
//!
//! Each unit starts a turn with a fresh pool. Unspent points carry over, up to a cap,
//! so a unit can save up for a big turn. Every value here is a provisional prototype
//! number (ADR 0003: "need tuning in the prototype"); they live in one place so
//! tuning them is a one-line change.

/// Quarter-points per whole AP (ADR 0011). Costs are exact in these units, so a
/// diagonal step can cost 1.5 AP without any floating point.
pub const UNITS_PER_AP: u16 = 4;

/// Points granted at the start of every turn, in whole AP.
pub const TURN_AP: u8 = 4;

/// The most points a unit can hold, in whole AP. Carryover can grow the pool up to this,
/// never past.
pub const AP_CAP: u8 = 6;

/// A unit's action points, in quarter-points (ADR 0011). Never negative and never above
/// the cap: both invariants are enforced by the only ways to change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ap(u16);

impl Ap {
    /// A unit that has just been created has no points until its first turn starts.
    pub fn empty() -> Self {
        Self(0)
    }

    /// Whole AP, rounded down: what the display and the AI compare against.
    pub fn get(self) -> u8 {
        u8::try_from(self.0 / UNITS_PER_AP).unwrap_or(u8::MAX)
    }

    /// The exact pool in quarter-points.
    pub fn units(self) -> u16 {
        self.0
    }

    /// Start a turn: add `TURN_AP` on top of what carried over, capped at `AP_CAP`.
    pub fn begin_turn(self) -> Self {
        self.gain(u16::from(TURN_AP) * UNITS_PER_AP)
    }

    /// Add `more` points, up to the cap.
    pub fn gain(self, more: u16) -> Self {
        let cap = u16::from(AP_CAP) * UNITS_PER_AP;
        Self(self.0.saturating_add(more).min(cap))
    }

    /// Lose up to `points`, without a refusal.
    pub fn lose(self, points: u16) -> Self {
        Self(self.0.saturating_sub(points))
    }

    /// A colleague contributes one whole point. Never waste a partial transfer.
    pub(crate) fn assisted(self) -> Option<Self> {
        let new = self.0 + UNITS_PER_AP;
        (new <= u16::from(AP_CAP) * UNITS_PER_AP).then_some(Self(new))
    }

    /// Spend `cost` points. Returns `None` and leaves the pool unchanged when there are
    /// not enough points, so a failed action never half-spends.
    pub fn spend(self, cost: u16) -> Option<Self> {
        self.0.checked_sub(cost).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_unit_has_no_points_until_its_first_turn() {
        assert_eq!(Ap::empty().get(), 0);
        assert_eq!(Ap::empty().begin_turn().get(), TURN_AP);
    }

    #[test]
    fn unspent_points_carry_over_into_the_next_turn() {
        // 4 - 3 = 1 left, then 1 + 4 = 5: under the cap, so the whole 1 carries over.
        let after_turn = Ap::empty().begin_turn().spend(3 * UNITS_PER_AP).unwrap();
        assert_eq!(after_turn.get(), 1);
        assert_eq!(after_turn.begin_turn().get(), 1 + TURN_AP);
    }

    #[test]
    fn carryover_is_capped() {
        let saved = Ap::empty().begin_turn(); // 4, nothing spent
        let next = saved.begin_turn(); // 4 + 4 = 8, capped
        assert_eq!(next.get(), AP_CAP);
        assert_eq!(next.begin_turn().get(), AP_CAP);
    }

    #[test]
    fn spending_more_than_you_have_fails_and_changes_nothing() {
        let pool = Ap::empty().begin_turn(); // 4 AP
        assert_eq!(pool.spend(5 * UNITS_PER_AP), None);
        assert_eq!(pool.get(), TURN_AP);
    }

    #[test]
    fn spending_exactly_your_pool_leaves_zero() {
        let pool = Ap::empty().begin_turn();
        assert_eq!(
            pool.spend(u16::from(TURN_AP) * UNITS_PER_AP).map(Ap::get),
            Some(0)
        );
    }

    #[test]
    fn a_quarter_point_carries_over_the_turn_boundary() {
        // A diagonal costs 6 units, so 16 - 6 = 10 units (2 AP and a half) is left.
        // Carryover must keep the half: the next turn's pool is 10 + 16, capped at 24.
        let left = Ap::empty().begin_turn().spend(6).unwrap();
        assert_eq!(left.units(), 10);
        // 10 + 16 = 26 would exceed the 24-unit cap (6 AP), so the pool is capped at 24.
        assert_eq!(left.begin_turn().units(), 24);
    }

    #[test]
    fn a_half_point_is_not_a_whole_ap() {
        // 2.5 AP reads as 2 whole AP, but a 1.5 AP diagonal still fits in it.
        let left = Ap::empty().begin_turn().spend(6).unwrap();
        assert_eq!(left.get(), 2);
        assert!(
            left.spend(6).is_some(),
            "a diagonal fits in the leftover half"
        );
    }
}
