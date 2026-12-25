//! Recess the galleries beyond the edge of the map. Only the sills remain
//! when the camera comes around to the near side.
use super::*;

fn arc(a: f32) -> Vec3 {
    v(a.cos(), a.sin(), 0.)
}

fn numeral(m: &mut Batch, p: Vec3, n: u32, step: f32, c: Paint) {
    let bits = surround::glyph(char::from_digit(n, 10).unwrap());
    for i in 0..15 {
        if bits & (1 << (14 - i)) != 0 {
            // A flat enamel mark on the drawer or the illuminated sign.
            let q = p + v((i % 3) as f32 - 1., 2. - (i / 3) as f32, 0.) * step;
            let x = Vec3::X * step * 0.44;
            let y = Vec3::Y * step * 0.44;
            m.quad([q - x - y, q + x - y, q + x + y, q - x + y], c);
        }
    }
}

pub(in super::super) fn bay(
    low: &mut Batch,
    high: &mut Batch,
    lit: &mut Batch,
    p: Vec3,
    area: Area,
    j: i32,
    quarter: u32,
) {
    let q = p - Vec3::Z * 2.01;
    let col = match area {
        Area::Banking => BLACK,
        Area::Offices => WALNUT,
        Area::Vault => STEEL,
        _ => unreachable!(),
    };
    low.block(q + up(0.28), v(3.43, 0.4, 1.22), 0., col);
    low.block(q + up(0.484), v(3.44, 0.045, 1.26), 0., BRASS);
    low.block(q + up(0.549), v(3.45, 0.092, 1.35), 0., col);
    let index = quarter * 6 + if j < 0 { (j + 4) as u32 } else { j as u32 + 3 };
    match area {
        Area::Banking => teller(high, lit, q, index),
        Area::Offices => records(high, q),
        Area::Vault => custody(high, lit, q, index, j.abs() == 1),
        _ => unreachable!(),
    }
}

fn teller(m: &mut Batch, lit: &mut Batch, p: Vec3, index: u32) {
    // The only working hatch faces the lift, just east of the central passage.
    let open = index == 16;
    m.block(p + v(0., 1.98, -0.37), v(3.44, 2.8, 0.31), 0., BLACK);
    for side in [-1., 1.] {
        let q = p + v(side * 1.54, 0.59, -0.114);
        m.block(q + up(1.39), v(0.32, 2.78, 0.46), 0., NAVY.tint(0x3a3741));
        for x in [-0.095, 0., 0.095] {
            m.block(q + v(x, 1.39, 0.236), v(0.032, 2.58, 0.04), 0., BLACK);
        }
        for y in [0.12, 2.62] {
            m.block(q + up(y), v(0.37, 0.076, 0.51), 0., BRASS);
        }
    }
    let centre = p + v(0., 1.487, -0.039);
    for r in [0.462, 0.535, 1.315] {
        for i in 0..32 {
            let at = |k: i32| centre + arc(PI * k as f32 / 32.) * r;
            m.beam(at(i), at(i + 1), 0.05, BRASS);
        }
    }
    for i in 0..=20 {
        let d = arc(i as f32 * PI / 20.);
        m.beam(centre + d * 0.54, centre + d * 1.313, 0.035, BRASS);
    }
    for side in [-1., 1.] {
        for i in 0..=6 {
            let q = centre + Vec3::X * (side * (0.483 + i as f32 * 0.14));
            m.beam(q, q - up(0.87), if i == 0 { 0.078 } else { 0.032 }, BRASS);
        }
    }
    m.block(p + v(0., 0.655, -0.01), v(2.79, 0.123, 0.15), 0., BRASS);
    if open {
        m.block(p + v(0., 1.288, -0.189), v(0.868, 1.12, 0.067), 0., FELT);
        m.block(p + v(0., 1.55, -0.132), v(0.52, 0.13, 0.089), 0., GREEN);
        m.block(p + v(0., 1.058, -0.134), v(0.741, 0.624, 0.069), 0., BLACK);
        m.block(p + v(0., 0.753, 0.134), v(0.839, 0.086, 0.636), 0., BRASS);
        m.block(p + v(0., 0.804, 0.21), v(0.429, 0.018, 0.311), 0.17, IVORY);
        lamp(m, p + v(0.74, 0.595, 0.32), 0.62);
    } else {
        for i in 0..11 {
            m.block(
                p + v(0., 0.759 + i as f32 * 0.105, -0.126),
                v(0.895, 0.087, 0.113),
                0.,
                NAVY.tint(0x44404a),
            );
        }
    }
    let sign = p + v(0., 3.087, -0.075);
    m.block(sign, v(0.839, 0.431, 0.325), 0., BRASS);
    m.block(sign + Vec3::Z * 0.166, v(0.777, 0.376, 0.032), 0., BLACK);
    numeral(lit, sign + v(-0.124, 0., 0.199), index / 10, 0.059, SUN);
    numeral(lit, sign + v(0.124, 0., 0.199), index % 10, 0.059, SUN);
}

fn records(m: &mut Batch, p: Vec3) {
    m.block(p + v(0., 1.27, -0.536), v(3.42, 1.36, 0.24), 0., WALNUT);
    m.block(
        p + v(0., 2.287, -0.542),
        v(3.31, 0.797, 0.127),
        0.,
        GLASS.tint(0xdbe5d4),
    );
    for i in -12..=12 {
        m.block(
            p + v(i as f32 * 0.132, 2.29, -0.464),
            v(0.038, 0.78, 0.039),
            0.,
            GLASS.tint(0x9fbdaf),
        );
    }
    for i in [-1., 0., 1.] {
        m.block(
            p + v(i * 1.637, 1.681, -0.435),
            v(0.139, 2.177, 0.337),
            0.,
            OAK,
        );
    }
    for y in [1.913, 2.731] {
        m.block(p + v(0., y, -0.439), v(3.435, 0.096, 0.306), 0., OAK);
    }
    for side in [-1., 1.] {
        let q = p + v(side * 0.802, 0.006, 0.);
        m.block(q + up(0.829), v(1.507, 0.442, 1.036), 0., OAK);
        m.block(q + up(1.085), v(1.58, 0.08, 1.134), 0., WALNUT);
        lamp(m, q + v(-0.346, 1.125, -0.031), 0.981);
        for i in 0..4 {
            let stack = q + v(0.333, 1.162 + i as f32 * 0.107, 0.092);
            m.block(stack, v(0.494, 0.074, 0.631), 0., BLACK);
            m.block(
                stack + up(0.057),
                v(0.434, 0.066, 0.623),
                0.064 * i as f32,
                IVORY,
            );
        }
        for i in 0..6 {
            let x = 0.289 + i as f32 * 0.186;
            m.block(
                p + v(side * x, 1.578, -0.289),
                v(0.154, 0.478, 0.282),
                0.,
                [WINE, FELT, BLACK][i % 3],
            );
            m.block(
                p + v(side * x, 1.513, -0.141),
                v(0.127, 0.084, 0.027),
                0.,
                STONE,
            );
        }
    }
}

// Stepped circular faces on the vertical steel wall.
fn plate(m: &mut Batch, p: Vec3, r: f32, depth: f32, paint: Paint) {
    let front = p + Vec3::Z * depth;
    for i in 0..48 {
        let at = |k: i32| arc(TAU * k as f32 / 48.) * r;
        let (a, b) = (at(i), at(i + 1));
        m.quad([p + a, p + b, front + b, front + a], paint);
        m.quad([front + a, front + b, front, front], paint);
    }
}

fn custody(m: &mut Batch, lit: &mut Batch, p: Vec3, index: u32, door: bool) {
    let c = p + v(0., 2.029, -0.21);
    m.block(c - Vec3::Z * 0.23, v(3.438, 2.876, 0.46), 0., BLACK);
    for side in [-1., 1.] {
        let lamp = c + v(side * 1.53, 0.897, 0.147);
        m.block(lamp, v(0.208, 0.87, 0.306), 0., BRASS);
        lit.block(lamp + Vec3::Z * 0.167, v(0.129, 0.679, 0.044), 0., SUN);
    }
    if door {
        for (z, r, h, col) in [
            (0., 1.394, 0.104, BRASS),
            (0.104, 1.349, 0.087, STEEL),
            (0.191, 1.069, 0.055, BLACK),
            (0.246, 1.015, 0.074, BRASS),
            (0.32, 0.949, 0.064, NAVY),
            (0.384, 0.274, 0.17, BRASS),
        ] {
            plate(m, c + Vec3::Z * z, r, h, col);
        }
        for i in 0..24 {
            let d = arc(i as f32 * TAU / 24.);
            m.block(
                c + d * 1.196 + Vec3::Z * 0.221,
                Vec3::splat(0.108),
                0.,
                BRASS,
            );
            let hub = c + Vec3::Z * 0.534;
            if i % 4 == 0 {
                m.beam(hub, hub + d * 0.684, 0.084, BRASS);
            }
            m.beam(
                hub + d * 0.684,
                hub + arc((i + 1) as f32 * TAU / 24.) * 0.684,
                0.089,
                BRASS,
            );
        }
    } else {
        for i in 0..20 {
            let q = c + v(
                (i % 4) as f32 * 0.68 - 1.02,
                (i / 4) as f32 * 0.54 - 1.08,
                0.087,
            );
            m.block(q, v(0.645, 0.501, 0.176), 0., STEEL);
            let n = (index * 20 + i) % 100;
            numeral(m, q + v(-0.071, 0.074, 0.099), n / 10, 0.033, IVORY);
            numeral(m, q + v(0.071, 0.074, 0.099), n % 10, 0.033, IVORY);
            m.block(q + v(0., -0.086, 0.124), v(0.319, 0.064, 0.094), 0., BRASS);
        }
    }
}
