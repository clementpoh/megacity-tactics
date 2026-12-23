//! Small signs of use. Each set is batched into its room so it appears with the furniture.
use super::*;

fn files(m: &mut Batch, base: Vec3, count: usize) {
    for j in 0..count {
        let p = base + up(j as f32 * 0.077);
        let yaw = 0.12 * ((j * 5 % 7) as f32 - 3.);
        let cover = [DARK, TEAL, OAK][j % 3];
        m.block(p + up(0.031), v(0.43, 0.061, 0.29), yaw, LINEN);
        m.block(p + up(0.066), v(0.47, 0.02, 0.32), yaw, cover);
    }
}

fn trunk(m: &mut Batch, base: Vec3, colour: Paint) {
    m.block(base + up(0.153), v(0.66, 0.306, 0.4), 0., colour);
    m.block(base + up(0.245), v(0.681, 0.035, 0.419), 0., DARK);
    for s in [-1., 1.] {
        m.block(
            base + v(0.213 * s, 0.16, 0.),
            v(0.051, 0.315, 0.429),
            0.,
            SHADE,
        );
        m.block(
            base + v(0.213 * s, 0.21, 0.22),
            v(0.062, 0.073, 0.02),
            0.,
            BRASS,
        );
    }
    m.block(base + v(0., 0.157, 0.218), v(0.162, 0.036, 0.055), 0., IRON);
}

fn ledgers(m: &mut Batch, base: Vec3) {
    for j in 0..6 {
        let foot = base + Vec3::X * (j as f32 - 2.5) * 0.098;
        let h = 0.26 + 0.038 * ((j * 3) % 5) as f32;
        let cover = [DARK, RED, OAK, TEAL, IRON, DARK][j];
        m.block(foot + up(h * 0.5), v(0.091, h, 0.228), 0., cover);
        m.block(
            foot + v(0., h - 0.076, 0.119),
            v(0.083, 0.028, 0.016),
            0.,
            GOLD,
        );
    }
}

pub(super) fn dispatch(m: &mut Batch) {
    ledgers(m, v(0.64, 1.817, -0.818));
    files(m, v(-0.68, 1.817, -0.812), 2);
    // A half-fed report and a return lever on the counter's typewriter.
    let p = v(1.51, 0.992, 0.58);
    m.block(p + up(0.072), v(0.546, 0.144, 0.372), 0., IRON);
    m.block(p + v(0., 0.19, -0.085), v(0.62, 0.118, 0.18), 0., DARK);
    m.block(p + v(0., 0.32, -0.094), v(0.396, 0.22, 0.015), 0., IVORY);
    for j in 0..3 {
        m.block(
            p + v(-0.025, 0.39 - j as f32 * 0.04, -0.084),
            v(0.27, 0.012, 0.006),
            0.,
            SHADE,
        );
    }
    m.beam(
        p + v(-0.26, 0.21, -0.06),
        p + v(-0.367, 0.29, 0.018),
        0.023,
        BRASS,
    );
    for j in -4..=4 {
        m.disk(p + v(j as f32 * 0.054, 0.144, 0.123), 0.02, 0.028, LINEN);
    }
    // A brass call bell and the handle of the tea cup.
    let bell = v(-0.954, 0.99, 0.828);
    m.disk(bell, 0.144, 0.034, DARK);
    m.drum(bell + up(0.034), 0.122, 0.054, 0.094, 12, GOLD);
    m.disk(bell + up(0.123), 0.022, 0.044, BRASS);
    m.block(v(0.656, 1.086, 0.71), v(0.083, 0.087, 0.028), 0., LINEN);
    counter(m);
    // Pneumatic mail. The brass tubes disappear into the wall above the gauges.
    for x in [2.32, 2.54, 2.76] {
        for h in [1.54, 2.02] {
            m.disk(v(x, h, -1.03), 0.066, 0.046, IRON);
        }
    }
    trunk(m, v(-3.27, 0.79, 1.13), TEAL);
}

pub(super) fn archive(m: &mut Batch) {
    // Files left on a book trolley outside the sealed door.
    let cart = v(-2.45, 0.15, 0.59);
    for s in [-1., 1.] {
        for z in [-0.231, 0.231] {
            let foot = cart + v(0.501 * s, 0.088, z);
            round(m, foot, 0.088, IRON);
            round(m, foot + Vec3::Z * 0.02, 0.038, GOLD);
            m.disk(foot, 0.026, 0.956, BRASS);
        }
        m.beam(
            cart + v(0.501 * s, 1.04, -0.231),
            cart + v(0.501 * s, 1.04, 0.231),
            0.051,
            BRASS,
        );
    }
    for h in [0.212, 0.782] {
        m.block(cart + up(h), v(1.106, 0.075, 0.532), 0., OAK);
    }
    ledgers(m, cart + v(-0.131, 0.251, 0.));
    files(m, cart + v(0.16, 0.821, 0.), 3);
    for x in [-3.33, 2.33, 3.37] {
        trunk(m, v(x, 2.475, -0.69), DARK);
    }
    crate_box(m, v(3.328, 0.15, 0.38), 0.72);
    files(m, v(3.32, 0.79, 0.39), 2);
}

pub(super) fn quarters(m: &mut Batch) {
    let rug = v(1.045, 0.163, 0.646);
    m.block(rug, v(1.487, 0.012, 1.39), 0., LINEN.tint(0x9b4930));
    for s in [-1., 1.] {
        m.block(
            rug + v(0.648 * s, 0.01, 0.),
            v(0.052, 0.008, 1.3),
            0.,
            LINEN,
        );
        m.block(
            rug + v(0., 0.01, 0.59 * s),
            v(1.388, 0.008, 0.061),
            0.,
            LINEN,
        );
    }
    trunk(m, v(0.702, 2.244, -0.671), TEAL);
    files(m, v(1.308, 2.244, -0.711), 3);
    m.block(v(2.827, 2.485, -1.114), v(1.48, 0.071, 0.413), 0., OAK);
    ledgers(m, v(3.133, 2.522, -1.06));
    files(m, v(2.412, 2.522, -1.069), 2);
    // Two pairs of boots, none beside the empty bunk.
    for x in [-1.986, -1.14] {
        for s in [-1., 1.] {
            let foot = v(x + 0.098 * s, 0.154, 1.223);
            m.block(foot + up(0.061), v(0.147, 0.115, 0.31), 0., DARK);
            m.disk(foot - Vec3::Z * 0.063, 0.079, 0.311, DARK);
            m.disk(foot + v(0., 0.261, -0.063), 0.082, 0.022, SHADE);
        }
    }
}

pub(super) const SPOUT: Vec3 = v(2.854, 1.47, 0.329);

pub(super) fn workshop(m: &mut Batch) {
    // An enamel kettle on the stove and firewood waiting beside it.
    let pot = v(3.135, 1.221, 0.329);
    m.drum(pot, 0.192, 0.141, 0.217, 16, TEAL);
    m.disk(pot + up(0.22), 0.151, 0.037, BRASS);
    m.beam(pot + v(-0.117, 0.09, 0.), SPOUT, 0.061, TEAL);
    m.beam(
        pot + v(-0.128, 0.21, 0.),
        pot + v(0., 0.394, 0.),
        0.033,
        IRON,
    );
    m.beam(pot + up(0.394), pot + v(0.128, 0.21, 0.), 0.033, IRON);
    for i in 0..4 {
        m.block(
            v(2.54, 0.203 + 0.101 * i as f32, 0.553),
            v(0.55, 0.099, 0.25),
            0.11 * i as f32,
            OAK,
        );
    }
    let bench = v(0., 1.08, 0.469);
    // A half-reassembled clock and loose wheels on a drawing.
    let clock = bench + v(0.471, 0.264, 0.114);
    m.block(clock, v(0.524, 0.528, 0.164), 0., DARK);
    super::rooms::dial(m, clock + Vec3::Z * 0.097, 0.241);
    for j in 0..3 {
        m.ring(
            bench
                + v(
                    -0.23 + j as f32 * 0.149,
                    0.035,
                    0.225 + 0.115 * (j % 2) as f32,
                ),
            0.075,
            0.02,
            0.026,
            BRASS,
        );
    }
    trunk(m, v(0.463, 0.405, 0.541), DARK);
    let lamp = v(-2.79, 1.854, 0.079);
    m.beam(lamp + up(0.11), v(-3.04, 2.35, -0.48), 0.042, IRON);
    m.drum(lamp, 0.152, 0.074, 0.128, 12, TEAL);
    m.disk(lamp - up(0.035), 0.124, 0.037, LIGHT);
}

pub(super) fn lab(m: &mut Batch) {
    // Labels and stoppers break up the rows of amber glass on the rear rail.
    for i in -5..=5 {
        let p = v(0.417 * i as f32, 0.994, -0.657);
        let h = 0.221 + 0.08 * ((i + 5) % 3) as f32;
        m.disk(p, 0.103, h, if i % 2 == 0 { DARK } else { TILE });
        m.disk(p + up(h), 0.051, 0.086, BRASS);
        m.disk(p + up(h + 0.082), 0.059, 0.048, OAK);
        m.disk(p + up(0.072), 0.105, 0.1, LINEN);
    }
    for s in [-1., 1.] {
        let p = v(3.31 * s, 1.035, 0.72);
        m.disk(p, 0.166, 0.037, IRON);
        m.disk(p, 0.026, 0.964, BRASS);
        m.beam(p + up(0.89), p + v(-0.416 * s, 0.89, 0.), 0.037, IRON);
        m.disk(p + v(-0.371 * s, 0.319, 0.), 0.039, 0.55, BRASS);
        m.drum(p + v(-0.371 * s, 0., 0.), 0.147, 0.055, 0.279, 12, GLASS);
        m.disk(p + v(-0.371 * s, 0.278, 0.), 0.055, 0.091, IVORY);
    }
    // A curved support joins the microscope barrel to its stand.
    let stand = v(0.142, 1.632, 0.696);
    round(m, stand + Vec3::Z * 0.071, 0.093, IRON);
    round(m, stand + Vec3::Z * 0.082, 0.061, GOLD);
    m.beam(stand, stand + v(-0.171, 0.074, 0.), 0.077, IRON);
    m.disk(v(-0.133, 1.342, 0.69), 0.067, 0.068, GLASS);
}

pub(super) fn containment(m: &mut Batch) {
    // Copper feeds loop around the porthole and descend to the meters.
    for s in [-1., 1.] {
        for j in 0..2 {
            let top = v(s * (2.722 + j as f32 * 0.451), 2.674, -0.681);
            m.disk(top - up(0.42), 0.046, 0.449, BRASS);
            m.beam(top - up(0.42), top + v(-s * 0.27, -0.42, 0.), 0.087, BRASS);
            if s > 0. {
                let centre = top + v(-0.27, -0.648, 0.);
                m.disk(centre - up(0.649), 0.042, 0.917, BRASS);
                super::rooms::dial(m, centre + Vec3::Z * 0.068, 0.179);
            }
        }
    }
    let base = v(3.531, 0.152, 0.672);
    m.disk(base, 0.163, 0.516, BRASS.tint(0x98582f));
    m.disk(base + up(0.482), 0.174, 0.054, IRON);
    m.disk(base + up(0.529), 0.068, 0.096, BRASS);
    m.block(v(3.13, 0.674, 0.264), v(1.086, 0.713, 0.053), 0., IRON);
    for j in -3..=3 {
        m.block(
            v(3.13 + j as f32 * 0.131, 0.69, 0.301),
            v(0.061, 0.465, 0.026),
            0.,
            TILE,
        );
    }
}

fn hoop(m: &mut Batch, p: Vec3, r: f32, width: f32, paint: Paint) {
    let at = |i: usize| {
        let a = TAU * i as f32 / 24.;
        p + v(a.cos(), a.sin(), 0.) * r
    };
    for i in 0..24 {
        m.beam(at(i), at(i + 1), width, paint);
    }
}

fn counter(m: &mut Batch) {
    // The old domed lamp peeks out behind the Bureau's pasted-on tick.
    let crest = v(0., 0.553, 1.022);
    round(m, crest, 0.306, GOLD);
    round(m, crest + Vec3::Z * 0.009, 0.276, IRON);
    let c = crest + v(-0.074, 0., 0.025);
    for i in 0..14 {
        let arch = |k: usize| {
            let a = k as f32 * TAU / 28.;
            c + v(0.159 * a.cos(), 0.136 * a.sin(), 0.)
        };
        m.beam(arch(i), arch(i + 1), 0.021, GOLD);
    }
    m.beam(c - Vec3::X * 0.182, c + Vec3::X * 0.182, 0.023, GOLD);
    m.disk(c - up(0.142), 0.021, 0.142, GOLD);
    round(m, c + up(0.061), 0.039, GOLD);
    let sign = crest + v(0.154, -0.014, 0.066);
    m.block(sign, v(0.399, 0.425, 0.021), 0., LINEN);
    let logo = sign + Vec3::Z * 0.021;
    hoop(m, logo, 0.143, 0.021, TEAL);
    m.beam(
        logo + v(-0.09, 0., 0.),
        logo + v(-0.024, -0.061, 0.),
        0.031,
        TEAL,
    );
    m.beam(
        logo + v(-0.024, -0.061, 0.),
        logo + v(0.088, 0.073, 0.),
        0.031,
        TEAL,
    );
    for s in [-1., 1.] {
        let corner = sign + v(0.16 * s, 0.172, 0.018);
        m.beam(
            corner + v(-0.067 * s, 0.053, 0.),
            corner + v(0.067 * s, -0.053, 0.),
            0.043,
            SHADE,
        );
    }
    // The archive keys are close enough to reach, on the public side of the desk.
    let ring = v(0.766, 0.771, 1.065);
    round(m, ring + up(0.079), 0.035, GOLD);
    hoop(m, ring, 0.108, 0.021, GOLD);
    for j in -1..=1 {
        let s = j as f32;
        let bow = ring + v(s * 0.059, -0.119 + s.abs() * 0.024, 0.022 * s);
        let end = bow + v(s * 0.061, -0.277 + s.abs() * 0.061, 0.);
        hoop(m, bow, 0.044, 0.017, GOLD);
        m.beam(bow - up(0.039), end, 0.024, GOLD);
        for y in [0.016, 0.064] {
            m.beam(end + up(y), end + v(0.056, y, 0.), 0.024, GOLD);
        }
    }
    // A letter left against the in-tray, its stamp still out on the counter.
    let tray = v(0.035, 0.99, 0.4);
    m.block(tray + up(0.024), v(0.56, 0.048, 0.415), 0., DARK);
    for j in 0..4 {
        m.block(
            tray + up(0.062 + j as f32 * 0.026),
            v(0.48, 0.024, 0.326),
            j as f32 * 0.045,
            LINEN,
        );
    }
    // The brass slip holder keeps the envelope upright.
    m.block(v(-0.25, 1.011, 0.691), v(0.53, 0.042, 0.134), 0., DARK);
    m.block(v(-0.25, 1.064, 0.666), v(0.478, 0.142, 0.032), 0., GOLD);
    m.block(v(-0.25, 1.04, 0.727), v(0.53, 0.033, 0.026), 0., GOLD);
    let letter = v(-0.25, 1.19, 0.696);
    m.block(letter, v(0.49, 0.314, 0.02), 0., IVORY);
    for s in [-1., 1.] {
        m.beam(
            letter + v(s * 0.238, 0.146, 0.015),
            letter + v(0., -0.028, 0.015),
            0.009,
            SHADE,
        );
    }
    round(m, letter + v(0., -0.028, 0.024), 0.038, RED);
    let stamp = v(-0.65, 0.99, 0.54);
    m.block(stamp + up(0.022), v(0.155, 0.044, 0.107), 0., DARK);
    m.block(stamp + up(0.05), v(0.139, 0.015, 0.098), 0., GOLD);
    m.drum(stamp + up(0.057), 0.027, 0.051, 0.118, 12, RED);
}
