//! Camera panning (ADR 0019 playtest). The arrow keys and WASD pan the view relative to the
//! screen, not the world: right always moves the view right, up always moves it up the
//! screen. The camera sits at a fixed offset, so the screen axes are derived from it.

use megacity_tactics::camera::{CAMERA_OFFSET, PAN_STEP, pan_focus, screen_to_ground};

#[test]
fn panning_moves_the_focus_by_one_step() {
    let (x, z) = pan_focus((10.0, 10.0), (1.0, 0.0), 24.0, 24.0);
    let moved = ((x - 10.0).powi(2) + (z - 10.0).powi(2)).sqrt();
    assert!((moved - PAN_STEP).abs() < 1e-4, "one step: {moved}");
}

#[test]
fn panning_stops_at_the_map_edge() {
    let (x, _) = pan_focus((0.0, 10.0), (-1.0, 0.0), 24.0, 24.0);
    assert!(x >= 0.0, "cannot pan off the west edge: {x}");
}

#[test]
fn screen_right_is_right_on_the_ground_for_this_camera() {
    // The camera looks along -offset. Screen-right on the ground is perpendicular to the
    // view, so for the offset (-18, -18) it is (-18, +18) normalised: away from +x.
    let (rx, rz) = screen_to_ground((1.0, 0.0));
    assert!(
        rx < 0.0 && rz > 0.0,
        "D must move the view right: ({rx}, {rz})"
    );
}

#[test]
fn screen_up_is_up_the_screen_for_this_camera() {
    // Up the screen is the view's forward direction on the ground: (+18, +18) for this
    // offset, toward the far side of the map.
    // Input convention: `up` is positive, the same as the key handler (W adds +1 to up).
    let (ux, uz) = screen_to_ground((0.0, 1.0));
    assert!(
        ux > 0.0 && uz > 0.0,
        "W must move the view up the screen: ({ux}, {uz})"
    );
    assert!(
        CAMERA_OFFSET.0 < 0.0 && CAMERA_OFFSET.2 < 0.0,
        "offset is behind-left of focus"
    );
}

#[test]
fn the_camera_starts_on_the_squad() {
    // The battle opens on the squad, so the camera should frame it, not the empty map centre.
    // The start focus is the squad's centre of mass (ADR 0019 playtest).
    use megacity_tactics::camera::start_focus;
    let (x, z) = start_focus(&sim::prototype_map::prototype_units());
    let squad: Vec<(f32, f32)> = sim::prototype_map::prototype_units()
        .iter()
        .filter(|u| u.side() == sim::battle::Side::Squad)
        .map(|u| (f32::from(u.pos().x) + 0.5, f32::from(u.pos().y) + 0.5))
        .collect();
    let cx = squad.iter().map(|p| p.0).sum::<f32>() / squad.len() as f32;
    let cz = squad.iter().map(|p| p.1).sum::<f32>() / squad.len() as f32;
    assert!(
        (x - cx).abs() < 1e-4 && (z - cz).abs() < 1e-4,
        "focus {x},{z} vs squad {cx},{cz}"
    );
}
