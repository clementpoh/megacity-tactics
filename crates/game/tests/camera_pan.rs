//! Camera panning (ADR 0019 playtest): the camera's focus moves on the arrow keys, clamped to
//! the map, so the player can look at any part of it. Pure data, so it is testable headless.

use megacity_tactics::camera::{PAN_STEP, pan_focus};

#[test]
fn panning_moves_the_focus_by_one_step() {
    let (x, z) = pan_focus((10.0, 10.0), (1.0, 0.0), 24.0, 24.0);
    assert!(
        (x - (10.0 + PAN_STEP)).abs() < 1e-6,
        "moved east by a step: {x}"
    );
    assert!((z - 10.0).abs() < 1e-6, "no change north-south: {z}");
}

#[test]
fn panning_stops_at_the_map_edge() {
    let (x, _) = pan_focus((23.5, 10.0), (1.0, 0.0), 24.0, 24.0);
    assert!(x <= 24.0, "cannot pan off the east edge: {x}");
    let (x, _) = pan_focus((0.5, 10.0), (-1.0, 0.0), 24.0, 24.0);
    assert!(x >= 0.0, "cannot pan off the west edge: {x}");
}
