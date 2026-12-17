//! The Window's reveal, staggered walk, and melee lunge.

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::battle_view::UnitMarker;

use super::actors::{Actor, ActorLook};
use super::motion::{CombatPlayback, WalkMotion};

// The base of the head in window.sculta, converted from Sculta's Z-up coordinates.
const NECK: Vec3 = Vec3::new(-0.012, 0.288, 0.005);
const LEFT_SHOULDER: Vec3 = Vec3::new(-0.084, 0.265, -0.053);
const RIGHT_SHOULDER: Vec3 = Vec3::new(0.078, 0.265, -0.039);
const HOLD_END: f32 = 0.10;
const SNAP_END: f32 = 0.20;
const REVEAL_END: f32 = 0.60;
const BODY_PARTS: [&str; 5] = [
    "window_body",
    "window_arm_left",
    "window_arm_right",
    "window_leg_left",
    "window_leg_right",
];
const LEFT_HIP: Vec3 = Vec3::new(-0.041, 0.014, 0.);
const RIGHT_HIP: Vec3 = Vec3::new(0.041, 0.014, 0.);

#[derive(Component)]
pub(crate) struct WindowBody([Entity; BODY_PARTS.len()]);

type RevealPose = fn(f32) -> Transform;
const SCENE_PARTS: [(&str, RevealPose); 6] = [
    ("window_head", head_pose),
    ("window_forehead_eyes", |time| eye_pose(time, 0.407, 0.15)),
    ("window_jaw_eyes", |time| eye_pose(time, 0.345, 0.24)),
    ("window_neck_eyes", |time| eye_pose(time, 0.270, 0.34)),
    ("window_tendrils", |time| {
        tendril_pose(time, LEFT_SHOULDER, 1.)
    }),
    ("window_tendrils_right", |time| {
        tendril_pose(time, RIGHT_SHOULDER, -1.)
    }),
];

/// Lives on the marker so the reveal clock survives a scene reload.
#[derive(Component, Default)]
pub struct WindowReveal {
    elapsed: f32,
    parts: [Option<Entity>; SCENE_PARTS.len()],
}

pub(crate) fn bind_window_reveal(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    actors: Query<&ActorLook>,
    mut reveals: Query<&mut WindowReveal>,
    children: Query<&Children>,
    mut parts: Query<(&Name, &mut Transform)>,
) {
    if !actors
        .get(event.entity)
        .is_ok_and(|look| look.0 == Actor::Window)
    {
        return;
    }
    let mut reveal = reveals.get_mut(event.entity).ok();
    if let Some(reveal) = reveal.as_deref_mut() {
        reveal.parts = [None; SCENE_PARTS.len()];
    }
    let elapsed = reveal.as_ref().map_or(REVEAL_END, |reveal| reveal.elapsed);
    let mut body = [None; BODY_PARTS.len()];
    for child in children.iter_descendants(event.entity) {
        let Ok((name, mut transform)) = parts.get_mut(child) else {
            continue;
        };
        if let Some(index) = BODY_PARTS.iter().position(|part| *part == name.as_str()) {
            body[index] = Some(child);
        }
        if let Some(part) = SCENE_PARTS
            .iter()
            .position(|(label, _)| *label == name.as_str())
        {
            *transform = SCENE_PARTS[part].1(elapsed);
            if let Some(reveal) = reveal.as_deref_mut() {
                reveal.parts[part] = Some(child);
            }
        }
    }
    if let [
        Some(torso),
        Some(left_arm),
        Some(right_arm),
        Some(left_leg),
        Some(right_leg),
    ] = body
    {
        commands.entity(event.entity).insert(WindowBody([
            torso, left_arm, right_arm, left_leg, right_leg,
        ]));
    }
}

pub(crate) fn play_window_reveals(
    mut commands: Commands,
    time: Res<Time>,
    mut reveals: Query<(Entity, &mut WindowReveal)>,
    mut transforms: Query<&mut Transform>,
) {
    for (marker, mut reveal) in &mut reveals {
        // Start when the model is ready, and pause if the asset is reloading.
        if reveal
            .parts
            .iter()
            .flatten()
            .all(|&part| !transforms.contains(part))
        {
            continue;
        }
        reveal.elapsed += time.delta_secs();
        for ((_, pose), part) in SCENE_PARTS.into_iter().zip(reveal.parts) {
            if let Some(part) = part
                && let Ok(mut transform) = transforms.get_mut(part)
            {
                *transform = pose(reveal.elapsed);
            }
        }
        if reveal.elapsed >= REVEAL_END {
            commands.entity(marker).remove::<WindowReveal>();
        }
    }
}

pub(crate) fn pose_windows(
    bodies: Query<(&UnitMarker, &WindowBody, &WalkMotion, Option<&WindowReveal>)>,
    playback: Res<CombatPlayback>,
    mut transforms: Query<&mut Transform>,
) {
    for (marker, body, motion, reveal) in &bodies {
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

        let torso = Quat::from_euler(
            EulerRot::XYZ,
            0.25 * hunch + 0.14 * stride - 0.22 * windup + 0.53 * lunge,
            0.18 * windup - 0.18 * lunge,
            0.10 * hunch + 0.20 * sway,
        );
        let torso_offset = Vec3::new(-0.016 * sway, -0.012 * lunge, 0.);
        let poses = [
            Transform::from_translation(torso_offset).with_rotation(torso),
            pivot_pose(
                LEFT_SHOULDER,
                Quat::from_rotation_x(-0.24 * sway - 0.54 * lunge),
            ),
            pivot_pose(
                RIGHT_SHOULDER,
                Quat::from_rotation_x(0.34 * sway + 0.42 * windup - 1.27 * lunge),
            ),
            pivot_pose(LEFT_HIP, Quat::from_rotation_x(-0.59 * sway + 0.12 * lunge)),
            pivot_pose(RIGHT_HIP, Quat::from_rotation_x(0.49 * sway - 0.19 * lunge)),
        ];
        for (part, pose) in body.0.into_iter().zip(poses) {
            if let Ok(mut transform) = transforms.get_mut(part)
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

fn eye_pose(elapsed: f32, height: f32, opens_at: f32) -> Transform {
    let aperture = 0.04 + 0.96 * ease((elapsed - opens_at) / 0.15);
    Transform::from_xyz(0., height * (1. - aperture), 0.).with_scale(Vec3::new(1., aperture, 1.))
}

fn tendril_pose(elapsed: f32, shoulder: Vec3, side: f32) -> Transform {
    let unfurl = 1. - ease((elapsed - HOLD_END) / (REVEAL_END - HOLD_END));
    let bend =
        Quat::from_rotation_y(0.65 * side * unfurl) * Quat::from_rotation_z(-0.75 * side * unfurl);
    Transform::from_translation(shoulder - bend * shoulder).with_rotation(bend)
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
