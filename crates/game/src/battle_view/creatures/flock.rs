//! A Murmuration is drawn as one bird for each hit point, wheeling over its tile (ADR 0061).
use super::*;
use crate::models::fall::smooth;
use std::f32::consts::{PI, TAU};

const BIRDS: usize = sim::battle::FLOCK_BIRDS as usize;
/// Height of a lying bird, and where its wings turn.
const GROUND: f32 = -0.345;
const SHOULDER: Vec3 = Vec3::new(0.028, 0.014, 0.);
const DROP_SECONDS: f32 = 0.5;

#[derive(Clone, Copy)]
struct Bird {
    /// The body, then the right and the left wing.
    nodes: [Entity; 3],
    /// Seconds since it was hit.
    lost: f32,
}

#[derive(Component)]
pub(in crate::battle_view) struct Birds {
    birds: [Bird; BIRDS],
    /// 0 while they wheel over a tile, 1 while they stream towards another.
    stream: f32,
}

impl Birds {
    pub(super) fn bind(parts: &HashMap<&str, Entity>) -> Option<Self> {
        let mut birds = Vec::with_capacity(BIRDS);
        for n in 1..=BIRDS {
            let node = |part: &str| parts.get(format!("bird{n}{part}").as_str()).copied();
            birds.push(Bird {
                nodes: [node("")?, node("_wing_r")?, node("_wing_l")?],
                lost: 0.,
            });
        }
        Some(Self {
            birds: birds.try_into().ok()?,
            stream: 0.,
        })
    }
}

struct Pose {
    at: Vec3,
    yaw: f32,
    pitch: f32,
    bank: f32,
    /// How far the wings are raised, in radians.
    wings: f32,
}

impl Pose {
    fn towards(self, other: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let turn = other.yaw - self.yaw;
        Self {
            at: self.at.lerp(other.at, t),
            yaw: self.yaw + turn.sin().atan2(turn.cos()) * t,
            pitch: mix(self.pitch, other.pitch),
            bank: mix(self.bank, other.bank),
            wings: mix(self.wings, other.wings),
        }
    }

    fn nodes(&self) -> [Transform; 3] {
        let body = Transform::from_translation(self.at).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            self.yaw,
            self.pitch,
            self.bank,
        ));
        let wing = |side: f32| {
            let hinge = SHOULDER * Vec3::new(side, 1., 1.);
            let turn = Quat::from_rotation_z(side * self.wings);
            body * Transform::from_translation(hinge - turn * hinge).with_rotation(turn)
        };
        [body, wing(1.), wing(-1.)]
    }
}

/// Each bird keeps its own circle, so that they never line up.
fn wheel(i: usize, t: f32) -> Pose {
    let n = i as f32;
    let radius = 0.17 + 0.045 * ((n * 2.) % BIRDS as f32) / 2.;
    let angle = n * TAU / BIRDS as f32 + t * (2.3 + 0.17 * n);
    // The birds ride the turn with outstretched wings between bursts.
    let glide = smooth(((t * 3.2 + n * 1.7).sin() - 0.12) / 0.72);
    Pose {
        at: Vec3::new(
            radius * angle.cos(),
            -0.06 + 0.115 * n + 0.035 * (t * 2.9 + n * 1.7).sin(),
            radius * angle.sin(),
        ),
        yaw: (-angle.sin()).atan2(angle.cos()),
        pitch: 0.12 * (t * 2.9 + n * 1.7).cos(),
        bank: 0.32 + 0.31 * glide,
        wings: 0.18 + (1. - glide) * 0.72 * (t * (15. + n) + n * 2.4).sin(),
    }
}

fn stream(i: usize, t: f32) -> Pose {
    let n = i as f32;
    Pose {
        at: Vec3::new(
            0.17 * (n * 2.4 + t * 1.6).sin(),
            0.10 + 0.075 * n * (1. - 0.12 * n),
            0.30 - 0.17 * n,
        ),
        yaw: 0.12 * (t * 5. + n).sin(),
        pitch: 0.,
        bank: 0.2 * (t * 4. + n * 1.3).cos(),
        wings: 0.14 + 0.85 * (t * (21. + n) + n * 2.4).sin(),
    }
}

/// On the ground with its wings open.
fn lying(from: &Pose) -> Pose {
    Pose {
        at: from.at.with_y(GROUND),
        yaw: from.yaw,
        pitch: 0.,
        bank: 0.5,
        wings: -0.06,
    }
}

pub(in crate::battle_view) fn fly(
    time: Res<Time>,
    playback: Res<CombatPlayback>,
    sim: Res<BattleSim>,
    mut flocks: Query<(&mut Birds, &UnitMarker, &WalkMotion, &UnitFall)>,
    mut parts: Query<(&mut Transform, &mut Visibility), Without<UnitMarker>>,
) {
    let Some(battle) = sim.battle() else { return };
    for (mut flock, marker, walk, fall) in &mut flocks {
        let id = marker.0;
        let standing = battle.unit(id);
        let Some(unit) = standing.or_else(|| battle.body(id)) else {
            continue;
        };
        let end = fall.weights().into_iter().fold(0., f32::max);
        // Fire takes the flock without killing a bird, so they all leave at once.
        let scattered = standing.is_none() && unit.scatters(sim.state().grid());
        // The last bird stays to be found, or to be caught.
        let left = usize::from(playback.displayed_hp(id, unit.hp())).max(1);
        let moving = walk.segment().is_some();
        let step = 5. * time.delta_secs();
        let target = if moving { 1. } else { 0. };
        flock.stream += (target - flock.stream).clamp(-step, step);
        // Over whatever is between the two tiles.
        let climb = 0.75 * (PI * walk.step_progress().0).sin();
        let strike = playback.melee_phase(id).map_or(0., |phase| {
            smooth(phase / 0.46) * (1. - smooth((phase - 0.5) / 0.5))
        });
        let t = time.elapsed_secs() + f32::from(id.0);
        let streaming = smooth(flock.stream);
        for (i, bird) in flock.birds.iter_mut().enumerate() {
            let mut pose = wheel(i, t).towards(stream(i, t), streaming);
            pose.at.y += climb;
            if strike > 0. {
                let dive = Pose {
                    at: Vec3::new(0.09 * (i as f32 - 2.), 0.05 * i as f32, 0.62),
                    yaw: 0.,
                    pitch: 0.25,
                    bank: 0.,
                    wings: 0.9,
                };
                pose = pose.towards(dive, strike);
            }
            let mut shown = true;
            if i >= left {
                bird.lost += time.delta_secs();
                let drop = (bird.lost / DROP_SECONDS).min(1.);
                let ground = lying(&pose);
                pose = pose.towards(ground, drop * drop);
                shown = drop < 1.;
            } else if scattered {
                let away = smooth(end);
                let angle = i as f32 * TAU / BIRDS as f32;
                pose.at += Vec3::new(angle.cos(), 1.5, angle.sin()) * 1.6 * away;
                shown = end < 1.;
            } else {
                bird.lost = 0.;
                if end > 0. {
                    let ground = lying(&pose);
                    let still = Pose {
                        at: ground.at.with_x(0.04).with_z(0.),
                        yaw: 0.7,
                        ..ground
                    };
                    pose = pose.towards(still, end);
                }
            }
            let look = if shown {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            for (&node, place) in bird.nodes.iter().zip(pose.nodes()) {
                if let Ok((mut transform, mut visibility)) = parts.get_mut(node) {
                    *transform = place;
                    visibility.set_if_neq(look);
                }
            }
        }
    }
}
