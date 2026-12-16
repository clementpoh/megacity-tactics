//! Short pipe bursts and arcs over the cells the simulation has electrified.

use std::collections::{BTreeMap, VecDeque};
use std::f32::consts::TAU;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use sim::grid::{GridPos, Surface, TileGrid, neighbours_on_level};

use crate::{CellLevel, CellPos};

const BURST_SECONDS: f32 = 0.82;
const SPARK_SECONDS: f32 = 0.43;

/// Transient map effects follow current visibility. The terrain underneath can be remembered.
#[derive(Component)]
pub struct UtilityEffect {
    kind: Effect,
    age: f32,
}

enum Effect {
    Burst,
    Spark,
    LiveWater { delay: f32, offset: f32 },
}

#[derive(Component)]
pub(crate) struct Stroke(usize);

pub(crate) struct UtilityAssets {
    drop: Handle<Mesh>,
    line: Handle<Mesh>,
    spray: Handle<StandardMaterial>,
    foam: Handle<StandardMaterial>,
    flash: Handle<StandardMaterial>,
}

impl UtilityAssets {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let luminous = |color, emission| StandardMaterial {
            base_color: color,
            emissive: emission,
            unlit: true,
            ..default()
        };
        Self {
            drop: meshes.add(Sphere::new(0.5)),
            line: meshes.add(Cuboid::new(1., 1., 1.)),
            spray: materials.add(luminous(Color::srgb(0.28, 0.80, 0.91), LinearRgba::BLACK)),
            foam: materials.add(luminous(Color::srgb(0.83, 0.98, 1.), LinearRgba::BLACK)),
            flash: materials.add(luminous(
                Color::srgb(0.81, 1., 1.),
                LinearRgba::new(0.10, 0.56, 0.82, 1.),
            )),
        }
    }

    pub(crate) fn burst(&self, commands: &mut Commands, cell: Entity, pos: GridPos) {
        let root = effect_root(commands, cell, pos, 0.36, Effect::Burst);
        for index in 0..22 {
            commands.spawn((
                ChildOf(root),
                Stroke(index),
                NotShadowCaster,
                Mesh3d(self.drop.clone()),
                MeshMaterial3d(if index % 3 == 0 {
                    self.foam.clone()
                } else {
                    self.spray.clone()
                }),
                Transform::from_scale(Vec3::ZERO),
                Visibility::Hidden,
            ));
        }
    }

    pub(crate) fn spark(&self, commands: &mut Commands, cell: Entity, pos: GridPos) {
        let root = effect_root(commands, cell, pos, 0.34, Effect::Spark);
        self.strokes(commands, root, 5);
    }

    pub(crate) fn live_water(
        &self,
        commands: &mut Commands,
        cell: Entity,
        pos: GridPos,
        distance: u16,
    ) {
        let delay = (0.049 * f32::from(distance)).min(0.68);
        let offset = ((u32::from(pos.x) * 13 + u32::from(pos.y) * 23) % 9) as f32 / 9.;
        let root = effect_root(
            commands,
            cell,
            pos,
            0.035,
            Effect::LiveWater { delay, offset },
        );
        self.strokes(commands, root, 5);
    }

    fn strokes(&self, commands: &mut Commands, root: Entity, count: usize) {
        for index in 0..count {
            commands.spawn((
                ChildOf(root),
                Stroke(index),
                NotShadowCaster,
                Mesh3d(self.line.clone()),
                MeshMaterial3d(self.flash.clone()),
                Transform::from_scale(Vec3::ZERO),
                Visibility::Hidden,
            ));
        }
    }
}

fn effect_root(
    commands: &mut Commands,
    cell: Entity,
    pos: GridPos,
    y: f32,
    kind: Effect,
) -> Entity {
    let label = match kind {
        Effect::Burst => "Water-main spray",
        Effect::Spark => "Conduit spark",
        Effect::LiveWater { .. } => "Live-water arc",
    };
    commands
        .spawn((
            Name::new(label),
            ChildOf(cell),
            CellPos(pos),
            CellLevel(pos.z),
            UtilityEffect { kind, age: 0. },
            Transform::from_xyz(0., y, 0.),
            Visibility::Inherited,
        ))
        .id()
}

pub(crate) fn animate_utilities(
    mut commands: Commands,
    time: Res<Time>,
    mut effects: Query<(Entity, &mut UtilityEffect, &Children)>,
    mut strokes: Query<(&Stroke, &mut Transform, &mut Visibility)>,
) {
    for (entity, mut effect, children) in &mut effects {
        effect.age += time.delta_secs();
        let age = effect.age;
        if matches!(effect.kind, Effect::Burst) && age >= BURST_SECONDS
            || matches!(effect.kind, Effect::Spark) && age >= SPARK_SECONDS
        {
            commands.entity(entity).despawn();
            continue;
        }
        for child in children {
            let Ok((stroke, mut transform, mut visibility)) = strokes.get_mut(*child) else {
                continue;
            };
            let pose = match effect.kind {
                Effect::Burst => spray(age, stroke.0),
                Effect::Spark => spark(age, stroke.0),
                Effect::LiveWater { delay, offset } => arc(age - delay, offset, stroke.0),
            };
            if let Some(pose) = pose {
                *transform = pose;
                *visibility = Visibility::Inherited;
            } else {
                *visibility = Visibility::Hidden;
            }
        }
    }
}

fn spray(age: f32, index: usize) -> Option<Transform> {
    let i = index as f32;
    // A dense column of pale water, with separate droplets falling away from it.
    if index < 5 {
        let t = age - 0.016 * i;
        if !(0. ..0.59).contains(&t) {
            return None;
        }
        let head = (4.9 * t).min(1.) * (1. - 0.6 * (t / 0.59));
        let thickness = (0.24 - i * 0.029) * (1. - t / 0.64);
        let height = 0.12 + i * 0.135;
        let position = Vec3::new(0.095 * i, height * head, -0.028 * i);
        return Some(Transform::from_translation(position).with_scale(Vec3::new(
            thickness,
            thickness + 0.26 * head,
            thickness,
        )));
    }
    let elapsed = age - (index % 7) as f32 * 0.033;
    let angle = i * 2.399_963;
    let speed = 0.47 + (index % 5) as f32 * 0.14;
    let height = (1.7 + (index % 4) as f32 * 0.34) * elapsed - 4.9 * elapsed * elapsed;
    if elapsed < 0. || height < -0.12 {
        return None;
    }
    let position = Vec3::new(
        (angle.cos() * speed + 0.38) * elapsed,
        height + 0.13,
        (angle.sin() * speed - 0.25) * elapsed,
    );
    let radius = (0.094 - 0.008 * (index % 5) as f32) * (1. - elapsed).max(0.4);
    Some(Transform::from_translation(position).with_scale(Vec3::new(radius, radius * 1.5, radius)))
}

fn spark(age: f32, index: usize) -> Option<Transform> {
    let angle = index as f32 * 2.4;
    let end = Vec3::new(
        angle.cos() * (0.26 + age),
        (0.34 + (index % 3) as f32 * 0.08) * (1. - age / SPARK_SECONDS),
        angle.sin() * (0.26 + age),
    );
    (age < 0.31).then(|| segment(end * (age * 2.5), end, 0.03))
}

fn arc(age: f32, offset: f32, index: usize) -> Option<Transform> {
    if age < 0. {
        return None;
    }
    let first_wave = age < 0.26;
    let cycle = age + offset * 0.69;
    if !first_wave && cycle.rem_euclid(0.83) > 0.15 {
        return None;
    }
    let yaw = Quat::from_rotation_y((offset + cycle.floor() * 0.21) * TAU);
    let points = [
        Vec3::new(-0.43, 0., -0.15),
        Vec3::new(-0.23, 0.020, 0.085),
        Vec3::new(-0.105, 0.010, -0.075),
        Vec3::new(0.035, 0.045, 0.120),
        Vec3::new(0.18, 0.010, 0.020),
        Vec3::new(0.41, 0., 0.135),
    ];
    Some(segment(
        yaw * points[index],
        yaw * points[index + 1],
        if first_wave { 0.045 } else { 0.026 },
    ))
}

fn segment(start: Vec3, end: Vec3, width: f32) -> Transform {
    let span = end - start;
    Transform::from_translation((start + end) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::X, span.normalize()))
        .with_scale(Vec3::new(span.length(), width, width))
}

/// Trace the on-screen wave along the same cardinal connections used by the sim.
pub(crate) fn charge_distances(
    grid: &TileGrid,
    conduits: impl Iterator<Item = GridPos>,
) -> BTreeMap<GridPos, u16> {
    let mut queue = VecDeque::new();
    for source in conduits {
        queue.extend(
            std::iter::once(source)
                .chain(neighbours_on_level(source))
                .map(|pos| (pos, 0u16)),
        );
    }
    let mut distances = BTreeMap::new();
    while let Some((pos, distance)) = queue.pop_front() {
        if matches!(grid.surface(pos), Some(Surface::ElectrifiedWater { .. }))
            && let std::collections::btree_map::Entry::Vacant(entry) = distances.entry(pos)
        {
            entry.insert(distance);
            queue.extend(neighbours_on_level(pos).map(|next| (next, distance.saturating_add(1))));
        }
    }
    distances
}
