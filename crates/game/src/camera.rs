//! Camera panning (ADR 0019 playtest). The camera looks at a focus point on the map; the
//! arrow keys and WASD move that focus, clamped to the map so the player cannot pan off it.
//! The rule is pure data, so it is testable without a window.

use bevy::prelude::*;

/// How far one key press moves the focus, in map cells.
pub const PAN_STEP: f32 = 2.0;

/// Where the camera looks, on the ground plane (x, z) in map cells.
#[derive(Resource, Clone, Copy, Debug)]
pub struct CameraFocus(pub (f32, f32));

/// Move a focus by `dir` (each component in -1, 0, 1), one `PAN_STEP`, clamped to the map
/// `[0, width] x [0, depth]`. Pure, so the clamp is tested without a window.
pub fn pan_focus(focus: (f32, f32), dir: (f32, f32), width: f32, depth: f32) -> (f32, f32) {
    let x = (focus.0 + dir.0 * PAN_STEP).clamp(0.0, width);
    let z = (focus.1 + dir.1 * PAN_STEP).clamp(0.0, depth);
    (x, z)
}

/// Pan with the arrow keys or WASD. Held keys are read as presses each frame the key is
/// pressed, so one tap is one step.
pub fn pan_camera(
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: ResMut<CameraFocus>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
    bounds: Option<Res<crate::MapBounds>>,
) {
    let mut dir = (0.0f32, 0.0f32);
    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        dir.0 -= 1.0;
    }
    if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        dir.0 += 1.0;
    }
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        dir.1 -= 1.0;
    }
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
        dir.1 += 1.0;
    }
    if dir == (0.0, 0.0) {
        return;
    }
    let (w, d) = bounds.map_or((24.0, 24.0), |b| (b.width, b.depth));
    focus.0 = pan_focus(focus.0, dir, w, d);
    let target = Vec3::new(focus.0.0, 0.0, focus.0.1);
    for mut t in &mut cameras {
        *t = Transform::from_translation(target + Vec3::new(-18.0, 17.0, -18.0))
            .looking_at(target, Vec3::Y);
    }
}
