//! Local trajectories in the miniature. Nothing here advances campaign time.
use super::{
    geometry::*,
    skyline::{BASIN, TRACK_Y, TRANSIT},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CAR_PITCH: f32 = 1.28 / TRANSIT;

#[derive(Component, Clone, Copy)]
pub(super) enum Motion {
    Car(f32),
    Ferry {
        phase: f32,
        radius: f32,
        height: f32,
        speed: f32,
    },
    Jets,
    Ripple(f32),
}

impl Motion {
    fn pose(self, t: f32) -> Transform {
        match self {
            Self::Car(phase) => {
                let a = phase + t * 0.31;
                Transform::from_translation(radial(a) * TRANSIT + up(TRACK_Y))
                    .with_rotation(Quat::from_rotation_y(a))
            }
            Self::Ferry {
                phase,
                radius,
                height,
                speed,
            } => {
                let a = phase + speed * t;
                let p = radial(a) * radius + up(height + 0.28 * (a * 4.).sin());
                Transform::from_translation(p).with_rotation(
                    Quat::from_rotation_y(a)
                        * Quat::from_rotation_x(-0.16)
                        * Quat::from_rotation_z(0.07 * (4. * a).cos()),
                )
            }
            Self::Jets => Transform::from_translation(BASIN + up(1.34)).with_scale(Vec3::new(
                1.,
                1. + 0.09 * (t * 2.8).sin() + 0.04 * (t * 5.2).sin(),
                1.,
            )),
            Self::Ripple(offset) => {
                let k = (t * 0.68 + offset).fract().max(0.001);
                Transform::from_translation(BASIN + up(1.35)).with_scale(Vec3::new(k, 1. - k, k))
            }
        }
    }
}

#[derive(Resource)]
pub(super) struct Pools(pub Handle<StandardMaterial>);

pub(super) fn animate(
    time: Res<Time>,
    mut movers: Query<(&Motion, &mut Transform)>,
    pools: Res<Pools>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if let Some(mut pool) = materials.get_mut(&pools.0) {
        pool.uv_transform.translation =
            Vec2::new(0.05, 0.03) * (time.elapsed_secs_f64() % 100.) as f32;
    }
    for (motion, mut transform) in &mut movers {
        *transform = motion.pose(time.elapsed_secs());
    }
}

fn tram() -> Batch {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    for (y, l, h, w, c) in [
        (0.06, 1.12, 0.11, 0.34, GLASS),
        (0.15, 1.21, 0.14, 0.43, IVORY),
        (0.21, 1.23, 0.05, 0.44, BRASS),
        (0.31, 1.19, 0.16, 0.42, SUN.tint(0x12374a)),
        (0.41, 1.16, 0.07, 0.44, IVORY),
        (0.46, 0.94, 0.04, 0.34, COPPER),
    ] {
        m.block(up(y), v(l, h, w), 0., c);
    }
    for i in -2..=2 {
        m.block(
            v(i as f32 * 0.22, 0.31, 0.),
            v(0.035, 0.17, 0.433),
            0.,
            STONE,
        );
    }
    m
}

fn ferry() -> Batch {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    // Sew elliptical cross sections into a ribbed envelope above the cabin.
    for i in 0..14 {
        let point = |i: usize, j: usize| {
            let u = i as f32 * TAU / 28.;
            let a = j as f32 * TAU / 16.;
            v(
                -1.18 * u.cos(),
                0.35 * u.sin() * a.cos(),
                0.41 * u.sin() * a.sin(),
            )
        };
        for j in 0..16 {
            let c = match (i, j) {
                (3 | 11, _) => BRASS,
                (_, 3 | 12) => COPPER,
                (_, 4..=11) => GLASS,
                _ => IVORY,
            };
            m.quad(
                [
                    point(i, j),
                    point(i, j + 1),
                    point(i + 1, j + 1),
                    point(i + 1, j),
                ],
                c,
            );
        }
    }
    m.block(v(-0.93, 0.16, 0.), v(0.28, 0.56, 0.055), 0., COPPER);
    m.block(v(-0.92, 0., 0.), v(0.32, 0.06, 1.), 0., BRASS);
    m.block(v(0.17, -0.345, 0.), v(0.76, 0.18, 0.32), 0., STONE);
    m.block(v(0.17, -0.348, 0.), v(0.8, 0.09, 0.33), 0., GLASS);
    m.block(v(0.51, -0.36, 0.), v(0.14, 0.065, 0.35), 0., SUN);
    m
}

fn fountain() -> Batch {
    let mut m = Batch::enamel();
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let w = tangent(a) * 0.039;
        let point = |j: usize| {
            let k = j as f32 / 16.;
            radial(a) * (0.1 + k) + up((4.5 + 1.9 * (i % 2) as f32) * k * (1. - k))
        };
        for j in 0..16 {
            let (p, q) = (point(j), point(j + 1));
            let c = if j < 6 {
                SUN.tint(0x87f0e9)
            } else {
                SUN.tint(0xe2ffff)
            };
            m.quad([p - w, p + w, q + w, q - w], c);
            m.quad([p + w, p - w, q - w, q + w], c);
        }
        m.drum(point(16), 0.1, 0.042, 0.16, 6, SUN.tint(0xbfffff));
    }
    m.drum(Vec3::ZERO, 0.19, 0.075, 2.08, 10, SUN.tint(0xaaffff));
    m.drum(up(2.), 0.08, 0.17, 0.19, 9, SUN.tint(0xeaffff));
    m
}

pub(super) fn populate(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    mat: Handle<StandardMaterial>,
) {
    let mut ripple = Batch::enamel();
    ripple.ring(Vec3::ZERO, 1.14, 0.046, 0.024, SUN.tint(0xabf8ed));
    let mut spawn = |mesh: &Handle<Mesh>, motion: Motion| {
        commands.spawn((
            ChildOf(root),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            motion,
            motion.pose(0.),
        ));
    };
    let train = meshes.add(tram().mesh());
    for i in 0..3 {
        for j in 0..4 {
            spawn(
                &train,
                Motion::Car(i as f32 * TAU / 3. - j as f32 * CAR_PITCH),
            );
        }
    }
    let ship = meshes.add(ferry().mesh());
    for (phase, radius, height, speed) in [
        (2.24, 12., 7.3, 0.118),
        (3.44, 18., 9.4, 0.082),
        (4.12, 23., 6.5, 0.058),
    ] {
        spawn(
            &ship,
            Motion::Ferry {
                phase,
                radius,
                height,
                speed,
            },
        );
    }
    spawn(&meshes.add(fountain().mesh()), Motion::Jets);
    let wave = meshes.add(ripple.mesh());
    for i in 0..3 {
        spawn(&wave, Motion::Ripple(i as f32 / 3.));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coaches_follow_the_curve_without_overlapping() {
        for t in [0., 3., 10., 60.] {
            let p = Motion::Car(0.).pose(t);
            let q = Motion::Car(-CAR_PITCH).pose(t);
            let radius = p.translation - up(TRACK_Y);
            assert!((radius.length() - TRANSIT).abs() < 0.001);
            assert!(radius.dot(*p.right()).abs() < 0.001);
            assert!((1.23..1.3).contains(&q.translation.distance(p.translation)));
        }
    }
}
