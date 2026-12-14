//! The real camera systems run headless with a fixed frame time: holding a key moves the camera
//! in many small steps (not one jump), and it settles on its target (ADR 0019 playtest).

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use megacity_tactics::MapBounds;
use megacity_tactics::camera::{CameraFocus, CameraRig, CameraTarget, ease_camera, move_camera};
use std::time::Duration;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(MapBounds {
            width: 24.0,
            depth: 24.0,
        })
        .insert_resource(CameraFocus((12.0, 12.0)))
        .init_resource::<CameraRig>()
        .insert_resource(CameraTarget {
            rig: CameraRig::default(),
            focus: (12.0, 12.0),
        })
        // A fixed 1/60 s per update, so the motion does not depend on how fast the test runs.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / 60.0,
        )))
        .add_systems(Update, (move_camera, ease_camera).chain());
    // Start the camera where the game does: on the rig, looking at the focus.
    let start = CameraRig::default().transform((12.0, 12.0));
    app.world_mut().spawn((Camera3d::default(), start));
    app.update(); // The first update initialises the clock; nothing moves yet.
    app
}

fn camera_x(app: &mut App) -> f32 {
    let mut q = app
        .world_mut()
        .query_filtered::<&Transform, With<Camera3d>>();
    q.single(app.world()).expect("a camera").translation.x
}

#[test]
fn holding_a_pan_key_moves_the_camera_in_many_small_steps() {
    let mut app = app();
    // Screen-up is +x +z for the default view, so W moves the focus along both.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    let mut xs = vec![camera_x(&mut app)];
    for _ in 0..30 {
        app.update();
        xs.push(camera_x(&mut app));
    }
    let steps: Vec<f32> = xs.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let moving = steps.iter().filter(|s| **s > 1e-4).count();
    let biggest = steps.iter().cloned().fold(0.0f32, f32::max);
    assert!(
        moving >= 20,
        "movement is spread over many frames, not one: {moving} of 30"
    );
    assert!(
        biggest < 1.0,
        "no single frame jumps the camera: biggest step {biggest}"
    );
}

#[test]
fn a_rotation_press_turns_the_camera_gradually_then_settles() {
    let mut app = app();
    let before = app.world().resource::<CameraRig>().offset();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyC);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyC);
    let after_one = app.world().resource::<CameraRig>().offset();
    // After one frame it has started to move but is not at the target yet.
    let moved_one = (after_one.0 - before.0).abs() + (after_one.2 - before.2).abs();
    assert!(moved_one > 1e-4, "it starts to turn on the first frame");
    let target = app.world().resource::<CameraTarget>().rig.offset();
    let gap_one = (after_one.0 - target.0).abs() + (after_one.2 - target.2).abs();
    assert!(
        gap_one > 0.5,
        "it has not jumped to the target: gap {gap_one}"
    );
    for _ in 0..180 {
        app.update();
    }
    let settled = app.world().resource::<CameraRig>().offset();
    let gap = (settled.0 - target.0).abs() + (settled.2 - target.2).abs();
    assert!(gap < 0.05, "it settles on the target: gap {gap}");
}

#[test]
fn zooming_eases_the_distance() {
    let mut app = app();
    let before = app.world().resource::<CameraRig>().distance();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Equal);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    let one = app.world().resource::<CameraRig>().distance();
    let target = app.world().resource::<CameraTarget>().rig.distance();
    assert!(
        one < before && one > target,
        "partway there after one frame: {before} > {one} > {target}"
    );
    for _ in 0..180 {
        app.update();
    }
    let settled = app.world().resource::<CameraRig>().distance();
    assert!(
        (settled - target).abs() < 0.01,
        "settles on the target distance: {settled} vs {target}"
    );
}
