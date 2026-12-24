//! Local trajectories in the miniature. Nothing here advances campaign time.
use super::{
    geometry::*,
    landmarks::{self, BANDS, PANORAMA},
    skyline::{BASIN, TRACK_Y, TRANSIT},
    wards::Shown,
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
    Traffic {
        phase: f32,
        lane: f32,
    },
    Walker {
        phase: f32,
        lane: f32,
        // Zero for the coat and head, +/-1 for the two legs.
        limb: f32,
    },
    Newsband {
        height: f32,
        speed: f32,
    },
    Cascade {
        phase: f32,
        side: f32,
    },
    Jets,
    Ripple(f32),
    /// Traffic that crosses one ward and comes round again.
    Lane {
        heading: f32,
        radius: f32,
        phase: f32,
        pace: f32,
        lift: f32,
    },
    /// Someone walking to and fro in front of a landmark.
    Stroll {
        centre: Vec3,
        radius: f32,
        from: f32,
        to: f32,
        phase: f32,
    },
    /// A light that is on for part of every beat.
    Blink {
        at: Vec3,
        phase: f32,
        rate: f32,
        lit: f32,
    },
}

impl Motion {
    pub(super) fn pose(self, t: f32) -> Transform {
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
            Self::Traffic { phase, lane } => {
                let a = phase + t * lane * 0.224;
                Transform::from_translation(radial(a) * (6.76 + lane * 0.156) + up(0.123))
                    .with_rotation(Quat::from_rotation_y(
                        a + if lane < 0. { TAU * 0.5 } else { 0. },
                    ))
            }
            Self::Walker { phase, lane, limb } => {
                let a = phase + t * lane * 0.055;
                let stride = (t * 7.6 + phase * 11.).sin();
                let swing = 0.49 * stride;
                let hips = radial(a) * (5.39 + lane * 0.062 + limb * 0.014)
                    + up(0.146 + 0.087 * swing.cos());
                let angle = if limb == 0. {
                    0.04 * stride
                } else {
                    swing * limb
                };
                Transform::from_translation(hips)
                    .with_rotation(Quat::from_rotation_y(a) * Quat::from_rotation_z(angle))
            }
            Self::Newsband { height, speed } => Transform::from_translation(PANORAMA + up(height))
                .with_rotation(Quat::from_rotation_y(t * speed)),
            Self::Cascade { phase, side } => {
                let t = (phase + t * 0.94).fract();
                let p = BASIN + Vec3::new(side * 2.17, 2.69 - 1.56 * t * t, 0.25 + 0.17 * t);
                Transform::from_translation(p).with_scale(Vec3::new(1., 0.55 + 1.4 * t, 1.))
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
            Self::Lane {
                heading,
                radius,
                phase,
                pace,
                lift,
            } => {
                let k = (phase + t * pace).rem_euclid(1.);
                let a = heading + (k - 0.5) * TAU / 4.;
                let p = radial(a) * radius;
                // Shrink out of sight at the ward's edge and behind the landmarks' grounds.
                let open = (k.min(1. - k) * 14.).min(1.)
                    * if landmarks::reserved(p, 0.3) { 0. } else { 1. };
                Transform::from_translation(p + up(0.1 + lift * open))
                    .with_rotation(Quat::from_rotation_y(
                        a + if pace < 0. { TAU * 0.5 } else { 0. },
                    ))
                    .with_scale(Vec3::splat(open.max(0.001) * 1.15))
            }
            Self::Stroll {
                centre,
                radius,
                from,
                to,
                phase,
            } => {
                let k = (phase + t * 0.06).fract() * 2.;
                let (k, back) = if k < 1. { (k, 0.) } else { (2. - k, TAU * 0.5) };
                let a = from.lerp(to, k);
                let step = (t * 7.6 + phase * 11.).sin().abs();
                Transform::from_translation(centre + radial(a) * radius + up(0.17 + 0.02 * step))
                    .with_rotation(Quat::from_rotation_y(a + back))
                    .with_scale(Vec3::splat(1.7))
            }
            Self::Blink {
                at,
                phase,
                rate,
                lit,
            } => {
                let on = (phase + t * rate).fract() < lit;
                Transform::from_translation(at).with_scale(Vec3::splat(if on {
                    1.4
                } else {
                    0.001
                }))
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
    title: Option<Res<super::title::Menu>>,
    preferences: Option<Res<super::title::Preferences>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let seconds = if title.is_some() {
        if preferences.is_some_and(|p| p.still) {
            0.
        } else {
            0.62 * time.elapsed_secs()
        }
    } else {
        time.elapsed_secs()
    };
    if let Some(mut pool) = materials.get_mut(&pools.0) {
        pool.uv_transform.translation = Vec2::new(0.05, 0.03) * (seconds % 100.);
    }
    for (motion, mut transform) in &mut movers {
        *transform = motion.pose(seconds);
    }
}

pub(super) fn taxi(paint: Paint) -> Batch {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    m.block(up(0.074), v(0.38, 0.101, 0.177), 0., paint);
    m.block(up(0.145), v(0.244, 0.066, 0.156), 0., GLASS.tint(0x22455a));
    m.block(up(0.184), v(0.209, 0.021, 0.158), 0., IVORY);
    for s in [-1., 1.] {
        m.block(v(0.19, 0.08, 0.054 * s), v(0.015, 0.032, 0.051), 0., SUN);
        for x in [-0.117, 0.117] {
            m.block(
                v(x, 0.035, s * 0.085),
                v(0.068, 0.068, 0.025),
                0.,
                GLASS.tint(0x1f303b),
            );
        }
    }
    m
}
pub(super) fn walker(coat: Paint) -> Batch {
    let mut m = Batch::enamel();
    m.drum(up(-0.018), 0.039, 0.032, 0.086, 7, coat);
    m.drum(up(0.069), 0.023, 0.026, 0.043, 7, SHADE);
    m.disk(up(0.105), 0.027, 0.013, GLASS.tint(0x3b302f));
    m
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
        let mut e = commands.spawn((
            ChildOf(root),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            motion,
            motion.pose(0.),
        ));
        // The promenade empties with the Hub.
        if let Motion::Walker { phase, .. } = motion {
            e.insert(Shown::person(0, (phase.abs() * 7.) as usize));
        }
    };
    let mut leg = Batch::enamel();
    leg.beam(Vec3::ZERO, up(-0.077), 0.023, GLASS.tint(0x193141));
    let leg = meshes.add(leg.mesh());
    for (level, h) in BANDS.into_iter().enumerate() {
        let mut band = Batch::enamel();
        for (i, a) in super::skyline::angles(48) {
            let colour = [LIGHT, SUN.tint(0x53cdce), IVORY, CLAY][(i / 6 + level) % 4];
            band.block(radial(a) * 1.224, Vec3::new(0.14, 0.18, 0.024), a, colour);
        }
        spawn(
            &meshes.add(band.mesh()),
            Motion::Newsband {
                height: h + 0.59,
                speed: [0.33, -0.45, 0.26][level],
            },
        );
    }
    for (i, paint) in [CLAY, SUN, IVORY, COPPER].into_iter().enumerate() {
        let cab = meshes.add(taxi(paint).mesh());
        let pedestrian = meshes.add(walker(paint).mesh());
        for lane in [-1., 1.] {
            for j in 0..3 {
                let phase = TAU * (j * 4 + i) as f32 / 12. + lane * 0.31;
                spawn(&cab, Motion::Traffic { phase, lane });
                for offset in [0., 0.037] {
                    for (mesh, limb) in [(&pedestrian, 0.), (&leg, -1.), (&leg, 1.)] {
                        spawn(
                            mesh,
                            Motion::Walker {
                                phase: phase + offset,
                                lane,
                                limb,
                            },
                        );
                    }
                }
            }
        }
    }
    let mut foam = Batch::enamel();
    foam.block(
        Vec3::ZERO,
        Vec3::new(0.338, 0.057, 0.04),
        0.,
        SUN.tint(0xcbffff),
    );
    let drop = meshes.add(foam.mesh());
    for side in [-1., 1.] {
        for i in 0..5 {
            spawn(
                &drop,
                Motion::Cascade {
                    side,
                    phase: i as f32 / 5.,
                },
            );
        }
    }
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
    fn signs_turn_in_place_and_the_promenade_stays_clear_of_traffic() {
        let band = Motion::Newsband {
            height: BANDS[0] + 0.59,
            speed: 0.33,
        };
        assert_eq!(band.pose(0.).translation, band.pose(1.).translation);
        assert_ne!(band.pose(0.).rotation, band.pose(1.).rotation);
        for lane in [-1., 1.] {
            for t in [0., 7., 42.] {
                let taxi = Motion::Traffic { phase: 1., lane }.pose(t);
                let body = Motion::Walker {
                    phase: 1.,
                    lane,
                    limb: 0.,
                }
                .pose(t);
                let radius = |t: Transform| t.translation.xz().length();
                assert!((radius(taxi) - 6.75).abs() < 0.22);
                assert!((radius(body) - 5.39).abs() < 0.10);
            }
        }
    }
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
