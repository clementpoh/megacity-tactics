//! The Silt's body bends along the short, accepted steps it skims across.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use super::actors::{Actor, ActorLook};
use super::motion::WalkMotion;

// Pivots sit inside overlapping rings, in glTF coordinates.
const JOINTS: [(&str, Vec3); 2] = [
    ("silt_midbody", Vec3::new(-0.009, -0.293, 0.113)),
    ("silt_tail", Vec3::new(0.019, -0.311, -0.146)),
];

#[derive(Component)]
pub(crate) struct SiltBody([Entity; JOINTS.len()]);

pub(crate) fn bind_silt_body(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    actors: Query<&ActorLook>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    if !actors
        .get(event.entity)
        .is_ok_and(|look| look.0 == Actor::Silt)
    {
        return;
    }
    let mut body = [None; JOINTS.len()];
    for child in children.iter_descendants(event.entity) {
        if let Ok(name) = names.get(child)
            && let Some(joint) = JOINTS.iter().position(|(joint, _)| name.as_str() == *joint)
        {
            body[joint] = Some(child);
        }
    }
    if let [Some(midbody), Some(tail)] = body {
        commands
            .entity(event.entity)
            .insert(SiltBody([midbody, tail]));
    }
}

pub(crate) fn pose_silt_bodies(
    bodies: Query<(&WalkMotion, &SiltBody)>,
    mut transforms: Query<&mut Transform>,
) {
    for (motion, body) in &bodies {
        let angles = motion.skitter_phase().map_or([0.; JOINTS.len()], |phase| {
            let envelope = (PI * phase).sin();
            let wave = TAU * phase;
            let midbody_yaw = 0.42 * envelope * (wave + 0.9).sin();
            let tail_yaw = 0.38 * envelope * (wave - 0.9).sin();
            // The tail inherits the midbody's yaw. Counter it so the second bend
            // is visible against the direction of travel.
            [midbody_yaw, tail_yaw - midbody_yaw]
        });
        for ((entity, (_, pivot)), yaw) in body.0.into_iter().zip(JOINTS).zip(angles) {
            let Ok(mut transform) = transforms.get_mut(entity) else {
                continue;
            };
            let rotation = Quat::from_rotation_y(yaw);
            let pose =
                Transform::from_translation(pivot - rotation * pivot).with_rotation(rotation);
            if *transform != pose {
                *transform = pose;
            }
        }
    }
}
