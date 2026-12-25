//! A row of open shopfronts beyond the walkable lane. The canopies,
//! hanging signs and piers cut away together above the low displays.
use super::*;

pub(super) fn awning(m: &mut Batch, p: Vec3, width: f32, depth: f32, drop: f32, n: i32) {
    let pitch = width / n as f32;
    for i in 0..n {
        let c = if i % 2 == 0 { TOMATO } else { CREAM };
        let x = (i as f32 + 0.5) * pitch - width * 0.5;
        let at = |k: i32, s: f32| {
            let t = k as f32 / 6.;
            p + v(
                x + pitch * s,
                -drop * (t + 0.15 * (PI * t).sin()),
                depth * t,
            )
        };
        for k in 0..6 {
            let [a, b, c1, d] = [at(k, -0.5), at(k + 1, -0.5), at(k + 1, 0.5), at(k, 0.5)];
            m.quad([a, b, c1, d], c);
            m.quad([d, c1, b, a], c);
        }
        let edge = |k: i32, low: bool| {
            let a = k as f32 * PI / 8.;
            at(6, -0.5 * a.cos())
                - up(if low {
                    pitch * (0.45 + 0.46 * a.sin())
                } else {
                    0.
                })
        };
        for j in 0..8 {
            let face = [
                edge(j, false),
                edge(j, true),
                edge(j + 1, true),
                edge(j + 1, false),
            ];
            m.quad(face, c);
            let [a, b, d, e] = face;
            m.quad([e, d, b, a], c);
        }
    }
}

pub(super) fn fanlight(m: &mut Batch, p: Vec3) {
    let arch = |t: f32| p + v(t * 1.57, 0.17 + 0.483 * (1. - t * t), 0.);
    for j in -10..10 {
        let t = j as f32 / 10.;
        let a = arch(t);
        let b = arch(t + 0.1);
        m.quad(
            [a, p + Vec3::X * 1.57 * t, p + Vec3::X * 1.57 * (t + 0.1), b],
            GLASS.tint(0x84b1b0),
        );
        m.beam(a, b, 0.067, BRONZE);
        m.beam(a + up(0.079), b + up(0.079), 0.094, CREAM);
        m.beam(a, p + Vec3::X * 1.57 * t, 0.026, OAK);
    }
    m.block(p, v(3.25, 0.067, 0.083), 0., OAK);
}

fn sign(m: &mut Batch, p: Vec3) {
    m.beam(p, p + v(0., 0., 0.68), 0.046, NAVY);
    m.beam(p - up(0.32), p + Vec3::Z * 0.45, 0.028, NAVY);
    let q = p + v(0., -0.399, 0.579);
    m.beam(q, p + v(0., 0., 0.579), 0.022, BRONZE);
    fruit(m, q, 0.233, ORANGE);
    for s in [-1., 1.] {
        m.leaf(
            q + up(0.179),
            v(s * 0.194, 0.083, 0.),
            v(-s * 0.031, 0.056, 0.043),
            v(0., 0., 0.06),
            JADE,
        );
    }
}

pub(crate) fn bay(low: &mut Batch, high: &mut Batch, p: Vec3, j: i32) {
    let q = p + v(0., 0., -3.54);
    let shop = (j + 3).rem_euclid(3);
    high.block(q + up(1.68), v(3.45, 3.36, 0.22), 0., CREAM);
    high.block(
        q + v(0., 1.269, 0.13),
        v(3.18, 2.19, 0.095),
        0.,
        OAK.tint(0x644131),
    );
    high.block(q + v(0., 3.36, 0.46), v(3.45, 0.136, 1.37), 0., CREAM);
    high.block(q + v(0., 3.42, 1.11), v(3.45, 0.081, 0.136), 0., CLAY);
    fanlight(high, q + v(0., 2.434, 0.173));
    for j in 0..3 {
        let shelf = q + v(0., 0.95 + 0.399 * j as f32, 0.339);
        high.block(shelf, v(2.84, 0.073, 0.333), 0., HONEY);
        for i in -5..=5 {
            if (i + 5 + j + shop) % 5 == 0 {
                continue;
            }
            let c = [TEAL, BRONZE, CREAM, TOMATO, SUN][(i + 5 + j + shop) as usize % 5];
            let jar = shelf + v(i as f32 * 0.239, 0.035, 0.);
            high.disk(jar + up(0.064), 0.092, 0.042, CREAM);
            high.drum(
                shelf + v(i as f32 * 0.239, 0.035, 0.),
                0.09,
                0.084,
                0.184 + 0.032 * ((i + j) % 3) as f32,
                7,
                c,
            );
        }
    }
    for x in [-1.57, 1.57] {
        let col = q + v(x, 0.083, 1.74);
        high.block(col + up(0.192), v(0.29, 0.384, 0.29), 0., CREAM);
        high.drum(col + up(0.364), 0.124, 0.106, 1.986, 16, TEAL);
        for h in [0.366, 0.454, 2.216, 2.291] {
            high.disk(col + up(h), 0.139, 0.053, GOLD);
        }
        high.beam(col + up(1.428), col + v(0., 1.848, 0.822), 0.024, BRONZE);
        high.beam(col + up(2.274), col + v(0., 2.274, -1.63), 0.087, OAK);
    }
    high.block(q + v(0., 2.413, 1.74), v(3.46, 0.157, 0.212), 0., CREAM);
    awning(high, q + v(0., 2.367, 0.426), 3.433, 2.34, 0.51, 13);
    for x in [-0.74, 0.74] {
        let lamp = q + v(x, 1.62, 1.268);
        high.disk(lamp, 0.01, 0.529, BRONZE);
        high.drum(lamp, 0.144, 0.039, 0.088, 16, TEAL);
        high.disk(lamp - up(0.038), 0.078, 0.049, LIGHT);
    }
    if shop == 1 {
        sign(high, q + v(1.422, 2.482, 2.351));
    }
    // Recessed tiled counter. Keep the pavement in front of the goods clear.
    let counter = q + v(0., 0.398, 1.946);
    tiles(low, counter, 8);
    for k in -1..=1 {
        let place = counter + v(k as f32 * 0.935, 0.354, 0.);
        match shop {
            0 if k != 0 => bread(low, place),
            2 if k != 1 => cloth(low, place),
            _ => {
                for i in 0..2 {
                    let c = [PLUM, LIME, JADE, SUN, ORANGE, TOMATO][((k + 1) * 2 + i) as usize];
                    crate_of(low, place + Vec3::X * (i as f32 * 0.452 - 0.226), c);
                }
            }
        }
    }
    let apron = q + v(0.842, 0.083, 2.956);
    if shop == 1 {
        cart(low, apron);
    } else {
        crate_of(low, apron, if shop == 0 { LIME } else { ORANGE });
    }
    if j.abs() == 3 {
        high.tree(q + v(-1.12, 3.43, 0.4), 1.59, j.unsigned_abs() as usize);
    }
}

pub(super) fn tiles(low: &mut Batch, counter: Vec3, half: i32) {
    let width = (2 * half + 1) as f32 * 0.166 + 0.042;
    low.block(counter, v(width, 0.64, 0.708), 0., TEAL);
    for x in -half..=half {
        for y in -1..=1 {
            low.block(
                counter + v(x as f32 * 0.166, y as f32 * 0.166, 0.359),
                v(0.159, 0.159, 0.023),
                0.,
                if (x + y) % 3 == 0 {
                    GLASS.tint(0x339095)
                } else {
                    BLUE
                },
            );
        }
    }
    low.block(
        counter + up(0.322),
        v(width + 0.068, 0.066, 0.773),
        0.,
        HONEY,
    );
}

pub(crate) fn sky(m: &mut Batch) {
    m.block(v(0., 7., -38.), v(80., 50., 0.19), 0., GLASS.tint(0xffefd0));
    for side in [-1., 1.] {
        // Close the oblique view through the gap at the end of the row.
        for j in 0..3 {
            let p = v((18. + 5.6 * j as f32) * side, 0., -16.5);
            m.block(p, v(4.7, 13., 3.38), 0., GLASS.tint(0x8ab2ae));
            for level in -1..4 {
                let a = p + up(level as f32 * 1.84);
                m.block(a, v(5.38, 0.25, 4.16), 0., CREAM);
                m.block(
                    a + v(-2.44 * side, 0.283, 0.),
                    v(0.41, 0.337, 3.92),
                    0.,
                    GRASS,
                );
            }
        }
        m.block(
            v(side * 35., 6., -25.),
            v(0.38, 46., 26.),
            0.,
            GLASS.tint(0xffebc4),
        );
    }
    for i in -5_i32..=5 {
        let x = i as f32 * 6.;
        let q = v(x, -1., -26. - (i % 2) as f32);
        m.block(q, v(5.41, 14., 4.), 0., GLASS.tint(0x8ab2ae));
        for floor in 0..(3 + i.rem_euclid(3)) {
            let a = q + up(floor as f32 * 1.84);
            m.block(a, v(5.98, 0.311, 5.07), 0., CREAM);
            m.block(a + v(0., 0.307, 2.32), v(5.084, 0.379, 0.57), 0., GRASS);
            m.block(a + up(0.918), v(5.362, 1.7, 4.), 0., GLASS.tint(0x82aca4));
        }
        m.beam(v(x, 3., -34.), v(x, 18., -25.), 0.158, IVORY);
    }
}
