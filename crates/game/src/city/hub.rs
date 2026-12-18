//! The three institutions share one planted terrace, one district and the
//! city's material batches. All positions here are local to the miniature.
use super::{
    geometry::*,
    skyline::{angles, arcade},
    texture::Finish,
};
use bevy::prelude::*;

const TERRACE: f32 = 2.55;
pub(super) const SENATE: Vec3 = Vec3::new(-1.94, TERRACE, 0.63);
pub(super) const RESERVE: Vec3 = Vec3::new(1.89, TERRACE, 0.34);
pub(super) const WELLSPRING: Vec3 = Vec3::new(0., TERRACE, -1.7);
const TEAL: Paint = GLASS.tint(0x27525a);

pub(super) fn build(m: &mut Batch) {
    plaza(m);
    senate(m);
    wellspring(m);
    reserve(m);
}

// A tapered stone shaft with a stepped foot, brass collar and projecting capital.
fn column(m: &mut Batch, p: Vec3, h: f32) {
    m.drum(p, 0.119, 0.101, 0.12, 8, STONE);
    m.band(p + up(0.12), 0.083, 0.069, h - 0.31, 8, IVORY);
    m.band(p + up(h - 0.19), 0.078, 0.083, 0.054, 8, BRASS);
    m.drum(p + up(h - 0.136), 0.087, 0.133, 0.136, 8, IVORY);
}

fn senate(m: &mut Batch) {
    let p = SENATE;
    for i in 0..5 {
        m.disk(
            p + up(0.06 * i as f32),
            1.75 - 0.069 * i as f32,
            0.06,
            STONE,
        );
    }
    m.disk(p + up(0.30), 1.06, 1.31, TEAL);
    for (i, a) in angles(20) {
        column(m, p + radial(a) * 1.32 + up(0.30), 1.31);
        // Deep reveals behind the freestanding colonnade.
        m.block(
            p + radial(a) * 1.055 + up(0.975),
            Vec3::new(0.13, 1.26, 0.09),
            a,
            STONE,
        );
        if i % 5 == 0 {
            m.block(
                p + radial(a + 0.157) * 1.07 + up(0.79),
                Vec3::new(0.19, 0.96, 0.04),
                a + 0.157,
                BRASS,
            );
        }
    }
    m.disk(p + up(1.61), 1.49, 0.12, IVORY);
    m.disk(p + up(1.73), 1.53, 0.055, BRASS);
    m.band(p + up(1.785), 1.53, 1.14, 0.13, 40, COPPER);
    m.disk(p + up(1.915), 1.15, 0.20, STONE);
    for (_, a) in angles(24) {
        m.block(
            p + radial(a) * 1.15 + up(2.015),
            Vec3::new(0.123, 0.107, 0.03),
            a,
            TEAL,
        );
    }
    // Shallow copper saucer, with raised seams running up to the oculus.
    let profile = [
        (2.115, 1.20),
        (2.26, 1.02),
        (2.40, 0.75),
        (2.49, 0.44),
        (2.52, 0.24),
    ];
    for pair in profile.windows(2) {
        let [(y, r), (top, outer)] = [pair[0], pair[1]];
        m.band(p + up(y), r, outer, top - y, 40, COPPER);
        for (_, a) in angles(20) {
            let w = tangent(a) * 0.016;
            let lo = p + up(y + 0.012) + radial(a) * r;
            let hi = p + up(top + 0.012) + radial(a) * outer;
            m.quad([lo - w, lo + w, hi + w, hi - w], BRASS);
        }
    }
    m.disk(p + up(2.51), 0.25, 0.065, BRASS);
    m.drum(p + up(2.575), 0.188, 0.12, 0.061, 8, GLASS);
}

// Diamond sections give each rib a lit edge, a shaded edge and a solid
// underside visible as the camera rises over the petals.
fn rib(m: &mut Batch, a: f32, profile: &[(f32, f32, f32)], paint: Paint) {
    let section = |(y, r, w)| {
        let mid = WELLSPRING + up(y) + radial(a) * r;
        let x = tangent(a) * w;
        let z = radial(a) * (w * 0.48);
        [mid - x, mid + z, mid + x, mid - z]
    };
    for pair in profile.windows(2) {
        let lo = section(pair[0]);
        let hi = section(pair[1]);
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.quad([lo[i], lo[j], hi[j], hi[i]], paint);
        }
    }
}

fn wellspring(m: &mut Batch) {
    let p = WELLSPRING;
    m.drum(p, 1.38, 1.2, 0.24, 24, IVORY);
    m.band(p + up(0.24), 1.2, 0.75, 1.54, 24, TEAL);
    m.band(p + up(1.78), 0.75, 0.55, 3.62, 24, GLASS);
    for (y, r) in [(0.36, 1.18), (1.77, 0.76), (4.54, 0.62), (5.34, 0.57)] {
        m.disk(p + up(y), r, 0.075, BRASS);
    }
    // Alternate tall petals which curl inward with shorter outward points.
    for (i, a) in angles(12) {
        rib(
            m,
            a,
            &[
                (0., 1.46, 0.22),
                (0.44, 1.23, 0.20),
                (1.78, 0.79, 0.137),
                (3.84, 0.66, 0.09),
                (4.87, 0.615, 0.102),
                (5.52, 0.63, 0.15),
            ],
            IVORY,
        );
        if i % 2 == 0 {
            rib(
                m,
                a,
                &[
                    (4.6, 0.66, 0.012),
                    (5.35, 0.68, 0.143),
                    (5.95, 0.83, 0.204),
                    (6.43, 1.02, 0.263),
                    (6.87, 1.083, 0.203),
                    (7.29, 0.98, 0.105),
                    (7.98, 0.61, 0.009),
                ],
                BRASS,
            );
        } else {
            rib(
                m,
                a,
                &[
                    (5.02, 0.65, 0.012),
                    (5.62, 0.73, 0.163),
                    (6.06, 0.98, 0.173),
                    (6.48, 1.36, 0.007),
                ],
                BRASS,
            );
        }
    }
    m.band(p + up(5.4), 0.57, 0.81, 0.76, 24, BRASS);
    m.band(p + up(6.16), 0.81, 0.63, 0.13, 24, BRASS);
    m.band(p + up(6.29), 0.63, 0.657, 0.49, 12, LIGHT);
    m.band(p + up(6.78), 0.657, 0.40, 0.48, 12, LIGHT);
    m.drum(p + up(7.26), 0.40, 0.01, 0.37, 12, LIGHT);
}

fn reserve(m: &mut Batch) {
    let v = Vec3::new;
    let p = RESERVE;
    m.block(p + up(0.22), v(3.47, 0.44, 2.47), 0., STONE);
    m.block(p + v(0., 1.59, -0.42), v(3.32, 2.33, 1.42), 0., IVORY);
    m.block(p + v(0., 1.41, 0.30), v(1.67, 1.94, 0.08), 0., TEAL);
    m.block(p + v(0., 1.04, 0.37), v(0.39, 1.20, 0.09), 0., BRASS);
    for sign in [-1., 1.] {
        let wing = p + Vec3::X * (sign * 1.24);
        m.block(wing + up(1.66), v(0.90, 2.47, 2.30), 0., STONE);
        for y in [0.94, 1.95] {
            for j in -1..=1 {
                let side = wing + v(sign * 0.45, y, j as f32 * 0.72);
                m.block(side, v(0.04, 0.62, 0.31), 0., TEAL);
                m.block(side - up(0.33), v(0.11, 0.065, 0.4), 0., IVORY);
            }
            let window = wing + v(0., y, 1.16);
            m.block(window, v(0.39, 0.64, 0.04), 0., TEAL);
            m.block(window, v(0.036, 0.64, 0.085), 0., BRASS);
            for offset in [-0.35, 0.35] {
                m.block(window + up(offset), v(0.51, 0.065, 0.14), 0., IVORY);
            }
        }
        for y in [0.50, 1.41, 2.50, 2.90] {
            m.block(wing + up(y), v(0.97, 0.10, 2.38), 0., IVORY);
        }
        m.block(wing + up(2.97), v(0.86, 0.09, 2.25), 0., BRASS);
        m.block(wing + up(3.06), v(0.71, 0.13, 2.11), 0., COPPER);
        m.block(wing + v(0., 0.29, 1.39), v(0.91, 0.20, 0.34), 0., JADE);
        m.tree(wing + v(0., 0.39, 1.39), 0.75, 4);
    }
    for i in 0..6 {
        column(m, p + v(-0.71 + 0.284 * i as f32, 0.44, 1.04), 1.90);
    }
    for i in 0..8 {
        m.block(
            p + v(0., 0.028 + i as f32 * 0.055, 2.08 - i as f32 * 0.115),
            v(1.53, 0.057, 0.124),
            0.,
            STONE,
        );
    }
    m.block(p + v(0., 2.45, 0.56), v(1.85, 0.23, 1.48), 0., IVORY);
    m.block(p + v(0., 2.56, 0.57), v(1.94, 0.075, 1.52), 0., BRASS);
    // Triangular pediment with a deep raking cornice and pitched copper roof.
    let peak = p + v(0., 3.02, 1.30);
    let left = p + v(-0.98, 2.59, 1.30);
    let right = p + v(0.98, 2.59, 1.30);
    m.quad([left, right, peak, peak], SHADE);
    for (a, b) in [(left, peak), (peak, right)] {
        let depth = Vec3::NEG_Z * 2.46;
        let lip = v(0., 0.065, 0.08);
        m.quad([a, b, b + lip, a + lip], IVORY);
        m.quad([a + lip, b + lip, b + lip + depth, a + lip + depth], COPPER);
    }
    for i in -3_i32..=3 {
        let h = 0.29 - i.abs() as f32 * 0.069;
        m.block(
            p + v(i as f32 * 0.16, 2.61 + h * 0.5, 1.32),
            v(0.088, h, 0.066),
            0.,
            BRASS,
        );
    }
}

fn plaza(m: &mut Batch) {
    arcade(m, up(0.1), 5.18, 0.96, 42);
    arcade(m, up(1.22), 4.05, 0.96, 32);
    m.disk(up(2.32), 4.04, 0.23, IVORY);
    m.ring(up(TERRACE), 3.97, 0.12, 0.08, STONE);
    for (i, a) in angles(64) {
        if (i + 1) % 16 < 3 {
            continue;
        }
        let p = radial(a) * 4.64 + up(1.21);
        m.tree(p, 0.68 + 0.16 * (i % 4) as f32, i);
        let edge = radial(a) * 5.16 + up(1.24);
        let drop = 0.14 + 0.072 * (i % 5) as f32;
        m.drum(
            edge - up(drop),
            0.04,
            0.26,
            drop + 0.07,
            7,
            if i % 2 == 0 { JADE } else { GRASS },
        );
    }
    for sign in [-1., 1.] {
        for i in 0..7 {
            let a = sign * (0.15 + i as f32 * 0.15);
            let p = radial(a) * 3.64 + up(TERRACE);
            m.block(p + up(0.083), Vec3::new(0.55, 0.17, 0.39), a, JADE);
            if i % 2 == 0 {
                m.tree(p + up(0.15), 0.58 + 0.12 * (i % 3) as f32, i);
            } else {
                for j in -1..=1 {
                    m.drum(
                        p + up(0.16) + tangent(a) * (j as f32 * 0.16),
                        0.094,
                        0.064,
                        0.082,
                        6,
                        if j == 0 { SUN } else { CLAY },
                    );
                }
            }
        }
    }
    for i in 0..12 {
        m.block(
            Vec3::new(0., 1.28 + 0.115 * i as f32, 5.22 - 0.115 * i as f32),
            Vec3::new(0.87, 0.12, 0.127),
            0.,
            STONE,
        );
    }
    for (i, a) in angles(42) {
        if i == 0 || i % 3 != 0 {
            continue;
        }
        let p = radial(a) * 5.24 + up(1.19);
        let x = tangent(a) * 0.13;
        let hem = p - up(0.48);
        let color = Paint(Finish::Canvas, if i % 2 == 0 { 0x237a76 } else { 0xcb5136 });
        m.quad([hem - x, hem + x, p + x, p - x], color);
        m.quad([hem - up(0.15), hem + x, hem - x, hem - x], color);
        m.block(p + up(0.014), Vec3::new(0.38, 0.035, 0.06), a, BRASS);
        m.block(
            hem + up(0.08) + radial(a) * 0.01,
            Vec3::new(0.26, 0.046, 0.01),
            a,
            SUN,
        );
    }
    m.ring(up(0.09), 5.92, 0.69, 0.08, WATER);
    for r in [5.55, 6.29] {
        m.ring(up(0.1), r, 0.08, 0.105, IVORY);
    }
    for (_, a) in angles(8) {
        m.block(
            radial(a) * 5.9 + up(0.22),
            Vec3::new(0.7, 0.1, 1.56),
            a,
            STONE,
        );
    }
}
