//! The three working rooms at the heart of the office, furnished from day one.
use super::*;

pub(super) fn briefing() -> Batch {
    let mut m = Batch::default();
    // Tram lines on a slate plan of Daymark, with route cards pinned at the edges.
    let board = v(0., 2.13, -1.11);
    m.block(board, v(4.14, 1.79, 0.13), 0., DARK);
    m.block(board + Vec3::Z * 0.07, v(4.01, 1.67, 0.03), 0., TEAL);
    let point = |r: f32, i: usize| {
        let a = i as f32 * TAU / 48.;
        board + v(1.94 * r * a.cos(), r * a.sin(), 0.105)
    };
    for r in [0.19, 0.41, 0.68] {
        for i in 0..48 {
            m.beam(point(r, i), point(r, i + 1), 0.017, TILE.tint(0xacd2c2));
        }
    }
    for i in (0..48).step_by(4) {
        m.beam(point(0., i), point(0.68, i), 0.012, SHADE);
    }
    for (i, r) in [(2, 0.68), (10, 0.41), (21, 0.68), (28, 0.41), (41, 0.68)] {
        let pin = point(r, i) + Vec3::Z * 0.03;
        round(&mut m, pin, 0.061, GOLD);
        round(&mut m, pin + Vec3::Z * 0.01, 0.045, RED);
    }
    for (x, y) in [(-1.59, 0.5), (-1.66, 0.16), (1.61, -0.47), (1.61, 0.47)] {
        let card = board + v(x, y, 0.14);
        m.block(card, v(0.3, 0.26, 0.014), 0., LINEN);
        round(&mut m, card + v(0., 0.107, 0.018), 0.025, RED);
        for j in 0..3 {
            m.block(
                card + v(-0.016, 0.035 - j as f32 * 0.05, 0.01),
                v(0.194, 0.013, 0.01),
                0.,
                IRON,
            );
        }
    }
    m.block(v(0., 1.26, -0.967), v(4.14, 0.064, 0.33), 0., OAK);
    let light_width = 3.02;
    m.block(
        v(0., 3.08, -0.83),
        v(light_width + 0.12, 0.098, 0.51),
        0.,
        BRASS,
    );
    m.block(v(0., 3.01, -0.77), v(light_width, 0.05, 0.32), 0., LIGHT);
    // Four chairs around the long table, with the near side left clear for the map.
    for s in [-1., 1.] {
        for (x, z, side) in [(0.77 * s, -0.45, false), (1.88 * s, 0.36, true)] {
            m.block(v(x, 0.6, z), v(0.48, 0.11, 0.47), 0., DARK);
            for a in [-0.19, 0.19] {
                for b in [-0.19, 0.19] {
                    m.block(v(x + a, 0.35, z + b), v(0.05, 0.4, 0.05), 0., DARK);
                }
            }
            let back = if side {
                v(x + s * 0.21, 0.94, z)
            } else {
                v(x, 0.94, z - 0.21)
            };
            let yaw = if side { FRAC_PI_2 } else { 0. };
            m.block(back, v(0.48, 0.69, 0.084), yaw, OAK);
            m.block(back + up(0.075), v(0.396, 0.436, 0.095), yaw, TEAL);
        }
        let foot = v(s * 1.14, 0.15, 0.39);
        m.block(foot + up(0.056), v(0.36, 0.112, 0.9), 0., DARK);
        m.drum(foot + up(0.11), 0.144, 0.097, 0.62, 12, OAK);
    }
    m.block(v(0., 0.91, 0.39), v(3.51, 0.119, 1.22), 0., DARK);
    m.block(v(0., 0.978, 0.39), v(3.58, 0.059, 1.26), 0., OAK);
    m.block(v(0., 1.012, 0.41), v(1.75, 0.014, 0.82), 0.08, LINEN);
    details::files(&mut m, v(-1.27, 1.01, 0.56), 3);
    for x in [-1.22, 1.18] {
        m.disk(v(x, 1.01, 0.06), 0.087, 0.152, IVORY);
        m.disk(v(x, 1.163, 0.06), 0.071, 0.005, DARK);
    }
    m.disk(v(1.35, 1.01, 0.74), 0.104, 0.163, TEAL);
    for j in -2..=2 {
        m.beam(
            v(1.35, 1.13, 0.74),
            v(1.35 + 0.061 * j as f32, 1.36, 0.74),
            0.021,
            SUN,
        );
    }
    m
}

pub(super) fn infirmary() -> Batch {
    let mut m = Batch::default();
    let white = Paint(Finish::Porcelain, 0xe7f3df);
    // A folding privacy screen with pleated fabric and brass hinges.
    for j in 0..4 {
        let x = -1.77 + j as f32 * 0.54;
        for k in 0..9 {
            let p = v(x + k as f32 * 0.06, 1.23, -0.72);
            m.block(
                p,
                v(0.064, 1.67, 0.07),
                0.,
                if k % 2 == 0 {
                    TILE
                } else {
                    TILE.tint(0x87bfb0)
                },
            );
        }
        for y in [0.37, 2.09] {
            m.block(v(x + 0.24, y, -0.72), v(0.54, 0.046, 0.08), 0., BRASS);
        }
    }
    for j in 0..5 {
        m.disk(v(-1.8 + j as f32 * 0.54, 0.15, -0.72), 0.029, 2., BRASS);
    }
    // Medicine cabinet, bottles and a wall clock.
    rooms::dial(&mut m, v(-0.62, 2.44, -1.12), 0.245);
    m.block(v(1.48, 2.04, -1.01), v(1.03, 1.03, 0.4), 0., TEAL);
    m.block(v(1.48, 2.04, -0.788), v(0.94, 0.95, 0.059), 0., white);
    for size in [v(0.59, 0.18, 0.02), v(0.18, 0.59, 0.02)] {
        m.block(v(1.48, 2.04, -0.746), size, 0., TEAL);
    }
    m.block(v(1.48, 0.61, -0.33), v(0.85, 0.919, 0.84), 0., TILE);
    m.block(v(1.48, 1.09, -0.33), v(0.92, 0.089, 0.89), 0., white);
    for j in 0..3 {
        let drawer = v(1.48, 0.34 + j as f32 * 0.28, 0.11);
        m.block(drawer, v(0.764, 0.255, 0.06), 0., white);
        m.block(drawer + Vec3::Z * 0.05, v(0.21, 0.042, 0.061), 0., IRON);
        let jar = v(1.27 + j as f32 * 0.21, 1.135, -0.29);
        let h = 0.224 + 0.076 * (j % 2) as f32;
        m.disk(jar, 0.081, h, DARK);
        m.disk(jar + up(0.065), 0.083, 0.114, LINEN);
        m.disk(jar + up(h), 0.061, 0.057, white);
    }
    // Clean linen on a narrow trolley at the head of the bed.
    for x in [-2.36, -1.67] {
        for z in [0.21, 0.84] {
            round(&mut m, v(x, 0.23, z), 0.08, IRON);
            m.disk(v(x, 0.24, z), 0.028, 0.97, TEAL);
        }
    }
    for y in [0.39, 1.08] {
        m.block(v(-2.015, y, 0.525), v(0.78, 0.056, 0.71), 0., white);
        for j in 0..3 {
            m.block(
                v(-2.015, y + 0.08 + 0.102 * j as f32, 0.53),
                v(0.59, 0.097, 0.52),
                j as f32 * 0.045,
                if j == 1 { TILE } else { LINEN },
            );
        }
    }
    // Enamel bedstead, turned-down sheet and folded blanket.
    for (x, h) in [(-1.36, 1.25), (0.76, 0.94)] {
        for z in [0.04, 1.] {
            m.disk(v(x, 0.21, z), 0.036, h - 0.21, white);
            round(&mut m, v(x, 0.23, z), 0.079, IRON);
        }
        m.block(v(x, h, 0.52), v(0.076, 0.074, 1.03), 0., white);
    }
    m.block(v(-0.3, 0.61, 0.52), v(2.16, 0.117, 1.), 0., TEAL);
    m.block(v(-0.3, 0.771, 0.52), v(2.04, 0.213, 0.95), 0., LINEN);
    m.block(v(-1., 0.95, 0.52), v(0.49, 0.156, 0.83), 0., white);
    m.block(v(0., 0.867, 0.52), v(1.39, 0.131, 0.994), 0., TILE);
    m.block(v(-0.64, 0.915, 0.52), v(0.231, 0.082, 1.012), 0., white);
    for x in [0.36, 0.44] {
        m.block(v(x, 0.868, 0.52), v(0.038, 0.14, 1.), 0., IVORY);
    }
    let stand = v(0.79, 0.15, -0.25);
    m.disk(stand, 0.18, 0.046, IRON);
    m.disk(stand, 0.019, 1.98, IRON);
    m.beam(stand + up(1.97), stand + v(-0.29, 1.97, 0.), 0.035, IRON);
    m.disk(v(0.57, 1.71, -0.25), 0.103, 0.395, white);
    m.disk(v(0.57, 1.63, -0.25), 0.043, 0.084, TEAL);
    m.beam(v(0.57, 1.64, -0.25), v(0., 0.96, 0.15), 0.012, IVORY);
    m
}

pub(super) fn evidence() -> Batch {
    let mut m = Batch::default();
    // Index drawers, each with a brass label holder and a shell pull.
    for j in -3..=3 {
        let x = j as f32 * 0.595;
        m.block(v(x, 1.16, -0.81), v(0.59, 2.02, 0.751), 0., DARK);
        for k in 0..6 {
            let p = v(x, 0.34 + k as f32 * 0.329, -0.4);
            m.block(
                p,
                v(0.556, 0.301, 0.089),
                0.,
                if (k + j) % 3 == 0 {
                    OAK.tint(0x965132)
                } else {
                    OAK
                },
            );
            m.block(p + v(0., 0.046, 0.057), v(0.308, 0.125, 0.028), 0., BRASS);
            m.block(p + v(0., 0.046, 0.075), v(0.251, 0.08, 0.012), 0., LINEN);
            m.block(p + v(0., -0.061, 0.068), v(0.141, 0.036, 0.086), 0., IRON);
        }
    }
    m.block(v(0., 2.193, -0.81), v(4.27, 0.08, 0.843), 0., DARK);
    details::trunk(&mut m, v(-1.55, 2.235, -0.82), TEAL);
    details::ledgers(&mut m, v(1.49, 2.235, -0.77));
    details::files(&mut m, v(0.34, 2.235, -0.71), 3);
    pendant(&mut m, -0.61, 2.39, TEAL);
    // Inspection desk with a light box, two mounted prints and a reading lamp.
    for x in [-0.986, 1.517] {
        for z in [0.286, 1.044] {
            m.block(v(x, 0.56, z), v(0.112, 0.82, 0.112), 0., DARK);
        }
    }
    m.block(v(0.26, 0.93, 0.67), v(2.94, 0.131, 0.99), 0., OAK);
    m.block(v(0.26, 1.012, 0.67), v(1.17, 0.038, 0.84), 0., IRON);
    m.block(v(0.26, 1.037, 0.67), v(1.09, 0.019, 0.77), 0., LIGHT);
    for x in [0.04, 0.46] {
        m.block(v(x, 1.058, 0.626), v(0.352, 0.018, 0.435), 0.17, LINEN);
        m.block(v(x, 1.069, 0.626), v(0.28, 0.01, 0.345), 0.17, IRON);
    }
    details::files(&mut m, v(-0.736, 1., 0.68), 4);
    details::trunk(&mut m, v(-1.68, 0.15, 0.734), TEAL);
    details::trunk(&mut m, v(-1.68, 0.47, 0.734), DARK);
    let lamp = v(1.371, 1., 0.6);
    m.disk(lamp, 0.155, 0.049, IRON);
    m.disk(lamp, 0.028, 0.61, BRASS);
    m.beam(lamp + up(0.59), lamp + v(-0.386, 0.756, 0.), 0.052, BRASS);
    m.drum(v(0.985, 1.56, 0.6), 0.216, 0.086, 0.196, 16, TEAL);
    m.disk(v(0.985, 1.531, 0.6), 0.199, 0.041, LIGHT);
    m
}
