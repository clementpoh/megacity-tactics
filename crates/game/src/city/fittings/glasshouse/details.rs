//! Wet glass, irrigation and the belongings left after a school visit.
use super::*;

// A reflective coat in front of the opaque partition. The cut glass and
// the condensation behind it disappear with the same destructible cell.
pub(super) fn film() -> Mesh {
    let mut m = Batch::enamel();
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        let at = |x, y| radial(a) * 0.475 + tangent(a) * x + up(y);
        m.quad(
            [at(-0.42, 0.32), at(0.42, 0.32), at(0.42, 1.), at(-0.42, 1.)],
            IVORY,
        );
        for (x, w) in [(-0.39, 0.043), (-0.32, 0.014), (0.09, 0.05)] {
            m.quad(
                [
                    at(x, 0.33),
                    at(x + w, 0.33),
                    at(x + w + 0.21, 0.99),
                    at(x + 0.21, 0.99),
                ],
                GLASS.tint(0x9de5fd),
            );
        }
    }
    m.block(up(1.345), v(0.884, 0.001, 0.884), 0., IVORY);
    m.mesh()
}

pub(super) fn trim() -> Mesh {
    let mut m = Batch::enamel();
    for (y, h) in [(0.31, 0.026), (1.324, 0.012)] {
        m.block(up(y), v(0.998, h, 0.998), 0., GILT);
    }
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        for sign in [-1., 1.] {
            let p = radial(a) * 0.488 + tangent(a) * sign * 0.35 + up(0.36);
            m.block(p, v(0.088, 0.095, 0.019), a, GILT);
            m.block(p + radial(a) * 0.01, v(0.025, 0.025, 0.004), a, VERDIGRIS);
        }
    }
    m.mesh()
}

pub(super) fn drops() -> Mesh {
    let mut m = Batch::enamel();
    for x in [-0.31, 0.31] {
        let p = v(x, 0., 0.255);
        m.drum(p - up(0.016), 0.003, 0.013, 0.012, 6, WATER);
        m.drum(p - up(0.004), 0.013, 0.002, 0.024, 6, IVORY);
    }
    m.mesh()
}

pub(super) fn trailing(m: &mut Batch, hook: Vec3, side: f32) {
    let basket = hook - up(0.42);
    for s in [-1., 1.] {
        m.beam(hook, basket + v(0.17 * s, 0.12, 0.), 0.016, VERDIGRIS);
    }
    m.drum(basket, 0.12, 0.19, 0.14, 10, CLAY);
    m.disk(basket + up(0.14), 0.197, 0.024, GILT);
    for strand in 0..5 {
        let dx = (strand as f32 - 2.) * 0.087;
        let mut stem = basket + v(dx, 0.16, 0.013);
        for i in 0..(7 + (strand * 3) % 7) {
            let d = i as f32;
            let q = basket
                + v(
                    dx + side * 0.062 * (d * 0.84 + dx * 13.).sin(),
                    0.17 - d * 0.104,
                    0.072,
                );
            m.beam(stem, q, 0.013, DARK_LEAF);
            let tip = q + v(if i % 2 == 0 { 0.10 } else { -0.10 }, -0.14, 0.033);
            let mid = q.lerp(tip, 0.42);
            let w = Vec3::X * 0.073;
            let leaf = [q, mid - w, tip, mid + w];
            m.quad(leaf, [GRASS, JADE, DARK_LEAF, LIME][(strand + i) % 4]);
            m.quad([q, mid + w, tip, mid - w], JADE);
            stem = q;
        }
    }
}

pub(super) fn bench(m: &mut Batch, seat: Vec3, school: bool) {
    if school {
        // Satchels with straps and the same plum class tags as the pots.
        for (x, cloth) in [(-0.61, CLAY), (-0.21, VERDIGRIS)] {
            let p = seat + v(x, 0., 0.);
            m.block(p + up(0.14), v(0.29, 0.28, 0.19), 0., cloth);
            m.block(p + v(0., 0.115, 0.11), v(0.24, 0.14, 0.07), 0., OAK);
            for s in [-1., 1.] {
                m.block(
                    p + v(s * 0.087, 0.15, 0.119),
                    v(0.027, 0.27, 0.064),
                    0.,
                    STONE,
                );
                m.beam(p + v(s * 0.065, 0.27, 0.), p + up(0.34), 0.029, OAK);
                m.block(
                    p + v(s * 0.087, 0.09, 0.153),
                    v(0.044, 0.029, 0.009),
                    0.,
                    GILT,
                );
            }
            m.block(p + v(0., 0.21, 0.1), v(0.1, 0.068, 0.019), 0., work::PLUM);
        }
        // A pressed blossom and a ruled observation sheet.
        let page = |x, y, z| seat + Vec3::X * 0.46 + Quat::from_rotation_y(0.23) * v(x, y, z);
        m.block(page(0., 0.012, 0.), v(0.33, 0.018, 0.24), 0.23, IVORY);
        m.block(
            page(0., 0.024, -0.09),
            v(0.29, 0.006, 0.021),
            0.23,
            work::PLUM,
        );
        for i in 0..5 {
            m.block(
                page(0.082, 0.023, i as f32 * 0.03 - 0.046),
                v(0.12, 0.004, 0.006),
                0.23,
                NAVY,
            );
            let a = TAU * i as f32 / 5.;
            m.disk(
                page(-0.072 + 0.044 * a.cos(), 0.022, 0.015 + 0.044 * a.sin()),
                0.027,
                0.006,
                work::PLUM,
            );
        }
        m.disk(page(-0.072, 0.023, 0.015), 0.028, 0.008, SUN);
    } else {
        let can = seat - v(0.64, 0., 0.);
        m.drum(can, 0.16, 0.14, 0.29, 12, VERDIGRIS);
        m.disk(can + up(0.29), 0.146, 0.024, GILT);
        m.beam(can + up(0.05), can + v(0.39, 0.28, 0.), 0.044, VERDIGRIS);
        m.disk(can + v(0.39, 0.28, 0.), 0.055, 0.036, GILT);
        for i in 0..10 {
            let arc = |k: i32| {
                let angle = k as f32 * std::f32::consts::PI / 10.;
                can + v(0.14 * angle.cos(), 0.31 + 0.13 * angle.sin(), 0.)
            };
            m.beam(arc(i), arc(i + 1), 0.023, GILT);
        }
        let tool = seat + v(0.56, 0.033, 0.);
        m.block(tool, v(0.29, 0.055, 0.046), 0., OAK);
        m.block(tool + Vec3::X * 0.229, v(0.19, 0.03, 0.112), 0., GLASS);
        // The shift notice is fixed to the outside of the bed.
        let board = seat + v(0.64, 0.43, -0.55);
        m.block(board, v(0.65, 0.44, 0.052), 0., VERDIGRIS);
        m.block(board + Vec3::Z * 0.029, v(0.52, 0.35, 0.012), 0., IVORY);
        for i in 0..4 {
            m.block(
                board + v(0., 0.11 - i as f32 * 0.062, 0.037),
                v(0.39, 0.021, 0.007),
                0.,
                if i == 0 { work::PLUM } else { NAVY },
            );
        }
        m.block(board - up(0.36), v(0.052, 0.35, 0.05), 0., GILT);
    }
}
