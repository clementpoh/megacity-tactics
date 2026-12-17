//! The Silt's body bends along the short, accepted steps it skims across.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use super::actors::{Actor, ActorLook};
use super::fall::UnitFall;
use super::motion::WalkMotion;
use crate::battle_view::UnitMarker;

// Pivots sit inside overlapping rings, in glTF coordinates.
const JOINTS: [(&str, Vec3); 4] = [
    ("silt_midbody", Vec3::new(-0.009, -0.293, 0.113)),
    ("silt_tail", Vec3::new(0.019, -0.311, -0.146)),
    ("silt_tip", Vec3::new(0.048, -0.335, -0.271)),
    ("silt_gullet", Vec3::new(-0.017, -0.315, 0.325)),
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
    if let [Some(midbody), Some(tail), Some(tip), Some(gullet)] = body {
        commands
            .entity(event.entity)
            .insert(SiltBody([midbody, tail, tip, gullet]));
    }
}

pub(crate) fn pose_silt_bodies(
    time: Res<Time>,
    bodies: Query<(&WalkMotion, &SiltBody, &UnitMarker, &UnitFall)>,
    mut transforms: Query<&mut Transform>,
) {
    for (motion, body, marker, fall) in &bodies {
        let phase = motion.skitter_phase().unwrap_or(0.);
        let envelope = (PI * phase).sin();
        let wave = TAU * phase;
        let midbody = 0.42 * envelope * (wave + 0.9).sin();
        let tail = 0.38 * envelope * (wave - 0.9).sin();
        let alive = 1. - fall.weights().into_iter().sum::<f32>();
        let pulse = 4.2 * time.elapsed_secs() + f32::from(marker.0.0);
        let tip = 0.51 * envelope * (wave - 2.3).sin() + 0.18 * alive * pulse.sin();
        let gape = 1. + 0.14 * alive * (pulse - 0.9).sin() + 0.19 * envelope;
        // Each link inherits its parent's yaw. Specify the visible heading
        // of each segment, then subtract its parent's heading.
        let poses = [
            Transform::from_rotation(Quat::from_rotation_y(midbody)),
            Transform::from_rotation(Quat::from_rotation_y(tail - midbody)),
            Transform::from_rotation(Quat::from_rotation_y(tip - tail)),
            Transform::from_scale(Vec3::new(1. + (gape - 1.) * 0.4, gape, 1.)),
        ];
        for ((entity, (_, pivot)), mut pose) in body.0.into_iter().zip(JOINTS).zip(poses) {
            pose.translation = pivot - pose.transform_point(pivot);
            if let Ok(mut transform) = transforms.get_mut(entity)
                && *transform != pose
            {
                *transform = pose;
            }
        }
    }
}
