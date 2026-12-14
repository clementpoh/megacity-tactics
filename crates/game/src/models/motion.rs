//! Presentation-only playback of grid steps. Logical positions still come from the battle.

use std::collections::VecDeque;

use bevy::animation::graph::{AnimationGraphHandle, AnimationNodeIndex};
use bevy::prelude::*;
use sim::grid::GridPos;

use crate::battle_view::cell_centre;

const CRUISE_SPEED: f32 = 1. / 0.34;
const ACCELERATION: f32 = CRUISE_SPEED / 0.10;
const MAX_MOTION_STEP: f32 = 1. / 120.;
const ARRIVAL_EPSILON: f32 = 0.0001;
// The speed baked by walk_cycle() in art/bonedry/walk.bd, in world units per second.
const RIG_WALK_SPEED: f32 = 2.0;

#[derive(Component)]
pub struct WalkMotion {
    pub(crate) generation: u64,
    origin: GridPos,
    steps: VecDeque<GridPos>,
    segment_distance: f32,
    distance_walked: f32,
    speed: f32,
}

pub(crate) struct Locomotion {
    pub(crate) graph: Handle<AnimationGraph>,
    pub(crate) idle: AnimationNodeIndex,
    pub(crate) walk: AnimationNodeIndex,
}

#[derive(Component)]
pub(crate) struct FigurePlayer {
    figure: Entity,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
}

impl Locomotion {
    pub(crate) fn attach(&self, figure: Entity, player: Entity, commands: &mut Commands) {
        commands.entity(player).insert((
            AnimationGraphHandle(self.graph.clone()),
            FigurePlayer {
                figure,
                idle: self.idle,
                walk: self.walk,
            },
        ));
    }
}

pub(crate) fn play_locomotion(
    motions: Query<&WalkMotion>,
    mut players: Query<(&mut AnimationPlayer, &FigurePlayer)>,
) {
    for (mut player, figure) in &mut players {
        let Ok(walk) = motions.get(figure.figure) else {
            continue;
        };
        let blend = (walk.speed / (0.75 * CRUISE_SPEED)).min(1.);
        let weight = blend * blend * (3. - 2. * blend);
        player.play(figure.idle).repeat().set_weight(1. - weight);
        // The baked gait moves at RIG_WALK_SPEED. Advancing it by distance keeps
        // the foot motion in step with the body during acceleration and braking.
        player
            .play(figure.walk)
            .repeat()
            .set_speed(0.)
            .set_seek_time(walk.distance_walked / RIG_WALK_SPEED)
            .set_weight(weight);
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

    pub(crate) fn yaw(&self) -> Option<f32> {
        let direction = cell_centre(*self.steps.front()?) - cell_centre(self.origin);
        (direction.x != 0. || direction.z != 0.).then(|| direction.x.atan2(direction.z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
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
