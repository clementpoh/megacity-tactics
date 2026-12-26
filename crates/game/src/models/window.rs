//! The Window's reveal, staggered walk, and melee lunge.

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::battle_view::UnitMarker;

use super::actors::{Actor, ActorLook};
use super::fall::UnitFall;
use super::motion::{CombatPlayback, WalkMotion};

// The base of the head in window.sculta, converted from Sculta's Z-up coordinates.
const NECK: Vec3 = Vec3::new(0., 0.274, -0.009);
const LEFT_SHOULDER: Vec3 = Vec3::new(-0.093, 0.222, 0.011);
const RIGHT_SHOULDER: Vec3 = Vec3::new(0.093, 0.222, 0.011);
const HOLD_END: f32 = 0.10;
const SNAP_END: f32 = 0.20;
const REVEAL_END: f32 = 0.60;
const BODY_PARTS: [&str; 6] = [
    "window_body",
    "window_arm_left",
    "window_arm_right",
    "window_leg_left",
    "window_leg_right",
    "window_elbow",
];
const LEFT_HIP: Vec3 = Vec3::new(-0.041, 0.014, 0.);
const RIGHT_HIP: Vec3 = Vec3::new(0.041, 0.014, 0.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Witness,
    Aperture,
    Hollow,
}

impl Form {
    fn choose(seed: u64, id: sim::turn::UnitId) -> Self {
        // A private draw, keyed to the initial mission and identity. Never
        // sample the live sequence or depend on scene load / iteration order.
        let mut draw = sim::replay::Rng::new(seed ^ (u64::from(id.0) << 32));
        match draw.next_u64() % 3 {
            0 => Self::Witness,
            1 => Self::Aperture,
            _ => Self::Hollow,
        }
    }

    fn shell(self) -> &'static str {
        match self {
            Self::Witness => "witness",
            Self::Aperture => "aperture",
            Self::Hollow => "hollow",
        }
    }

    // Wait for the neck snap, then roll the eye out of its socket. The
    // Aperture catches halfway open and the Hollow emerges last.
    fn opening(self, t: f32) -> f32 {
        match self {
            Self::Witness => ease((t - 0.12) / 0.23),
            Self::Aperture => 0.38 * ease((t - 0.15) / 0.12) + 0.62 * ease((t - 0.32) / 0.18),
            Self::Hollow => ease((t - 0.27) / 0.33),
        }
    }

    fn gaze(self, t: f32, phase: f32, free: f32) -> (Transform, Transform) {
        let open = self.opening(t);
        let idle = free * ease((t - 0.41) / 0.19);
        let (height, forward, size, yaw, pitch, tilt) = match self {
            Self::Witness => {
                // Alternate long fixations and quick sweeps.
                let scan = (3.5 * (phase * 0.68).sin()).tanh();
                (
                    0.35,
                    0.042,
                    1.31,
                    0.39 * scan,
                    0.11 * (phase * 1.3).cos(),
                    0.06 * scan,
                )
            }
            Self::Aperture => {
                let twitch = ((phase * 0.83).sin().max(0.)).powi(24);
                (
                    0.345,
                    0.039,
                    0.82,
                    -0.15 + 0.32 * twitch,
                    0.05 * phase.sin(),
                    -0.19 * twitch,
                )
            }
            Self::Hollow => (
                0.353,
                0.047,
                0.55,
                0.09 * (phase * 0.37).sin(),
                0.05 * (phase * 0.31).cos(),
                0.,
            ),
        };
        let snap = head_pose(t);
        // Counter the forward hunch so the socket remains readable from above.
        let roll = if self == Self::Aperture {
            0.37 * open
        } else {
            0.
        };
        let head = pivot_pose(
            NECK,
            snap.rotation
                * Quat::from_euler(
                    EulerRot::YXZ,
                    yaw * idle * 0.38,
                    -0.47 * open + pitch * idle,
                    roll + tilt * idle,
                ),
        );
        // Keep the opening on the diagonal of the Aperture's lids. Its
        // visible slit widens in two beats. The Hollow instead advances
        // from the back of the cavity and the Witness rolls out at once.
        let (depth, scale, angle) = match self {
            Self::Aperture => (
                0.008,
                Vec3::new(0.65 + 0.35 * open, 0.04 + 0.96 * open, 0.72 + 0.28 * open),
                41_f32.to_radians() * (1. - open),
            ),
            Self::Hollow => (0.022, Vec3::splat(0.36 + 0.64 * open), 0.),
            Self::Witness => (0.013, Vec3::splat(0.48 + 0.52 * open), 0.),
        };
        let rotation = Quat::from_euler(EulerRot::YXZ, yaw * idle, -0.095 + pitch * idle, angle);
        let eye = Transform::from_xyz(0., height, forward - depth * (1. - open))
            .with_rotation(rotation)
            .with_scale(scale * size);
        (head, eye)
    }
}

#[derive(Component)]
pub(crate) struct WindowBody {
    limbs: [Entity; BODY_PARTS.len()],
    face: [Entity; 5],
    form: Form,
    strap: bool,
}

/// Lives on the marker so the reveal clock survives a scene reload.
#[derive(Component, Default)]
pub struct WindowReveal {
    elapsed: f32,
}

type Part<'a> = (&'a Name, &'a mut Transform, &'a mut Visibility);

impl WindowBody {
    fn pose_face(&self, parts: &mut Query<Part>, elapsed: f32, phase: f32, free: f32) {
        let [neck, human, hair, shell, globe] = self.face;
        let (head, eye) = self.form.gaze(elapsed, phase, free);
        let opening = self.form.opening(elapsed);
        let change = ease((elapsed - HOLD_END) / 0.16);
        let human_size = 1. - 0.99 * change;
        let center = Vec3::Y * 0.345;
        let scale = |s: Vec3| Transform::from_translation(center - center * s).with_scale(s);
        let spread = match self.form {
            Form::Witness => Vec3::splat(0.68 + 0.32 * opening),
            Form::Aperture => Vec3::new(1., 0.82 + 0.18 * opening, 0.67 + 0.33 * opening),
            Form::Hollow => Vec3::new(0.78 + 0.22 * change, 0.65 + 0.35 * change, 1.),
        };
        let turned = change > 0.32;
        for (entity, pose, visible) in [
            (neck, head, true),
            (human, scale(Vec3::splat(human_size)), !turned),
            (
                hair,
                Transform::IDENTITY,
                !turned || self.form == Form::Aperture,
            ),
            (shell, scale(spread), turned),
            (globe, eye, turned && opening > 0.),
        ] {
            if let Ok((_, mut transform, mut visibility)) = parts.get_mut(entity) {
                transform.set_if_neq(pose);
                visibility.set_if_neq(if visible {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}

pub(crate) fn bind_window_reveal(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    actors: Query<(&ActorLook, &UnitMarker, Option<&WindowReveal>)>,
    sim: Res<crate::battle_view::BattleSim>,
    children: Query<&Children>,
    mut parts: Query<Part>,
) {
    let Ok((look, marker, reveal)) = actors.get(event.entity) else {
        return;
    };
    if look.0 != Actor::Window {
        return;
    }
    let form = Form::choose(sim.start().rng_position(), marker.0);
    let mut limbs = [None; BODY_PARTS.len()];
    let mut face = [None; 5];
    let labels = [
        "window_head",
        "human_face",
        "human_hair",
        form.shell(),
        "window_eye",
    ];
    for child in children.iter_descendants(event.entity) {
        let Ok((name, _, mut visibility)) = parts.get_mut(child) else {
            continue;
        };
        let label = name.as_str();
        if let Some(i) = BODY_PARTS.iter().position(|&s| s == label) {
            limbs[i] = Some(child);
        }
        if let Some(i) = labels.iter().position(|&s| s == label) {
            face[i] = Some(child);
        } else if matches!(label, "witness" | "aperture" | "hollow") {
            *visibility = Visibility::Hidden;
        }
    }
    let (
        [
            Some(torso),
            Some(la),
            Some(ra),
            Some(ll),
            Some(rl),
            Some(elbow),
        ],
        [
            Some(head),
            Some(human),
            Some(hair),
            Some(shell),
            Some(globe),
        ],
    ) = (limbs, face)
    else {
        warn!("Window scene is missing a joint");
        commands.entity(event.entity).remove::<WindowReveal>();
        return;
    };
    let body = WindowBody {
        limbs: [torso, la, ra, ll, rl, elbow],
        face: [head, human, hair, shell, globe],
        form,
        strap: super::people::turned_person(&sim, marker)
            .as_ref()
            .is_some_and(super::people::holds_strap),
    };
    // A scene can arrive after the pose system. Seed the first visible
    // frame here, just as for the face, even on a late load.
    if body.strap
        && let Some(turn) = reveal
    {
        let (upper, lower) = strap_arm(turn.elapsed, Quat::IDENTITY);
        for (joint, pose) in [
            (la, pivot_pose(LEFT_SHOULDER, upper)),
            (elbow, pivot_pose(ELBOW, lower)),
        ] {
            if let Ok((_, mut transform, _)) = parts.get_mut(joint) {
                *transform = pose;
            }
        }
    }
    body.pose_face(&mut parts, reveal.map_or(REVEAL_END, |r| r.elapsed), 0., 0.);
    commands.entity(event.entity).insert(body);
}

pub(crate) fn play_window_reveals(
    mut commands: Commands,
    time: Res<Time>,
    mut reveals: Query<(Entity, &WindowBody, &mut WindowReveal)>,
    transforms: Query<&Transform>,
) {
    for (marker, body, mut reveal) in &mut reveals {
        if !transforms.contains(body.face[0]) {
            continue;
        }
        reveal.elapsed += time.delta_secs();
        if reveal.elapsed >= REVEAL_END {
            commands.entity(marker).remove::<WindowReveal>();
        }
    }
}

const ELBOW: Vec3 = Vec3::new(-0.126, 0.063, -0.005);
const PALM: Vec3 = Vec3::new(-0.106, -0.085, 0.038);
const STRAP: Vec3 = Vec3::new(-0.039, 0.199, 0.069);

fn strap_arm(elapsed: f32, loose: Quat) -> (Quat, Quat) {
    let release = ease((elapsed - 0.14) / 0.32);
    if release >= 1. {
        return (loose, Quat::IDENTITY);
    }
    // rest_arms in rig-figure.py, converted to +Z forward. The upper arm
    // owns the forearm, so remove its rotation from the hand alignment.
    let bent = Vec3::new(-0.12304005, 0.06871704, 0.05820094);
    let align = |a: Vec3, b: Vec3| Quat::from_rotation_arc(a.normalize(), b.normalize());
    let upper = align(ELBOW - LEFT_SHOULDER, bent - LEFT_SHOULDER);
    let lower = upper.inverse() * align(PALM - ELBOW, STRAP - bent);
    (
        upper.slerp(loose, release),
        lower.slerp(Quat::IDENTITY, release),
    )
}

pub(crate) fn pose_windows(
    time: Res<Time>,
    bodies: Query<(
        &UnitMarker,
        &WindowBody,
        &WalkMotion,
        Option<&WindowReveal>,
        &UnitFall,
    )>,
    playback: Res<CombatPlayback>,
    mut transforms: Query<Part>,
) {
    for (marker, body, motion, reveal, fall) in &bodies {
        let hunch = reveal.map_or(1., |reveal| ease((reveal.elapsed - HOLD_END) / 0.35));
        // It loads one shoulder before the step, drives through it, then holds the
        // landing. Alternating the leading side keeps the gait from looking like a hop.
        let (stride, sway) = if reveal.is_none()
            && let Some((phase, left)) = motion.window_step()
        {
            let side = if left { 1. } else { -1. };
            let stride = (std::f32::consts::PI * phase).sin();
            (stride, side * stride)
        } else {
            (0., 0.)
        };
        let attack = playback.melee_phase(marker.0);
        let (windup, lunge) = attack.map_or((0., 0.), |phase| {
            let windup = ease(phase / 0.20) * (1. - ease((phase - 0.20) / 0.26));
            let contact = ease((phase - 0.20) / 0.26) * (1. - ease((phase - 0.49) / 0.51));
            (windup, contact)
        });

        let phase = time.elapsed_secs() * 3.1 + f32::from(marker.0.0);
        let free = (1. - fall.weights().into_iter().sum::<f32>()) * (1. - lunge);
        body.pose_face(
            &mut transforms,
            reveal.map_or(REVEAL_END, |r| r.elapsed),
            phase,
            free,
        );
        let recoil = reveal.map_or(0., |r| recoil(r.elapsed));
        // Neck first, shoulder second. Let the slack arm swing past rest.
        // The feet stay fixed under the body during the turn.
        let hang = hunch * free * (1. - stride) * (1. - windup);
        let torso = Quat::from_euler(
            EulerRot::XYZ,
            0.32 * hunch - 0.33 * recoil + 0.14 * stride - 0.22 * windup + 0.53 * lunge,
            0.18 * windup - 0.18 * lunge + 0.37 * recoil,
            0.16 * hunch + 0.20 * sway - 0.21 * recoil,
        );
        let torso_offset = Vec3::new(-0.016 * sway, -0.012 * lunge, 0.);
        let loose = Quat::from_rotation_z(-0.31 * hang - 0.43 * recoil)
            * Quat::from_rotation_x(0.55 * hang - 0.24 * sway - 0.54 * lunge);
        let (upper, lower) = match reveal {
            Some(turn) if body.strap => strap_arm(turn.elapsed, loose),
            _ => (loose, Quat::IDENTITY),
        };
        let poses = [
            Transform::from_translation(torso_offset).with_rotation(torso),
            pivot_pose(LEFT_SHOULDER, upper),
            pivot_pose(
                RIGHT_SHOULDER,
                Quat::from_rotation_z(0.13 * hang + 0.55 * recoil)
                    * Quat::from_rotation_x(
                        -0.57 * hang + 0.34 * sway + 0.42 * windup - 1.27 * lunge,
                    ),
            ),
            pivot_pose(LEFT_HIP, Quat::from_rotation_x(-0.59 * sway + 0.12 * lunge)),
            pivot_pose(RIGHT_HIP, Quat::from_rotation_x(0.49 * sway - 0.19 * lunge)),
            pivot_pose(ELBOW, lower),
        ];
        for (part, pose) in body.limbs.into_iter().zip(poses) {
            if let Ok((_, mut transform, _)) = transforms.get_mut(part)
                && *transform != pose
            {
                *transform = pose;
            }
        }
    }
}

fn pivot_pose(pivot: Vec3, rotation: Quat) -> Transform {
    Transform::from_translation(pivot - rotation * pivot).with_rotation(rotation)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn recoil(t: f32) -> f32 {
    let pulse = |start: f32, peak: f32, end: f32| {
        ease((t - start) / (peak - start)) * ease((end - t) / (end - peak))
    };
    pulse(HOLD_END, 0.24, 0.38) - 0.38 * pulse(0.36, 0.44, REVEAL_END)
}

fn head_pose(elapsed: f32) -> Transform {
    let rotation = |yaw: f32, roll: f32| {
        Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_z(roll.to_radians())
    };
    let held = rotation(-28., 15.);
    let snapped = rotation(33., -21.);
    let rest = rotation(2., -13.);
    let rotation = if elapsed <= HOLD_END {
        held
    } else if elapsed < SNAP_END {
        held.slerp(snapped, ease((elapsed - HOLD_END) / (SNAP_END - HOLD_END)))
    } else if elapsed < REVEAL_END {
        snapped.slerp(rest, ease((elapsed - SNAP_END) / (REVEAL_END - SNAP_END)))
    } else {
        rest
    };
    Transform::from_translation(NECK - rotation * NECK).with_rotation(rotation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strap_hand_holds_then_unfolds_without_changing_arm_length() {
        let loose = Quat::from_rotation_x(0.55);
        let mut previous = STRAP;
        for frame in 0..=36 {
            let t = frame as f32 / 60.;
            let (upper, lower) = strap_arm(t, loose);
            let arm = pivot_pose(LEFT_SHOULDER, upper);
            let elbow = arm.transform_point(ELBOW);
            let hand = arm.transform_point(pivot_pose(ELBOW, lower).transform_point(PALM));
            if t <= HOLD_END {
                assert!(hand.distance(STRAP) < 1e-5);
            }
            assert!((hand.distance(elbow) - ELBOW.distance(PALM)).abs() < 1e-5);
            assert!(hand.distance(previous) < 0.05);
            previous = hand;
        }
        assert_eq!(strap_arm(REVEAL_END, loose), (loose, Quat::IDENTITY));
    }

    #[test]
    fn shoulders_follow_the_snap_then_settle_before_play_resumes() {
        assert_eq!(recoil(HOLD_END), 0.);
        assert!(recoil(0.24) > recoil(SNAP_END));
        assert!(recoil(0.44) < 0.);
        assert_eq!(recoil(REVEAL_END), 0.);
    }

    #[test]
    fn the_reveal_holds_then_snaps_and_returns_to_rest_around_the_neck() {
        let held = head_pose(0.);
        let snapped = head_pose(SNAP_END);
        assert_eq!(held, head_pose(HOLD_END));
        assert!(held.rotation.angle_between(snapped.rotation) > 1.);
        for pose in [held, head_pose(0.15), snapped, head_pose(0.4)] {
            assert!(pose.transform_point(NECK).distance(NECK) < 1e-6);
        }
        let rest = head_pose(REVEAL_END);
        assert!(rest.rotation.angle_between(Quat::IDENTITY) > 0.2);
        assert_eq!(head_pose(REVEAL_END + 0.1), rest);
    }
}
