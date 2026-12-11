//! How a unit marker shows its statuses (ADR 0009). The choice is a pure function, so it is
//! tested without a window; the drawing just applies it.

use megacity_tactics::battle_view::{MarkerLook, marker_look};
use sim::battle::Side;

#[test]
fn a_plain_unit_shows_its_side() {
    assert_eq!(
        marker_look(Side::Squad, false, false, false),
        MarkerLook {
            tint: megacity_tactics::battle_view::Tint::Squad,
            lying: false
        }
    );
    assert_eq!(
        marker_look(Side::Enemy, false, false, false),
        MarkerLook {
            tint: megacity_tactics::battle_view::Tint::Enemy,
            lying: false
        }
    );
}

#[test]
fn the_active_unit_is_highlighted() {
    assert_eq!(
        marker_look(Side::Squad, true, false, false).tint,
        megacity_tactics::battle_view::Tint::Active
    );
}

#[test]
fn burning_beats_the_active_highlight_and_the_side() {
    // A burning unit is the thing the player most needs to spot, so its tint wins.
    assert_eq!(
        marker_look(Side::Enemy, false, true, false).tint,
        megacity_tactics::battle_view::Tint::Burning
    );
    assert_eq!(
        marker_look(Side::Squad, true, true, false).tint,
        megacity_tactics::battle_view::Tint::Burning
    );
}

#[test]
fn a_knocked_down_unit_lies_flat_and_keeps_its_colour() {
    let look = marker_look(Side::Enemy, false, false, true);
    assert!(look.lying, "knocked down units lie flat");
    assert_eq!(
        look.tint,
        megacity_tactics::battle_view::Tint::Enemy,
        "lying flat does not hide its side"
    );
}

#[test]
fn a_burning_knocked_down_unit_lies_flat_and_burns() {
    let look = marker_look(Side::Squad, false, true, true);
    assert!(look.lying);
    assert_eq!(look.tint, megacity_tactics::battle_view::Tint::Burning);
}
