//! Secondary motion on the shared human rig. BoneDry exports the joints as
//! siblings facing +X. Group them under identity pivots so the animation
//! player still owns every keyed transform and offsets never accumulate.
use bevy::prelude::*;

use super::{CRUISE_SPEED, WalkMotion};
use sim::turn::UnitId;

/// Measurements in the rig's local axes. The equipment and its colors are
/// independent of the person wearing it.
#[derive(Clone, Copy)]
struct AgentProfile {
    height: f32,
    breadth: f32,
    tempo: f32,
    sway: f32,
    pitch: f32,
    glance: f32,
    drive: f32,
}

impl AgentProfile {
    fn for_agent(id: UnitId) -> Self {
        match id.0 {
            2 => Self {
                height: 0.964,
                breadth: 0.94,
                tempo: 1.14,
                sway: -0.083,
                pitch: 0.103,
                glance: 0.21,
                drive: 0.17,
            },
            3 => Self {
                height: 1.02,
                breadth: 1.075,
                tempo: 0.82,
                sway: 0.042,
                pitch: 0.068,
                glance: -0.11,
                drive: 0.09,
            },
            4 => Self {
                height: 1.052,
                breadth: 0.966,
                tempo: 0.93,
                sway: -0.105,
                pitch: -0.024,
                glance: -0.24,
                drive: 0.13,
            },
            _ => Self {
                height: 1.,
                breadth: 1.,
                tempo: 1.,
                sway: 0.056,
                pitch: 0.020,
                glance: 0.07,
                drive: 0.11,
            },
        }
    }
}

#[derive(Component)]
pub(crate) struct Pivot;

#[derive(Component)]
pub(crate) struct Stance {
    profile: AgentProfile,
    pivots: [Entity; 4],
    generation: Option<u64>,
    last_target: f32,
    turn_start: f32,
    turn_time: f32,
    turned: f32,
    lead: f32,
    momentum: f32,
    speed: f32,
}

const STEP: f32 = 0.15;

fn angle(delta: f32) -> f32 {
    delta.sin().atan2(delta.cos())
}

pub(super) fn around(point: Vec3, rotation: Quat) -> Transform {
    Transform::from_translation(point - rotation * point).with_rotation(rotation)
}

pub(super) fn rig<'a>(
    actor: Entity,
    children: &'a Query<&Children>,
    names: &Query<&Name>,
) -> Option<(Entity, &'a Children)> {
    // The glTF scene and the skeleton both have the name "figure".
    // Locate the actual sibling group by its pelvis joint.
    children.iter_descendants(actor).find_map(|root| {
        let bones = children.get(root).ok()?;
        bones
            .iter()
            .any(|bone| names.get(bone).is_ok_and(|n| n.as_str() == "pelvis"))
            .then_some((root, bones))
    })
}

pub(super) fn pivot(commands: &mut Commands, root: Entity, name: &'static str) -> Entity {
    commands
        .spawn((
            Name::new(name),
            Pivot,
            Transform::IDENTITY,
            Visibility::Inherited,
            ChildOf(root),
        ))
        .id()
}

impl Stance {
    pub(crate) fn bind(
        commands: &mut Commands,
        actor: Entity,
        agent: UnitId,
        children: &Query<&Children>,
        names: &Query<&Name>,
    ) {
        let Some((root, bones)) = rig(actor, children, names) else {
            return;
        };
        let profile = AgentProfile::for_agent(agent);
        // Scale the render skeleton about the soles. The logical marker,
        // camera focus and floor position must stay on the original cell.
        let scale = Vec3::new(1., profile.height, 1.);
        commands.entity(root).insert(
            Transform::from_scale(scale).with_translation(Vec3::Y * (0.40 * (scale.y - 1.))),
        );
        let [body, neck, left, right] =
            ["balance", "look", "step_L", "step_R"].map(|name| pivot(commands, root, name));
        commands.entity(neck).insert(ChildOf(body));
        for &bone in bones {
            let Ok(name) = names.get(bone) else { continue };
            let pivot = match name.as_str() {
                "spine" | "chest" | "upper_arm_L" | "upper_arm_R" | "forearm_L" | "forearm_R"
                | "elbow_fold_L" | "elbow_fold_R" | "carbine_socket" => body,
                "head" => neck,
                "thigh_L" | "shin_L" | "knee_fold_L" | "foot_L" => left,
                "thigh_R" | "shin_R" | "knee_fold_R" | "foot_R" => right,
                _ => continue,
            };
            commands.entity(bone).insert(ChildOf(pivot));
        }
        commands.entity(actor).insert(Self {
            profile,
            pivots: [body, neck, left, right],
            generation: None,
            last_target: 0.,
            turn_start: 0.,
            turned: 0.,
            turn_time: 2. * STEP,
            lead: 0.,
            momentum: 0.,
            speed: 0.,
        });
    }

    pub(super) fn tempo(&self) -> f32 {
        self.profile.tempo
    }

    /// Read the displayed route and heading, including the easing at corners.
    /// A fresh scene or mission starts with both feet down.
    pub(crate) fn follow(
        &mut self,
        walk: &WalkMotion,
        current: f32,
        target: f32,
        heading: f32,
        dt: f32,
    ) {
        let moving = walk.segment().is_some();
        let speed = walk.speed / CRUISE_SPEED;
        if self.generation != Some(walk.generation) {
            self.generation = Some(walk.generation);
            self.turn_time = 2. * STEP;
            self.momentum = speed;
            self.lead = 0.;
        } else {
            if moving {
                self.turn_time = 2. * STEP;
            } else if self.speed == 0. && angle(target - self.last_target).abs() > 0.25 {
                self.turn_start = current;
                self.turn_time = 0.;
            }
            // The shoulders catch up to a change of pace more slowly than the gaze.
            self.momentum += (speed - self.momentum) * (1. - (-12. * dt).exp());
            let remaining = angle(target - heading).clamp(-0.8, 0.8);
            self.lead += (remaining - self.lead) * (1. - (-26. * dt).exp());
        }
        self.last_target = target;
        self.turn_time = (self.turn_time + dt).min(2. * STEP);
        self.turned = angle(heading - self.turn_start);
        self.speed = speed;
    }

    pub(super) fn pose(
        &self,
        transforms: &mut Query<&mut Transform, With<Pivot>>,
        idle: f32,
        gait: f32,
        cycle: f32,
    ) {
        let Ok([mut body, mut neck, mut left, mut right]) = transforms.get_many_mut(self.pivots)
        else {
            return;
        };
        let strength = idle + gait;
        let AgentProfile {
            sway,
            pitch,
            glance,
            drive,
            ..
        } = self.profile;
        // Settle onto one hip, then make a short second glance between breaths.
        let shift = (cycle * std::f32::consts::PI).sin().powi(2) * idle;
        let scan = (1. - ((cycle - 0.80) / 0.15).powi(2)).max(0.).powi(2) * idle;
        let turn = self.lead * strength;
        let lean = pitch * shift + drive * (gait * 0.52 + (self.speed - self.momentum) * strength);
        let roll = sway * shift + 0.065 * turn;
        *body = around(
            Vec3::Y * 0.071,
            Quat::from_euler(EulerRot::YZX, 0.22 * turn, -lean, roll),
        );
        // Vary shoulder breadth above the waist only. Scaling the horizontal
        // axes of the legs would change stride length and slide a planted boot.
        body.scale.z = self.profile.breadth;
        *neck = around(
            Vec3::new(-0.012, 0.254, 0.),
            Quat::from_euler(
                EulerRot::YZX,
                0.44 * turn + glance * scan,
                0.55 * lean,
                -0.65 * roll,
            ),
        );

        // Step into a stationary turn, then bring the other boot around.
        // Counter-rotate the supporting leg against the marker's eased yaw.
        let step = |delay: f32| {
            let t = (self.turn_time / STEP - delay).clamp(0., 1.);
            let support = 1. - t * t * (3. - 2. * t);
            Transform::from_rotation(Quat::from_rotation_y(-self.turned * support * idle))
                .with_translation(Vec3::Y * (0.018 * 4. * t * (1. - t) * idle))
        };
        let (first, second) = (step(0.), step(1.));
        (*left, *right) = if self.turned > 0. {
            (second, first)
        } else {
            (first, second)
        };
    }
}
