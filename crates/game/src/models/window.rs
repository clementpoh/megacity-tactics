//! The newly revealed Window pauses, then snaps its gaze to one side.

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

const HEAD_GROUP: &str = "window_head";
// The base of the head in window.sculta, converted from Sculta's Z-up coordinates.
const NECK: Vec3 = Vec3::new(-0.012, 0.288, 0.005);
const HOLD_END: f32 = 0.10;
const SNAP_END: f32 = 0.20;
const REVEAL_END: f32 = 0.55;

/// Lives on the marker, so switching GLB variants does not replay the reveal.
#[derive(Component, Default)]
pub(crate) struct WindowReveal {
    elapsed: f32,
    head: Option<Entity>,
}

pub(crate) fn bind_window_head(
    event: On<WorldInstanceReady>,
    mut reveals: Query<&mut WindowReveal>,
    children: Query<&Children>,
    mut parts: Query<(&Name, &mut Transform)>,
) {
    let Ok(mut reveal) = reveals.get_mut(event.entity) else {
        return;
    };
    reveal.head = None;
    for child in children.iter_descendants(event.entity) {
        if let Ok((name, mut transform)) = parts.get_mut(child)
            && name.as_str() == HEAD_GROUP
        {
            *transform = head_pose(reveal.elapsed);
            reveal.head = Some(child);
            break;
        }
    }
}

pub(crate) fn play_window_reveals(
    mut commands: Commands,
    time: Res<Time>,
    mut reveals: Query<(Entity, &mut WindowReveal)>,
    mut transforms: Query<&mut Transform>,
) {
    for (marker, mut reveal) in &mut reveals {
        // Start when the model is ready. A briefly missing variant pauses the pose.
        let Some(mut head) = reveal.head.and_then(|head| transforms.get_mut(head).ok()) else {
            continue;
        };
        reveal.elapsed += time.delta_secs();
        *head = head_pose(reveal.elapsed);
        if reveal.elapsed >= REVEAL_END {
            commands.entity(marker).remove::<WindowReveal>();
        }
    }
}

fn head_pose(elapsed: f32) -> Transform {
    let rotation = |yaw: f32, roll: f32| {
        Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_z(roll.to_radians())
    };
    let held = rotation(-28., 15.);
    let snapped = rotation(33., -21.);
    let ease = |t: f32| t * t * (3. - 2. * t);
    let rotation = if elapsed <= HOLD_END {
        held
    } else if elapsed < SNAP_END {
        held.slerp(snapped, ease((elapsed - HOLD_END) / (SNAP_END - HOLD_END)))
    } else if elapsed < REVEAL_END {
        snapped.slerp(
            Quat::IDENTITY,
            ease((elapsed - SNAP_END) / (REVEAL_END - SNAP_END)),
        )
    } else {
        Quat::IDENTITY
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
        assert_eq!(head_pose(REVEAL_END), Transform::IDENTITY);
    }
}
