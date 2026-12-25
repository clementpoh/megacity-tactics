//! What moves over a burning, oily, foaming or gassy cell. The flat tile or box under it still
//! marks the exact cell, so these parts only add life. They belong to their cell, repeat
//! forever, and show only where the squad can see now.
use std::f32::consts::{PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use sim::grid::GridPos;

use crate::{Look, SurfaceShade};

/// Where the floor lies below the middle of a cloud's box.
const CLOUD_FLOOR: f32 = -0.46;

#[derive(Clone, Copy)]
enum Kind {
    Flame,
    Ember,
    Smoke,
    Sheen,
    Bubble,
    Gas,
    Steam,
}

/// Parts alike: their kind, how many, how big, and what they are made of.
type Group<'a> = (
    Kind,
    u32,
    f32,
    &'a Handle<Mesh>,
    &'a Handle<StandardMaterial>,
);

#[derive(Component)]
pub(super) struct Wisp {
    kind: Kind,
    /// Where in its cell and in its cycle this part is. No two in a cell match.
    seat: Vec2,
    phase: f32,
    size: f32,
}

pub(super) struct Hazards {
    tongue: Handle<Mesh>,
    ball: Handle<Mesh>,
    disc: Handle<Mesh>,
    flame: Handle<StandardMaterial>,
    core: Handle<StandardMaterial>,
    oil_flame: Handle<StandardMaterial>,
    smoke: Handle<StandardMaterial>,
    sheens: [Handle<StandardMaterial>; 2],
    bubble: Handle<StandardMaterial>,
    gas: Handle<StandardMaterial>,
    steam: Handle<StandardMaterial>,
}

impl Hazards {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut flat = |r, g, b, alpha: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgba(r, g, b, alpha),
                alpha_mode: if alpha < 1. {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                unlit: true,
                ..default()
            })
        };
        Self {
            flame: flat(1., 0.46, 0.05, 1.),
            core: flat(1., 0.83, 0.32, 1.),
            oil_flame: flat(0.87, 0.24, 0.04, 1.),
            smoke: flat(0.15, 0.13, 0.14, 0.55),
            sheens: [flat(0.42, 0.34, 0.62, 0.13), flat(0.30, 0.52, 0.58, 0.13)],
            gas: flat(0.80, 0.77, 0.22, 0.36),
            steam: flat(0.97, 0.97, 0.97, 0.30),
            bubble: materials.add(StandardMaterial {
                base_color: Color::srgb(0.95, 0.98, 0.97),
                perceptual_roughness: 0.75,
                ..default()
            }),
            tongue: meshes.add(tongue()),
            ball: meshes.add(Sphere::new(1.).mesh().uv(10, 7)),
            disc: meshes.add(Cylinder::new(1., 1.).mesh().resolution(14)),
        }
    }

    pub(super) fn dress(&self, cell: &mut EntityCommands, look: Look, p: GridPos) {
        use Kind::*;
        let parts: &[Group] = match look {
            Look::Surface(SurfaceShade::Fire) => &[
                (Flame, 4, 0.44, &self.tongue, &self.flame),
                (Flame, 3, 0.27, &self.tongue, &self.core),
                (Ember, 2, 0.018, &self.ball, &self.core),
            ],
            Look::Surface(SurfaceShade::BurningOil) => &[
                (Flame, 4, 0.66, &self.tongue, &self.oil_flame),
                (Flame, 3, 0.40, &self.tongue, &self.flame),
                (Smoke, 14, 0.30, &self.ball, &self.smoke),
            ],
            Look::Surface(SurfaceShade::Oil) => &[
                (Sheen, 2, 0.34, &self.disc, &self.sheens[0]),
                (Sheen, 2, 0.24, &self.disc, &self.sheens[1]),
            ],
            Look::Surface(SurfaceShade::Foam) => &[(Bubble, 14, 0.13, &self.ball, &self.bubble)],
            Look::Gas => &[(Gas, 6, 0.25, &self.ball, &self.gas)],
            Look::Steam => &[(Steam, 6, 0.27, &self.ball, &self.steam)],
            _ => return,
        };
        let tile = f32::from(p.x) * 0.37 + f32::from(p.y) * 0.71 + f32::from(p.z) * 0.53;
        let mut index = 0.;
        for &(kind, count, size, mesh, material) in parts {
            for i in 0..count {
                // Seats spiral out by the golden ratio, so any number of parts covers the cell.
                let phase = (tile + index * 0.618).fract();
                let angle = TAU * (index * 0.618 + tile * 0.4);
                let reach = 0.42 * ((i as f32 + 0.4) / count as f32).sqrt();
                cell.with_child((
                    Name::new("Hazard wisp"),
                    Wisp {
                        kind,
                        seat: Vec2::from_angle(angle) * reach,
                        phase,
                        size: size * (0.8 + 0.4 * phase),
                    },
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_scale(Vec3::ZERO),
                    Visibility::Hidden,
                    NotShadowCaster,
                ));
                index += 1.;
            }
        }
    }
}

/// A flame one unit tall and one wide, standing on its base.
fn tongue() -> Mesh {
    const SIDES: u32 = 7;
    const PROFILE: [(f32, f32); 5] = [
        (0.30, 0.),
        (0.47, 0.14),
        (0.42, 0.32),
        (0.2, 0.66),
        (0., 1.),
    ];
    let mut positions = Vec::new();
    for (radius, height) in PROFILE {
        for side in 0..SIDES {
            let (z, x) = (TAU * side as f32 / SIDES as f32).sin_cos();
            positions.push([radius * x, height, radius * z]);
        }
    }
    let mut indices = Vec::new();
    for ring in 0..PROFILE.len() as u32 - 1 {
        for side in 0..SIDES {
            let next = (side + 1) % SIDES;
            let (a, b) = (ring * SIDES + side, ring * SIDES + next);
            indices.extend([a, a + SIDES, b, b, a + SIDES, b + SIDES]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
    .with_computed_smooth_normals()
}

impl Wisp {
    fn pose(&self, t: f32) -> Transform {
        let turn = TAU * self.phase;
        let seat = Vec3::new(self.seat.x, 0., self.seat.y);
        // One pass from appearing to vanishing, for the parts that rise and are replaced.
        let life = |seconds: f32| (t / seconds + self.phase).fract();
        let fade = |age: f32| (PI * age).sin().max(0.).sqrt();
        match self.kind {
            Kind::Flame => {
                let lick =
                    0.78 + 0.20 * (7.1 * t + turn).sin() + 0.12 * (12.7 * t + 2.3 * turn).sin();
                let lean = Quat::from_euler(
                    EulerRot::XZY,
                    0.16 * (4.3 * t + turn).sin(),
                    0.16 * (5.2 * t + 1.7 * turn).cos(),
                    0.,
                );
                let width = self.size * (0.62 - 0.12 * lick);
                Transform::from_translation(seat)
                    .with_rotation(lean)
                    .with_scale(Vec3::new(width, self.size * lick, width))
            }
            Kind::Ember => {
                let age = life(1.3);
                let sway = 0.07 * (5. * t + turn).sin();
                Transform::from_translation(seat + Vec3::new(sway, 0.15 + 0.75 * age, sway * 0.6))
                    .with_scale(Vec3::splat(self.size * fade(age)))
            }
            Kind::Smoke => {
                let age = life(2.6);
                let drift = Vec3::new(0.18 * age, 0.42 + 0.75 * age, 0.12 * age);
                Transform::from_translation(seat * 0.75 + drift)
                    .with_scale(Vec3::splat(self.size * (0.5 + age) * fade(age)))
            }
            Kind::Sheen => {
                // Thin colour sliding over the slick, just clear of its top.
                let swing = 0.33 * t + turn;
                let slide = Vec3::new(0.09 * swing.cos(), 0.0215, 0.07 * (1.3 * swing).sin());
                let swell = 1. + 0.28 * (0.6 * t + 2. * turn).sin();
                Transform::from_translation(seat * 0.6 + slide)
                    .with_rotation(Quat::from_rotation_y(0.2 * t + turn))
                    .with_scale(Vec3::new(
                        self.size * swell,
                        0.001,
                        self.size * 0.34 / swell,
                    ))
            }
            Kind::Bubble => {
                // Swell slowly, then sink back quickly.
                let age = life(3.4 + self.phase);
                let grown = if age < 0.85 {
                    0.45 + 0.55 * (age / 0.85)
                } else {
                    1. - 0.55 * ((age - 0.85) / 0.15)
                };
                let r = self.size * grown;
                Transform::from_translation(seat + Vec3::Y * 0.02).with_scale(Vec3::new(
                    r,
                    r * 0.62,
                    r,
                ))
            }
            Kind::Gas => {
                // Hangs low and rolls across the floor.
                let swing = 0.55 * t + turn;
                let roll = Vec3::new(
                    0.12 * swing.sin(),
                    CLOUD_FLOOR + 0.2 + 0.3 * self.phase + 0.05 * (1.7 * swing).sin(),
                    0.12 * (0.8 * swing).cos(),
                );
                let swell = 1. + 0.16 * (1.1 * t + 2. * turn).sin();
                Transform::from_translation(seat * 0.8 + roll).with_scale(Vec3::new(
                    self.size * swell,
                    self.size * 0.72 / swell,
                    self.size * swell,
                ))
            }
            Kind::Steam => {
                let age = life(3.1);
                let rise = Vec3::new(0.06 * (t + turn).sin(), CLOUD_FLOOR + 0.12 + 0.95 * age, 0.);
                Transform::from_translation(seat + rise)
                    .with_scale(Vec3::splat(self.size * (0.6 + 0.5 * age) * fade(age)))
            }
        }
    }
}

pub(super) fn animate(
    time: Res<Time>,
    memory: Option<Res<crate::fog::FogMemory>>,
    cells: Query<(&crate::CellPos, &Visibility)>,
    mut wisps: Query<(&Wisp, &ChildOf, &mut Transform, &mut Visibility), Without<crate::CellPos>>,
) {
    for (wisp, parent, mut pose, mut visibility) in &mut wisps {
        let Ok((cell, shown)) = cells.get(parent.parent()) else {
            continue;
        };
        let live = *shown != Visibility::Hidden
            && memory.as_ref().is_none_or(|m| m.visible.contains(&cell.0));
        visibility.set_if_neq(if live {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if live {
            *pose = wisp.pose(time.elapsed_secs());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hazards_keep_moving_inside_their_own_cell() {
        use Kind::*;
        for kind in [Flame, Ember, Smoke, Sheen, Bubble, Gas, Steam] {
            for i in 0..12 {
                let turn = i as f32 / 12.;
                let wisp = Wisp {
                    kind,
                    seat: Vec2::from_angle(TAU * turn) * 0.42,
                    phase: turn,
                    size: 0.1,
                };
                assert_ne!(wisp.pose(1.), wisp.pose(1.3));
                for step in 0..400 {
                    let pose = wisp.pose(step as f32 * 0.05);
                    let p = pose.translation;
                    assert!(p.is_finite() && pose.scale.is_finite());
                    assert!(pose.scale.min_element() >= 0.);
                    assert!(p.x.abs() < 0.5 && p.z.abs() < 0.5, "part {i} at {p}");
                }
            }
        }
    }

    #[test]
    fn hazards_move_only_in_sight() {
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let hazards = Hazards::new(&mut meshes, &mut materials);
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, animate);
        let looks = [
            Look::Surface(SurfaceShade::Fire),
            Look::Surface(SurfaceShade::Oil),
            Look::Surface(SurfaceShade::BurningOil),
            Look::Surface(SurfaceShade::Foam),
            Look::Gas,
            Look::Steam,
        ];
        let p = GridPos { x: 3, y: 4, z: 0 };
        for look in looks {
            let mut commands = app.world_mut().commands();
            let mut cell = commands.spawn((crate::CellPos(p), Visibility::Inherited));
            hazards.dress(&mut cell, look, p);
            let cell = cell.id();
            app.world_mut().flush();
            app.update();
            let parts: Vec<Entity> = app.world().get::<Children>(cell).unwrap().to_vec();
            assert!(!parts.is_empty(), "{look:?}");
            let at = |app: &App| *app.world().get::<Transform>(parts[0]).unwrap();
            let before = at(&app);
            let step = |app: &mut App| {
                app.world_mut()
                    .resource_mut::<Time>()
                    .advance_by(std::time::Duration::from_millis(400));
                app.update();
            };
            step(&mut app);
            assert_ne!(at(&app), before, "{look:?}");
            app.world_mut().entity_mut(cell).insert(Visibility::Hidden);
            step(&mut app);
            let held = at(&app);
            step(&mut app);
            assert_eq!(at(&app), held, "{look:?}");
            assert_eq!(
                app.world().get::<Visibility>(parts[0]),
                Some(&Visibility::Hidden)
            );
        }
    }
}
