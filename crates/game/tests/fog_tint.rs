//! The fog tint (ADR 0013, presentation): a cell the squad has seen before, but cannot see now,
//! is shaded grey so remembered ground reads differently from ground in view. Unseen cells are
//! hidden already; visible cells stay clear. Pure, so testable without a window.

use megacity_tactics::fog::{FogLook, fog_tint};

#[test]
fn ground_in_view_is_not_tinted() {
    assert_eq!(fog_tint(FogLook::Visible), 0.0);
}

#[test]
fn remembered_ground_is_tinted_grey() {
    let t = fog_tint(FogLook::Remembered);
    assert!(
        t > 0.0 && t < 1.0,
        "a partial grey, not clear and not opaque: {t}"
    );
}

#[test]
fn unseen_ground_has_no_tint_because_it_is_hidden() {
    // Unseen cells are not drawn at all, so a tint on them would be wasted.
    assert_eq!(fog_tint(FogLook::Unseen), 0.0);
}

#[test]
fn the_tint_is_stronger_than_nothing_and_weaker_than_solid() {
    let remembered = fog_tint(FogLook::Remembered);
    assert!(remembered > fog_tint(FogLook::Visible));
    assert!(remembered < 1.0);
}
