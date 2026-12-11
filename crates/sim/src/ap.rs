//! Action points with carryover (ADR 0003, design doc "Tactical layer").
//!
//! Each unit starts a turn with a fresh pool. Unspent points carry over, up to a cap,
//! so a unit can save up for a big turn. Every value here is a provisional prototype
//! number (ADR 0003: "need tuning in the prototype"); they live in one place so
//! tuning them is a one-line change.

/// Points granted at the start of every turn.
pub const TURN_AP: u8 = 4;

/// The most points a unit can hold. Carryover can grow the pool up to this, never past.
pub const AP_CAP: u8 = 6;

/// A unit's action points. Never negative and never above `AP_CAP`: both invariants are
/// enforced by the only ways to change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ap(u8);

impl Ap {
    /// A unit that has just been created has no points until its first turn starts.
    pub fn empty() -> Self {
        Self(0)
    }

    pub fn get(self) -> u8 {
        self.0
    }

    /// Start a turn: add `TURN_AP` on top of what carried over, capped at `AP_CAP`.
    pub fn begin_turn(self) -> Self {
        Self(self.0.saturating_add(TURN_AP).min(AP_CAP))
    }

    /// Spend `cost` points. Returns `None` and leaves the pool unchanged when there are
    /// not enough points, so a failed action never half-spends.
    pub fn spend(self, cost: u8) -> Option<Self> {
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
        let after_turn = Ap::empty().begin_turn().spend(3).unwrap();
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
        let pool = Ap::empty().begin_turn(); // 4
        assert_eq!(pool.spend(5), None);
        assert_eq!(pool.get(), TURN_AP);
    }

    #[test]
    fn spending_exactly_your_pool_leaves_zero() {
        let pool = Ap::empty().begin_turn();
        assert_eq!(pool.spend(TURN_AP).map(Ap::get), Some(0));
    }
}
