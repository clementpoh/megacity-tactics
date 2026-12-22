//! The Senate drum. Each quarter of the visitors' gallery cuts away with
//! its own wall. All the masonry lies beyond the 24 × 24 playable square.
mod furniture;
use super::*;
pub(super) use furniture::Furniture;
pub use furniture::VotingLight;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const GOLD: Paint = BRASS.tint(0xe1a34e);
const INK: Paint = NAVY.tint(0x142d37);
const PATINA: Paint = COPPER.tint(0x24615f);
const WINE: Paint = RED.tint(0x761731);
const VELVET: Paint = RED.tint(0xb52f47);
const WALNUT: Paint = OAK.tint(0x512820);
const PANEL: Paint = OAK.tint(0x83432a);

// Wall coordinates for a bay on the circular drum, positive depth inward.
fn point(angle: f32, x: f32, height: f32, depth: f32) -> Vec3 {
    tangent(angle) * x + up(height) + radial(angle) * (depth - 20.)
}

pub(super) fn chamber(base: &mut Batch, m: &mut Batch, gate: f32, quarter: u32) {
    let north = quarter == 0;
    let speaker = quarter == 2;
    // Marble apron joins the square map to the circular colonnade.
    for i in 0..48 {
        let edge = |j: i32| {
            let a = FRAC_PI_4 - j as f32 * FRAC_PI_2 / 48.;
            (radial(a) * (-12. / a.cos()), -radial(a) * 20.)
        };
        let (a, b) = edge(i);
        let (c, d) = edge(i + 1);
        base.quad(
            [a, c, d, b].map(|p| p + up(0.082)),
            if (i / 3) % 2 == 0 { STONE } else { IVORY },
        );
        for r in [17.34, 17.53] {
            base.beam(b * r / 20. + up(0.09), d * r / 20. + up(0.09), 0.048, GOLD);
        }
    }
    base.block(v(gate, 0.098, -16.), v(1.35, 0.024, 8.), 0., WINE);
    for s in [-1., 1.] {
        base.block(
            v(gate + s * 0.61, 0.115, -16.),
            v(0.032, 0.01, 8.),
            0.,
            GOLD,
        );
    }
    // Brass sill at the last playable square, with breaks at the exits.
    for side in [-1., 1.] {
        let width = 11.12 - side * gate;
        base.block(
            v(side * (12. - width * 0.5), 0.126, -12.12),
            v(width, 0.084, 0.23),
            0.,
            WALNUT,
        );
        base.block(
            v(side * (12. - width * 0.5), 0.172, -12.085),
            v(width, 0.016, 0.067),
            0.,
            GOLD,
        );
        // Public benches beyond the square follow the drum. Keep the aisles
        // leading to the clock, the exit and the lift completely clear.
        for j in 0..6 {
            let a = side * (0.241 + j as f32 * 0.059);
            if north && side > 0. && j >= 4 {
                continue;
            }
            for (d, h) in [(4.76, 0.), (3.63, 0.28)] {
                for (z, y, w, t, c) in [
                    (0., 0.08 + h * 0.5, 1.11, 0.11 + h, PANEL),
                    (0., 0.27 + h, 0.53, 0.31, WALNUT),
                    (0., 0.47 + h, 0.59, 0.105, WINE),
                    (-0.29, 0.64 + h, 0.092, 0.61, WALNUT),
                    (-0.22, 0.68 + h, 0.065, 0.36, VELVET),
                    (-0.29, 0.96 + h, 0.13, 0.045, GOLD),
                ] {
                    let centre = point(a, 0., y, d + z);
                    m.block(centre, v((20. - d) * 0.058, t, w), a, c);
                }
            }
        }
    }
    let step = FRAC_PI_2 / 7.;
    for i in -3_i32..=3 {
        let a = step * i as f32;
        let block = |m: &mut Batch, y, d, size, color| m.block(point(a, 0., y, d), size, a, color);
        // Recessed walnut portals below two swept public galleries.
        block(m, 7., -0.23, v(4.64, 14., 0.36), INK);
        for (h, w, d, c) in [
            (0.24, 0.33, 0.37, WALNUT),
            (2.96, 0.19, 0.35, GOLD),
            (3.23, 0.48, 1.84, WALNUT),
            (3.47, 0.08, 1.9, GOLD),
            (6.81, 0.42, 1.34, STONE),
            (7.05, 0.09, 1.39, GOLD),
            (11.97, 0.31, 1.74, IVORY),
            (12.3, 0.42, 1.84, PATINA),
            (12.55, 0.12, 1.97, GOLD),
            (13.24, 1.24, 0.7, STONE),
            (13.9, 0.18, 1.57, INK),
        ] {
            block(m, h, d * 0.5, v(4.55, w, d), c);
        }
        for x in [-0.75, 0.75] {
            let p = point(a, x, 0., 0.);
            for (height, width, thick, depth, paint) in [
                (1.57, 1.47, 2.73, 0.12, PANEL),
                (1.61, 1.24, 2.44, 0.21, WALNUT),
                (1.72, 1.12, 1.94, 0.24, PANEL),
                (2.15, 0.89, 0.83, 0.28, PATINA),
                (1.36, 0.11, 0.34, 0.31, GOLD),
            ] {
                m.block(
                    p + up(height) + radial(a) * depth,
                    v(width, thick, 0.09),
                    a,
                    paint,
                );
            }
        }
        for s in [-1., 1.] {
            m.block(point(a, 1.58 * s, 1.6, 0.38), v(0.17, 2.92, 0.25), a, STONE);
            m.block(
                point(a, 1.58 * s, 2.21, 0.58),
                v(0.19, 0.53, 0.17),
                a,
                LIGHT.tint(0xffebb0),
            );
        }
        for j in -4..=4 {
            m.block(
                point(a, j as f32 * 0.45, 12.15, 1.79),
                v(0.17, 0.23, 0.23),
                a,
                GOLD,
            );
        }
        for j in -2..=2 {
            m.block(
                point(a, j as f32 * 0.68, 13.25, 0.71),
                v(0.39, 0.73, 0.13),
                a,
                PATINA,
            );
        }
        let central = i == 0 && speaker;
        if central {
            clock(m);
        } else {
            window(m, a);
        }
        for (y, depth) in [(3.52, 1.76), (7.1, 1.24)] {
            if central && y > 6. {
                continue;
            }
            block(m, y + 0.34, depth, v(4.14, 0.72, 0.21), WALNUT);
            for j in -3..=3 {
                let x = j as f32 * 0.57;
                m.block(
                    point(a, x, y + 0.34, depth + 0.11),
                    v(0.52, 0.53, 0.05),
                    a,
                    PANEL,
                );
                m.block(
                    point(a, x, y + 0.34, depth + 0.15),
                    v(0.37, 0.38, 0.05),
                    a,
                    WALNUT,
                );
            }
            block(m, y + 0.73, depth, v(4.19, 0.09, 0.32), GOLD);
            if y < 6. {
                block(m, 5.39, 0.14, v(3.72, 2.5, 0.16), PATINA);
                for x in [-1.48, -0.74, 0., 0.74, 1.48] {
                    m.block(point(a, x, 5.34, 0.24), v(0.052, 2.5, 0.05), a, GOLD);
                }
                for side in [-1., 1.] {
                    curtain(m, a, side, central);
                }
            }
        }
        // In the service quarter the lift carries the lower colonnade.
        if !north || i.abs() < 2 {
            column(m, point(a - step * 0.5, 0., 0.1, 1.85));
        }
    }
    if speaker {
        for side in [-1., 1.] {
            column(m, v(side * 2.53, 0.1, -15.77));
            banner(m, side);
        }
        m.block(v(0., 3.33, -16.86), v(4.87, 0.33, 2.88), 0., WALNUT);
        for (y, depth, h, c) in [
            (3.54, 0.38, 0.13, GOLD),
            (3.93, 0.32, 0.7, WINE),
            (4.33, 0.39, 0.11, GOLD),
        ] {
            m.block(v(0., y, -15.52), v(4.85, h, depth), 0., c);
        }
        for i in -5..=5 {
            m.block(
                v(i as f32 * 0.36, 3.93, -15.34),
                v(0.041, 0.65, 0.04),
                0.,
                GOLD,
            );
        }
        crest(m, v(0., 3.88, -15.25), 0.59);
    }
}

fn column(m: &mut Batch, p: Vec3) {
    for (y, r, h, c) in [
        (0., 0.57, 0.24, IVORY),
        (0.24, 0.51, 0.13, GOLD),
        (0.37, 0.46, 0.19, STONE),
        (10.98, 0.4, 0.12, GOLD),
        (11.1, 0.47, 0.19, STONE),
        (11.29, 0.53, 0.11, GOLD),
        (11.4, 0.61, 0.34, IVORY),
    ] {
        m.drum(p + up(y), r, r, h, 20, c);
    }
    m.drum(p + up(0.56), 0.408, 0.328, 10.42, 20, STONE);
    for j in 0..16 {
        let n = radial(j as f32 * TAU / 16.);
        m.beam(
            p + n * 0.398 + up(0.56),
            p + n * 0.323 + up(10.98),
            0.066,
            IVORY,
        );
    }
}

// Pleats follow a gathered edge. The hem and braid follow the same curves.
fn curtain(m: &mut Batch, a: f32, side: f32, box_seat: bool) {
    let at = |i: i32, j: i32| {
        let t = j as f32 / 12.;
        let f = i as f32 / 16.;
        let gather = (PI * t).sin();
        let width = if box_seat { 1.55 } else { 1.08 };
        point(
            a,
            side * (1.96 - f * width * (1. - 0.61 * gather)),
            4.14 + 2.51 * t + 0.16 * f * (1. - t),
            0.69 + (f * TAU * 4.).cos() * 0.093 + gather * 0.11,
        )
    };
    for i in 0..16 {
        for j in 0..12 {
            let mut q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            if side > 0. {
                q.reverse();
            }
            m.quad(
                q,
                if j == 4 || i == 15 {
                    GOLD
                } else if i % 4 < 2 {
                    VELVET
                } else {
                    WINE
                },
            );
        }
    }
}

fn window(m: &mut Batch, a: f32) {
    for i in -2..=2 {
        let x = i as f32 * 0.69;
        m.block(
            point(a, x, 9.39, 0.12),
            v(0.626, 4.11, 0.13),
            a,
            GLASS.tint(0x87bdbd),
        );
        for j in [8.36, 9.12, 10.71, 11.2] {
            m.block(point(a, x, j, 0.21), v(0.63, 0.05, 0.045), a, PATINA);
        }
    }
    for s in [-1., 1.] {
        m.block(point(a, s * 1.81, 9.38, 0.36), v(0.13, 4.55, 0.18), a, GOLD);
    }
}

fn banner(m: &mut Batch, side: f32) {
    let p = v(side * 3.67, 10.85, -15.34);
    m.block(p, v(1.92, 0.12, 0.14), 0., GOLD);
    for i in 0..24 {
        let f = i as f32 / 24.;
        let x = (f - 0.5) * 1.68;
        let h = 7.36 - x.abs() * 0.78;
        let z = (f * TAU * 3.).sin() * 0.065;
        m.block(
            p + v(x, -h / 2., z),
            v(0.072, h, 0.085),
            0.,
            if i == 1 || i == 22 {
                GOLD
            } else if i % 8 < 4 {
                VELVET
            } else {
                WINE
            },
        );
        m.block(
            p + v(x, -h + 0.18, z + 0.05),
            v(0.072, 0.11, 0.024),
            0.,
            GOLD,
        );
    }
    crest(m, p + v(-0.03, -3.21, 0.17), 0.65);
}

fn crest(m: &mut Batch, p: Vec3, r: f32) {
    let at = |a: f32| p + v(a.sin(), a.cos(), 0.) * r;
    for i in 0..32 {
        let t = i as f32 * TAU / 32.;
        m.beam(at(t), at(t + TAU / 32.), 0.061, GOLD);
    }
    for i in -4..=4 {
        let t = PI + i as f32 * 0.51;
        m.beam(
            p.lerp(at(t), 0.58),
            p.lerp(at(t + 0.22), 0.84),
            r * 0.11,
            IVORY,
        );
    }
    m.block(p, v(r * 0.39, r * 0.39, 0.067), FRAC_PI_4, GOLD);
}

fn clock(m: &mut Batch) {
    let p = v(0., 8.55, -17.64);
    let ray = |i: i32| {
        let a = i as f32 * TAU / 60.;
        v(a.sin(), a.cos(), 0.)
    };
    for i in 0..60 {
        let (a, b) = (ray(i), ray(i + 1));
        m.quad([p, p + b * 1.94, p + a * 1.94, p], STONE);
        for (r, w, c) in [
            (2.21, 0.23, PATINA),
            (2.07, 0.067, GOLD),
            (1.95, 0.14, GOLD),
            (1.47, 0.039, PANEL),
        ] {
            m.beam(p + a * r, p + b * r, w, c);
        }
        let q = p + Vec3::Z * 0.08;
        let (inner, w) = if i % 5 == 0 {
            (1.54, 0.102)
        } else {
            (1.74, 0.041)
        };
        m.beam(q + a * inner, q + a * 1.85, w, INK);
    }
    let q = p + Vec3::Z * 0.16;
    m.beam(q - ray(50) * 0.26, q + ray(50) * 1.1, 0.137, INK);
    m.beam(q - ray(9) * 0.29, q + ray(9) * 1.49, 0.085, INK);
    m.block(q + Vec3::Z * 0.068, Vec3::splat(0.17), 0., GOLD);
}

// Inside faces only. The camera above the chamber looks straight through
// the saucer. The leadwork alone contributes to the shadow map.
pub(super) fn skylight() -> (Mesh, Mesh) {
    let mut glass = Batch::enamel();
    let mut ribs = Batch::enamel();
    let p = |r: f32, a: f32| v(12., 17.62 - 0.009 * r * r, 12.) + radial(a) * r;
    let step = TAU / 48.;
    let bands = [
        0., 1.73, 2., 2.86, 3.12, 6.21, 6.42, 10.44, 10.69, 14.71, 15.06, 18.27, 18.77, 20.72,
    ];
    for i in 0..48 {
        let a = i as f32 * step;
        let b = a + step;
        for (j, band) in bands.windows(2).enumerate() {
            let (r, s) = (band[0], band[1]);
            let c = match j {
                0 => IVORY,
                1 | 3 | 9 | 11 => GOLD,
                2 | 12 => PATINA,
                5 | 7 => INK,
                _ => GLASS.tint([0x87c5cb, 0xb1d8d3, 0xbde1d8, 0x97c4bc][(i / 2 + j) % 4]),
            };
            let width = if i % 4 == 0 { 0.022 } else { 0.0065 };
            let panel = |x, y| [p(r, x), p(r, y), p(s, y), p(s, x)];
            glass.quad(panel(a, a + width), if i % 4 == 0 { PATINA } else { GOLD });
            glass.quad(panel(a + width, b), c);
            if matches!(j, 4 | 6 | 8 | 10) {
                // Faceted stained glass, a double border and a gilded boss.
                let bead = |radius, angle| p(radius, angle) - up(0.065);
                let middle = (r + s) * 0.5;
                let t = (a + b + width) * 0.5;
                let lo = bead(r + 0.12, t);
                let hi = bead(s - 0.12, t);
                let left = bead(middle, a + width + 0.006);
                let right = bead(middle, b - 0.006);
                glass.quad(
                    [lo, right, hi, left],
                    if j == 4 || j == 10 {
                        GLASS.tint(0xf4d49a)
                    } else {
                        GLASS.tint(0xd7ede7)
                    },
                );
                let delta = radial(t) * 0.108;
                let cross = tangent(t) * 0.074;
                let q = bead(middle, t) - up(0.022);
                glass.quad([q - delta, q + cross, q + delta, q - cross], PATINA);
            }
            if i % 4 == 0 {
                ribs.beam(p(r, a), p(s, a), 0.137, STONE);
            }
            if matches!(j, 3 | 5 | 7 | 9 | 11) {
                ribs.beam(p(r, a), p(r, b), 0.104, STONE);
            }
        }
    }
    (glass.mesh(), ribs.mesh())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn senate_galleries_and_skylight_clear_the_playable_volume() {
        let check = |mesh: Mesh, inside: fn(Vec3) -> bool| {
            for &xyz in mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
            {
                let p = Vec3::from_array(xyz);
                assert!(p.is_finite() && inside(p), "{p:?}");
            }
        };
        for quarter in 0..4 {
            let gate = if matches!(quarter, 0 | 3) { 0.5 } else { -0.5 };
            let mut high = Batch::enamel();
            let mut base = Batch::enamel();
            chamber(&mut base, &mut high, gate, quarter);
            for mesh in [base.mesh(), high.mesh()] {
                check(mesh, |p| p.z <= -12. + 1e-5);
            }
        }
        let (roof, ribs) = skylight();
        for mesh in [roof, ribs] {
            check(mesh, |p| p.y > 13.);
        }
    }
}
