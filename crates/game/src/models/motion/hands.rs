//! Short, interruptible gestures on the shared rig. The authored stride and
//! shoulders drive the reach. Elbows solve in the same space as rig-figure.py.
use super::{CombatPlayback, Stance, UnitFall, passenger::PassengerRig, rig};
use crate::battle_view::UnitMarker;
use bevy::prelude::*;
use bevy::transform::helper::TransformHelper;
use bevy::world_serialization::WorldInstanceReady;
use sim::{grid::GridPos, turn::UnitId};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Load {
    Agent(UnitId),
    Civilian(sim::civilians::CivilianId),
    Goods,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Task {
    Treat,
    Bandage,
    Reload,
    Fasten,
    Lift,
    Hoist,
    Shoulder,
    Lower(Load),
    Switch,
    Throw,
    Carry,
}

#[derive(Clone, Copy)]
pub(crate) struct Gesture {
    pub unit: UnitId,
    pub task: Task,
    pub at: GridPos,
    pub adjacent: bool,
}

impl Gesture {
    pub(super) fn seconds(self) -> f32 {
        match self.task {
            Task::Treat | Task::Bandage => 0.84,
            Task::Fasten | Task::Reload => 0.70,
            Task::Hoist | Task::Lower(Load::Agent(_) | Load::Civilian(_)) => 0.84,
            Task::Lift | Task::Lower(Load::Goods) => 0.62,
            Task::Switch | Task::Throw => 0.52,
            Task::Carry | Task::Shoulder => 0.,
        }
    }
}

impl CombatPlayback {
    pub(crate) fn lowering(&self, load: Load) -> Option<(UnitId, f32)> {
        let (g, t) = self.active_gesture()?;
        (g.task == Task::Lower(load)).then_some((
            g.unit,
            match load {
                Load::Goods => lift(t),
                _ => 1. - lift(1. - t),
            },
        ))
    }

    pub(crate) fn gesture(&self, id: UnitId) -> Option<(Gesture, f32)> {
        self.active_gesture().filter(|(g, _)| g.unit == id)
    }

    fn active_gesture(&self) -> Option<(Gesture, f32)> {
        let (cue, elapsed) = self.current.as_ref()?;
        let g = cue.gesture?;
        Some((g, (elapsed / g.seconds()).min(1.)))
    }
}

/// The held model leaves the floor once the hands arrive.
pub(crate) fn lift(t: f32) -> f32 {
    ramp((t - 0.27) / 0.53)
}

fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy)]
pub(super) struct Reach {
    task: Task,
    t: f32,
    pub weight: f32,
    adjacent: bool,
}

impl Reach {
    pub(super) fn new(task: Task, t: f32, adjacent: bool) -> Self {
        Self {
            task,
            t,
            adjacent,
            weight: match task {
                Task::Shoulder | Task::Carry => 1.,
                Task::Hoist => ramp(t / 0.26),
                Task::Lower(Load::Agent(_) | Load::Civilian(_)) => ramp((1. - t) / 0.26),
                _ => ramp(t / 0.26) * ramp((1. - t) / 0.28),
            },
        }
    }
    fn rescue(self) -> bool {
        matches!(
            self.task,
            Task::Hoist | Task::Shoulder | Task::Lower(Load::Agent(_) | Load::Civilian(_))
        )
    }
    fn supported(self) -> f32 {
        match self.task {
            Task::Shoulder => 1.,
            Task::Hoist => lift(self.t),
            Task::Lower(Load::Agent(_) | Load::Civilian(_)) => lift(1. - self.t),
            _ => 0.,
        }
    }

    pub fn step(self) -> f32 {
        if self.adjacent && self.task == Task::Bandage {
            self.weight
        } else {
            0.
        }
    }
    // Close the gap before lifting, and reverse the step on set-down.
    // Work on our own tile (e.g. a carried patient) never steps forward.
    pub fn advance(self) -> f32 {
        if !self.adjacent {
            return 0.;
        }
        let contact = match self.task {
            Task::Lift => 1. - lift(self.t),
            Task::Lower(Load::Goods) => lift(self.t),
            _ => 1.,
        };
        self.crouch() * contact
    }
    pub fn crouch(self) -> f32 {
        match self.task {
            Task::Treat | Task::Fasten | Task::Lift | Task::Lower(Load::Goods) => self.weight,
            Task::Hoist | Task::Lower(_) => self.weight * (1. - self.supported()),
            _ => 0.,
        }
    }
    pub fn lean(self) -> f32 {
        (if self.rescue() { 1.35 } else { 0.79 }) * self.crouch()
            + 0.17 * self.supported()
            + self.weight
                * match self.task {
                    Task::Throw => -0.14 + 0.49 * ramp((self.t - 0.33) / 0.31),
                    Task::Switch => 0.22,
                    Task::Reload => 0.20,
                    Task::Bandage => 0.48,
                    Task::Carry => -0.08,
                    _ => 0.,
                }
    }
    fn goal(self, side: f32) -> Vec3 {
        let t = self.t;
        let pulse = (t * std::f32::consts::TAU * 2.).cos();
        match self.task {
            Task::Bandage => Vec3::new(0.29, 0.145 + side * 0.032 + pulse * 0.021, side * 0.052),
            Task::Treat => Vec3::new(0.242, 0.068 - 0.023 * pulse, side * 0.041),
            // Leave the right hand on the socket. The left dips to the
            // belt, returns to chest height, then blends back to the grip.
            Task::Reload => Vec3::new(0.075, 0.018, 0.158)
                .lerp(Vec3::new(0.16, 0.078, 0.012), ramp((t - 0.29) / 0.31)),
            Task::Fasten => Vec3::new(
                0.239,
                0.048 + 0.016 * side,
                side * (0.113 - 0.083 * ramp((t - 0.3) / 0.29)),
            ),
            Task::Hoist | Task::Shoulder | Task::Lower(Load::Agent(_) | Load::Civilian(_)) => {
                // The left forearm wraps under the thighs. The right arm
                // helps with the lift, then relaxes for balance.
                let held = if side > 0. {
                    Vec3::new(0.185, 0.14, 0.22)
                } else {
                    Vec3::new(0.123, -0.036, -0.148)
                };
                Vec3::new(0.235, 0.042, side * 0.115).lerp(held, self.supported())
            }
            Task::Lift | Task::Lower(Load::Goods) => {
                let rise = ramp((if self.task == Task::Lift { t } else { 1. - t } - 0.38) / 0.39);
                Vec3::new(0.22 - 0.07 * rise, 0.04 + 0.102 * rise, side * 0.126)
            }
            Task::Carry => Vec3::new(0.234, 0.003, side * 0.19),
            Task::Switch if side < 0. => {
                Vec3::new(0.25 + 0.048 * pulse, 0.19 - 0.080 * ramp(t * 2.), -0.066)
            }
            Task::Throw if side < 0. => {
                let release = ramp((t - 0.34) / 0.31);
                Vec3::new(
                    -0.093 + 0.376 * release,
                    0.336 + 0.085 * (release * std::f32::consts::PI).sin() - 0.131 * release,
                    -0.186 + 0.119 * release,
                )
            }
            _ => Vec3::new(0.115, 0.096, side * 0.135),
        }
    }
}

struct Arm {
    bones: [Entity; 3],
    upper: Vec3,
    lower: Vec3,
    bind: [Quat; 2],
    side: f32,
}

#[derive(Component)]
pub(crate) struct Hands([Arm; 2]);

pub(crate) fn bind(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<&Name>,
    transforms: Query<&Transform>,
    units: Query<&UnitMarker>,
) {
    let entity = event.entity;
    if !units.contains(entity) {
        return;
    }
    let Some((_, bones)) = rig(entity, &children, &names) else {
        return;
    };
    let joint = |name: &str| {
        bones
            .iter()
            .find(|&e| names.get(e).is_ok_and(|n| n.as_str() == name))
    };
    let bind_arm = |side, a, b, c| {
        let bones = [joint(a)?, joint(b)?, joint(c)?];
        let top = transforms.get(bones[0]).ok()?;
        let elbow = transforms.get(bones[1]).ok()?;
        Some(Arm {
            bones,
            upper: elbow.translation - top.translation,
            lower: Vec3::new(0.038, -0.085, 0.153 * side) - elbow.translation,
            bind: [top.rotation, elbow.rotation],
            side,
        })
    };
    if let (Some(left), Some(right)) = (
        bind_arm(1., "upper_arm_L", "forearm_L", "elbow_fold_L"),
        bind_arm(-1., "upper_arm_R", "forearm_R", "elbow_fold_R"),
    ) {
        commands.entity(entity).insert(Hands([left, right]));
    }
}

// Interpolate the hand before solving, so even a partially blended pose
// keeps both bone lengths and the elbow seam intact.
fn joint(reach: Vec3, a: f32, b: f32, side: f32) -> (Vec3, Vec3) {
    let axis = reach.try_normalize().unwrap_or(Vec3::X);
    let length = reach.length().clamp((a - b).abs() + 0.001, a + b - 0.001);
    let along = (a * a - b * b + length * length) / (2. * length);
    let height = (a * a - along * along).max(0.).sqrt();
    let pole = Vec3::new(-0.28, -1., 0.65 * side);
    let direction = (pole - axis * pole.dot(axis))
        .try_normalize()
        .unwrap_or_else(|| axis.any_orthonormal_vector());
    let elbow = axis * along + direction * height;
    (elbow, axis * length - elbow)
}

struct Contact {
    step: Vec3,
    targets: [Vec3; 2],
}

impl Hands {
    // The stance has already set the pivots for this frame. Correct the
    // approach on the render skeleton, leaving the logical marker on its tile.
    fn contact(
        &self,
        stance: &Stance,
        reach: Reach,
        patient: &PassengerRig,
        parents: &Query<&ChildOf>,
        transforms: &TransformHelper,
    ) -> Option<Contact> {
        let global = |e| transforms.compute_global_transform(e).ok();
        let [left_arm, right_arm] = self.0.each_ref().map(|arm| arm.bones[0]);
        let body = global(parents.get(left_arm).ok()?.parent())?.affine();
        let root = global(parents.get(stance.hips()).ok()?.parent())?.affine();
        let amount = reach.supported();
        let [mut left, mut right] = patient.grips(transforms, amount)?;

        // Keep both shoulders near the load until it rolls onto the left
        // shoulder. A fixed step falls short on diagonals and during turns.
        let shoulders = global(left_arm)?
            .translation()
            .midpoint(global(right_arm)?.translation());
        let forward = root.transform_vector3(Vec3::X).normalize();
        let approach = reach.weight * (1. - ramp((amount - 0.48) / 0.52));
        let step = (left.midpoint(right) - shoulders - 0.12 * forward).with_y(0.) * approach;
        let side = root.transform_vector3(Vec3::Z) * (0.034 * approach);
        left += side;
        right += Vec3::Y * (0.046 * approach) - side;

        // Apply the same step to the hand targets in reverse. The arm solver
        // works in body space, while the hips translate in the rig's axes.
        let local = body.inverse();
        Some(Contact {
            step: root.inverse().transform_vector3(step),
            targets: [left, right].map(|p| local.transform_point3(p - step)),
        })
    }
}

pub(crate) fn animate(
    actors: Query<(&UnitMarker, &Hands, &Stance)>,
    patients: Query<(&PassengerRig, &UnitFall)>,
    parents: Query<&ChildOf>,
    mut pose: ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    for (marker, hands, stance) in &actors {
        let Some(reach) = stance.reach else { continue };
        let contact = if reach.rescue() {
            patients
                .iter()
                .find(|(_, fall)| fall.passenger.is_some_and(|d| d.carrier == marker.0))
                .and_then(|(patient, _)| {
                    hands.contact(stance, reach, patient, &parents, &pose.p0())
                })
        } else {
            None
        };
        let mut transforms = pose.p1();
        if let Some(grip) = &contact
            && let Ok(mut hips) = transforms.get_mut(stance.hips())
        {
            hips.translation += grip.step;
        }
        for (i, arm) in hands.0.iter().enumerate() {
            if reach.task == Task::Reload && arm.side < 0. {
                continue;
            }
            let Ok([mut top, mut elbow, mut fold]) = transforms.get_many_mut(arm.bones) else {
                continue;
            };
            let [a, b] = arm.bind;
            // Palm centre in the shared forearm's local coordinates.
            let lower_arm = if contact.is_some() {
                b * Vec3::new(0.03593, 0.13558, 0.025 * arm.side)
            } else {
                arm.lower
            };
            let current = elbow.translation + elbow.rotation * b.inverse() * lower_arm;
            let mut goal = reach.goal(arm.side);
            if let Some(grip) = &contact {
                // The right hand lets go once the shoulder takes the weight.
                let release = if i == 0 {
                    0.
                } else {
                    ramp((reach.supported() - 0.45) / 0.45)
                };
                goal = grip.targets[i].lerp(goal, release);
            }
            let target = current.lerp(goal, reach.weight);
            let (upper, lower) = joint(
                target - top.translation,
                arm.upper.length(),
                lower_arm.length(),
                arm.side,
            );
            top.rotation = Quat::from_rotation_arc(arm.upper.normalize(), upper.normalize()) * a;
            elbow.translation = top.translation + upper;
            elbow.rotation = Quat::from_rotation_arc(lower_arm.normalize(), lower.normalize()) * b;
            fold.translation = elbow.translation;
            fold.rotation = (top.rotation * a.inverse() * b).slerp(elbow.rotation, 0.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn set_down_reverses_the_lift_and_releases_only_at_floor_level() {
        for tick in 0..=100 {
            let t = tick as f32 / 100.;
            let up = Reach::new(Task::Hoist, t, true);
            let down = Reach::new(Task::Lower(Load::Agent(UnitId(1))), 1. - t, true);
            assert!((up.supported() - down.supported()).abs() < 1e-5);
            assert!((up.weight - down.weight).abs() < 1e-5);
            if up.supported() > 0. {
                assert_eq!(up.weight, 1.);
                assert_eq!(down.weight, 1.);
            }
        }
    }

    #[test]
    fn both_arms_keep_length_while_reaching_and_releasing() {
        for task in [
            Task::Treat,
            Task::Bandage,
            Task::Reload,
            Task::Fasten,
            Task::Lift,
            Task::Lower(Load::Goods),
            Task::Hoist,
            Task::Shoulder,
            Task::Lower(Load::Agent(UnitId(1))),
            Task::Switch,
            Task::Throw,
            Task::Carry,
        ] {
            for side in [-1., 1.] {
                for tick in 0..=40 {
                    let pose = Reach::new(task, tick as f32 / 40., true);
                    let goal = pose.goal(side) - Vec3::new(-0.011, 0.222, 0.093 * side);
                    let (u, l) = joint(goal, 0.162, 0.153, side);
                    assert!((u.length() - 0.162).abs() < 1e-5 && (l.length() - 0.153).abs() < 1e-5);
                    if task != Task::Carry && matches!(tick, 0 | 40) {
                        assert_eq!(pose.weight, pose.supported());
                    }
                }
            }
        }
    }
}
