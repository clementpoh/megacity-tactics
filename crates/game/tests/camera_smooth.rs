//! The camera eases toward where it was told to go instead of jumping (ADR 0019 playtest). A
//! key press moves the rig's target; each frame the camera moves part of the way there. The
//! easing is a pure function of the gap and the frame time, so it is tested without a window.

use megacity_tactics::camera::{CameraRig, ease};

#[test]
fn easing_moves_part_of_the_way_and_never_overshoots() {
    let next = ease(0.0, 10.0, 1.0 / 60.0);
    assert!(
        next > 0.0 && next < 10.0,
        "moves toward the target, not past it: {next}"
    );
}

#[test]
fn easing_arrives_after_enough_frames() {
    let mut v = 0.0;
    for _ in 0..600 {
        v = ease(v, 10.0, 1.0 / 60.0);
    }
    assert!((v - 10.0).abs() < 1e-3, "settles on the target: {v}");
}

#[test]
fn easing_is_the_same_whatever_the_frame_rate() {
    // One second of 30 fps frames and one second of 120 fps frames end in the same place, so a
    // slow machine does not make the camera sluggish or a fast one twitchy.
    let run = |fps: u32| {
        let mut v = 0.0;
        for _ in 0..fps {
            v = ease(v, 10.0, 1.0 / fps as f32);
        }
        v
    };
    assert!(
        (run(30) - run(120)).abs() < 0.05,
        "30 fps {} vs 120 fps {}",
        run(30),
        run(120)
    );
}

#[test]
fn a_huge_frame_gap_lands_on_the_target_and_does_not_overshoot() {
    // A stall of several seconds must not throw the camera past its target.
    let v = ease(0.0, 10.0, 5.0);
    assert!(
        v <= 10.0 && v > 9.9,
        "a long frame lands on the target: {v}"
    );
}

#[test]
fn a_rotation_takes_the_short_way_round() {
    // From just past 0 to just below a full turn is a short step back, not nearly a full lap.
    let mut rig = CameraRig::default();
    rig.rotate(0.1);
    rig.rotate(-0.2);
    // Yaw wraps, so rotating -0.1 from 0 is the same as TAU - 0.1: the shortest gap is 0.1.
    let gap = rig.shortest_yaw_gap(0.0);
    assert!(gap.abs() < 0.2, "short way round: {gap}");
}

// Units turn smoothly too: a facing change eases the rotation instead of snapping it.

use bevy::prelude::Quat;
use megacity_tactics::camera::ease_rotation;

#[test]
fn a_turn_eases_part_of_the_way_and_does_not_overshoot() {
    let from = Quat::IDENTITY;
    let to = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let next = ease_rotation(from, to, 1.0 / 60.0);
    let moved = from.angle_between(next);
    let total = from.angle_between(to);
    assert!(moved > 0.0 && moved < total, "partway: {moved} of {total}");
}

#[test]
fn a_turn_settles_on_its_target() {
    let to = Quat::from_rotation_y(2.0);
    let mut q = Quat::IDENTITY;
    for _ in 0..600 {
        q = ease_rotation(q, to, 1.0 / 60.0);
    }
    assert!(
        q.angle_between(to) < 1e-3,
        "settles: {}",
        q.angle_between(to)
    );
}

#[test]
fn a_turn_takes_the_short_way_round() {
    // Facing from just past north to just before it is a small turn, never nearly a full lap.
    let from = Quat::from_rotation_y(0.1);
    let to = Quat::from_rotation_y(std::f32::consts::TAU - 0.1);
    let next = ease_rotation(from, to, 1.0 / 60.0);
    assert!(
        from.angle_between(next) < 0.2,
        "a small step: {}",
        from.angle_between(next)
    );
}
