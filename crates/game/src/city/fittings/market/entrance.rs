//! The greengrocers around the lift. Short shades sit behind the
//! produce, far enough back to keep the kerb clear when the wall cuts away.
use super::*;

pub(crate) fn junction(site: Location) -> bool {
    site.area() == Area::Market && site.wing() == sim::sites::Wing::Front
}

pub(crate) fn apron(p: GridPos) -> bool {
    matches!((p.x, p.y), (0, 0..=9) | (1..=9, 0) | (5..=11, 3))
}

// A slice of orange set between bands of turquoise along the original
// stripe from the flower roundel to the crossroads.
pub(crate) fn cross_lane() -> Mesh {
    let mut m = Batch::enamel();
    paving(&mut m, STONE.tint(0xffdfaa), false);
    for s in [-1., 1.] {
        let p = v(0., 0.162, 0.352 * s);
        m.block(p, v(1., 0.006, 0.177), 0., TEAL);
        m.block(p + up(0.004), v(1., 0.004, 0.107), 0., BLUE);
        for i in -2..=2 {
            let q = p + v(i as f32 * 0.2, 0.008, 0.);
            m.block(q, v(0.091, 0.004, 0.091), PI / 4., CREAM);
        }
    }
    let centre = up(0.161);
    m.disk(centre, 0.245, 0.004, TOMATO);
    m.disk(centre + up(0.004), 0.218, 0.003, CREAM);
    for i in 0..8 {
        let a = i as f32 * PI / 4.;
        let q = centre + up(0.009) + radial(a) * 0.037;
        let at = |t| centre + up(0.009) + radial(a + t) * 0.191;
        m.quad([q, at(-0.32), at(0.), at(0.32)], ORANGE);
    }
    m.mesh()
}

// The brass scales above the lift are a shop sign. Keep the floor number
// visible below the beam. Only the real desk in the square prints receipts.
pub(crate) fn arch(m: &mut Batch, p: Vec3) {
    let top = p + v(0., 3.17, -1.12);
    for s in [-1., 1.] {
        let foot = p + v(s * 1.68, 0., -1.12);
        m.disk(foot + up(0.86), 0.144, 1.9, TEAL);
        for h in [0.9, 1.06, 2.51, 2.61] {
            m.disk(foot + up(h), 0.17, 0.069, GOLD);
        }
        m.beam(foot + up(2.64), top + Vec3::X * s * 0.53, 0.125, TEAL);
        m.beam(foot + up(2.64), foot + v(0., 2., -1.77), 0.09, BRONZE);
    }
    m.block(top, v(1.13, 0.14, 0.24), 0., TEAL);
    let pivot = top + v(0., -0.47, 0.18);
    m.beam(top, pivot, 0.09, GOLD);
    let arm = v(1.07, 0.135, 0.);
    m.beam(pivot - arm, pivot + arm, 0.078, GOLD);
    for s in [-1., 1.] {
        let hook = pivot + arm * s;
        let pan = hook - up(0.77);
        for i in 0..3 {
            let a = radial(i as f32 * TAU / 3. + PI);
            m.beam(hook, pan + a * 0.313, 0.021, BRONZE);
            if s < 0. {
                fruit(m, pan + a * 0.131 + up(0.031), 0.112, ORANGE);
            }
        }
        m.band(pan - up(0.147), 0.107, 0.329, 0.147, 24, BRONZE);
        m.band(pan, 0.32, 0.102, -0.133, 24, GOLD);
        m.disk(pan - up(0.137), 0.109, 0.01, GOLD);
        m.ring(pan, 0.327, 0.037, 0.034, GOLD);
    }
    fruit(m, pivot, 0.32, ORANGE);
    for s in [-1., 1.] {
        m.leaf(
            pivot + up(0.226),
            v(s * 0.41, 0.225, 0.03),
            v(0., 0.104, 0.065),
            v(0., 0., 0.092),
            JADE,
        );
    }
}

// A dropped paper bag, its folded cuff still open, and the run of oranges
// along the gutter. Nothing follows the fruit across the brass line.
fn spill(m: &mut Batch, p: Vec3) {
    m.block(p + v(-0.34, 0.103, 0.), v(0.41, 0.206, 0.245), 0., HONEY);
    // The fruit mark on the side repeats the one above the lift.
    let stamp = p + v(-0.34, 0.094, 0.124);
    circle(m, stamp, 0.073, CREAM);
    circle(m, stamp + Vec3::Z * 0.002, 0.059, TOMATO);
    m.leaf(
        stamp + up(0.055),
        v(0.075, 0.044, 0.),
        v(-0.008, 0.029, 0.),
        Vec3::Z * 0.007,
        TEAL,
    );
    let mouth = p + v(-0.13, 0.105, 0.);
    m.block(mouth, v(0.019, 0.185, 0.222), 0., OAK);
    for s in [-1., 1.] {
        m.block(mouth + up(s * 0.093), v(0.09, 0.021, 0.252), 0., CREAM);
        m.block(
            mouth + Vec3::Z * (s * 0.115),
            v(0.09, 0.201, 0.021),
            0.,
            CREAM,
        );
    }
    for (x, z) in [
        (-0.032, -0.002),
        (0.14, 0.067),
        (0.39, -0.09),
        (0.84, 0.023),
    ] {
        fruit(m, p + v(x, 0.078, z), 0.093, ORANGE);
    }
}

pub(crate) fn booth(low: &mut Batch, high: &mut Batch, p: Vec3, j: i32) {
    let narrow = j == -2;
    let (p, width, half) = if narrow {
        (p + Vec3::X * 0.68, 1.94, 5)
    } else {
        (p, 3.41, 8)
    };
    let back = p + v(0., 0., -3.28);
    high.block(back + up(1.54), v(width, 3.08, 0.18), 0., CREAM);
    high.block(back + v(0., 1.11, 0.1), v(width - 0.18, 2., 0.08), 0., TEAL);
    high.block(back + up(3.09), v(width, 0.14, 0.56), 0., TOMATO);
    if !narrow {
        street::fanlight(high, back + v(0., 2.21, 0.15));
    }
    // Slatted shutters and the last jars on the shelf behind the fruit.
    for i in 0..9 {
        high.block(
            back + v(0., 0.36 + i as f32 * 0.148, 0.165),
            v(width - 0.22, 0.131, 0.077),
            0.,
            TEAL.tint(0x277675),
        );
    }
    high.block(
        back + v(0., 0.86, 0.31),
        v(width - 0.17, 0.061, 0.352),
        0.,
        OAK,
    );
    let count = if narrow { 3 } else { 6 };
    for i in -count..=count {
        if (i + j) % 5 == 0 {
            continue;
        }
        let jar = back + v(i as f32 * 0.225, 0.89, 0.34);
        let h = if i % 2 == 0 { 0.25 } else { 0.19 };
        high.disk(
            jar,
            0.085,
            h,
            if (i + j) % 3 == 0 { TOMATO } else { BRONZE },
        );
        high.disk(jar + up(0.059), 0.086, 0.087, CREAM);
        high.disk(jar + up(h), 0.091, 0.034, GOLD);
    }
    let canopy = p + v(0., 1.89, -2.97);
    street::awning(low, canopy, width, 1.43, 0.437, if narrow { 7 } else { 11 });
    for s in [-1., 1.] {
        let pole = canopy + Vec3::X * s * (width / 2. - 0.107);
        low.disk(pole - up(1.81), 0.066, 1.81, TEAL);
        low.beam(pole - up(0.97), pole + v(0., -0.45, 1.4), 0.048, GOLD);
        low.disk(pole - up(1.074), 0.081, 0.104, GOLD);
    }
    let counter = p + v(0., 0.398, -1.004);
    street::tiles(low, counter, half);
    let n = if narrow { 4 } else { 6 };
    for i in 0..n {
        let x = (i as f32 - (n - 1) as f32 * 0.5) * 0.454;
        let c = [JADE, LIME, SUN, ORANGE, TOMATO, PLUM][match j {
            -2 => i + 2,
            2 => 5 - i,
            _ => i,
        }];
        crate_of(low, counter + v(x, 0.354, 0.), c);
    }
    if j == 2 {
        spill(low, p + v(0., 0.08, -0.33));
    }
}
