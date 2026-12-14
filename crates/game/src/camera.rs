//! Camera panning (ADR 0019 playtest). The camera looks at a focus point on the map; the
//! arrow keys and WASD move that focus, clamped to the map so the player cannot pan off it.
//! The rule is pure data, so it is testable without a window.

use bevy::prelude::*;

/// How far one key press moves the focus, in map cells.
pub const PAN_STEP: f32 = 2.0;

/// Where the camera looks, on the ground plane (x, z) in map cells.
#[derive(Resource, Clone, Copy, Debug)]
pub struct CameraFocus(pub (f32, f32));

/// The camera's starting focus: the centre of the squad (ADR 0019 playtest), so the battle
/// opens framed on the units rather than the empty middle of the map. Falls back to the map
/// centre when there is no squad.
pub fn start_focus(units: &[sim::battle::Unit]) -> (f32, f32) {
    let squad: Vec<(f32, f32)> = units
        .iter()
        .filter(|u| u.side() == sim::battle::Side::Squad)
        .map(|u| (f32::from(u.pos().x) + 0.5, f32::from(u.pos().y) + 0.5))
        .collect();
    if squad.is_empty() {
        return (13.0, 13.0);
    }
    let n = squad.len() as f32;
    (
        squad.iter().map(|p| p.0).sum::<f32>() / n,
        squad.iter().map(|p| p.1).sum::<f32>() / n,
    )
}

/// Where the camera sits relative to its focus. Setup in `lib.rs` and panning both use this,
/// so the screen axes below always match what is drawn.
pub const CAMERA_OFFSET: (f32, f32, f32) = (-18.0, 17.0, -18.0);

/// Map a screen direction to a ground direction (x, z), for the camera in `CAMERA_OFFSET`.
/// Input is `(right, up)` with `right` positive to the right of the screen and `up` positive
/// up the screen. Screen-right on the ground is perpendicular to the view; screen-up is the
/// view's forward direction on the ground.
pub fn screen_to_ground(screen: (f32, f32)) -> (f32, f32) {
    let (ox, _, oz) = CAMERA_OFFSET;
    // The view looks along -offset on the ground, so forward = (-ox, -oz).
    let forward = (-ox, -oz);
    // Right = forward x up, on the ground plane: for forward (fx, fz) this is (-fz, fx).
    let right = (-forward.1, forward.0);
    let len = |v: (f32, f32)| (v.0 * v.0 + v.1 * v.1).sqrt();
    let norm = |v: (f32, f32)| {
        let l = len(v);
        (v.0 / l, v.1 / l)
    };
    let r = norm(right);
    let f = norm(forward);
    (
        screen.0 * r.0 + screen.1 * f.0,
        screen.0 * r.1 + screen.1 * f.1,
    )
}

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
    // Screen directions: right and up, in -1..1. Converted to the ground through the camera,
    // so the keys follow the screen whatever the camera's angle.
    let mut screen = (0.0f32, 0.0f32);
    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        screen.0 -= 1.0;
    }
    if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        screen.0 += 1.0;
    }
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        screen.1 += 1.0;
    }
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
        screen.1 -= 1.0;
    }
    if screen == (0.0, 0.0) {
        return;
    }
    let dir = screen_to_ground(screen);
    let (w, d) = bounds.map_or((24.0, 24.0), |b| (b.width, b.depth));
    focus.0 = pan_focus(focus.0, dir, w, d);
    let target = Vec3::new(focus.0.0, 0.0, focus.0.1);
    let (ox, oy, oz) = CAMERA_OFFSET;
    for mut t in &mut cameras {
        *t =
            Transform::from_translation(target + Vec3::new(ox, oy, oz)).looking_at(target, Vec3::Y);
    }
}
