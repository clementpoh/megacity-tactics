//! Rigid Sculta parts in the same bind space. Solve each elbow or knee
//! between a moving socket and a planted foot. +Z points forward.
mod vatborn;
use super::action::{Action, Turn};
use super::*;
use crate::models::fall::smooth;
use std::f32::consts::TAU;

const LIMBS: [&str; 4] = ["front_l", "front_r", "back_l", "back_r"];

#[derive(Component)]
pub(in crate::battle_view) struct Rig {
    torso: Entity,
    turn: Turn,
    windup: f32,
    cage: Option<Entity>,
    head: Entity,
    limbs: [[Entity; 3]; 4],
}

impl Rig {
    pub(super) fn bind(parts: &HashMap<&str, Entity>) -> Option<Self> {
        let mut limbs = [[Entity::PLACEHOLDER; 3]; 4];
        for (leg, name) in limbs.iter_mut().zip(LIMBS) {
            *leg = [
                *parts.get(name)?,
                *parts.get(format!("{name}_lower").as_str())?,
                *parts.get(format!("{name}_foot").as_str())?,
            ];
        }
        Some(Self {
            torso: *parts.get("torso")?,
            turn: Turn::default(),
            windup: 0.,
            cage: parts.get("cage").copied(),
            head: *parts.get("head")?,
            limbs,
        })
    }
}

struct Leg {
    socket: Vec3,
    knee: Vec3,
    ankle: Vec3,
}

impl Leg {
    fn bind_pose(actor: Actor, fore: bool, side: f32) -> Self {
        let point = |x, y, z| Vec3::new(side * x, y, if fore { z } else { -z });
        // The Stoker's short inner link follows the keel. The outer
        // arch then flexes from its low hinge to the base of the spike.
        match (actor, fore) {
            (Actor::Bulwark, true) => Self {
                socket: point(0.29, 0.205, 0.16),
                knee: point(0.374, -0.012, 0.124),
                ankle: point(0.32, -0.26, 0.348),
            },
            (Actor::Bulwark, false) => Self {
                socket: point(0.21, 0.145, 0.365),
                knee: point(0.267, -0.116, 0.282),
                ankle: point(0.268, -0.337, 0.424),
            },
            // The shovels reach forward and the short hind legs push.
            (Actor::Borer, true) => Self {
                socket: point(0.235, -0.06, 0.145),
                knee: point(0.375, 0.055, 0.265),
                ankle: point(0.347, -0.24, 0.42),
            },
            (Actor::Borer, false) => Self {
                socket: point(0.175, -0.13, 0.225),
                knee: point(0.33, -0.025, 0.315),
                ankle: point(0.352, -0.295, 0.385),
            },
            (Actor::Husk | Actor::HuskShell, true) => Self {
                socket: point(0.110, 0.075, 0.175),
                knee: point(0.142, -0.105, 0.110),
                ankle: point(0.150, -0.33, 0.190),
            },
            (Actor::Husk | Actor::HuskShell, false) => Self {
                socket: point(0.100, 0.070, 0.250),
                knee: point(0.145, -0.103, 0.213),
                ankle: point(0.150, -0.33, 0.290),
            },
            _ => Self {
                socket: point(0.309, -0.12, 0.277),
                knee: point(0.433, 0.113, 0.354),
                ankle: point(0.531, -0.227, 0.417),
            },
        }
    }

    fn solve(&self, torso: Transform, step: Vec3) -> [Transform; 3] {
        let socket = torso.transform_point(self.socket);
        let ankle = self.ankle + step;
        let upper = self.knee - self.socket;
        let lower = self.ankle - self.knee;
        let span = ankle - socket;
        let axis = span.normalize();
        // Transport the original bend plane with the leg. A fixed pole
        // would flip the crawler's high knees as the foot passes beneath.
        let rest = (self.ankle - self.socket).normalize();
        let pole =
            Quat::from_rotation_arc(rest, axis) * upper.reject_from_normalized(rest).normalize();
        let along = (upper.length_squared() - lower.length_squared() + span.length_squared())
            / (2. * span.length());
        let outward = (upper.length_squared() - along * along).max(0.).sqrt();
        let knee = socket + axis * along + pole * outward;
        let align = |from, to, bone: Vec3, direction: Vec3| {
            let rot = Quat::from_rotation_arc(bone.normalize(), direction.normalize());
            Transform::from_rotation(rot).with_translation(to - rot * from)
        };
        [
            align(self.socket, socket, upper, knee - socket),
            align(self.ankle, ankle, lower, ankle - knee),
            Transform::from_translation(step),
        ]
    }
}

// On the support half of the cycle, the foot travels back by exactly
// the distance the marker advances. The other diagonal clears the floor.
fn footstep(phase: f32, stride: f32, height: f32) -> Vec3 {
    let t = (phase + 0.25).fract();
    let swing = (2. * t - 1.).max(0.);
    let travel = 0.25 - t + smooth(swing);
    Vec3::new(
        0.,
        height * (4. * swing * (1. - swing)).powi(2),
        travel * stride,
    )
}

// Breath, yaw and head cant. The shell has no breath or searching gaze.
// Give it a loose hinge that catches twice per cycle as the weight falls.
fn manner(actor: Actor, t: f32) -> (f32, f32, f32) {
    match actor {
        Actor::Bulwark => (
            (2.1 * t).sin(),
            0.066 * (1.18 * t).sin(),
            0.025 * (1.18 * t - 0.6).sin(),
        ),
        Actor::Borer => (
            (3.1 * t).sin(),
            0.064 * (2.6 * t).sin(),
            0.21 * (4.1 * t).sin().powi(3),
        ),
        Actor::Husk => (
            (5.4 * t).sin(),
            0.29 * (2.4 * t).sin().powi(5),
            -0.19 * (2.4 * t - 0.48).sin().powi(7),
        ),
        Actor::HuskShell => (0., 0., 0.09 + 0.12 * (2.6 * t).sin().powi(6)),
        // Stoker opens its cage quickly and lets the pressure fall away.
        Actor::Stoker => {
            let phase = 4.2 * t;
            (
                (phase - 0.37 * (phase * 2.).sin()).sin(),
                0.10 * (2.9 * t).sin().powi(5),
                0.,
            )
        }
        _ => (0., 0., 0.),
    }
}

pub(in crate::battle_view) fn stride(
    time: Res<Time>,
    playback: Res<CombatPlayback>,
    sim: Res<BattleSim>,
    mut rigs: Query<(
        &mut Rig,
        &ActorLook,
        &UnitMarker,
        &WalkMotion,
        &UnitFall,
        &Transform,
    )>,
    mut parts: Query<&mut Transform, Without<Rig>>,
) {
    for (mut rig, actor, marker, walk, fall, root) in &mut rigs {
        rig.turn.follow(root.rotation, time.delta_secs());
        let mut set = |id, pose| {
            if let Ok(mut transform) = parts.get_mut(id) {
                *transform = pose;
            }
        };
        if actor.0 == Actor::Vatborn {
            let warned = sim
                .battle()
                .and_then(|b| b.unit(marker.0))
                .and_then(|u| u.haymaker_target())
                .is_some();
            let target =
                if warned && walk.segment().is_none() && playback.melee_phase(marker.0).is_none() {
                    1.
                } else {
                    0.
                };
            let step = time.delta_secs() * 3.5;
            rig.windup += (target - rig.windup).clamp(-step, step);
            rig.vatborn(
                walk,
                &playback,
                marker.0,
                time.elapsed_secs(),
                fall.weights()[1],
                set,
            );
            continue;
        }
        let heavy = actor.0 == Actor::Bulwark;
        let alive = 1. - fall.weights().into_iter().sum::<f32>();
        let t = time.elapsed_secs() + f32::from(marker.0.0);
        let (breathing, scan, tilt) = manner(actor.0, t);
        let breath = alive * breathing;
        let (progress, distance) = walk.step_progress();
        let cycles = if heavy { 1. } else { 2. };
        let phase = progress * cycles;
        let weight = smooth(progress.min(1. - progress) * 9.) * alive;
        let sway = (TAU * phase).sin() * weight;
        let land = sway * sway;
        // Sink between the planted feet as the limbs reach full extension.
        // This keeps both the leading wrist and trailing heel in reach.
        let sink = if heavy {
            0.025 * weight + 0.041 * land
        } else {
            0.018 * land
        };
        let action = Action::sample(&playback, marker.0, heavy, fall.weights()[1]);
        let lean = rig.turn.lean * alive;
        // Drop onto the loaded knuckle, or rock lightly between pointed feet.
        let (roll, heave) = if heavy { (0.05, 0.012) } else { (0.035, 0.006) };
        let torso = Transform::from_translation(
            Vec3::new(
                -0.32 * roll * sway,
                heave * breath - sink - 0.026 * lean.abs(),
                0.,
            ) + action.shift,
        )
        .with_rotation(Quat::from_euler(
            EulerRot::ZXY,
            roll * sway + action.roll - 0.044 * lean,
            0.03 * land + action.pitch,
            0.04 * sway + action.yaw,
        ));
        set(rig.torso, torso);
        if let Some(cage) = rig.cage {
            let expansion = action.spread + 0.042 * breath;
            let scale = Vec3::new(1. + expansion, 1. + 0.68 * expansion, 1.);
            let hinge = Vec3::Y * 0.07;
            set(
                cage,
                Transform::from_scale(scale).with_translation(hinge - scale * hinge),
            );
        }
        let neck = if heavy {
            Vec3::new(0., 0.26, 0.19)
        } else if actor.0 == Actor::Borer {
            Vec3::new(0., -0.05, 0.24)
        } else if matches!(actor.0, Actor::Husk | Actor::HuskShell) {
            Vec3::new(0., 0.11, 0.21)
        } else {
            Vec3::new(0., 0.08, 0.28)
        };
        let nod = Quat::from_euler(
            EulerRot::YXZ,
            scan * alive + 0.18 * lean,
            0.055 * land - 0.036 * breath + action.nod,
            tilt * alive * (1. - weight) - 0.5 * roll * sway,
        );
        set(
            rig.head,
            Transform::from_rotation(nod)
                .with_translation(neck - nod * neck + Vec3::Z * action.reach),
        );
        let scale = root.scale.x;
        for (index, joints) in rig.limbs.iter().enumerate() {
            let fore = index < 2;
            let left = index % 2 == 0;
            let leg = Leg::bind_pose(actor.0, fore, if left { -1. } else { 1. });
            let shift = if fore == left { 0. } else { 0.5 };
            let mut step = footstep(
                phase + shift,
                distance / (cycles * scale),
                if heavy { 0.088 } else { 0.11 },
            );
            step.y *= weight;
            if walk.segment().is_none() {
                step.y += rig.turn.lift(if shift == 0. { 1. } else { -1. }) * alive;
            }
            step.x -= if left { -action.tuck } else { action.tuck };
            if fore {
                step.z += action.step - 0.48 * action.tuck;
                if !heavy || left {
                    step.y += action.kick;
                }
            } else {
                step.z += 0.48 * action.tuck;
            }
            for (&id, pose) in joints.iter().zip(leg.solve(torso, step)) {
                set(id, pose);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_cants_without_breathing_or_searching() {
        let mut saw_tilt = false;
        let mut saw_glance = false;
        for frame in 0..240 {
            let t = frame as f32 / 60.;
            let (breath, scan, tilt) = manner(Actor::HuskShell, t);
            assert_eq!((breath, scan), (0., 0.));
            saw_tilt |= tilt > 0.2;
            let (breath, scan, _) = manner(Actor::Husk, t);
            saw_glance |= scan.abs() > 0.25 && breath.abs() > 0.25;
        }
        assert!(saw_tilt && saw_glance);
    }
}
