//! Secondary motion on the shared human rig. BoneDry exports the joints as
//! siblings facing +X. Group them under identity pivots so the animation
//! player still owns every keyed transform and offsets never accumulate.
use bevy::prelude::*;

use super::{
    CRUISE_SPEED, WalkMotion,
    hands::{Gesture, Reach, Task},
};
use sim::{crews::Crew, soldiers::SoldierId, turn::UnitId};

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

/// Height and breadth of the hired gunmen. Their faces are masked, so build is what tells
/// one from the next. Neighbours in a patrol have consecutive ids and never match.
const GUNMEN: [(f32, f32); 5] = [
    (1., 1.),
    (0.955, 1.07),
    (1.045, 0.94),
    (0.97, 0.92),
    (1.03, 1.08),
];

impl AgentProfile {
    /// The neutral figure, with no habits of its own.
    const PLAIN: Self = Self {
        height: 1.,
        breadth: 1.,
        tempo: 1.,
        sway: 0.,
        pitch: 0.,
        glance: 0.,
        drive: 0.,
    };

    /// Build only. A gunman's bearing never hints at who has turned.
    fn for_gunman(id: UnitId, crew: Option<Crew>) -> Self {
        let (height, breadth) = GUNMEN[usize::from(id.0) % GUNMEN.len()];
        let profile = Self::patrol(crew);
        // Keep individual variation within the shared rig's tested envelope.
        let mix = if crew.is_some() { 0.55 } else { 0. };
        Self {
            height: height + mix * (profile.height - height),
            breadth: breadth + mix * (profile.breadth - breadth),
            ..profile
        }
    }

    // Same dimensions as the squad. The breath clock changes, but the
    // distance-driven foot cycle and time of contact stay with the rig.
    fn patrol(crew: Option<Crew>) -> Self {
        use Crew::*;
        let [height, breadth, tempo, sway, pitch, glance, drive] = match crew {
            // A collector stands back and takes a long look.
            Some(Tallymen) => [1.048, 0.95, 0.84, 0.062, -0.062, 0.37, 0.07],
            // Lean forward against the weight of the hose.
            Some(Sumpers) => [0.955, 1.08, 1.08, -0.084, 0.212, -0.19, 0.22],
            // Rock from one hip to the other beneath the load.
            Some(Ferrymen) => [1.008, 1.058, 0.91, 0.155, 0.095, 0.24, 0.16],
            // Short checks over the shoulder with almost no body sway.
            Some(QuietHours) => [0.97, 0.922, 1.18, -0.019, 0.121, -0.43, 0.18],
            Some(OldGarrison) => [1.061, 1.074, 0.78, 0.025, -0.022, 0.14, 0.09],
            None => [1., 1., 1., -0.047, 0.075, 0.21, 0.12],
        };
        Self {
            height,
            breadth,
            tempo,
            sway,
            pitch,
            glance,
            drive,
        }
    }

    fn for_agent(id: SoldierId) -> Self {
        // The founders have their own six profiles. Recruits vary within a
        // profile by service file, even if a later dispatch reshuffles seats.
        let index = id.founder().map_or(id.0.saturating_sub(1), |i| i as u64);
        let mut profile = match index % 6 + 1 {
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
            5 => Self {
                height: 0.945,
                breadth: 1.045,
                tempo: 0.91,
                sway: 0.062,
                pitch: 0.082,
                glance: -0.17,
                drive: 0.13,
            },
            6 => Self {
                height: 1.038,
                breadth: 0.91,
                tempo: 1.07,
                sway: -0.038,
                pitch: 0.056,
                glance: 0.18,
                drive: 0.078,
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
        };
        if id == sim::soldiers::SERA {
            // A compact forward set and a deliberate check over one shoulder.
            profile.pitch = 0.104;
            profile.sway = -0.074;
            profile.glance = 0.34;
            profile.drive = 0.16;
        }
        let variation = ((index / 6) % 8) as f32 / 7.;
        profile.height += 0.024 * variation;
        profile.breadth -= 0.036 * variation;
        profile.tempo += 0.07 * variation;
        profile
    }
}

#[derive(Component)]
pub(crate) struct Pivot;

#[derive(Component)]
pub(crate) struct Stance {
    profile: AgentProfile,
    pub(super) reach: Option<Reach>,
    injury: f32,
    pub(super) aiming: f32,
    braced: f32,
    kneeling: f32,
    pivots: [Entity; 5],
    /// The right shoulder and elbow of someone with a sidearm.
    sidearm: [Entity; 2],
    /// The hips, then the knee of the raised left leg and of the right leg on the floor.
    kneel: [Entity; 3],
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
// One knee on the floor. The thighs are 0.21 long and the shins 0.15, so with these
// angles the front boot stays flat and the back knee meets the floor.
const KNEEL_SINK: f32 = 0.16;
const KNEEL_BACK: f32 = 0.06;
const FRONT_THIGH: f32 = 1.33;
const FRONT_SHIN: f32 = -1.33;
const BACK_THIGH: f32 = -0.05;
const BACK_SHIN: f32 = -1.42;
const SIDEARM_RAISE: f32 = 1.45;
/// Which way the right forearm points while idle, folded in front of the chest.
const FOLDED_FOREARM: Vec3 = Vec3::new(0.453, 0.374, 0.809);

fn angle(delta: f32) -> f32 {
    delta.sin().atan2(delta.cos())
}

pub(super) fn around(point: Vec3, rotation: Quat) -> Transform {
    Transform::from_translation(point - rotation * point).with_rotation(rotation)
}

pub(crate) fn rig<'a>(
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
        agent: Option<SoldierId>,
        gunman: Option<(UnitId, Option<Crew>)>,
        children: &Query<&Children>,
        names: &Query<&Name>,
    ) {
        let Some((root, bones)) = rig(actor, children, names) else {
            return;
        };
        let profile = agent
            .map(AgentProfile::for_agent)
            .or_else(|| gunman.map(|(id, crew)| AgentProfile::for_gunman(id, crew)))
            .unwrap_or(AgentProfile::PLAIN);
        // Scale the render skeleton about the soles. The logical marker,
        // camera focus and floor position must stay on the original cell.
        let scale = Vec3::new(1., profile.height, 1.);
        commands.entity(root).insert(
            Transform::from_scale(scale).with_translation(Vec3::Y * (0.40 * (scale.y - 1.))),
        );
        let hips = pivot(commands, root, "hips");
        let [body, neck, left, right] =
            ["balance", "look", "step_L", "step_R"].map(|name| pivot(commands, hips, name));
        let left_knee = pivot(commands, left, "knee_L");
        let right_knee = pivot(commands, right, "knee_R");
        let elbow = pivot(commands, body, "guard");
        // Agents hold a carbine in both hands, so only a sidearm moves one arm alone.
        let arm = pivot(commands, body, "sidearm");
        let reach = pivot(commands, arm, "sidearm elbow");
        let (right_arm, right_forearm) = if agent.is_none() {
            (arm, reach)
        } else {
            (body, body)
        };
        commands.entity(neck).insert(ChildOf(body));
        for &bone in bones {
            let Ok(name) = names.get(bone) else { continue };
            let pivot = match name.as_str() {
                "spine" | "chest" | "upper_arm_L" | "elbow_fold_L" | "carbine_socket" => body,
                "upper_arm_R" | "elbow_fold_R" => right_arm,
                "forearm_R" => right_forearm,
                "forearm_L" => elbow,
                "head" => neck,
                "pelvis" => hips,
                "thigh_L" => left,
                "shin_L" | "knee_fold_L" | "foot_L" => left_knee,
                "thigh_R" => right,
                "shin_R" | "knee_fold_R" | "foot_R" => right_knee,
                _ => continue,
            };
            commands.entity(bone).insert(ChildOf(pivot));
        }
        commands.entity(actor).insert(Self {
            profile,
            reach: None,
            injury: 0.,
            aiming: 0.,
            braced: 0.,
            kneeling: 0.,
            pivots: [body, neck, left, right, elbow],
            sidearm: [arm, reach],
            kneel: [hips, left_knee, right_knee],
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

    pub(crate) fn ready(&mut self, aiming: bool, braced: bool, dt: f32) {
        let blend = 1. - (-14. * dt).exp();
        self.aiming += (f32::from(aiming) - self.aiming) * blend;
        self.braced += (f32::from(braced) - self.braced) * blend;
    }

    /// Go down on one knee, or get up again. Takes about a third of a second.
    pub(crate) fn kneel(&mut self, down: bool, dt: f32) {
        self.kneeling += (f32::from(down) - self.kneeling) * (1. - (-10. * dt).exp());
    }

    pub(super) fn hips(&self) -> Entity {
        self.kneel[0]
    }

    pub(super) fn shoulder_offset(&self) -> f32 {
        0.7 * (self.profile.height - 1.) - KNEEL_SINK * self.kneeling
    }

    pub(crate) fn work(&mut self, gesture: Option<(Gesture, f32)>, hold: Option<Task>) {
        self.reach = gesture
            .map(|(g, t)| Reach::new(g.task, t, g.adjacent))
            .or_else(|| hold.map(|task| Reach::new(task, 1., false)));
    }

    pub(crate) fn set_health(&mut self, hp: u16, start: u16) {
        self.injury = f32::from(start.saturating_sub(hp)) / f32::from(start.max(1));
    }

    pub(crate) fn injury(&self) -> f32 {
        self.injury
    }

    pub(super) fn tempo(&self) -> f32 {
        self.profile.tempo * (1. + 0.66 * self.injury)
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

    /// Fold the legs onto one knee, after `pose` has placed the feet.
    /// The front boot stays flat and the back shin lies along the floor.
    pub(super) fn settle(&self, transforms: &mut Query<&mut Transform, With<Pivot>>) {
        let [_, _, left, right, _] = self.pivots;
        let [hips, left_knee, right_knee] = self.kneel;
        let k = self.kneeling.max(self.reach.map_or(0., Reach::crouch));
        // Step toward a standing patient. The rear leg pivots back under
        // the weight shift while the lead boot lifts over the paving.
        let step = self.reach.map_or(0., Reach::step) * (1. - k);
        let stride = 0.74 * step;
        let advance = self.reach.map_or(0., Reach::advance);
        if let Ok(mut hips) = transforms.get_mut(hips) {
            *hips = Transform::from_xyz(
                0.36 * stride.sin() - KNEEL_BACK * k + 0.48 * advance,
                0.36 * (stride.cos() - 1.) - KNEEL_SINK * k,
                0.,
            );
        }
        for (hip, knee, thigh, shin, at) in [
            (
                left,
                left_knee,
                FRONT_THIGH,
                FRONT_SHIN,
                Vec3::new(0.027, -0.2, 0.),
            ),
            (
                right,
                right_knee,
                BACK_THIGH,
                BACK_SHIN,
                Vec3::new(-0.002, -0.203, 0.),
            ),
        ] {
            let leading = hip == left;
            if let Ok([mut hip, mut knee]) = transforms.get_many_mut([hip, knee]) {
                // The lead boot swings first and the rear knee follows.
                let foot = (2. * advance - if leading { 0. } else { 1. }).clamp(0., 1.);
                let phase = if leading { foot + step } else { foot };
                let swing = 0.72 * (foot - advance) + if leading { stride } else { -stride };
                *hip = *hip
                    * around(
                        Vec3::new(-0.008, 0.01, 0.),
                        Quat::from_rotation_z(thigh * k + swing),
                    );
                hip.translation.y += 0.035 * (phase * std::f32::consts::PI).sin();
                *knee = around(at, Quat::from_rotation_z(shin * k));
            }
        }
    }

    /// Aim the sidearm: 0 keeps the arm folded, 1 points it ahead.
    pub(super) fn raise(&self, transforms: &mut Query<&mut Transform, With<Pivot>>, sidearm: f32) {
        let Ok([mut arm, mut reach]) = transforms.get_many_mut(self.sidearm) else {
            return;
        };
        // Swing the upper arm to the shoulder line and unfold the forearm to point ahead.
        *arm = around(
            Vec3::new(-0.011, 0.222, -0.093),
            Quat::from_rotation_z(SIDEARM_RAISE * sidearm),
        );
        let ahead = Quat::from_rotation_z(-SIDEARM_RAISE) * Vec3::X;
        let unfold = Quat::from_rotation_arc(FOLDED_FOREARM.normalize(), ahead);
        *reach = around(
            Vec3::new(0.004, 0.07, -0.149),
            Quat::IDENTITY.slerp(unfold, sidearm),
        );
    }

    /// Layer weight shifts on this frame’s keyed pose. The marker stays
    /// planted, including when the camera follows a reaction shot.
    pub(super) fn follow_through(
        &self,
        transforms: &mut Query<&mut Transform, With<Pivot>>,
        pose: super::CombatPose,
        t: f32,
        standing: f32,
    ) {
        let [body, neck, lead, rear, _] = self.pivots;
        let Ok([mut body, mut neck, mut lead, mut rear, mut hips, mut knee]) =
            transforms.get_many_mut([body, neck, lead, rear, self.kneel[0], self.kneel[1]])
        else {
            return;
        };
        let (pitch, turn, step) = effort(pose, t);
        // The head catches up a few frames after the shoulders. Fade the
        // delayed sample at the clip boundary so it cannot leak into idle.
        let (late_pitch, late_turn, _) = effort(pose, (t - 0.042).max(0.));
        let lag = pose.weight(t) * standing;
        let pitch = pitch * standing;
        let turn = turn * standing;
        *body = *body
            * around(
                Vec3::Y * 0.071,
                Quat::from_euler(EulerRot::YZX, turn, pitch, -0.35 * pitch),
            );
        *neck = *neck
            * around(
                Vec3::new(-0.012, 0.254, 0.),
                Quat::from_euler(
                    EulerRot::YZX,
                    -0.71 * turn + 0.25 * late_turn * lag,
                    -0.86 * pitch + 0.42 * late_pitch * lag,
                    0.21 * pitch,
                ),
            );

        // The hips move along the arc of the supporting leg. Bend the
        // advancing knee so the shin returns close to vertical at contact.
        let step = step * standing * (1. - self.kneeling);
        if step > 0. {
            let (shift, back, front, bend) = weight_transfer(step);
            hips.translation += shift;
            *rear = *rear * back;
            *lead = *lead * front;
            *knee = *knee * bend;
        }
    }

    pub(super) fn pose(
        &self,
        transforms: &mut Query<&mut Transform, With<Pivot>>,
        idle: f32,
        gait: f32,
        cycle: f32,
        distance: f32,
        hand_free: bool,
    ) {
        let Ok([mut body, mut neck, mut left, mut right, mut elbow]) =
            transforms.get_many_mut(self.pivots)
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
        // The left boot carries weight at phase zero in walk.bd. Pitch and
        // unload that side once per stride, with no retiming of the feet.
        let phase = (std::f32::consts::TAU * distance / 0.72).cos();
        let limp = self.injury * gait * phase.max(0.).powi(2);
        let guard = self.injury * strength;
        let heave = self.injury * idle * (cycle * std::f32::consts::TAU).sin().powi(2);
        // Settle the shoulders into a compact guard. Keep boots planted
        // and the head looking along the player's chosen facing.
        let tucked = self.braced * idle;
        let lean =
            lean + self.reach.map_or(0., Reach::lean) + 0.30 * tucked + 0.27 * guard + 0.12 * limp
                - 0.09 * heave;
        let roll = sway * shift + 0.065 * turn - 0.14 * guard - 0.16 * limp;

        *body = around(
            Vec3::Y * 0.071,
            Quat::from_euler(EulerRot::YZX, 0.22 * turn, -lean, roll),
        );
        // Vary shoulder breadth above the waist only. Scaling the horizontal
        // axes of the legs would change stride length and slide a planted boot.
        body.translation.y -= 0.036 * tucked + 0.024 * limp + 0.009 * heave;
        body.scale.z = self.profile.breadth;
        *neck = around(
            Vec3::new(-0.012, 0.254, 0.),
            Quat::from_euler(
                EulerRot::YZX,
                0.44 * turn + glance * scan * (1. - self.injury),
                0.55 * lean - 0.32 * guard + 0.10 * heave,
                -0.65 * roll,
            ),
        );

        // Draw an empty hand in against the ribs when catching breath.
        let brace = if hand_free && self.reach.is_none() {
            idle * (1.5 * self.injury).min(1.)
        } else {
            0.
        };
        *elbow = around(
            Vec3::new(-0.003, 0.063, 0.126),
            Quat::from_rotation_y(0.90 * brace) * Quat::from_rotation_z(1.42 * brace),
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
        // Reduce clearance only during the middle of the free foot's swing.
        left.translation.y -= 0.028 * self.injury * gait * (-phase).max(0.).powi(2);
    }
}

// The attack clip pins the boots in bind space. Use the toe of the
// tread in body.sculta and the knee at the clip's contact key as pivots.
const TOE: Vec3 = Vec3::new(0.088, -0.40, -0.052);

fn weight_transfer(step: f32) -> (Vec3, Transform, Transform, Transform) {
    let hip = Vec3::new(-0.008, 0.01, 0.);
    let knee = Vec3::new(0.142, -0.215, 0.045);
    let back = around(hip, Quat::from_rotation_z(-0.91 * step));
    // Gather the rear boot early, then roll over a stationary toe.
    let gather = (step * 1.5).min(1.);
    let gather = gather * gather * (3. - 2. * gather);
    let shift = TOE - back.transform_point(TOE)
        + Vec3::new(
            0.14 * gather,
            0.035 * (gather * std::f32::consts::PI).sin(),
            0.018 * gather,
        );
    // Solve for the leading thigh angle that gives the boot its arc.
    // The equal counterrotation leaves the sole flat when it lands.
    let lift = 0.074 * (step * std::f32::consts::PI).sin();
    let leg = (knee - hip).truncate();
    let angle = ((leg.y + lift - shift.y) / leg.length())
        .clamp(-1., 1.)
        .asin()
        - leg.y.atan2(leg.x);
    let front = Quat::from_rotation_z(angle);
    (
        shift,
        back,
        around(hip, front),
        around(knee, front.inverse()),
    )
}

// Pitch, shoulder turn and lead foot travel. A short attack and a longer
// recovery keep the peak tied to contact even at different playback rates.
fn effort(pose: super::CombatPose, t: f32) -> (f32, f32, f32) {
    use super::{ATTACK_SECONDS, CONTACT_SECONDS, CombatPose, FIRE_SECONDS};
    let ramp = |v: f32| {
        let x = v.clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let pulse =
        |start, peak, end| ramp((t - start) / (peak - start)) * ramp((end - t) / (end - peak));
    match pose {
        CombatPose::Shot => {
            let kick = pulse(FIRE_SECONDS, FIRE_SECONDS + 0.052, FIRE_SECONDS + 0.22);
            let settle = pulse(
                FIRE_SECONDS + 0.145,
                FIRE_SECONDS + 0.23,
                FIRE_SECONDS + 0.39,
            );
            (0.107 * kick - 0.034 * settle, -0.047 * kick, 0.)
        }
        CombatPose::Attack => {
            let load = pulse(0., 0.115, CONTACT_SECONDS);
            let strike = pulse(0.074, CONTACT_SECONDS, ATTACK_SECONDS - 0.032);
            let travel = ramp((t - 0.018) / (CONTACT_SECONDS - 0.041))
                * ramp((ATTACK_SECONDS - t) / (ATTACK_SECONDS - CONTACT_SECONDS - 0.025));
            (
                0.105 * load - 0.34 * strike,
                0.14 * load - 0.22 * strike,
                travel,
            )
        }
        CombatPose::Hit => {
            let jolt = pulse(0., 0.065, 0.21);
            let curl = pulse(0.085, 0.19, super::HIT_SECONDS);
            (0.22 * jolt - 0.14 * curl, 0.16 * jolt, 0.)
        }
    }
}

#[cfg(test)]
mod effort_tests {
    use super::{AgentProfile, Crew, effort};
    use crate::models::motion::{CONTACT_SECONDS, CombatPose::*, FIRE_SECONDS};

    #[test]
    fn patrols_have_distinct_builds_and_breathing_cycles() {
        let profiles = Crew::ALL.map(|crew| AgentProfile::patrol(Some(crew)));
        for (i, profile) in profiles.iter().enumerate() {
            for other in profiles[..i].iter().chain([&AgentProfile::patrol(None)]) {
                assert_ne!(profile.tempo, other.tempo);
                assert_ne!(
                    (profile.height, profile.breadth),
                    (other.height, other.breadth)
                );
            }
        }
    }

    #[test]
    fn combat_blends_end_cleanly_and_the_support_leg_keeps_its_ground() {
        for pose in [Shot, Attack, Hit] {
            assert_eq!(pose.weight(0.), 0.);
            assert_eq!(pose.weight(pose.duration()), 0.);
            assert!(pose.weight(0.02) > pose.weight(pose.duration() - 0.02));
            assert_eq!(pose.weight(pose.duration() * 0.5), 1.);
        }
        for i in 0..=40 {
            let step = i as f32 / 40.;
            let (shift, back, front, bend) = super::weight_transfer(step);
            let toe = super::TOE;
            let rear = shift + back.transform_point(toe);
            let lead = shift + (front * bend).transform_point(toe);
            assert!(rear.y >= toe.y - 1e-6 && lead.y >= toe.y - 1e-6);
            if step >= 2. / 3. {
                assert!((rear.y - toe.y).abs() < 1e-6);
                assert!((rear.x - toe.x - 0.14).abs() < 1e-6);
            }
            if i == 40 || i == 0 {
                assert!((lead.y - toe.y).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn the_step_peaks_at_contact_and_the_jolt_follows_the_flash() {
        for pose in [Shot, Attack, Hit] {
            for t in [0., pose.duration()] {
                assert_eq!(effort(pose, t), (0., 0., 0.));
            }
        }
        assert_eq!(effort(Attack, CONTACT_SECONDS).2, 1.);
        assert_eq!(effort(Shot, FIRE_SECONDS).0, 0.);
        assert!(effort(Shot, FIRE_SECONDS + 0.05).0 > 0.09);
        assert!(effort(Hit, 0.06).0 > 0.2 && effort(Hit, 0.19).0 < 0.);
    }
}
#[cfg(test)]
mod build_tests {
    use super::{AgentProfile, Crew, GUNMEN};
    use sim::turn::UnitId;

    #[test]
    fn neighbouring_gunmen_differ_in_build_and_in_nothing_else() {
        for crew in Crew::ALL.map(Some).into_iter().chain([None]) {
            let of = |id| AgentProfile::for_gunman(UnitId(id), crew);
            for id in 0..40 {
                let p = of(id);
                for other in (id + 1)..id + GUNMEN.len() as u16 {
                    let o = of(other);
                    assert_ne!((p.height, p.breadth), (o.height, o.breadth));
                }
                // Within the range of the agents, so doors, hats and held guns still fit.
                assert!((0.945..=1.076).contains(&p.height));
                assert!((0.87..=1.08).contains(&p.breadth));
                let habits = |p: AgentProfile| [p.tempo, p.sway, p.pitch, p.glance, p.drive];
                assert_eq!(habits(p), habits(AgentProfile::patrol(crew)));
            }
        }
    }
}
