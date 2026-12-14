//! The camera (ADR 0019 playtest). It orbits a focus point on the map: arrow keys and WASD pan
//! the focus, clamped to the map; Q and E... are battle keys, so rotation is on Z and C, and the
//! mouse wheel (or - and =) zooms. The rig holds yaw, pitch and distance, and everything the
//! screen needs (the offset, screen-right, screen-forward) is derived from it, so panning stays
//! aligned with the screen at any angle. The rules are pure data, testable without a window.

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

/// How the camera orbits its focus: a yaw about the vertical, a fixed downward pitch, and a
/// distance. The default is the view the game has always had, behind and above the focus.
#[derive(Resource, Clone, Copy, Debug)]
pub struct CameraRig {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl CameraRig {
    /// Closest and furthest the camera may sit from its focus, in map cells.
    pub const MIN_DISTANCE: f32 = 8.0;
    pub const MAX_DISTANCE: f32 = 45.0;
    /// How far one zoom step moves the camera.
    pub const ZOOM_STEP: f32 = 3.0;
    /// How far one rotation key press turns the camera, in radians (45 degrees).
    pub const ROTATE_STEP: f32 = std::f32::consts::FRAC_PI_4;

    /// The distance to the focus of the original fixed view, (-18, 17, -18).
    fn original_distance() -> f32 {
        (18.0f32 * 18.0 + 17.0 * 17.0 + 18.0 * 18.0).sqrt()
    }

    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// Zoom by `steps`: negative moves the camera closer, positive further. Clamped.
    pub fn zoom(&mut self, steps: f32) {
        self.distance =
            (self.distance + steps * Self::ZOOM_STEP).clamp(Self::MIN_DISTANCE, Self::MAX_DISTANCE);
    }

    /// Orbit the camera about the focus by `radians` of yaw.
    pub fn rotate(&mut self, radians: f32) {
        self.yaw = (self.yaw + radians).rem_euclid(std::f32::consts::TAU);
    }

    /// Where the camera sits relative to its focus, (x, y, z), derived from the rig.
    pub fn offset(&self) -> (f32, f32, f32) {
        let flat = self.distance * self.pitch.cos();
        // Yaw 0 is the original view: behind-left, so x and z are both negative.
        let base = std::f32::consts::FRAC_PI_4 * 5.0;
        let a = base + self.yaw;
        (
            flat * a.cos(),
            self.distance * self.pitch.sin(),
            flat * a.sin(),
        )
    }

    /// The ground direction the view looks along, (x, z), as a unit vector.
    pub fn screen_forward(&self) -> (f32, f32) {
        let (ox, _, oz) = self.offset();
        let len = (ox * ox + oz * oz).sqrt();
        (-ox / len, -oz / len)
    }

    /// The ground direction of screen-right, (x, z), as a unit vector: forward x up.
    pub fn screen_right(&self) -> (f32, f32) {
        let (fx, fz) = self.screen_forward();
        (-fz, fx)
    }

    /// Map a screen direction `(right, up)` to a ground direction `(x, z)`.
    pub fn to_ground(&self, screen: (f32, f32)) -> (f32, f32) {
        let r = self.screen_right();
        let f = self.screen_forward();
        (
            screen.0 * r.0 + screen.1 * f.0,
            screen.0 * r.1 + screen.1 * f.1,
        )
    }

    /// The yaw an all-round unit turns to so it faces the camera, in radians.
    pub fn face_camera_yaw(&self) -> f32 {
        let (x, _, z) = self.offset();
        x.atan2(z)
    }

    /// The camera's transform when it looks at `focus` (x, z) on the ground.
    pub fn transform(&self, focus: (f32, f32)) -> Transform {
        let target = Vec3::new(focus.0, 0.0, focus.1);
        let (ox, oy, oz) = self.offset();
        Transform::from_translation(target + Vec3::new(ox, oy, oz)).looking_at(target, Vec3::Y)
    }
}

impl Default for CameraRig {
    fn default() -> Self {
        // Pitch is the original view's elevation: atan(17 / sqrt(18^2 + 18^2)).
        let flat = (18.0f32 * 18.0 + 18.0 * 18.0).sqrt();
        Self {
            yaw: 0.0,
            pitch: (17.0f32 / flat).atan(),
            distance: Self::original_distance(),
        }
    }
}

/// Where a pan of `screen` `(right, up)` takes a focus, in ground coordinates, for the rig's
/// current yaw. Clamped to the map `[0, width] x [0, depth]`. Pure, so the alignment with the
/// screen is tested without a window.
pub fn pan_focus_on_screen(
    rig: &CameraRig,
    focus: (f32, f32),
    screen: (f32, f32),
    width: f32,
    depth: f32,
) -> (f32, f32) {
    pan_focus(focus, rig.to_ground(screen), width, depth)
}

/// Move a focus by `dir` (each component in -1, 0, 1), one `PAN_STEP`, clamped to the map
/// `[0, width] x [0, depth]`. Pure, so the clamp is tested without a window.
pub fn pan_focus(focus: (f32, f32), dir: (f32, f32), width: f32, depth: f32) -> (f32, f32) {
    let x = (focus.0 + dir.0 * PAN_STEP).clamp(0.0, width);
    let z = (focus.1 + dir.1 * PAN_STEP).clamp(0.0, depth);
    (x, z)
}

/// Pan, rotate and zoom the camera. Arrow keys and WASD pan the focus along the screen; Z and
/// C turn the camera a step left and right about the focus; the mouse wheel and `-` / `=` zoom.
/// A tap is one step. Every input updates the rig and the camera's transform together.
pub fn move_camera(
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Option<Res<bevy::input::mouse::AccumulatedMouseScroll>>,
    mut focus: ResMut<CameraFocus>,
    mut rig: ResMut<CameraRig>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
    bounds: Option<Res<crate::MapBounds>>,
) {
    let mut changed = false;

    // Rotation: Z turns the view left, C turns it right.
    if keys.just_pressed(KeyCode::KeyZ) {
        rig.rotate(-CameraRig::ROTATE_STEP);
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        rig.rotate(CameraRig::ROTATE_STEP);
        changed = true;
    }

    // Zoom: the wheel, or `-` out and `=` in. A wheel up zooms in.
    let mut zoom = 0.0f32;
    if let Some(scroll) = scroll {
        zoom -= scroll.delta.y.signum() * if scroll.delta.y == 0.0 { 0.0 } else { 1.0 };
    }
    if keys.just_pressed(KeyCode::Equal) {
        zoom -= 1.0;
    }
    if keys.just_pressed(KeyCode::Minus) {
        zoom += 1.0;
    }
    if zoom != 0.0 {
        rig.zoom(zoom);
        changed = true;
    }

    // Pan: screen directions, converted to the ground through the rig's current yaw.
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
    if screen != (0.0, 0.0) {
        let (w, d) = bounds.map_or((24.0, 24.0), |b| (b.width, b.depth));
        focus.0 = pan_focus_on_screen(&rig, focus.0, screen, w, d);
        changed = true;
    }

    if changed {
        for mut t in &mut cameras {
            *t = rig.transform(focus.0);
        }
    }
}
