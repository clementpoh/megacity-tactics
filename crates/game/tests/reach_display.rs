//! The movement display's colour rule: a reachable cell's colour depends only on how
//! much AP is left there. The drawing reads this, so the thresholds are tested headless.

use megacity_tactics::battle_view::{ReachTier, reach_tier};

#[test]
fn plenty_of_ap_left_is_the_best_tier() {
    assert_eq!(reach_tier(4), ReachTier::Plenty);
    assert_eq!(reach_tier(3), ReachTier::Plenty);
}

#[test]
fn a_little_ap_left_is_the_middle_tier() {
    assert_eq!(reach_tier(2), ReachTier::Little);
    assert_eq!(reach_tier(1), ReachTier::Little);
}

#[test]
fn no_ap_left_is_the_last_tier() {
    assert_eq!(reach_tier(0), ReachTier::None);
}

#[test]
fn the_tiers_are_ordered_from_most_to_least_ap() {
    // Every AP value maps to exactly one tier, and the tier only gets worse as AP drops.
    let mut last = ReachTier::Plenty;
    for ap in (0..=6u8).rev() {
        let t = reach_tier(ap);
        assert!(
            rank(t) >= rank(last),
            "AP {ap} is a worse tier than AP {}",
            ap + 1
        );
        last = t;
    }
}

fn rank(t: ReachTier) -> u8 {
    match t {
        ReachTier::Plenty => 0,
        ReachTier::Little => 1,
        ReachTier::None => 2,
    }
}
