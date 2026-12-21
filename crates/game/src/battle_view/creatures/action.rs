//! Pose offsets on top of the planted gait, timed from combat playback.
use super::*;
use crate::models::fall::smooth;
use std::f32::consts::{PI, TAU};

#[derive(Default)]
pub(super) struct Action {
    pub shift: Vec3,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
    pub nod: f32,
    pub reach: f32,
    pub spread: f32,
    pub tuck: f32,
    pub kick: f32,
    pub step: f32,
}

impl Action {
    pub fn sample(playback: &CombatPlayback, id: UnitId, heavy: bool, death: f32) -> Self {
        let mut pose = Self::default();
        if let Some(phase) = playback.melee_phase(id) {
            // Both meet the existing contact marker at 46%. The Bulwark
            // loads one shoulder. The Stoker draws back, then snaps forward.
            let breach = playback.breaching(id);
            let windup = if heavy { 0.23 } else { 0.31 };
            let drive = smooth((phase - windup) / (0.46 - windup));
            let load = smooth(phase / windup) * (1. - drive);
            let hit = drive * (1. - smooth((phase - 0.50) / 0.50));
            let force = if breach { 1.25 } else { 1. };
            let ram = hit * force;
            if heavy {
                pose.shift = Vec3::new(
                    0.06 * load - 0.045 * hit,
                    -0.075 * load - 0.052 * ram,
                    0.15 * ram - 0.069 * load,
                );
                pose.roll = 0.17 * (load - hit);
                pose.yaw = 0.22 * (hit - load);
                pose.nod = 0.24 * load + if breach { 0.26 } else { -0.12 } * hit;
                pose.step = 0.10 * ram;
            } else {
                pose.shift = Vec3::new(0., 0.046 * load - 0.046 * hit, 0.185 * ram - 0.07 * load);
                pose.pitch = -0.14 * load + 0.13 * ram;
                pose.nod = 0.28 * hit - 0.18 * load;
                pose.spread = 0.08 * load;
                pose.step = 0.145 * ram;
            }
            pose.reach = 0.056 * ram;
            pose.kick = (PI * phase).sin() * 0.08;
        }
        if let Some((t, blocked)) = playback.impact(id) {
            let jolt = smooth(t / 0.16) * (1. - smooth((t - 0.16) / 0.84));
            if blocked {
                // Brace behind the crown, absorb contact and rebound in place.
                pose.shift = Vec3::new(0., -0.054 * jolt, -0.038 * jolt);
                pose.nod = 0.20 * jolt + 0.065 * (TAU * t).sin() * (1. - t);
            } else {
                pose.roll = if heavy { -0.17 } else { 0.21 } * jolt;
                pose.nod = -0.26 * jolt;
                pose.shift = Vec3::new(0.038 * jolt, -0.057 * jolt, -0.082 * jolt);
                if !heavy {
                    pose.kick = 0.13 * jolt;
                    pose.tuck = 0.07 * jolt;
                    pose.spread = -0.10 * jolt;
                }
            }
        }
        if let Some(t) = playback.vent_phase(id) {
            // Expand before the steam obscures the body, then exhale.
            let inhale = smooth(t / 0.44) * (1. - smooth((t - 0.51) / 0.45));
            pose.spread = 0.21 * inhale;
            pose.shift.y = 0.053 * inhale;
            pose.nod = -0.27 * inhale;
        }
        if death > 0. {
            let buckle = smooth(death / 0.65);
            let settle = smooth((death - 0.35) / 0.65);
            if heavy {
                // The front gives way before the haunches. The crown tips
                // down and the knuckles slide out as the chest hits the floor.
                pose.shift.y -= 0.17 * buckle + 0.11 * settle;
                pose.pitch += 0.28 * buckle - 0.18 * settle;
                pose.nod += 0.37 * buckle;
                pose.roll -= 0.12 * settle;
                pose.step = 0.12 * buckle;
            } else {
                pose.shift.y -= 0.21 * death;
                pose.nod += 0.17 * death;
                pose.spread -= 0.19 * settle;
                pose.tuck = 0.17 * buckle;
            }
            pose.kick *= 1. - death;
        }
        pose
    }
}

/// Let the head lead a pivot and lift alternating feet as the root turns.
#[derive(Default)]
pub(super) struct Turn {
    heading: Option<f32>,
    phase: f32,
    pub lean: f32,
}

impl Turn {
    pub fn follow(&mut self, rotation: Quat, dt: f32) {
        let front = rotation * Vec3::Z;
        let heading = front.x.atan2(front.z);
        let previous = self.heading.replace(heading).unwrap_or(heading);
        let delta = heading - previous;
        let turn = delta.sin().atan2(delta.cos());
        self.phase = (self.phase + turn.abs() * 4.) % TAU;
        let speed = (turn / (dt.max(0.001) * 6.)).clamp(-1., 1.);
        self.lean += (speed - self.lean) * (1. - (-18. * dt).exp());
        if self.lean.abs() < 0.0001 {
            self.lean = 0.;
        }
    }

    pub fn lift(&self, diagonal: f32) -> f32 {
        (self.phase.sin() * diagonal).max(0.) * self.lean.abs() * 0.078
    }
}
