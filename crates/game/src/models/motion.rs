//! Presentation-only playback of grid steps. Logical positions still come from the battle.

use std::collections::VecDeque;

use bevy::animation::graph::{AnimationGraphHandle, AnimationNodeIndex};
use bevy::prelude::*;
use sim::grid::GridPos;
use sim::turn::UnitId;

use crate::battle_view::{UnitMarker, cell_centre};

const CRUISE_SPEED: f32 = 1. / 0.34;
const ACCELERATION: f32 = CRUISE_SPEED / 0.10;
const MAX_MOTION_STEP: f32 = 1. / 120.;
const ARRIVAL_EPSILON: f32 = 0.0001;
// The speed baked by walk_cycle() in art/bonedry/walk.bd, in world units per second.
const RIG_WALK_SPEED: f32 = 2.0;

const SKITTER_STEP: f32 = 0.22;
const SKITTER_HOLD: f32 = 0.035;
const SKITTER_DART: f32 = 0.13;

// Matches the clips in art/bonedry/combat.bd and BoneDry's swing contact marker.
const ATTACK_SECONDS: f32 = 0.38;
const CONTACT_SECONDS: f32 = 0.46 * ATTACK_SECONDS;
const HIT_SECONDS: f32 = 0.30;
// Matches the ranged clip in art/bonedry/ranged.bd and its trigger key at 44% of the clip.
const FIRE_SECONDS: f32 = 0.78;
const FIRE_TRIGGER_SECONDS: f32 = 0.44 * FIRE_SECONDS;

#[derive(Clone, Copy)]
pub(crate) struct CombatCue {
    pub(crate) swing: Option<UnitId>,
    pub(crate) recoil: Option<UnitId>,
    /// A shot plays the ranged clip, and the target recoils at its trigger, not at the
    /// swing's contact (ADR 0023).
    pub(crate) shot: bool,
}

impl CombatCue {
    /// When the target's recoil starts, measured from the start of the cue.
    fn contact(self) -> f32 {
        match (self.swing, self.shot) {
            (None, _) => 0.,
            (Some(_), true) => FIRE_TRIGGER_SECONDS,
            (Some(_), false) => CONTACT_SECONDS,
        }
    }

    /// How long the attacker's own pose lasts.
    fn action(self) -> f32 {
        if self.shot {
            FIRE_SECONDS
        } else {
            ATTACK_SECONDS
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct CombatPlayback {
    pub(crate) generation: u64,
    pub(crate) pending: VecDeque<CombatCue>,
    current: Option<(CombatCue, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CombatPose {
    Attack,
    Fire,
    Hit,
}

impl CombatPose {
    fn duration(self) -> f32 {
        match self {
            Self::Attack => ATTACK_SECONDS,
            Self::Fire => FIRE_SECONDS,
            Self::Hit => HIT_SECONDS,
        }
    }

    fn weight(self, time: f32) -> f32 {
        (time.min(self.duration() - time) / 0.045).clamp(0., 1.)
    }
}

impl CombatPlayback {
    pub(crate) fn advance(&mut self, delta: f32, walking: impl Fn(UnitId) -> bool) {
        if let Some((cue, elapsed)) = &mut self.current {
            *elapsed += delta;
            let duration = match (cue.swing, cue.recoil) {
                (Some(_), Some(_)) => (cue.contact() + HIT_SECONDS).max(cue.action()),
                (Some(_), None) => cue.action(),
                (None, _) => HIT_SECONDS,
            };
            if *elapsed < duration {
                return;
            }
            self.current = None;
        }
        // A swing waits for the unit to finish its displayed walk into reach.
        if self
            .pending
            .front()
            .is_some_and(|cue| !cue.swing.is_some_and(walking))
        {
            self.current = self.pending.pop_front().map(|cue| (cue, 0.));
        }
    }

    fn pose(&self, unit: UnitId) -> Option<(CombatPose, f32)> {
        let (cue, elapsed) = self.current?;
        if cue.swing == Some(unit) && elapsed < cue.action() {
            let pose = if cue.shot {
                CombatPose::Fire
            } else {
                CombatPose::Attack
            };
            return Some((pose, elapsed));
        }
        let hit_time = elapsed - cue.contact();
        (cue.recoil == Some(unit) && (0. ..HIT_SECONDS).contains(&hit_time))
            .then_some((CombatPose::Hit, hit_time))
    }
}

#[derive(Component)]
pub struct WalkMotion {
    pub(crate) generation: u64,
    origin: GridPos,
    steps: VecDeque<GridPos>,
    segment_distance: f32,
    distance_walked: f32,
    speed: f32,
    skitter_elapsed: f32,
    skitter_heading: Option<f32>,
}

pub(crate) struct Locomotion {
    pub(crate) graph: Handle<AnimationGraph>,
    pub(crate) idle: AnimationNodeIndex,
    pub(crate) walk: AnimationNodeIndex,
    pub(crate) combat: Option<[AnimationNodeIndex; 2]>,
    /// The ranged clip, if the model has one. Without it a shot plays the melee swing.
    pub(crate) fire: Option<AnimationNodeIndex>,
}

#[derive(Component)]
pub(crate) struct FigurePlayer {
    figure: Entity,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    combat: Option<[AnimationNodeIndex; 2]>,
    fire: Option<AnimationNodeIndex>,
}

impl Locomotion {
    pub(crate) fn attach(&self, figure: Entity, player: Entity, commands: &mut Commands) {
        commands.entity(player).insert((
            AnimationGraphHandle(self.graph.clone()),
            FigurePlayer {
                figure,
                idle: self.idle,
                walk: self.walk,
                combat: self.combat,
                fire: self.fire,
            },
        ));
    }
}

pub(crate) fn play_locomotion(
    motions: Query<&WalkMotion>,
    units: Query<&UnitMarker>,
    combat: Res<CombatPlayback>,
    mut players: Query<(&mut AnimationPlayer, &FigurePlayer)>,
) {
    for (mut player, figure) in &mut players {
        let Ok(walk) = motions.get(figure.figure) else {
            continue;
        };
        let mut locomotion_weight = 1.;
        if let Some([attack, hit]) = figure.combat {
            let action = units
                .get(figure.figure)
                .ok()
                .and_then(|unit| combat.pose(unit.0));
            // A shot plays the ranged clip when the model has one, and the swing otherwise.
            let fire = figure.fire.unwrap_or(attack);
            let action = action.map(|(kind, t)| match (kind, figure.fire) {
                (CombatPose::Fire, None) => (CombatPose::Attack, t.min(ATTACK_SECONDS)),
                other => (other.0, t),
            });
            let poses = [
                (CombatPose::Attack, attack),
                (CombatPose::Fire, fire),
                (CombatPose::Hit, hit),
            ];
            for (pose, index) in poses {
                if pose == CombatPose::Fire && figure.fire.is_none() {
                    continue;
                }
                if let Some((kind, elapsed)) = action
                    && kind == pose
                {
                    let weight = kind.weight(elapsed);
                    player
                        .play(index)
                        .set_speed(0.)
                        .set_seek_time(elapsed)
                        .set_weight(weight);
                    locomotion_weight = 1. - weight;
                } else {
                    player.stop(index);
                }
            }
        }
        let blend = (walk.speed / (0.75 * CRUISE_SPEED)).min(1.);
        let weight = blend * blend * (3. - 2. * blend);
        player
            .play(figure.idle)
            .repeat()
            .set_weight((1. - weight) * locomotion_weight);
        // The baked gait moves at RIG_WALK_SPEED. Advancing it by distance keeps
        // the foot motion in step with the body during acceleration and braking.
        player
            .play(figure.walk)
            .repeat()
            .set_speed(0.)
            .set_seek_time(walk.distance_walked / RIG_WALK_SPEED)
            .set_weight(weight * locomotion_weight);
    }
}

impl WalkMotion {
    pub(crate) fn at(cell: GridPos, generation: u64) -> Self {
        Self {
            generation,
            origin: cell,
            steps: VecDeque::new(),
            segment_distance: 0.,
            distance_walked: 0.,
            speed: 0.,
            skitter_elapsed: 0.,
            skitter_heading: None,
        }
    }

    pub(crate) fn push(&mut self, cell: GridPos) {
        if self.steps.back().copied().unwrap_or(self.origin) != cell {
            self.steps.push_back(cell);
        }
    }

    pub(crate) fn segment(&self) -> Option<[GridPos; 2]> {
        Some([self.origin, *self.steps.front()?])
    }

    pub(crate) fn advance(&mut self, mut delta: f32) {
        let Some(&destination) = self.steps.back() else {
            return;
        };
        let mut previous = self.origin;
        let mut remaining = -self.segment_distance;
        for &step in &self.steps {
            remaining += cell_centre(previous).distance(cell_centre(step));
            previous = step;
        }

        // Brake for the end of the queued route, so passing a tile boundary at
        // cruising speed or appending another step does not restart the gait.
        let mut distance = 0.;
        while delta > 0. {
            let dt = delta.min(MAX_MOTION_STEP);
            delta -= dt;
            let target = CRUISE_SPEED.min((2. * ACCELERATION * (remaining - distance)).sqrt());
            let change = ACCELERATION * dt;
            let next_speed = self.speed + (target - self.speed).clamp(-change, change);
            distance += (self.speed + next_speed) * 0.5 * dt;
            self.speed = next_speed;
            if remaining - distance <= ARRIVAL_EPSILON {
                *self = Self::at(destination, self.generation);
                return;
            }
        }
        self.distance_walked += distance;
        self.segment_distance += distance;
        while let Some(&next) = self.steps.front() {
            let segment_length = cell_centre(self.origin).distance(cell_centre(next));
            if self.segment_distance < segment_length {
                break;
            }
            self.origin = next;
            self.steps.pop_front();
            self.segment_distance -= segment_length;
        }
    }

    pub(crate) fn translation(&self) -> Vec3 {
        let origin = cell_centre(self.origin);
        self.steps.front().map_or(origin, |&next| {
            let next = cell_centre(next);
            origin.lerp(next, self.segment_distance / origin.distance(next))
        })
    }

    /// Silt move in isolated bursts, with a short hold on either side of each dart.
    pub(crate) fn advance_skitter(&mut self, delta: f32) {
        self.skitter_elapsed += delta;
        while let Some(&next) = self.steps.front() {
            self.skitter_heading = self.yaw();
            if self.skitter_elapsed < SKITTER_STEP {
                let t = ((self.skitter_elapsed - SKITTER_HOLD) / SKITTER_DART).clamp(0., 1.);
                let distance = cell_centre(self.origin).distance(cell_centre(next));
                self.segment_distance = distance * t * t * (3. - 2. * t);
                return;
            }
            self.skitter_elapsed -= SKITTER_STEP;
            self.origin = next;
            self.steps.pop_front();
        }
        self.segment_distance = 0.;
        self.skitter_elapsed = 0.;
    }

    pub(crate) fn skitter_phase(&self) -> Option<f32> {
        self.steps
            .front()
            .map(|_| self.skitter_elapsed / SKITTER_STEP)
    }

    pub(crate) fn yaw(&self) -> Option<f32> {
        self.steps
            .front()
            .and_then(|&next| {
                let direction = cell_centre(next) - cell_centre(self.origin);
                (direction.x != 0. || direction.z != 0.).then(|| direction.x.atan2(direction.z))
            })
            .or(self.skitter_heading)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    fn playing(cue: CombatCue) -> CombatPlayback {
        let mut p = CombatPlayback::default();
        p.pending.push_back(cue);
        p.advance(0., |_| false);
        p
    }

    #[test]
    fn a_shot_plays_the_fire_pose_and_the_target_recoils_at_the_trigger() {
        let (shooter, target) = (UnitId(1), UnitId(2));
        let mut p = playing(CombatCue {
            swing: Some(shooter),
            recoil: Some(target),
            shot: true,
        });
        assert!(matches!(p.pose(shooter), Some((CombatPose::Fire, _))));
        assert_eq!(p.pose(target), None, "no recoil before the trigger");
        p.advance(FIRE_TRIGGER_SECONDS + 0.01, |_| false);
        assert!(
            matches!(p.pose(target), Some((CombatPose::Hit, _))),
            "recoil after the trigger"
        );
    }

    #[test]
    fn a_melee_cue_still_plays_the_swing() {
        let p = playing(CombatCue {
            swing: Some(UnitId(1)),
            recoil: Some(UnitId(2)),
            shot: false,
        });
        assert!(matches!(p.pose(UnitId(1)), Some((CombatPose::Attack, _))));
    }

    #[test]
    fn a_shot_cue_lasts_until_the_recoil_and_the_shooters_clip_have_both_finished() {
        // The ranged clip (0.78 s) outlasts trigger plus recoil (about 0.64 s), so the cue runs
        // to the end of the clip: the shooter finishes its follow-through before the next cue.
        let end = (FIRE_TRIGGER_SECONDS + HIT_SECONDS).max(FIRE_SECONDS);
        let mut p = playing(CombatCue {
            swing: Some(UnitId(1)),
            recoil: Some(UnitId(2)),
            shot: true,
        });
        p.advance(end - 0.01, |_| false);
        assert!(
            p.current.is_some(),
            "the cue is still running just before its end"
        );
        p.advance(0.02, |_| false);
        assert!(p.current.is_none(), "the cue ends once both have finished");
    }

    #[test]
    fn a_walk_eases_at_the_route_ends_and_carries_speed_through_a_tile() {
        let mut walk = WalkMotion::at(at(1, 1), 0);
        walk.push(at(2, 1));
        walk.push(at(2, 2));
        walk.advance(0.05);
        assert!(walk.translation().x > 1.5 && walk.translation().x < 1.6);
        assert!(walk.speed < CRUISE_SPEED);

        walk.advance(0.37);
        assert_eq!(walk.segment(), Some([at(2, 1), at(2, 2)]));
        assert!((walk.speed - CRUISE_SPEED).abs() < 0.001);
        assert_eq!(walk.yaw(), Some(0.));

        walk.advance(0.32);
        assert!(walk.translation().z > 2.4 && walk.translation().z < 2.5);
        assert!(walk.speed < CRUISE_SPEED);
        walk.advance(0.10);
        assert!(walk.segment().is_none());
        assert_eq!(walk.speed, 0.);
        assert_eq!(walk.translation(), cell_centre(at(2, 2)));
    }
}
