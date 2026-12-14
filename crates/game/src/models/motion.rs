//! Presentation-only playback of grid steps. Logical positions still come from the battle.

use std::collections::VecDeque;
use std::time::Duration;

use bevy::animation::graph::{AnimationGraphHandle, AnimationNodeIndex};
use bevy::animation::transition::AnimationTransitions;
use bevy::prelude::*;
use sim::grid::GridPos;

use crate::battle_view::cell_centre;

const SECONDS_PER_TILE: f32 = 0.34;
// The speed baked by walk_cycle() in art/bonedry/walk.bd, in world units per second.
const RIG_WALK_SPEED: f32 = 2.0;

#[derive(Component)]
pub struct WalkMotion {
    pub(crate) generation: u64,
    origin: GridPos,
    steps: VecDeque<GridPos>,
    elapsed: f32,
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
    walking: bool,
}

impl Locomotion {
    pub(crate) fn attach(&self, figure: Entity, player: Entity, commands: &mut Commands) {
        commands.entity(player).insert((
            AnimationGraphHandle(self.graph.clone()),
            AnimationTransitions::new(),
            FigurePlayer {
                figure,
                idle: self.idle,
                walk: self.walk,
                walking: false,
            },
        ));
    }
}

pub(crate) fn play_locomotion(
    motions: Query<&WalkMotion>,
    mut players: Query<(
        &mut AnimationPlayer,
        &mut AnimationTransitions,
        &mut FigurePlayer,
    )>,
) {
    for (mut player, mut transitions, mut figure) in &mut players {
        let Ok(walk) = motions.get(figure.figure) else {
            continue;
        };
        let moving = walk.is_walking();
        let clip = if moving { figure.walk } else { figure.idle };
        if figure.walking != moving || !player.is_playing_animation(clip) {
            figure.walking = moving;
            let speed = if moving {
                (SECONDS_PER_TILE * RIG_WALK_SPEED).recip()
            } else {
                1.
            };
            transitions
                .play(&mut player, clip, Duration::from_millis(65))
                .repeat()
                .set_speed(speed);
        }
    }
}

impl WalkMotion {
    pub(crate) fn at(cell: GridPos, generation: u64) -> Self {
        Self {
            generation,
            origin: cell,
            steps: VecDeque::new(),
            elapsed: 0.,
        }
    }

    pub(crate) fn push(&mut self, cell: GridPos) {
        if self.steps.back().copied().unwrap_or(self.origin) != cell {
            self.steps.push_back(cell);
        }
    }

    pub(crate) fn is_walking(&self) -> bool {
        !self.steps.is_empty()
    }

    pub(crate) fn segment(&self) -> Option<[GridPos; 2]> {
        Some([self.origin, *self.steps.front()?])
    }

    pub(crate) fn advance(&mut self, delta: f32) {
        self.elapsed += delta;
        while let Some(&next) = self.steps.front() {
            let duration = self.duration(next);
            if self.elapsed < duration {
                return;
            }
            self.origin = next;
            self.steps.pop_front();
            self.elapsed -= duration;
        }
        // The next command starts a fresh step, even after a long pause.
        self.elapsed = 0.;
    }

    pub(crate) fn translation(&self) -> Vec3 {
        let origin = cell_centre(self.origin);
        self.steps.front().map_or(origin, |&next| {
            origin.lerp(cell_centre(next), self.elapsed / self.duration(next))
        })
    }

    pub(crate) fn yaw(&self) -> Option<f32> {
        let direction = cell_centre(*self.steps.front()?) - cell_centre(self.origin);
        (direction.x != 0. || direction.z != 0.).then(|| direction.x.atan2(direction.z))
    }

    fn duration(&self, next: GridPos) -> f32 {
        cell_centre(self.origin).distance(cell_centre(next)) * SECONDS_PER_TILE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    #[test]
    fn a_walk_follows_every_accepted_cell_and_then_stops() {
        let mut walk = WalkMotion::at(at(1, 1), 0);
        walk.push(at(2, 1));
        walk.push(at(2, 2));
        walk.advance(SECONDS_PER_TILE * 0.5);
        assert_eq!(walk.translation(), Vec3::new(2., 0.6, 1.5));
        walk.advance(SECONDS_PER_TILE);
        assert!(walk.translation().distance(Vec3::new(2.5, 0.6, 2.)) < 0.0001);
        assert_eq!(walk.yaw(), Some(0.));
        walk.advance(SECONDS_PER_TILE);
        assert!(!walk.is_walking());
        assert_eq!(walk.translation(), cell_centre(at(2, 2)));
    }
}
