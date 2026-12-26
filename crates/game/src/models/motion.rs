//! Presentation-only playback of grid steps. Logical positions still come from the battle.

pub(crate) mod hands;
mod idle;
pub(crate) mod passenger;
pub(crate) use idle::Bystander;
mod stance;
pub(crate) use stance::{Stance, rig};

use std::collections::VecDeque;

use bevy::animation::graph::{AnimationGraphHandle, AnimationNodeIndex};
use bevy::prelude::*;
use sim::battle::UnitKind;
use sim::grid::{GridPos, PartKind};
use sim::turn::UnitId;

use super::fall::{DEFEAT_SECONDS, UnitFall};
use crate::{battle_view::UnitMarker, view::Storey};

const CRUISE_SPEED: f32 = 1. / 0.34;
const ACCELERATION: f32 = CRUISE_SPEED / 0.10;
const MAX_MOTION_STEP: f32 = 1. / 120.;
const ARRIVAL_EPSILON: f32 = 0.0001;
// The speed baked by walk_cycle() in art/bonedry/walk.bd, in world units per second.
const RIG_WALK_SPEED: f32 = 2.0;

const SKITTER_STEP: f32 = 0.22;
const SKITTER_HOLD: f32 = 0.035;
const SKITTER_DART: f32 = 0.13;
const WINDOW_STEP: f32 = 0.39;
const WINDOW_HOLD: f32 = 0.09;
const WINDOW_SURGE: f32 = 0.21;
const WITNESS_HOLD: f32 = 0.11;
const WITNESS_RECOIL: f32 = 0.42;
// Hold after the camera reaches the eye but before Bevy wraps the clip.
const CAMERA_HOLD_TIME: f32 = 0.32;

// Matches the clips in art/bonedry/combat.bd and BoneDry's swing contact marker.
const ATTACK_SECONDS: f32 = 0.38;
const CONTACT_SECONDS: f32 = 0.46 * ATTACK_SECONDS;
const HIT_SECONDS: f32 = 0.30;
// The raise, trigger and recovery keys in art/bonedry/ranged.bd and rig-figure.py.
const SHOT_SECONDS: f32 = 0.78;
pub(crate) const FIRE_SECONDS: f32 = 0.44 * SHOT_SECONDS;
pub(crate) const SHOT_FLIGHT: f32 = 0.09;
const AIM_HOLD: f32 = FIRE_SECONDS - 0.04;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShotEnd {
    Unit(UnitKind),
    Cover(PartKind),
    Miss(UnitKind),
}

#[derive(Clone, Copy)]
pub(crate) struct ShotCue {
    pub(crate) sidearm: bool,
    pub(crate) wait_for: Option<UnitId>,
    pub(crate) from: GridPos,
    pub(crate) to: GridPos,
    pub(crate) end: ShotEnd,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CreatureAction {
    Strike,
    Fling {
        unit: UnitId,
        from: GridPos,
        to: GridPos,
        other: Option<UnitId>,
    },
    Breach,
    Vent(UnitId),
    Block,
}

const FLIGHT_SECONDS: f32 = 0.43;
const VENT_SECONDS: f32 = 0.68;

#[derive(Default)]
pub(crate) struct CombatCue {
    pub(crate) gesture: Option<hands::Gesture>,
    pub(crate) creature: Option<CreatureAction>,
    pub(crate) swing: Option<UnitId>,
    /// Victim and HP immediately before this impact.
    pub(crate) recoil: Option<(UnitId, u16)>,
    pub(crate) shot: Option<ShotCue>,
    pub(crate) defeated: Vec<UnitId>,
}

impl CombatCue {
    fn contact(&self) -> f32 {
        if matches!(self.creature, Some(CreatureAction::Vent(_))) {
            VENT_SECONDS * 0.56
        } else if self.shot.is_some() {
            FIRE_SECONDS + SHOT_FLIGHT
        } else if self.swing.is_some() {
            CONTACT_SECONDS
        } else {
            0.
        }
    }

    fn duration(&self) -> f32 {
        if let Some(g) = self.gesture {
            return g.seconds();
        }
        let strike = if matches!(self.creature, Some(CreatureAction::Vent(_))) {
            VENT_SECONDS
        } else if self.shot.is_some() {
            SHOT_SECONDS
        } else if self.swing.is_some() {
            ATTACK_SECONDS
        } else {
            0.
        };
        let aftermath = if !self.defeated.is_empty() {
            DEFEAT_SECONDS
        } else if matches!(self.creature, Some(CreatureAction::Fling { .. })) {
            FLIGHT_SECONDS + 0.13
        } else if self.recoil.is_some() {
            HIT_SECONDS
        } else {
            0.
        };
        strike.max(self.contact() + aftermath)
    }
}

#[derive(Resource, Default)]
pub struct CombatPlayback {
    pub(crate) generation: u64,
    pub(crate) pending: VecDeque<CombatCue>,
    pub(crate) fist_contact: bool,
    current: Option<(CombatCue, f32)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CombatPose {
    Attack,
    Shot,
    Hit,
}

impl CombatPose {
    fn duration(self) -> f32 {
        match self {
            Self::Attack => ATTACK_SECONDS,
            Self::Shot => SHOT_SECONDS,
            Self::Hit => HIT_SECONDS,
        }
    }

    fn weight(self, time: f32) -> f32 {
        // Let the reaction arrive quickly and take longer to return to breathing.
        let (enter, leave) = match self {
            Self::Hit => (0.036, 0.084),
            Self::Attack => (0.055, 0.079),
            Self::Shot => (0.080, 0.112),
        };
        let x = (time / enter)
            .min((self.duration() - time) / leave)
            .clamp(0., 1.);
        x * x * (3. - 2. * x)
    }
}

impl CombatPlayback {
    pub(crate) fn advance(&mut self, delta: f32, walking: impl Fn(UnitId) -> bool) {
        self.fist_contact = false;
        if let Some((cue, elapsed)) = &mut self.current {
            self.fist_contact = matches!(cue.creature, Some(CreatureAction::Fling { .. }))
                && *elapsed < cue.contact()
                && *elapsed + delta >= cue.contact();
            *elapsed += delta;
            if *elapsed < cue.duration() {
                return;
            }
            self.current = None;
        }
        // A swing waits for the unit to finish its displayed walk into reach.
        if self.pending.front().is_some_and(|cue| {
            !matches!(cue.creature, Some(CreatureAction::Vent(id)) if walking(id))
                && !cue.gesture.is_some_and(|g| walking(g.unit))
                && !cue.swing.is_some_and(&walking)
                && !cue.shot.and_then(|s| s.wait_for).is_some_and(walking)
        }) {
            self.current = self.pending.pop_front().map(|cue| (cue, 0.));
        }
    }

    fn pose(&self, unit: UnitId) -> Option<(CombatPose, f32)> {
        let (cue, elapsed) = self.current.as_ref()?;
        let elapsed = *elapsed;
        let strike = if cue.shot.is_some() {
            CombatPose::Shot
        } else {
            CombatPose::Attack
        };
        if cue.swing == Some(unit) && elapsed < strike.duration() {
            return Some((strike, elapsed));
        }
        let hit_time = elapsed - cue.contact();
        (cue.recoil.is_some_and(|(id, _)| id == unit) && (0. ..HIT_SECONDS).contains(&hit_time))
            .then_some((CombatPose::Hit, hit_time))
    }

    // Several commands may already have resolved. Show the state immediately
    // before the earliest impact still waiting to be drawn for this person.
    pub(crate) fn displayed_hp(&self, unit: UnitId, hp: u16) -> u16 {
        self.current
            .iter()
            .filter(|(cue, t)| *t < cue.contact())
            .map(|(cue, _)| cue)
            .chain(&self.pending)
            .find_map(|cue| {
                let (target, before) = cue.recoil?;
                (target == unit).then_some(before)
            })
            .unwrap_or(hp)
    }

    /// Hold a second body upright until the thrown unit reaches it.
    pub(crate) fn flight(&self, id: UnitId, storey: Storey) -> Option<(Vec3, f32)> {
        self.current
            .iter()
            .map(|(cue, t)| (cue, *t))
            .chain(self.pending.iter().map(|cue| (cue, 0.)))
            .find_map(|(cue, t)| {
                let CreatureAction::Fling {
                    unit,
                    from,
                    to,
                    other,
                } = cue.creature?
                else {
                    return None;
                };
                let progress = ((t - cue.contact()) / FLIGHT_SECONDS).clamp(0., 1.);
                if other == Some(id) && progress < 0.8 {
                    return Some((Vec3::ZERO, 0.));
                }
                if unit != id {
                    return None;
                }
                let delta = storey.centre(from) - storey.centre(to);
                let lift = if from == to { 0. } else { 0.39 };
                // Horizontal velocity is constant. Gravity accelerates a drop.
                let arc = (lift * 4. + delta.y.max(0.)) * progress * (1. - progress);
                Some((delta * (1. - progress) + Vec3::Y * arc, progress))
            })
    }

    pub(crate) fn melee_phase(&self, unit: UnitId) -> Option<f32> {
        let (CombatPose::Attack, elapsed) = self.pose(unit)? else {
            return None;
        };
        Some(elapsed / ATTACK_SECONDS)
    }

    pub(crate) fn creature_busy(&self) -> bool {
        self.current.iter().any(|(cue, _)| cue.creature.is_some())
            || self.pending.iter().any(|cue| cue.creature.is_some())
    }

    pub(crate) fn vent_phase(&self, unit: UnitId) -> Option<f32> {
        let (cue, elapsed) = self.current.as_ref()?;
        (cue.creature == Some(CreatureAction::Vent(unit))).then_some(*elapsed / VENT_SECONDS)
    }

    pub(crate) fn breaching(&self, unit: UnitId) -> bool {
        self.current.as_ref().is_some_and(|(cue, _)| {
            cue.swing == Some(unit) && cue.creature == Some(CreatureAction::Breach)
        })
    }

    /// Reaction progress from contact, with a separate plate deflection.
    pub(crate) fn impact(&self, unit: UnitId) -> Option<(f32, bool)> {
        let (CombatPose::Hit, elapsed) = self.pose(unit)? else {
            return None;
        };
        let (cue, _) = self.current.as_ref()?;
        Some((
            elapsed / HIT_SECONDS,
            cue.creature == Some(CreatureAction::Block),
        ))
    }

    /// Preserve the old heat state until the projectile reaches this unit.
    pub(crate) fn organ_before_impact(&self, unit: UnitId) -> Option<sim::battle::HeatOrgan> {
        self.current
            .iter()
            .filter(|(cue, t)| *t < cue.contact())
            .map(|(cue, _)| cue)
            .chain(&self.pending)
            .find_map(|cue| {
                let (target, _) = cue.recoil?;
                if let ShotEnd::Unit(UnitKind::Stoker(heat)) = cue.shot?.end
                    && target == unit
                {
                    return Some(heat);
                }
                None
            })
    }

    pub(crate) fn shot(&self) -> Option<(UnitId, ShotCue, f32)> {
        let (cue, elapsed) = self.current.as_ref()?;
        (*elapsed < SHOT_SECONDS).then_some((cue.swing?, cue.shot?, *elapsed))
    }

    pub(crate) fn has_shot(&self) -> bool {
        self.shot().is_some() || self.pending.iter().any(|cue| cue.shot.is_some())
    }

    /// Whether a blow or a shot has yet to land, so its result should not show.
    pub(crate) fn awaiting_contact(&self) -> bool {
        !self.pending.is_empty()
            || self
                .current
                .as_ref()
                .is_some_and(|(cue, elapsed)| *elapsed < cue.contact())
    }

    /// Keep the old scenery visible until the tracer reaches the cover.
    pub(crate) fn awaiting_cover_impact(&self) -> bool {
        let strikes_cover = |cue: &CombatCue| {
            matches!(cue.shot.map(|shot| shot.end), Some(ShotEnd::Cover(_)))
                || matches!(
                    cue.creature,
                    Some(
                        CreatureAction::Breach
                            | CreatureAction::Vent(_)
                            | CreatureAction::Fling { .. }
                    )
                )
        };
        self.pending.iter().any(strikes_cover)
            || self
                .current
                .as_ref()
                .is_some_and(|(cue, elapsed)| strikes_cover(cue) && *elapsed < cue.contact())
    }

    pub(crate) fn holds_target(&self, unit: UnitId) -> bool {
        self.pending.iter().any(|cue| cue.defeated.contains(&unit))
            || self.current.as_ref().is_some_and(|(cue, elapsed)| {
                cue.defeated.contains(&unit) && *elapsed < cue.contact() + DEFEAT_SECONDS
            })
    }

    pub(crate) fn defeat_time(&self, unit: UnitId) -> Option<f32> {
        let (cue, elapsed) = self.current.as_ref()?;
        let since_contact = *elapsed - cue.contact();
        (cue.defeated.contains(&unit) && since_contact >= 0.).then_some(since_contact)
    }

    pub(crate) fn has_defeat(&self) -> bool {
        self.pending.iter().any(|cue| !cue.defeated.is_empty())
            || self
                .current
                .as_ref()
                .is_some_and(|(cue, _)| !cue.defeated.is_empty())
    }
}

/// Store the geometry at the time of the step so a later change to the
/// grid cannot turn an in-progress climb into a lift ride.
#[derive(Clone, Copy)]
struct Stride {
    to: GridPos,
    wet: bool,
    length: f32,
    path: Travel,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Travel {
    Level,
    Stairs,
    Lift,
    Fall,
}

#[derive(Component)]
pub struct WalkMotion {
    storey: Storey,
    pub(crate) generation: u64,
    origin: GridPos,
    steps: VecDeque<Stride>,
    segment_distance: f32,
    distance_walked: f32,
    speed: f32,
    burst_elapsed: f32,
    burst_heading: Option<f32>,
    lead_left: bool,
}

#[derive(Component)]
pub(crate) struct CarbineEquipped;

/// Someone holding a sidearm. Their figure has no ranged clip, so the arm is raised by hand.
#[derive(Component)]
pub(crate) struct PistolEquipped;

#[derive(Component, Default)]
pub(crate) struct CivilianMotion {
    pub(crate) fleeing: bool,
    reaction: Option<CivilianReaction>,
    pub(crate) idle: idle::Idle,
    pub(super) flinch: Option<idle::Flinch>,
    pub(super) hidden: f32,
}

enum CivilianReaction {
    Recoil(f32),
    Camera(f32),
}

impl CivilianMotion {
    pub(crate) fn witness(&mut self, press: bool) {
        self.reaction = Some(if press {
            CivilianReaction::Camera(0.)
        } else {
            CivilianReaction::Recoil(0.)
        });
    }

    /// A bystander recoils before moving along the escape route.
    pub(crate) fn advance(&mut self, delta: f32) -> f32 {
        let moving_time = match &mut self.reaction {
            Some(CivilianReaction::Recoil(elapsed)) => {
                let duration = WITNESS_HOLD + WITNESS_RECOIL;
                let holding = delta.min(duration - *elapsed);
                *elapsed += holding;
                if *elapsed >= duration {
                    self.reaction = None;
                }
                delta - holding
            }
            Some(CivilianReaction::Camera(elapsed)) => {
                *elapsed = (*elapsed + delta).min(CAMERA_HOLD_TIME);
                delta
            }
            None => delta,
        };
        moving_time * if self.fleeing { 1.55 } else { 1. }
    }

    fn pose(&self, walk_weight: f32) -> Option<(f32, f32)> {
        match self.reaction.as_ref()? {
            CivilianReaction::Recoil(elapsed) => {
                let clip_time = (*elapsed - WITNESS_HOLD).max(0.);
                Some((clip_time, 1.))
            }
            CivilianReaction::Camera(elapsed) => {
                let weight = (*elapsed / 0.13).min(1.) * (1. - walk_weight);
                Some((*elapsed, weight))
            }
        }
    }

    pub(crate) fn faces_horror(&self, moving: bool) -> bool {
        match self.reaction {
            Some(CivilianReaction::Recoil(_)) => true,
            Some(CivilianReaction::Camera(_)) => !moving,
            None => false,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Locomotion {
    pub(crate) graph: Handle<AnimationGraph>,
    pub(crate) idle: AnimationNodeIndex,
    pub(crate) walk: AnimationNodeIndex,
    pub(crate) combat: Option<[AnimationNodeIndex; 2]>,
    pub(crate) ranged: Option<AnimationNodeIndex>,
    pub(crate) carry: Option<[AnimationNodeIndex; 4]>,
    pub(crate) hurry: Option<AnimationNodeIndex>,
    pub(crate) witness: Option<AnimationNodeIndex>,
    pub(crate) fallen: Option<[AnimationNodeIndex; 2]>,
}

#[derive(Component)]
pub(crate) struct FigurePlayer {
    figure: Entity,
    clips: Locomotion,
}

impl Locomotion {
    pub(crate) fn attach(&self, figure: Entity, player: Entity, commands: &mut Commands) {
        commands.entity(player).insert((
            AnimationGraphHandle(self.graph.clone()),
            FigurePlayer {
                figure,
                clips: self.clone(),
            },
        ));
    }
}

pub(crate) fn play_locomotion(
    motions: Query<(&WalkMotion, Option<&Stance>)>,
    mut transforms: Query<&mut Transform, With<stance::Pivot>>,
    units: Query<(&UnitMarker, Has<CarbineEquipped>, Has<PistolEquipped>)>,
    civilians: Query<(&CivilianMotion, Option<&Bystander>)>,
    falls: Query<&UnitFall>,
    combat: Res<CombatPlayback>,
    mut players: Query<(&mut AnimationPlayer, &FigurePlayer)>,
) {
    for (mut player, figure) in &mut players {
        let Ok((walk, stance)) = motions.get(figure.figure) else {
            continue;
        };
        let mut locomotion_weight = 1.;
        let clips = &figure.clips;
        let unit = units.get(figure.figure).ok();
        let sidearm = unit
            .filter(|(_, _, pistol)| *pistol)
            .and_then(|(unit, _, _)| combat.pose(unit.0))
            .filter(|(pose, _)| *pose == CombatPose::Shot)
            .map(|(_, elapsed)| elapsed);
        let action = unit
            .filter(|_| sidearm.is_none())
            .and_then(|(unit, _, _)| combat.pose(unit.0))
            .map(|(pose, elapsed)| {
                // Older figures may have a melee clip and no dedicated ranged clip.
                if pose == CombatPose::Shot && clips.ranged.is_none() {
                    (CombatPose::Attack, elapsed)
                } else {
                    (pose, elapsed)
                }
            });
        let bystander = civilians.get(figure.figure).ok();
        let civilian = bystander.map(|(motion, _)| motion);
        let fallen_weights = falls.get(figure.figure).map_or([0., 0.], UnitFall::weights);
        let standing_weight = 1. - fallen_weights.into_iter().sum::<f32>();
        let mut idle = clips.idle;
        let mut gait = clips.walk;
        let mut melee = clips.combat;
        if unit.is_some_and(|(_, armed, _)| armed)
            && let Some([carry_idle, carry_walk, attack, hit]) = clips.carry
        {
            idle = carry_idle;
            gait = carry_walk;
            melee = Some([attack, hit]);
        }
        if civilian.is_some_and(|motion| motion.fleeing)
            && let Some(hurry) = clips.hurry
        {
            gait = hurry;
        }
        let actions = melee
            .into_iter()
            .flat_map(|[attack, hit]| [(CombatPose::Attack, attack), (CombatPose::Hit, hit)])
            .chain(clips.ranged.map(|ranged| (CombatPose::Shot, ranged)));
        for (pose, index) in actions {
            if let Some((kind, elapsed)) = action
                && kind == pose
            {
                let weight = if kind == CombatPose::Shot {
                    1.
                } else {
                    kind.weight(elapsed)
                };
                // Keep the held pose through the raise when a preview turns
                // into a shot. The impact and recovery keep their original timing.
                let elapsed = if kind == CombatPose::Shot && elapsed < AIM_HOLD {
                    player.animation(index).map_or(elapsed, |clip| {
                        if clip.seek_time() == AIM_HOLD && clip.weight() > 0.5 {
                            AIM_HOLD
                        } else {
                            elapsed
                        }
                    })
                } else {
                    elapsed
                };
                player
                    .play(index)
                    .set_speed(0.)
                    .set_seek_time(elapsed)
                    .set_weight(weight * standing_weight);
                locomotion_weight = 1. - weight;
            } else if pose == CombatPose::Shot
                && action.is_none()
                && let Some(stance) = stance
                && stance.aiming > 0.01
                && walk.segment().is_none()
            {
                // Hold the existing clip just before the firing key.
                player
                    .play(index)
                    .set_speed(0.)
                    .set_seek_time(AIM_HOLD)
                    .set_weight(stance.aiming * standing_weight);
                locomotion_weight = 1. - stance.aiming;
            } else {
                player.stop(index);
            }
        }
        // A passenger stands on the moving platform with both feet planted.
        let blend =
            if walk.riding_lift() || walk.steps.front().is_some_and(|s| s.path == Travel::Fall) {
                0.
            } else {
                (walk.speed / (0.75 * CRUISE_SPEED)).min(1.)
            };
        let weight = blend * blend * (3. - 2. * blend);
        if let Some(witness) = clips.witness {
            if let Some((elapsed, reaction_weight)) =
                civilian.and_then(|motion| motion.pose(weight))
            {
                player
                    .play(witness)
                    .set_speed(0.)
                    .set_seek_time(elapsed)
                    .set_weight(reaction_weight);
                locomotion_weight = 1. - reaction_weight;
            } else {
                player.stop(witness);
            }
        }
        if let Some(fallen) = clips.fallen {
            for (clip, weight) in fallen.into_iter().zip(fallen_weights) {
                if weight > 0. {
                    player
                        .play(clip)
                        .set_speed(0.)
                        .set_seek_time(0.)
                        .set_weight(weight);
                } else {
                    player.stop(clip);
                }
            }
            locomotion_weight *= standing_weight;
        }
        if gait != clips.walk {
            player.stop(clips.walk);
        } else if let Some(hurry) = clips.hurry {
            player.stop(hurry);
        }
        // Start the four-second breathing loop at a different point for each
        // spawn cell. Turns, status changes and subsequent steps keep its time.
        if !player.is_playing_animation(idle) {
            let offset = (f32::from(walk.origin.x) * 1.53 + f32::from(walk.origin.y) * 0.87) % 4.;
            player.play(idle).set_seek_time(offset);
        }
        let breathing = player
            .play(idle)
            .repeat()
            .set_speed(stance.map_or(1., Stance::tempo))
            .set_weight((1. - weight) * locomotion_weight);
        if let Some((motion, Some(person))) = bystander {
            person.pose(&mut transforms, &motion.idle, breathing.weight());
        }
        if let Some(stance) = stance {
            stance.pose(
                &mut transforms,
                breathing.weight(),
                weight * locomotion_weight,
                breathing.seek_time() / 4.,
                walk.distance_walked,
                unit.is_some_and(|(_, equipped, _)| !equipped),
            );
            stance.settle(&mut transforms);
            stance.raise(&mut transforms, sidearm.map_or(0., sidearm_raise));
            if let Some((marker, ..)) = unit
                && let Some((kind, time)) = combat.pose(marker.0)
            {
                stance.follow_through(&mut transforms, kind, time, standing_weight);
            }
        }
        // The baked gait moves at RIG_WALK_SPEED. Advancing it by distance keeps
        // the foot motion in step with the body during acceleration and braking.
        player
            .play(gait)
            .repeat()
            .set_speed(0.)
            .set_seek_time(walk.distance_walked / RIG_WALK_SPEED)
            .set_weight(weight * locomotion_weight);
    }
}

/// Raise the sidearm before the shot, hold it through the recoil, then lower it.
fn sidearm_raise(elapsed: f32) -> f32 {
    let ease = |t: f32| {
        let t = t.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    ease(elapsed / (0.7 * FIRE_SECONDS)) * ease((SHOT_SECONDS - elapsed) / 0.2)
}

impl WalkMotion {
    pub(crate) fn at(cell: GridPos, generation: u64, storey: Storey) -> Self {
        Self {
            storey,
            generation,
            origin: cell,
            steps: VecDeque::new(),
            segment_distance: 0.,
            distance_walked: 0.,
            speed: 0.,
            burst_elapsed: 0.,
            burst_heading: None,
            lead_left: true,
        }
    }

    pub(crate) fn push(&mut self, cell: GridPos, grid: &sim::grid::TileGrid) {
        let from = self.steps.back().map_or(self.origin, |step| step.to);
        if from == cell {
            return;
        }
        // A lift can be called from the adjacent tile. Board first rather
        // than carrying the entire platform diagonally through a wall.
        let pad = GridPos { z: from.z, ..cell };
        if cell.z != from.z && from != pad && grid.fixture(pad) == Some(sim::grid::Fixture::Lift) {
            self.push(pad, grid);
            self.push(cell, grid);
            return;
        }
        let stairs = sim::path::stairs_link(grid, from, cell);
        let path = if stairs {
            Travel::Stairs
        } else if cell.z == from.z {
            Travel::Level
        } else if cell.z < from.z && grid.fixture(from) != Some(sim::grid::Fixture::Lift) {
            Travel::Fall
        } else {
            Travel::Lift
        };
        let length = if stairs {
            let arc = Storey::STAIR_RADIUS * Storey::TREAD_ANGLE * self.storey.steps() as f32;
            self.storey.rise().hypot(arc)
        } else {
            self.storey.centre(from).distance(self.storey.centre(cell))
        };
        self.steps.push_back(Stride {
            to: cell,
            wet: sim::silt::is_water(grid, cell),
            length,
            path,
        });
    }

    pub(crate) fn riding_lift(&self) -> bool {
        self.steps
            .front()
            .is_some_and(|step| step.path == Travel::Lift)
    }

    /// Fraction and length of the displayed step, including diagonal travel.
    pub(crate) fn step_progress(&self) -> (f32, f32) {
        self.steps.front().map_or((0., 0.), |step| {
            (self.segment_distance / step.length, step.length)
        })
    }

    pub(crate) fn segment(&self) -> Option<[GridPos; 2]> {
        Some([self.origin, self.steps.front()?.to])
    }

    pub(crate) fn advance(&mut self, mut delta: f32) {
        let Some(destination) = self.steps.back().map(|s| s.to) else {
            return;
        };
        let remaining = self.steps.iter().map(|s| s.length).sum::<f32>() - self.segment_distance;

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
                *self = Self::at(destination, self.generation, self.storey);
                return;
            }
        }
        self.distance_walked += distance;
        self.segment_distance += distance;
        while let Some(&next) = self.steps.front() {
            if self.segment_distance < next.length {
                break;
            }
            self.origin = next.to;
            self.steps.pop_front();
            self.segment_distance -= next.length;
        }
    }

    // Ascending and descending use the very same helix. Ease out from
    // the centre of the cell and back onto the landing at the top.
    fn stair_angle(&self, step: Stride) -> (f32, f32) {
        let t = self.segment_distance / step.length;
        let progress = if step.to.z > self.origin.z { t } else { 1. - t };
        let count = self.storey.steps() as f32;
        let angle = self.storey.stair_rotation() + (progress * count - 1.) * Storey::TREAD_ANGLE;
        let radius = Storey::STAIR_RADIUS * (progress.min(1. - progress) * count).clamp(0., 1.);
        (angle, radius)
    }

    pub(crate) fn translation(&self) -> Vec3 {
        let origin = self.storey.centre(self.origin);
        let Some(&step) = self.steps.front() else {
            return origin;
        };
        let centre = origin.lerp(
            self.storey.centre(step.to),
            self.segment_distance / step.length,
        );
        if step.path == Travel::Fall {
            // Clear the lip before accelerating vertically into the open shaft.
            let t = self.segment_distance / step.length;
            let end = self.storey.centre(step.to);
            let descent = ((t - 0.22) / 0.78).clamp(0., 1.);
            return origin
                .lerp(end, (t / 0.38).min(1.))
                .with_y(origin.y + (end.y - origin.y) * descent * descent);
        }
        if step.path != Travel::Stairs {
            return centre;
        }
        let (angle, radius) = self.stair_angle(step);
        centre + Vec3::new(angle.sin(), 0., angle.cos()) * radius
    }

    /// Dry strides take two contractions. Time each queued step separately
    /// so a frame straddling the shoreline carries the correct spare time.
    pub(crate) fn advance_skitter(&mut self, delta: f32) {
        self.advance_burst(delta, SKITTER_STEP, SKITTER_HOLD, SKITTER_DART, true);
    }

    pub(crate) fn advance_window(&mut self, delta: f32) {
        self.advance_burst(delta, WINDOW_STEP, WINDOW_HOLD, WINDOW_SURGE, false);
    }

    fn advance_burst(&mut self, delta: f32, duration: f32, hold: f32, surge: f32, skitter: bool) {
        self.burst_elapsed += delta;
        while let Some(&next) = self.steps.front() {
            self.burst_heading = self.yaw();
            let beats = if skitter && !next.wet { 2. } else { 1. };
            let duration = duration * beats;
            if self.burst_elapsed < duration {
                let beat = (self.burst_elapsed * beats / duration).floor();
                let t =
                    ((self.burst_elapsed - beat * duration / beats - hold) / surge).clamp(0., 1.);
                self.segment_distance = next.length * (beat + t * t * (3. - 2. * t)) / beats;
                return;
            }
            self.burst_elapsed -= duration;
            self.origin = next.to;
            self.steps.pop_front();
            self.lead_left = !self.lead_left;
        }
        self.segment_distance = 0.;
        self.burst_elapsed = 0.;
    }

    pub(crate) fn skitter_phase(&self) -> Option<(f32, bool)> {
        let stride = self.steps.front()?;
        let phase = self.burst_elapsed / SKITTER_STEP;
        Some((if stride.wet { phase } else { phase * 0.5 }, !stride.wet))
    }

    pub(crate) fn window_step(&self) -> Option<(f32, bool)> {
        self.steps.front()?;
        Some((self.burst_elapsed / WINDOW_STEP, self.lead_left))
    }

    pub(crate) fn yaw(&self) -> Option<f32> {
        self.steps
            .front()
            .and_then(|&next| {
                if next.path == Travel::Stairs {
                    let sign = if next.to.z > self.origin.z { 1. } else { -1. };
                    return Some(self.stair_angle(next).0 + sign * std::f32::consts::FRAC_PI_2);
                }
                let direction = self.storey.centre(next.to) - self.storey.centre(self.origin);
                (direction.x != 0. || direction.z != 0.).then(|| direction.x.atan2(direction.z))
            })
            .or(self.burst_heading)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    #[test]
    fn a_drop_clears_the_lip_before_descent_and_never_calls_a_lift() {
        let start = GridPos { z: 2, ..at(1, 1) };
        let end = at(2, 1);
        let mut motion = WalkMotion::at(start, 0, Storey::Domestic);
        motion.push(end, &sim::grid::TileGrid::new(4, 4, 3));
        assert!(!motion.riding_lift());
        motion.segment_distance = motion.steps[0].length * 0.5;
        let position = motion.translation();
        assert_eq!(position.x, Storey::Domestic.centre(end).x);
        assert!(position.y > Storey::Domestic.centre(start).y * 0.5);
    }
    #[test]
    fn stair_travel_follows_the_same_flight_in_reverse_and_lifts_stay_centred() {
        let grid = crate::playtest::sections().next().unwrap().1.start();
        for storey in Storey::ALL {
            for x in [5, 13] {
                let foot = at(x, 4);
                let landing = GridPos { z: 1, ..foot };
                let mut up = WalkMotion::at(foot, 0, storey);
                let mut down = WalkMotion::at(landing, 0, storey);
                up.push(landing, grid.grid());
                down.push(foot, grid.grid());
                assert_eq!(up.riding_lift(), x == 13);
                assert_eq!(down.riding_lift(), x == 13);
                let len = up.steps[0].length;
                for k in 1..10 {
                    up.segment_distance = len * k as f32 / 10.;
                    down.segment_distance = len - up.segment_distance;
                    let p = up.translation();
                    assert!(p.distance(down.translation()) < 0.0001);
                    let radius = (p - storey.centre(foot)).xz().length();
                    if x == 5 {
                        assert!((radius - Storey::STAIR_RADIUS).abs() < 0.0001);
                    } else {
                        assert!(radius < 0.0001);
                    }
                }
                up.advance(2.);
                assert_eq!(up.translation(), storey.centre(landing));
                assert!(!up.riding_lift());
            }
        }
    }

    fn playing(cue: CombatCue) -> CombatPlayback {
        let mut playback = CombatPlayback::default();
        playback.pending.push_back(cue);
        playback.advance(0., |_| false);
        playback
    }

    fn shot_cue(shooter: UnitId, target: UnitId) -> CombatCue {
        CombatCue {
            gesture: None,
            creature: None,
            swing: Some(shooter),
            recoil: Some((target, 10)),
            shot: Some(ShotCue {
                sidearm: false,
                wait_for: None,
                from: at(1, 1),
                to: at(4, 1),
                end: ShotEnd::Unit(UnitKind::Standard),
            }),
            defeated: Vec::new(),
        }
    }

    #[test]
    fn a_punch_sounds_once_at_contact_and_a_miss_is_silent() {
        let victim = UnitId(1);
        for hit in [true, false] {
            let mut playback = playing(CombatCue {
                swing: Some(UnitId(10)),
                creature: Some(if hit {
                    CreatureAction::Fling {
                        unit: victim,
                        from: at(3, 2),
                        to: at(1, 2),
                        other: None,
                    }
                } else {
                    CreatureAction::Strike
                }),
                ..Default::default()
            });
            playback.advance(CONTACT_SECONDS - 0.005, |_| false);
            assert!(!playback.fist_contact);
            playback.advance(0.01, |_| false);
            assert_eq!(playback.fist_contact, hit);
            playback.advance(0.01, |_| false);
            assert!(!playback.fist_contact);
        }
    }

    #[test]
    fn a_shot_plays_the_ranged_pose_and_the_target_recoils_on_impact() {
        let (shooter, target) = (UnitId(1), UnitId(2));
        let mut playback = playing(shot_cue(shooter, target));
        assert!(matches!(
            playback.pose(shooter),
            Some((CombatPose::Shot, _))
        ));
        playback.advance(FIRE_SECONDS + SHOT_FLIGHT - 0.01, |_| false);
        assert!(playback.pose(target).is_none(), "no recoil before impact");
        playback.advance(0.02, |_| false);
        assert!(matches!(playback.pose(target), Some((CombatPose::Hit, _))));
    }

    #[test]
    fn queued_impacts_reveal_injuries_one_at_a_time() {
        let target = UnitId(2);
        let mut playback = playing(shot_cue(UnitId(1), target));
        playback.pending.push_back(CombatCue {
            recoil: Some((target, 7)),
            ..shot_cue(UnitId(3), target)
        });
        assert_eq!(playback.displayed_hp(target, 4), 10);
        playback.advance(FIRE_SECONDS + SHOT_FLIGHT, |_| false);
        assert_eq!(playback.displayed_hp(target, 4), 7);
        playback.advance(1., |_| false);
        assert_eq!(playback.displayed_hp(target, 4), 7);
        playback.advance(FIRE_SECONDS + SHOT_FLIGHT, |_| false);
        assert_eq!(playback.displayed_hp(target, 4), 4);
    }

    #[test]
    fn a_melee_cue_still_plays_the_swing() {
        let playback = playing(CombatCue {
            gesture: None,
            creature: None,
            swing: Some(UnitId(1)),
            recoil: Some((UnitId(2), 10)),
            shot: None,
            defeated: Vec::new(),
        });
        assert!(matches!(
            playback.pose(UnitId(1)),
            Some((CombatPose::Attack, _))
        ));
    }

    #[test]
    fn a_shot_cue_lasts_until_recoil_and_follow_through_have_finished() {
        let end = (FIRE_SECONDS + SHOT_FLIGHT + HIT_SECONDS).max(SHOT_SECONDS);
        let mut playback = playing(shot_cue(UnitId(1), UnitId(2)));
        playback.advance(end - 0.01, |_| false);
        assert!(playback.current.is_some());
        playback.advance(0.02, |_| false);
        assert!(playback.current.is_none());
    }

    #[test]
    fn a_walk_eases_at_the_route_ends_and_carries_speed_through_a_tile() {
        let mut walk = WalkMotion::at(at(1, 1), 0, Storey::default());
        let grid = sim::prototype_map::prototype_map();
        walk.push(at(2, 1), &grid);
        walk.push(at(2, 2), &grid);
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
        assert_eq!(walk.translation(), Storey::default().centre(at(2, 2)));
    }
}
