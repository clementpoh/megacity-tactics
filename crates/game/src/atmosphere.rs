//! Pump Street daylight and wind. All moving parts belong to the cell that
//! supplied them, including the small pool of particles recycled in place.
use std::f32::consts::PI;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::Scenery;

#[derive(Component)]
pub struct AmbientCell {
    model: Scenery,
    phase: f32,
    wind: Vec3,
    pub(crate) live: bool,
}

#[derive(Component)]
pub(super) struct Detail {
    cell: Entity,
    rest: Transform,
    motion: Motion,
}

impl Detail {
    pub(super) fn canvas(cell: Entity) -> Self {
        Self {
            cell,
            rest: Transform::IDENTITY,
            motion: Motion::Canvas,
        }
    }
}

enum Motion {
    Tree(f32),
    Stem(Vec3),
    Canvas,
    Hem(f32),
    Pollen(f32),
    Dust(f32),
    Leaf,
    Stop(f32),
    Lamp,
}

pub(super) struct Details {
    grain: Handle<Mesh>,
    bar: Handle<Mesh>,
    sun: Handle<StandardMaterial>,
    leaf: Handle<StandardMaterial>,
    light: Handle<StandardMaterial>,
}

impl Details {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            grain: meshes.add(Sphere::new(1.).mesh().uv(6, 4)),
            bar: meshes.add(Cuboid::new(1., 1., 1.)),
            sun: materials.add(StandardMaterial {
                base_color: Color::srgb(1., 0.89, 0.56),
                emissive: LinearRgba::rgb(0.9, 0.68, 0.3),
                ..default()
            }),
            leaf: materials.add(Color::srgb(0.62, 0.78, 0.18)),
            light: materials.add(StandardMaterial {
                base_color: Color::srgb(0.63, 1., 0.93),
                emissive: LinearRgba::rgb(0.46, 1.65, 1.32),
                ..default()
            }),
        }
    }

    pub(super) fn dress(&self, entity: &mut EntityCommands, model: Scenery, tile: Transform) {
        use Scenery::*;
        let cell = entity.id();
        let mut add = |name, motion, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
            entity.with_child((
                Name::new(name),
                Detail {
                    cell,
                    rest: Transform::IDENTITY,
                    motion,
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
                Visibility::Hidden,
            ));
        };
        match model {
            PavingPlanter | DeckPier | StationPlanter => {
                for i in 0..4 {
                    add("pollen", Motion::Pollen(i as f32), &self.grain, &self.sun);
                }
                if model == PavingPlanter {
                    add("falling leaf", Motion::Leaf, &self.grain, &self.leaf);
                }
            }
            Stall | StallTeal | PavingMedallion | PavingFlower => {
                for i in 0..4 {
                    add(
                        "sunlit dust",
                        Motion::Dust(i as f32),
                        &self.grain,
                        &self.sun,
                    );
                }
            }
            StationSign => {
                for i in 0..6 {
                    add(
                        "route stop",
                        Motion::Stop(i as f32),
                        &self.grain,
                        &self.light,
                    );
                }
                add("platform light", Motion::Lamp, &self.bar, &self.light);
            }
            _ => return,
        }
        let direction = Vec3::new(0.8, 0., 0.6);
        entity.insert(AmbientCell {
            model,
            phase: tile.translation.dot(direction),
            wind: tile.rotation.inverse() * direction,
            live: true,
        });
    }
}

// Sculta exports vertices in tile space. Repeated meshes (notably the
// stripes) also carry a node offset, which must survive every pose.
pub(super) fn bind(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    cells: Query<&AmbientCell>,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform)>,
) {
    let cell = event.entity;
    let Ok(ambient) = cells.get(cell) else { return };
    for entity in children.iter_descendants(cell) {
        let Ok((name, &rest)) = nodes.get(entity) else {
            continue;
        };
        if let Some(motion) = authored(ambient.model, name.as_str()) {
            commands
                .entity(entity)
                .insert(Detail { cell, rest, motion });
        }
    }
}

fn authored(model: Scenery, name: &str) -> Option<Motion> {
    use Scenery::*;
    let stem = |x, y, z| Motion::Stem(Vec3::new(x, y, z));
    Some(match (model, name) {
        (PavingPlanter, "trunk" | "bough" | "branch") => Motion::Tree(0.),
        (PavingPlanter, "low" | "east") => Motion::Tree(1.),
        (PavingPlanter, "west" | "main") => Motion::Tree(2.),
        (PavingPlanter, "high" | "tips") => Motion::Tree(3.),
        (PavingPlanter, "fern_a" | "coral" | "coral_hearts" | "coral_stalks") => {
            stem(-0.8, 0.4, 0.255)
        }
        (PavingPlanter, "fern_b" | "spires") => stem(-0.8, 0.4, -0.265),
        (PavingPlanter, "fern_c") => stem(-0.7, 0.4, 0.),
        (PavingPlanter, "fern_d") => stem(-1.06, 0.4, -0.31),
        (PavingPlanter, "fern_e") => stem(-1.06, 0.4, 0.31),
        (StationPlanter, "left" | "bud" | "bud_hearts" | "bud_stalks") => {
            stem(-0.246, 0.446, -0.31)
        }
        (StationPlanter, "middle") => stem(0., 0.446, -0.31),
        (StationPlanter, "right" | "poppy" | "poppy_hearts" | "poppy_stalks") => {
            stem(0.242, 0.446, -0.31)
        }
        (DeckPier, "vine" | "bud" | "bud_hearts" | "bud_stalks") => stem(-0.224, 0.448, 0.435),
        (DeckPier, "sprout") => stem(0., 0.448, 0.435),
        (DeckPier, "vine_b") => stem(0.224, 0.448, 0.435),
        (Stall | StallTeal, "bunch") => stem(0.18, 0.38, 0.355),
        (Stall | StallTeal, "stems" | "bouquet" | "bouquet_hearts" | "bouquet_stalks") => {
            stem(-0.245, 0.38, 0.362)
        }
        (Stall | StallTeal, n) if n.starts_with("cover_") => Motion::Canvas,
        (Stall | StallTeal, n) if n.starts_with("skirt_") => Motion::Hem(
            ["skirt_a", "skirt_b", "skirt_c", "skirt_d", "skirt_e"]
                .iter()
                .position(|&s| s == n)? as f32,
        ),
        _ => return None,
    })
}

pub(super) fn animate(
    time: Res<Time>,
    cells: Query<(&AmbientCell, &Visibility), Without<Detail>>,
    mut parts: Query<(&Detail, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    for (part, mut transform, mut visibility) in &mut parts {
        let Ok((cell, shown)) = cells.get(part.cell) else {
            continue;
        };
        if *shown == Visibility::Hidden {
            continue;
        }
        let transient = matches!(
            part.motion,
            Motion::Pollen(_) | Motion::Leaf | Motion::Dust(_) | Motion::Lamp | Motion::Stop(_)
        );
        if transient {
            visibility.set_if_neq(if cell.live {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        // Leave the last seen pose in memory, with no airborne or lit details.
        if cell.live {
            *transform = cell.pose(&part.motion, t).mul_transform(part.rest);
        }
    }
}

impl AmbientCell {
    fn pose(&self, motion: &Motion, t: f32) -> Transform {
        let wave = 1.56 * t - 0.64 * self.phase;
        let gust = 0.24 + 0.58 * wave.sin() + 0.24 * (2.37 * wave + 0.3 * t).sin();
        let bend = |pivot, angle| {
            let rotation = Quat::from_axis_angle(Vec3::Y.cross(self.wind), angle);
            Transform::from_translation(pivot - rotation * pivot).with_rotation(rotation)
        };
        match *motion {
            Motion::Tree(layer) => {
                let ripple = 0.006 * layer * (3.1 * t - self.phase - layer).sin();
                bend(Vec3::new(-0.94, 0.401, -0.04), 0.046 * gust + ripple)
            }
            Motion::Stem(p) => bend(p, 0.13 * gust + 0.05 * (3.2 * wave + 5. * p.x).sin()),
            Motion::Canvas => {
                // Lift the crown of the whole sheet together, keeping the piping still.
                let lift = 0.085 * gust;
                Transform::from_scale(Vec3::new(1., 1. + lift, 1.))
                    .with_translation(Vec3::NEG_Y * (0.87 * lift))
            }
            Motion::Hem(i) => {
                let hinge = Vec3::new(0., 0.87, 0.409);
                let angle = 0.23 * gust + 0.10 * (3.4 * wave - i * 0.75).sin();
                let rotation = Quat::from_rotation_x(angle);
                Transform::from_translation(hinge - rotation * hinge).with_rotation(rotation)
            }
            Motion::Pollen(i) | Motion::Dust(i) => {
                let pollen = matches!(motion, Motion::Pollen(_));
                let seed = self.phase * 1.71 + i * 2.4;
                let age = (t / (5.8 + i * 0.63) + seed).fract();
                let center = match self.model {
                    Scenery::PavingPlanter => Vec3::new(-0.48, 0.91, 0.),
                    Scenery::DeckPier => Vec3::new(0., 0.64, 0.41),
                    Scenery::StationPlanter => Vec3::new(0., 0.67, -0.55),
                    Scenery::Stall | Scenery::StallTeal => Vec3::new(0., 0.75, 0.63),
                    _ => Vec3::new(0., 0.54, 0.),
                };
                let drift = self.wind * (age - 0.5) * 1.48
                    + Vec3::new(
                        0.18 * seed.cos(),
                        0.26 * seed.sin() + 0.12 * (t + seed).sin(),
                        0.24 * (seed + t * 0.58).cos(),
                    );
                let size = if pollen { 0.013 } else { 0.009 };
                Transform::from_translation(center + drift).with_scale(Vec3::splat(
                    size * (age * PI).sin() * (0.83 + 0.17 * (seed + t * 2.).sin()),
                ))
            }
            Motion::Leaf => {
                let age = (t * 0.106 + self.phase * 1.37).fract();
                let flutter = 4.2 * t + self.phase;
                let p = Vec3::new(-0.94, 1.42 - 1.18 * age, 0.)
                    + self.wind * (age + 0.14 * flutter.sin())
                    + self.wind.cross(Vec3::Y) * (0.22 * (0.63 * flutter).cos());
                Transform::from_translation(p)
                    .with_rotation(Quat::from_euler(
                        EulerRot::YZX,
                        flutter * 0.58,
                        0.64 * flutter.sin(),
                        flutter,
                    ))
                    .with_scale(Vec3::new(0.049, 0.005, 0.021) * (PI * age).sin())
            }
            Motion::Stop(i) => {
                let pulse = (1. - (i - ((t * 1.65) % 10. - 2.)).abs() * 0.65).max(0.);
                Transform::from_xyz(0.115 - i * 0.082, 0.551, -0.482)
                    .with_scale(Vec3::splat(0.008 + 0.009 * pulse * pulse))
            }
            Motion::Lamp => Transform::from_xyz(0., 0.827, -0.465).with_scale(Vec3::new(
                0.69,
                0.015 + 0.006 * (t * 1.2).sin(),
                0.005,
            )),
        }
    }
}
