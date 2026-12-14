//! The camera orbits its focus: yaw turns it about the vertical, distance zooms, and pan stays
//! aligned with the screen at any yaw (ADR 0019 playtest). Pure data, so testable headless.

use megacity_tactics::camera::{CameraRig, pan_focus_on_screen};

#[test]
fn the_default_rig_matches_the_original_view() {
    // The rig's default offset is the view the game has always had: behind and above the focus.
    let rig = CameraRig::default();
    let (x, y, z) = rig.offset();
    assert!(
        x < 0.0 && z < 0.0 && y > 0.0,
        "behind-left and above: {x},{y},{z}"
    );
}

#[test]
fn zooming_in_moves_the_camera_closer_and_is_clamped() {
    let mut rig = CameraRig::default();
    let far = rig.distance();
    rig.zoom(-1.0);
    assert!(rig.distance() < far, "zoom in reduces distance");
    for _ in 0..100 {
        rig.zoom(-1.0);
    }
    assert!(
        rig.distance() >= CameraRig::MIN_DISTANCE,
        "cannot zoom past the minimum"
    );
    for _ in 0..100 {
        rig.zoom(1.0);
    }
    assert!(
        rig.distance() <= CameraRig::MAX_DISTANCE,
        "cannot zoom past the maximum"
    );
}

#[test]
fn rotating_turns_the_camera_a_quarter_turn_for_a_quarter_turn_of_yaw() {
    let mut rig = CameraRig::default();
    let (x0, _, z0) = rig.offset();
    rig.rotate(std::f32::consts::FRAC_PI_2);
    let (x1, _, z1) = rig.offset();
    // A quarter turn of yaw moves the offset to a different quadrant, but keeps its length.
    let len0 = (x0 * x0 + z0 * z0).sqrt();
    let len1 = (x1 * x1 + z1 * z1).sqrt();
    assert!(
        (len0 - len1).abs() < 1e-3,
        "orbit keeps the distance: {len0} vs {len1}"
    );
    assert!(
        (x0 - x1).abs() > 1.0 || (z0 - z1).abs() > 1.0,
        "the offset moved"
    );
}

#[test]
fn pan_moves_the_view_right_whatever_the_yaw() {
    // Screen-right stays screen-right after a rotation: a D press moves the focus to the right
    // of the view. Checked as a dot product with the view's own right vector.
    for quarters in 0..4 {
        let mut rig = CameraRig::default();
        for _ in 0..quarters {
            rig.rotate(std::f32::consts::FRAC_PI_2);
        }
        // Start mid-map, so a pan in any direction is not clamped away at an edge.
        let start = (500.0, 500.0);
        let (ox, oz) = pan_focus_on_screen(&rig, start, (1.0, 0.0), 1000.0, 1000.0);
        let (right_x, right_z) = rig.screen_right();
        let along = (ox - start.0) * right_x + (oz - start.1) * right_z;
        assert!(
            along > 0.0,
            "yaw {quarters} quarter turns: D must move right, got {along}"
        );
    }
}

#[test]
fn zoom_and_rotate_stay_out_of_each_others_way() {
    let mut rig = CameraRig::default();
    rig.rotate(0.7);
    let before = rig.distance();
    rig.zoom(-1.0);
    let (_, y, _) = rig.offset();
    assert!(
        y > 0.0 && rig.distance() < before,
        "zooming keeps the camera above the ground"
    );
}

// Wheel zoom (ADR 0019 playtest): one notch is one zoom step, and a trackpad's pixel scroll is
// scaled so a swipe does not run the camera to its limit in one event.

use bevy::input::mouse::MouseScrollUnit;
use bevy::math::Vec2;
use megacity_tactics::camera::wheel_steps;

#[test]
fn one_wheel_notch_is_one_zoom_step() {
    let steps = wheel_steps(MouseScrollUnit::Line, Vec2::new(0.0, 1.0));
    assert!((steps - 1.0).abs() < 1e-6, "one notch: {steps}");
}

#[test]
fn a_trackpad_swipe_is_a_small_fraction_of_a_notch_per_pixel() {
    // A swipe of 100 pixels should be a modest zoom, not 100 notches of it.
    let steps = wheel_steps(MouseScrollUnit::Pixel, Vec2::new(0.0, 100.0));
    assert!(
        steps > 0.0 && steps < 3.0,
        "a swipe is a few steps at most: {steps}"
    );
}

#[test]
fn the_wheel_zooms_the_same_way_for_both_units() {
    let line = wheel_steps(MouseScrollUnit::Line, Vec2::new(0.0, 1.0));
    let pixel = wheel_steps(MouseScrollUnit::Pixel, Vec2::new(0.0, 1.0));
    assert!(line > 0.0 && pixel > 0.0, "up zooms in either way");
    assert!(pixel < line, "a pixel is less than a notch");
}

#[test]
fn scrolling_up_is_zooming_in_and_down_is_out() {
    assert!(wheel_steps(MouseScrollUnit::Line, Vec2::new(0.0, 1.0)) > 0.0);
    assert!(wheel_steps(MouseScrollUnit::Line, Vec2::new(0.0, -1.0)) < 0.0);
}
