//! Presentation timing for a unit falling, recovering, or being defeated.

use crate::models::actors::has_creature_rig;
use bevy::prelude::*;
use sim::battle::UnitKind;

const FALL_SECONDS: f32 = 0.39;
const PRONE_HOLD: f32 = 0.16;
const RISE_SECONDS: f32 = 0.61;
const COLLAPSE_SECONDS: f32 = 0.46;
pub(crate) const DEFEAT_SECONDS: f32 = COLLAPSE_SECONDS + 0.27;

#[derive(Default)]
enum Phase {
    #[default]
    Standing,
    Falling(f32),
    Prone(f32),
    Rising(f32),
}

#[derive(Clone, Copy, Default)]
struct Pose {
    roll: f32,
    pitch: f32,
    drop: f32,
    brace: f32,
    limp: f32,
}

#[derive(Component, Default)]
pub struct UnitFall {
    pub(crate) squad: bool,
    pub(crate) kind: UnitKind,
    pub(crate) passenger: Option<super::motion::passenger::Drape>,
    phase: Phase,
    pose: Pose,
    defeat_start: Option<Pose>,
}

impl UnitFall {
    pub(crate) fn new(kind: UnitKind, squad: bool) -> Self {
        Self {
            kind,
            squad,
            ..default()
        }
    }

    pub(crate) fn is_occupied(&self) -> bool {
        !matches!(self.phase, Phase::Standing)
    }

    pub(crate) fn advance(&mut self, delta: f32, knocked_down: bool, new_fall: bool) {
        self.passenger = None;
        if (knocked_down || new_fall) && matches!(self.phase, Phase::Standing | Phase::Rising(_)) {
            // Keep a unit that falls again during recovery partway to the ground.
            self.phase = Phase::Falling(self.pose.brace * FALL_SECONDS);
        }
        self.phase = match self.phase {
            Phase::Falling(elapsed) if elapsed + delta >= FALL_SECONDS => Phase::Prone(0.),
            Phase::Falling(elapsed) => Phase::Falling(elapsed + delta),
            Phase::Prone(elapsed) if !knocked_down && elapsed >= PRONE_HOLD => Phase::Rising(0.),
            Phase::Prone(elapsed) => Phase::Prone(elapsed + delta),
            Phase::Rising(elapsed) if elapsed + delta >= RISE_SECONDS => Phase::Standing,
            Phase::Rising(elapsed) => Phase::Rising(elapsed + delta),
            Phase::Standing => Phase::Standing,
        };

        let (lean, brace, push) = match self.phase {
            Phase::Standing => (0., 0., 0.),
            Phase::Falling(elapsed) => {
                let progress = elapsed / FALL_SECONDS;
                (settle(progress), smooth(progress * 1.65), 0.)
            }
            Phase::Prone(_) => (1., 1., 0.),
            Phase::Rising(elapsed) => {
                let progress = elapsed / RISE_SECONDS;
                let weight_on_hand =
                    smooth(progress / 0.32) * (1. - smooth((progress - 0.32) / 0.68));
                (
                    1. - smooth(progress / 0.78),
                    1. - smooth((progress - 0.40) / 0.60),
                    weight_on_hand,
                )
            }
        };
        self.pose = Pose {
            roll: 1.38 * lean,
            pitch: 0.09 * lean + 0.60 * push,
            drop: 0.19 * lean + 0.067 * brace + 0.044 * push,
            brace,
            limp: 0.,
        };
    }

    pub(crate) fn collapse(&mut self, elapsed: f32) {
        self.passenger = None;
        let start = *self.defeat_start.get_or_insert(self.pose);
        let progress = smooth(elapsed / COLLAPSE_SECONDS);
        // The creature rigs collapse at their own joints, keeping
        // the footprint upright so the knees can fold toward the floor.
        if has_creature_rig(self.kind) || self.kind == UnitKind::Murmuration {
            self.pose = Pose {
                limp: progress,
                ..Pose::default()
            };
            return;
        }
        let end_roll = if start.roll > 0.2 { 1.48 } else { -1.48 };
        self.pose = Pose {
            roll: start.roll
                + (end_roll - start.roll)
                    * if self.kind == UnitKind::Standard {
                        settle(elapsed / COLLAPSE_SECONDS)
                    } else {
                        progress
                    },
            pitch: start.pitch * (1. - progress) - 0.14 * progress,
            drop: start.drop + (0.275 - start.drop) * progress,
            brace: start.brace * (1. - progress),
            limp: progress,
        };
    }

    pub(crate) fn weights(&self) -> [f32; 2] {
        [self.pose.brace, self.pose.limp]
    }

    pub(crate) fn heading(&self, rotation: Quat) -> f32 {
        if let Some(drape) = self.passenger {
            return drape.heading;
        }
        let upright = if matches!(self.kind, UnitKind::Silt | UnitKind::Murmuration) {
            rotation
        } else {
            rotation * self.tilt().inverse()
        };
        let facing = upright * Vec3::Z;
        facing.x.atan2(facing.z)
    }

    fn tilt(&self) -> Quat {
        Quat::from_euler(EulerRot::ZXY, self.pose.roll, self.pose.pitch, 0.)
    }

    pub(crate) fn transform(&self, centre: Vec3, yaw: f32) -> Transform {
        let pose = self.pose;
        let heading = Quat::from_rotation_y(yaw);
        // The birds drop one by one, and the tile they circle stays level.
        if self.kind == UnitKind::Murmuration {
            return Transform::from_translation(centre).with_rotation(heading);
        }
        if self.kind == UnitKind::Silt {
            // Its low body is authored around a pivot below the unit centre.
            let amount = (pose.brace + pose.limp).min(1.);
            let pivot = Vec3::new(0., -0.35, 0.);
            let scale = Vec3::new(1. + 0.20 * amount, 1. - 0.65 * amount, 1. - 0.20 * amount);
            return Transform::from_translation(centre + pivot - scale * pivot)
                .with_rotation(heading)
                .with_scale(scale);
        }
        let tilt = self.tilt();
        let drop = if self.kind == UnitKind::Standard && pose.brace + pose.limp > 0. {
            // The soles and shoulder pads provide support as the rig rolls. Use
            // their locations in the authored poses to keep the rise grounded.
            let left = Vec3::new(-0.052, -0.394, 0.030)
                + Vec3::new(-0.035, 0.030, 0.055) * pose.brace
                + Vec3::new(-0.062, 0.006, 0.016) * pose.limp;
            let right = Vec3::new(0.052, -0.394, 0.030)
                + Vec3::new(0.017, 0.035, -0.086) * pose.brace
                + Vec3::new(0.042, 0.027, 0.030) * pose.limp;
            let shoulder_height = 0.23 - 0.071 * pose.brace - 0.045 * pose.limp;
            let lowest = [
                left,
                right,
                Vec3::new(-0.146, shoulder_height, 0.),
                Vec3::new(0.146, shoulder_height, 0.),
            ]
            .into_iter()
            .map(|point| (tilt * point).y)
            .fold(0., f32::min);
            0.394 + lowest
        } else {
            pose.drop
        };
        let sideways = Vec3::X * (0.11 * pose.roll.sin());
        Transform::from_translation(centre + heading * sideways - Vec3::Y * drop)
            .with_rotation(heading * tilt)
    }
}

pub(crate) fn smooth(progress: f32) -> f32 {
    let t = progress.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Knees soften first, then the shoulder takes the weight and settles once.
fn settle(t: f32) -> f32 {
    let landing = smooth((t - 0.12) / 0.73);
    landing + 0.044 * landing * (1. - smooth((t - 0.85) / 0.15))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_shoulder_lands_before_the_body_settles() {
        assert_eq!(super::settle(0.), 0.);
        assert!(super::settle(0.85) > 1.);
        assert_eq!(super::settle(1.), 1.);
    }
}
