//! A casualty folds over the left shoulder. Bind to the shared skeleton so
//! clothes, helmets, hair and bags stay on the same person through the lift.
use super::{Stance, WalkMotion, rig, stance::around};
use crate::models::fall::UnitFall;
use bevy::{
    prelude::*, transform::helper::TransformHelper, world_serialization::WorldInstanceReady,
};
use sim::turn::UnitId;

#[derive(Clone, Copy)]
pub(crate) struct Shoulder {
    carrier: UnitId,
    pose: Transform,
    swing: f32,
}

impl Shoulder {
    pub(crate) fn new(
        carrier: UnitId,
        root: &Transform,
        walk: &WalkMotion,
        stance: Option<&Stance>,
    ) -> Self {
        // Both feet take a share of the load each stride. Derive the sway
        // from distance so there is no pendulum while waiting or paused.
        let gait = (walk.speed / super::CRUISE_SPEED).min(1.);
        let phase = std::f32::consts::TAU * walk.distance_walked / 0.72;
        let swing = phase.sin() * gait;
        let lift = (2. * phase).cos() * 0.013 * gait;
        let height = stance.map_or(0., Stance::shoulder_offset);
        // +Z is the carrier's front. Head behind, boots ahead, face down.
        let pose = root.mul_transform(
            Transform::from_xyz(-0.182, 0.323 + height + lift, 0.104).with_rotation(
                Quat::from_euler(
                    EulerRot::ZXY,
                    0.05 * swing,
                    -std::f32::consts::FRAC_PI_2 + 0.055 * swing,
                    std::f32::consts::PI,
                ),
            ),
        );
        Self {
            carrier,
            pose,
            swing,
        }
    }

    pub(crate) fn place(self, fall: &mut UnitFall, floor: Transform, amount: f32) -> Transform {
        fall.passenger = Some(Drape {
            carrier: self.carrier,
            heading: fall.heading(floor.rotation),
            amount,
            swing: self.swing,
        });
        // Roll up and over the shoulder instead of through the carrier's chest.
        let arc = 4. * amount * (1. - amount);
        Transform::from_translation(
            floor.translation.lerp(self.pose.translation, amount) + Vec3::Y * (0.115 * arc),
        )
        .with_rotation(floor.rotation.slerp(self.pose.rotation, amount))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Drape {
    pub(super) carrier: UnitId,
    pub heading: f32,
    amount: f32,
    swing: f32,
}

#[derive(Clone, Copy)]
struct Bone {
    id: Entity,
    rest: Transform,
}

struct Limbs {
    side: f32,
    arm: [Bone; 3],
    leg: [Bone; 4],
}

#[derive(Component)]
pub(crate) struct PassengerRig {
    trunk: [Bone; 3],
    limbs: [Limbs; 2],
}

impl PassengerRig {
    // Read the folded skeleton before transform propagation. Last frame's
    // world positions would leave the hands behind during a turn.
    pub(super) fn grips(&self, transforms: &TransformHelper, amount: f32) -> Option<[Vec3; 2]> {
        let point = |bone: Bone| {
            Some(
                transforms
                    .compute_global_transform(bone.id)
                    .ok()?
                    .translation(),
            )
        };
        let [left, right] = &self.limbs;
        let hips = point(left.leg[0])?.midpoint(point(right.leg[0])?);
        let knees = point(left.leg[2])?.midpoint(point(right.leg[2])?);
        let thighs = hips.lerp(knees, 0.22 + 0.54 * amount);
        let waist = hips.lerp(point(self.trunk[1])?, 0.36);
        Some([thighs - Vec3::Y * (0.039 * amount), waist])
    }
}

pub(crate) fn bind(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<&Name>,
    transforms: Query<&Transform>,
    people: Query<(), With<UnitFall>>,
) {
    if !people.contains(event.entity) {
        return;
    }
    let Some((_, bones)) = rig(event.entity, &children, &names) else {
        return;
    };
    let bone = |name: &str| {
        let id = bones
            .iter()
            .find(|&id| names.get(id).is_ok_and(|n| n.as_str() == name))?;
        Some(Bone {
            id,
            rest: *transforms.get(id).ok()?,
        })
    };
    let limbs = |suffix: &str, side| {
        let at = |name: &str| bone(&format!("{name}_{suffix}"));
        Some(Limbs {
            side,
            arm: [at("upper_arm")?, at("elbow_fold")?, at("forearm")?],
            leg: [at("thigh")?, at("knee_fold")?, at("shin")?, at("foot")?],
        })
    };
    let bind = || {
        Some(PassengerRig {
            trunk: [bone("spine")?, bone("chest")?, bone("head")?],
            limbs: [limbs("L", 1.)?, limbs("R", -1.)?],
        })
    };
    if let Some(rig) = bind() {
        commands.entity(event.entity).insert(rig);
    }
}

// The authored bones are siblings, facing +X. Use each figure's own joints
// as pivots, so a shorter sleeve or shin stays attached during the fold.
pub(crate) fn animate(
    actors: Query<(&PassengerRig, &UnitFall)>,
    mut transforms: Query<&mut Transform>,
) {
    for (rig, fall) in &actors {
        let Some(Drape { amount, swing, .. }) = fall.passenger else {
            continue;
        };
        let mut pose = |joint: Bone, offset: Transform| {
            let Ok(mut bone) = transforms.get_mut(joint.id) else {
                return;
            };
            let target = offset * joint.rest;
            bone.translation = bone.translation.lerp(target.translation, amount);
            bone.rotation = bone.rotation.slerp(target.rotation, amount);
        };
        let bend =
            |joint: Bone, angle| around(joint.rest.translation, Quat::from_rotation_z(angle));
        let [spine, chest, head] = rig.trunk;
        let torso = bend(spine, -0.70);
        pose(spine, bend(spine, -0.37));
        pose(chest, torso);
        pose(head, torso * bend(head, -0.28 + 0.06 * swing));
        for limb in &rig.limbs {
            let side = limb.side;
            let [top, elbow, wrist] = limb.arm;
            let arm = torso * bend(top, 1.93 + 0.15 * side + 0.14 * swing);
            pose(top, arm);
            pose(elbow, arm * bend(wrist, 0.20));
            pose(wrist, arm * bend(wrist, 0.40));

            let [hip, knee, shin, foot] = limb.leg;
            let thigh = bend(hip, 1.16 + 0.12 * side);
            let flex = 0.59 + 0.10 * side + 0.095 * swing;
            let calf = thigh * bend(shin, -flex);
            pose(hip, thigh);
            pose(knee, thigh * bend(shin, -0.5 * flex));
            pose(shin, calf);
            pose(foot, calf * bend(foot, -0.12));
        }
    }
}
