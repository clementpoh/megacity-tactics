//! The cutaway removes the upper cabinets, glazing and trellises together.
//! Sills and irrigation strips keep the outside edge legible from above.
use super::*;

pub(in super::super) fn bay(
    low: &mut Batch,
    high: &mut Batch,
    lit: &mut Batch,
    p: Vec3,
    area: Area,
    j: i32,
) {
    let q = p - Vec3::Z * 2.;
    if area == Area::Laboratory {
        low.block(q + up(0.303), v(3.22, 0.45, 1.34), 0., PLUM);
        low.block(q + up(0.554), v(3.27, 0.052, 1.39), 0., BRASS);
        cabinet(high, lit, q);
    } else {
        low.block(q + up(0.279), v(3.16, 0.4, 1.084), 0., POT);
        low.block(q + up(0.478), v(3.29, 0.087, 1.159), 0., CLAY);
        low.block(q + up(0.527), v(3.13, 0.042, 1.026), 0., BARK);
        low.block(q + v(0., 0.114, 0.87), v(3.45, 0.054, 0.362), 0., WATER);
        for z in [0.671, 1.07] {
            low.block(q + v(0., 0.139, z), v(3.45, 0.118, 0.063), 0., IVORY);
        }
        trellis(high, q, j);
    }
}

fn cabinet(m: &mut Batch, lit: &mut Batch, p: Vec3) {
    let width = 3.16;
    let inset = 0.01;
    m.block(
        p + v(0., 1.872, -0.58),
        v(width - 2. * inset, 2.59, 0.128),
        0.,
        PLUM,
    );
    for s in [-1., 1.] {
        m.block(
            p + v(1.524 * s, 1.874, 0.),
            v(0.122, 2.598, 1.256),
            0.,
            ENAMEL,
        );
    }
    for h in [0.612, 1.849, 3.084] {
        m.block(p + up(h), v(width, 0.065, 1.272), 0., GOLD);
    }
    for i in -1..=1 {
        let x = i as f32 * 0.975;
        for j in 0..2 {
            let q = p + v(x, 0.678 + j as f32 * 1.235, -0.138);
            let ink = if (i + j) % 2 == 0 { GREEN } else { OAK };
            m.block(q + up(0.559), v(0.814, 1.118, 0.038), 0., ENAMEL);
            let start = q + v(-0.042, 0.105, 0.043);
            let axis = v(0.085, 0.855, 0.);
            m.beam(start, start + axis, 0.022, ink);
            for k in 0..6 {
                let s = if k % 2 == 0 { 1. } else { -1. };
                let stem = v(s * (0.301 - 0.022 * k as f32), 0.203, 0.);
                leaf(
                    m,
                    start + axis * (0.13 * k as f32),
                    stem,
                    v(-0.051 * s, 0.079, 0.),
                    ink,
                );
            }
            m.block(q + v(0.266, 0.086, 0.028), v(0.168, 0.074, 0.022), 0., PLUM);
        }
        let pane = p + v(x, 1.848, 0.582);
        let (w, h) = (Vec3::X * 0.486, up(1.209));
        lit.quad(
            [pane - w - h, pane + w - h, pane + w + h, pane - w + h],
            JADE_GLASS,
        );
        m.block(
            pane + v(0.371, 0., 0.048),
            v(0.064, 0.284, 0.064),
            0.,
            BRASS,
        );
    }
    for x in [-1.464, -0.488, 0.488, 1.464] {
        m.block(p + v(x, 1.85, 0.593), v(0.047, 2.5, 0.083), 0., GREEN);
    }
    m.block(p + up(3.181), v(3.244, 0.149, 1.302), 0., ENAMEL);
    lit.block(p + v(0., 3.043, 0.19), v(2.82, 0.041, 0.186), 0., LIGHT);
    // Arched fanlight over the display.
    let arch = |i: i32| {
        let a = FRAC_PI_2 * i as f32 / 8.;
        p + v(1.496 * a.sin(), 3.244 + 1.053 * a.cos(), 0.)
    };
    for i in -8..8 {
        m.beam(arch(i), arch(i + 1), 0.118, ENAMEL);
    }
    for i in -3..=3 {
        m.beam(p + up(3.249), arch(2 * i), 0.032, BRASS);
    }
    m.disk(p + up(3.251), 0.207, 0.108, PLUM);
}

fn trellis(m: &mut Batch, p: Vec3, j: i32) {
    let copper = COPPER.tint(0x825032);
    let rail = p + up(3.27);
    m.block(rail, v(3.45, 0.095, 0.123), 0., copper);
    for side in [-1., 1.] {
        let post = p + Vec3::X * side * 1.394;
        m.disk(post + up(0.537), 0.049, 2.756, copper);
        m.disk(post + up(3.31), 0.084, 0.098, GOLD);
        m.beam(post + up(2.73), rail + Vec3::X * side * 0.92, 0.054, copper);
    }
    for i in -1..=1 {
        let stalk = |k: i32| {
            p + v(
                0.746 * i as f32 + 0.091 * (k as f32 * 1.45 + j as f32).cos(),
                0.537 + k as f32 * 0.273,
                0.,
            )
        };
        for k in 0..10 {
            let a = stalk(k);
            m.beam(a, stalk(k + 1), 0.034, GREEN);
            let side = if (k + i) % 2 == 0 { 1. } else { -1. };
            let c = if (k + j) % 3 == 0 { BUD } else { GREEN };
            leaf(
                m,
                a,
                v(side * 0.356, 0.212, 0.218),
                v(-side * 0.08, 0.171, -0.064),
                c,
            );
            leaf(
                m,
                a,
                v(-side * 0.321, 0.144, -0.223),
                v(side * 0.067, 0.178, 0.068),
                JADE,
            );
            if k > 0 && (i + j + k).rem_euclid(4) == 0 {
                let fruit = a + v(-side * 0.145, 0., 0.245);
                m.beam(a, fruit, 0.024, GREEN);
                m.drum(fruit - up(0.226), 0.055, 0.132, 0.13, 10, GOLD);
                m.drum(fruit - up(0.096), 0.132, 0.047, 0.116, 10, SUN);
            }
        }
    }
    let side = j.signum() as f32;
    let hook = rail + v(side * 1.148, 0., 0.937);
    m.beam(hook, hook - Vec3::Z, 0.056, copper);
    let bowl = hook - up(if j.abs() == 2 { 1.599 } else { 1.069 });
    for s in [-1., 1.] {
        m.beam(hook, bowl + v(0.32 * s, 0.292, 0.), 0.022, BARK);
    }
    m.drum(bowl, 0.232, 0.324, 0.296, 16, OAK);
    for k in 0..5 {
        m.ring(
            bowl + up(0.054 + k as f32 * 0.058),
            0.257 + 0.018 * k as f32,
            0.025,
            0.029,
            GOLD,
        );
    }
    m.disk(bowl + up(0.295), 0.307, 0.014, BARK);
    for i in 0..5 {
        m.drum(
            bowl + up(0.307) + radial(TAU * i as f32 / 5.) * 0.172,
            0.091,
            0.048,
            0.092,
            8,
            SUN,
        );
    }
}
