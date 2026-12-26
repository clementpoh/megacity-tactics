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

/// Where the camera is heading: the keys move this, and the live rig and focus ease toward it
/// each frame, so movement is smooth and not a jump (ADR 0019 playtest).
#[derive(Resource, Clone, Copy, Debug)]
pub struct CameraTarget {
    pub rig: CameraRig,
    pub focus: (f32, f32),
}

/// The camera's starting focus: the centre of the squad (ADR 0019 playtest), so the battle
/// opens framed on the units rather than the empty middle of the map. Falls back to the map
/// centre when there is no squad.
pub fn start_focus(units: &[sim::battle::Unit]) -> (f32, f32) {
    squad_centre(units.iter())
}

pub(crate) fn squad_centre<'a>(units: impl Iterator<Item = &'a sim::battle::Unit>) -> (f32, f32) {
    let mut centre = Vec2::ZERO;
    let mut count = 0;
    for unit in units.filter(|unit| unit.side() == sim::battle::Side::Squad) {
        centre += Vec2::new(f32::from(unit.pos().x), f32::from(unit.pos().y)) + Vec2::splat(0.5);
        count += 1;
    }
    if count == 0 {
        (13., 13.)
    } else {
        (centre / count as f32).into()
    }
}

/// How the camera orbits its focus: a yaw about the vertical, a fixed downward pitch, and a
/// distance. The opening view looks across the squad toward the street.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct CameraRig {
    elevation: f32,
    yaw: f32,
    pitch: f32,
    distance: f32,
}

/// Yaw 0 is the original view: behind-left, so x and z are both negative.
const BASE_YAW: f32 = std::f32::consts::FRAC_PI_4 * 5.0;

impl CameraRig {
    /// Keep the opening focus on the squad even when all levels are drawn.
    pub fn frame_level(&mut self, storey: crate::view::Storey, z: u8) {
        self.elevation = storey.base(z);
    }

    /// Closest and furthest the camera may sit from its focus, in map cells.
    pub const MIN_DISTANCE: f32 = 5.5;
    pub const MAX_DISTANCE: f32 = 45.0;
    /// How far one zoom step moves the camera.
    pub const ZOOM_STEP: f32 = 2.0;
    /// How far one rotation key press turns the camera, in radians (45 degrees).
    pub const ROTATE_STEP: f32 = std::f32::consts::FRAC_PI_4;

    /// Leave room to inspect the nearby tiles before pulling out to the district.
    pub const OPENING_DISTANCE: f32 = 9.0;

    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// Zoom by `steps`: negative moves the camera closer, positive further. Clamped.
    pub fn zoom(&mut self, steps: f32) {
        self.distance =
            (self.distance + steps * Self::ZOOM_STEP).clamp(Self::MIN_DISTANCE, Self::MAX_DISTANCE);
    }

    /// Move this rig part of the way toward `target` over `dt` seconds: distance eases, and yaw
    /// eases the short way round. Returns whether it is still moving, so the caller knows when
    /// the camera has settled and can stop updating.
    pub fn ease_toward(&mut self, target: &CameraRig, dt: f32) -> bool {
        self.elevation = ease(self.elevation, target.elevation, dt);
        self.distance = ease(self.distance, target.distance, dt);
        self.pitch = ease(self.pitch, target.pitch, dt);
        let gap = target.shortest_yaw_gap(self.yaw);
        self.yaw = (self.yaw + gap - ease(gap, 0.0, dt)).rem_euclid(std::f32::consts::TAU);
        let moving = (self.elevation - target.elevation).abs() > 1e-3
            || (self.distance - target.distance).abs() > 1e-3
            || (self.pitch - target.pitch).abs() > 1e-3
            || target.shortest_yaw_gap(self.yaw).abs() > 1e-3;
        if !moving {
            self.elevation = target.elevation;
            self.distance = target.distance;
            self.pitch = target.pitch;
            self.yaw = target.yaw;
        }
        moving
    }

    /// The signed yaw difference from `other` the short way round, in (-pi, pi].
    pub fn shortest_yaw_gap(&self, other: f32) -> f32 {
        let tau = std::f32::consts::TAU;
        let mut d = (self.yaw - other).rem_euclid(tau);
        if d > std::f32::consts::PI {
            d -= tau;
        }
        d
    }

    /// Look almost straight down from high enough to fit a `width` by `depth` map in a window
    /// of this `aspect`, turned to the nearest edge of the map so its walls stand upright.
    pub fn look_down(&mut self, width: f32, depth: f32, aspect: f32) {
        use std::f32::consts::FRAC_PI_2;
        // Straight down leaves no upright direction, so stop just short of it.
        self.pitch = 88_f32.to_radians();
        self.yaw = (((self.yaw + BASE_YAW) / FRAC_PI_2).round() * FRAC_PI_2 - BASE_YAW)
            .rem_euclid(std::f32::consts::TAU);
        let (x, _) = self.screen_right();
        let (across, along) = if x.abs() > 0.5 {
            (width, depth)
        } else {
            (depth, width)
        };
        // The default lens is 45 degrees tall. The margin leaves room for the legend.
        let tall = 2. * std::f32::consts::FRAC_PI_8.tan();
        self.distance = (along / tall).max(across / (tall * aspect.max(0.1))) * 1.2;
    }

    /// Orbit the camera about the focus by `radians` of yaw.
    pub fn rotate(&mut self, radians: f32) {
        self.yaw = (self.yaw + radians).rem_euclid(std::f32::consts::TAU);
    }

    /// Where the camera sits relative to its focus, (x, y, z), derived from the rig.
    pub fn offset(&self) -> (f32, f32, f32) {
        let flat = self.distance * self.pitch.cos();
        let a = BASE_YAW + self.yaw;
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

    /// Aim just above the floor so the agents occupy the centre of the frame.
    pub fn transform(&self, focus: (f32, f32)) -> Transform {
        let target = Vec3::new(focus.0, self.elevation + 0.45, focus.1);
        let (ox, oy, oz) = self.offset();
        Transform::from_translation(target + Vec3::new(ox, oy, oz)).looking_at(target, Vec3::Y)
    }
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            elevation: 0.,
            yaw: 0.,
            pitch: 39_f32.to_radians(),
            distance: Self::OPENING_DISTANCE,
        }
    }
}

/// How quickly the camera closes the gap to its target, per second (exponential ease). Higher
/// is snappier. Tunable in play; kept as one number.
pub const EASE_RATE: f32 = 9.0;

/// Move `current` toward `target` over a frame of `dt` seconds. The gap shrinks by the same
/// fraction for the same elapsed time whatever the frame rate, and the value never passes the
/// target, however long the frame. Pure, so it is tested without a window.
pub fn ease(current: f32, target: f32, dt: f32) -> f32 {
    ease_at(current, target, dt, EASE_RATE)
}

/// `ease` at a chosen rate, so the settings can slow or quicken the camera.
pub fn ease_at(current: f32, target: f32, dt: f32, rate: f32) -> f32 {
    let keep = (-rate * dt.max(0.0)).exp();
    target + (current - target) * keep
}

/// Screen pan from a pointer on the window edge. Each axis is -1, 0 or 1.
/// A pointer outside the window does not pan.
pub fn edge_scroll(cursor: Vec2, size: Vec2, margin: f32) -> (f32, f32) {
    if cursor.x < 0. || cursor.y < 0. || cursor.x > size.x || cursor.y > size.y {
        return (0., 0.);
    }
    let x = if cursor.x <= margin {
        -1.
    } else if cursor.x >= size.x - margin {
        1.
    } else {
        0.
    };
    let y = if cursor.y <= margin {
        1.
    } else if cursor.y >= size.y - margin {
        -1.
    } else {
        0.
    };
    (x, y)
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
    keys: crate::controls::Keyboard,
    scroll: Option<Res<bevy::input::mouse::AccumulatedMouseScroll>>,
    mut target: ResMut<CameraTarget>,
    bounds: Option<Res<crate::MapBounds>>,
    time: Res<Time>,
    windows: Query<&Window>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    use crate::controls::Bind::*;
    let dt = time.delta_secs();

    // Rotation: Z turns the view left, C turns it right; a press adds one step to the target.
    if keys.pressed(RotateLeft) {
        target.rig.rotate(-CameraRig::ROTATE_STEP);
    }
    if keys.pressed(RotateRight) {
        target.rig.rotate(CameraRig::ROTATE_STEP);
    }

    // Zoom: the wheel, or `-` out and `=` in. The wheel is continuous, so it scales by how far
    // it scrolled; the keys are one step per press. A wheel up zooms in.
    let mut zoom = 0.0f32;
    if let Some(scroll) = scroll
        && !keys.held(Floors)
    {
        // Up (positive) zooms in, which is a negative change in distance.
        zoom -= wheel_steps(scroll.unit, Vec2::new(scroll.delta.x, scroll.delta.y));
    }
    if keys.pressed(ZoomIn) {
        zoom -= 1.0;
    }
    if keys.pressed(ZoomOut) {
        zoom += 1.0;
    }
    if zoom != 0.0 {
        target.rig.zoom(zoom);
    }

    // Pan: held keys keep moving the target at a steady speed, so a press is smooth, not a
    // single jump. Screen directions, through the target's yaw.
    let mut screen = (0.0f32, 0.0f32);
    if keys.held(West) || keys.held(WestAlt) {
        screen.0 -= 1.0;
    }
    if keys.held(East) || keys.held(EastAlt) {
        screen.0 += 1.0;
    }
    if keys.held(North) || keys.held(NorthAlt) {
        screen.1 += 1.0;
    }
    if keys.held(South) || keys.held(SouthAlt) {
        screen.1 -= 1.0;
    }
    if settings.as_ref().is_some_and(|s| s.edge_scroll)
        && let Ok(window) = windows.single()
        && let Some(cursor) = window.cursor_position()
    {
        let edge = edge_scroll(cursor, window.size(), 12.);
        screen.0 += edge.0;
        screen.1 += edge.1;
    }
    if screen != (0.0, 0.0) {
        let (w, d) = bounds.map_or((24.0, 24.0), |b| (b.width, b.depth));
        let scale = settings.as_ref().map_or(1.0, |s| s.pan_scale());
        let step = PAN_SPEED * scale * dt;
        let dir = target.rig.to_ground(screen);
        let len = (dir.0 * dir.0 + dir.1 * dir.1).sqrt().max(1e-6);
        let (x, z) = target.focus;
        target.focus = (
            (x + dir.0 / len * step).clamp(0.0, w),
            (z + dir.1 / len * step).clamp(0.0, d),
        );
    }
}

/// Eases the live camera toward the target every frame, so every input is smooth (ADR 0019
/// playtest). The live rig and focus are what the camera is drawn from; the target is what the
/// keys set.
pub fn ease_camera(
    time: Res<Time>,
    target: Res<CameraTarget>,
    mut focus: ResMut<CameraFocus>,
    mut rig: ResMut<CameraRig>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    let dt = time.delta_secs();
    let rate = EASE_RATE * settings.as_ref().map_or(1.0, |s| s.ease_scale());
    rig.ease_toward(&target.rig, dt);
    let fx = ease_at(focus.0.0, target.focus.0, dt, rate);
    let fz = ease_at(focus.0.1, target.focus.1, dt, rate);
    let still_panning = (fx - target.focus.0).abs() > 1e-3 || (fz - target.focus.1).abs() > 1e-3;
    focus.0 = if still_panning {
        (fx, fz)
    } else {
        target.focus
    };
    // Also apply the final, snapped position and mission resets.
    let transform = rig.transform(focus.0);
    for mut t in &mut cameras {
        t.set_if_neq(transform);
    }
}

/// Ease a rotation toward `target` over `dt` seconds, the short way round, at the same rate as
/// the camera so units and the view feel alike. Never overshoots. Used when a unit's facing
/// changes, so it turns instead of snapping (ADR 0019 playtest).
pub fn ease_rotation(current: Quat, target: Quat, dt: f32) -> Quat {
    let keep = (-EASE_RATE * dt.max(0.0)).exp();
    // slerp(t) moves fraction t of the way; the share left to travel is `keep`. slerp takes the
    // shorter arc, flipping the target's sign when needed.
    let target = if current.dot(target) < 0.0 {
        -target
    } else {
        target
    };
    current.slerp(target, 1.0 - keep).normalize()
}

/// Zoom steps for one wheel event (ADR 0019 playtest). A notch of a mouse wheel (line units) is
/// one step, so scrolling up zooms in by one notch. A trackpad reports pixels, and a single
/// swipe is hundreds of them; each pixel counts for a hundredth of a notch so a swipe is a
/// modest zoom, not the whole range. Up is positive and zooms in, so the result is negated
/// into `CameraRig::zoom`'s convention (negative is closer).
pub fn wheel_steps(unit: bevy::input::mouse::MouseScrollUnit, delta: bevy::math::Vec2) -> f32 {
    use bevy::input::mouse::MouseScrollUnit;
    let per_unit = match unit {
        MouseScrollUnit::Line => 1.0,
        MouseScrollUnit::Pixel => 0.01,
    };
    delta.y * per_unit
}

/// How fast a held pan key moves the focus, in map cells per second.
pub const PAN_SPEED: f32 = 9.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_scroll_pans_toward_the_side_the_pointer_rests_on() {
        let size = Vec2::new(100., 80.);
        assert_eq!(edge_scroll(Vec2::new(2., 40.), size, 12.), (-1., 0.));
        assert_eq!(edge_scroll(Vec2::new(98., 40.), size, 12.), (1., 0.));
        assert_eq!(edge_scroll(Vec2::new(50., 2.), size, 12.), (0., 1.));
        assert_eq!(edge_scroll(Vec2::new(50., 78.), size, 12.), (0., -1.));
        assert_eq!(edge_scroll(Vec2::new(50., 40.), size, 12.), (0., 0.));
        assert_eq!(edge_scroll(Vec2::new(-1., 40.), size, 12.), (0., 0.));
    }
}
