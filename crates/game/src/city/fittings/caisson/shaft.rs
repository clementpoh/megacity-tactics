//! Iron bridges across the open shaft beneath the founding vaults.
use super::*;

const ASH: Paint = SHADE.tint(0x80776b);
const STONEWORK: Paint = STONE.tint(0xc0ac96);
const WELL: Paint = NAVY.tint(0x172836);
const BAY: f32 = 8.8;
const LOWER_CROSSINGS: [f32; 3] = [-6.7, 4.4, -2.];

// One quarter at a time, in the same frame as the cutting wall. The rear
// wall is ten metres past the brass edge. The bridges stop at that edge.
pub(in crate::city::fittings) fn build(
    base: &mut Batch,
    wall: &mut Batch,
    gate: f32,
    lift: Option<f32>,
) {
    base.block(v(0., -8.32, -12.35), v(24., 16.7, 0.67), 0., WELL);
    base.block(v(0., -16.52, -17.), v(44., 0.28, 10.), 0., WELL);
    base.block(v(0., -0.057, -12.49), v(24., 0.26, 0.98), 0., ASH);
    // Both wings have a lift on the north edge, on opposite sides of the
    // bridge. Leave its threshold clear and rail the rest of the drop.
    for side in [-1., 1.] {
        let start = gate + side * 1.11;
        let end = side * 12.;
        let centre = (start + end) * 0.5;
        base.block(
            v(centre, 0.084, -12.18),
            v((end - start).abs(), 0.018, 0.147),
            0.,
            OCHRE,
        );
        let post = |x| v(x, 0.08, -12.88);
        if let Some(x) = lift.filter(|x| side * (x - gate) > 0.) {
            let jamb = x - side * 1.68;
            if side * (jamb - start) > 0.1 {
                rail(wall, post(start), post(jamb));
            }
            rail(wall, post(x + side * 1.68), post(end));
        } else {
            rail(wall, post(start), post(end));
        }
    }
    bridge(base, gate, 0., true);
    for (i, x) in LOWER_CROSSINGS.into_iter().enumerate() {
        bridge(base, x, -4.4 * (i + 1) as f32, false);
    }
    ceiling(wall);
    for i in -2_i32..=2 {
        let x = i as f32 * BAY;
        vault(wall, x);
        if i == 0 {
            wall.block(v(x, 1.57, -21.35), v(3.64, 3.15, 0.26), 0., BRONZE);
            for s in [-1., 1.] {
                wall.block(v(s * 0.83, 1.56, -21.18), v(1.59, 3.05, 0.15), 0., PINE);
                wall.block(v(s * 0.83, 1.95, -21.09), v(1.16, 1.33, 0.06), 0., IRON);
                wall.block(v(s * 0.26, 1.31, -21.03), v(0.055, 0.66, 0.065), 0., RIM);
            }
        } else if i.abs() == 1 {
            pipe(wall, x);
        }
        for (level, gap) in std::iter::once(gate).chain(LOWER_CROSSINGS).enumerate() {
            let y = level as f32 * -4.4;
            let deck = if level == 0 { &mut *wall } else { &mut *base };
            deck.block(v(x, y - 0.11, -20.39), v(BAY, 0.34, 2.68), 0., IRON);
            deck.block(v(x, y - 0.024, -19.03), v(BAY, 0.067, 0.075), 0., RIM);
            if level > 0 {
                deck.block(v(x, y + 2.19, -21.73), v(BAY, 4.44, 0.54), 0., WELL);
                deck.block(v(x - 4., y + 2.19, -20.92), v(0.89, 4.44, 1.34), 0., NAVY);
                for j in -2..=2 {
                    deck.disk(
                        v(x + j as f32 * 1.12, y - 0.46, -19.24),
                        0.083,
                        0.174,
                        AMBER,
                    );
                }
            }
            for s in [-1., 1.] {
                let dx = gap - x;
                let a = if dx.abs() <= 4.41 { dx + s * 1.19 } else { 0. };
                if s * a < 4.35 {
                    rail(
                        deck,
                        v(x + a, y + 0.06, -19.18),
                        v(x + s * 4.4, y + 0.06, -19.18),
                    );
                }
            }
        }
    }
}

fn rail(m: &mut Batch, a: Vec3, b: Vec3) {
    for h in [0.38, 0.756] {
        m.beam(
            a + up(h),
            b + up(h),
            0.043,
            if h > 0.5 { BRONZE } else { IRON },
        );
    }
    let n = (a.distance(b) / 1.28).ceil() as usize;
    for i in 0..=n {
        let p = a.lerp(b, i as f32 / n as f32);
        m.beam(p, p + up(0.773), 0.047, IRON);
        m.disk(p, 0.063, 0.122, BRONZE);
    }
}

fn bridge(m: &mut Batch, x: f32, y: f32, main: bool) {
    let p = v(x, y, -15.8);
    m.block(p - up(0.12), v(2.21, 0.344, 6.96), 0., IRON);
    m.block(
        p + up(0.057),
        v(2.17, 0.048, 6.75),
        0.,
        if main { ASH } else { NAVY },
    );
    for s in [-1., 1.] {
        m.block(p + v(s * 0.85, 0.084, 0.), v(0.092, 0.013, 6.72), 0., OCHRE);
        let q = p + v(s * 1.07, 0.076, 0.);
        rail(m, q + Vec3::Z * 3.15, q - Vec3::Z * 3.35);
        for i in -5..5 {
            let z = i as f32 * 0.66;
            let brace = |z: f32| q + v(0., -0.49 - 0.076 * z * z, z);
            m.beam(brace(z), brace(z + 0.66), 0.122, BRONZE);
            m.beam(brace(z), q + v(0., -0.317, z + 0.29), 0.064, IRON);
        }
    }
    if main {
        for i in -17..=17 {
            m.block(
                p + v(0., 0.082, i as f32 * 0.19),
                v(1.43, 0.009, 0.026),
                0.,
                IRON,
            );
        }
    }
}

fn vault(m: &mut Batch, x: f32) {
    let p = v(x, 0., -22.);
    m.block(p + up(7.12), v(BAY, 14.26, 0.77), 0., ASH);
    // Recessed arch with a stepped spring line, a bright inner reveal
    // and alternating voussoirs. Every lamp hangs at the same height.
    for s in [-1., 1.] {
        let q = p + v(s * 4.065, 0., 1.02);
        m.block(q + up(3.64), v(0.674, 7.28, 1.42), 0., STONEWORK);
        for (h, w, d, c) in [
            (0.41, 0.82, 0.94, ASH),
            (0.91, 0.126, 0.92, BRONZE),
            (6.81, 0.21, 0.89, ASH),
            (7.04, 0.18, 0.96, STONEWORK),
        ] {
            m.block(q + up(h), v(d, w, 1.68), 0., c);
        }
        m.block(q + v(0., 5.96, 0.82), v(0.5, 0.23, 0.31), 0., BRONZE);
    }
    for i in 0..24 {
        let a = i as f32 * PI / 24.;
        let b = (i + 1) as f32 * PI / 24.;
        let pt = |t: f32, r: f32, z: f32| p + v(t.cos() * r, 7.13 + t.sin() * r, z);
        m.quad(
            [
                pt(a, 3.72, 1.71),
                pt(a, 4.39, 1.71),
                pt(b, 4.39, 1.71),
                pt(b, 3.72, 1.71),
            ],
            if i % 2 == 0 {
                STONEWORK
            } else {
                SHADE.tint(0xae9b85)
            },
        );
        m.quad(
            [
                pt(a, 3.72, 0.36),
                pt(a, 3.72, 1.71),
                pt(b, 3.72, 1.71),
                pt(b, 3.72, 0.36),
            ],
            ASH,
        );
        for r in [3.72, 4.37] {
            m.beam(pt(a, r, 1.71), pt(b, r, 1.71), 0.074, BRONZE);
        }
    }
    m.block(p + v(0., 6.67, 1.18), v(7.56, 0.143, 0.27), 0., IRON);
    for q in sockets(x) {
        lamp(m, q);
    }
    for y in [11.77, 12.17, 13.6] {
        m.block(p + v(0., y, 0.96), v(BAY, 0.24, 1.42), 0., STONEWORK);
    }
    for j in -3..=3 {
        m.block(
            p + v(j as f32 * 1.21, 12.87, 0.79),
            v(0.23, 1.32, 0.71),
            0.,
            ASH,
        );
    }
}
fn lamp(m: &mut Batch, p: Vec3) {
    m.disk(p, 0.035, 0.446, IRON);
    m.drum(p + up(0.34), 0.243, 0.088, 0.097, 10, BRONZE);
    m.disk(p, 0.149, 0.037, IRON);
    for j in 0..4 {
        let d = radial(j as f32 * FRAC_PI_2);
        m.beam(p + d * 0.146, p + d * 0.191 + up(0.344), 0.021, IRON);
    }
}

fn pipe(m: &mut Batch, x: f32) {
    let foot = v(x, -16.5, -20.53);
    m.drum(foot, 0.69, 0.69, 20.8, 24, ENAMEL);
    for y in [-12., -8., -4., 0.4, 2.8, 4.18] {
        let p = v(x, y, -20.53);
        m.disk(p, 0.805, 0.161, BRONZE);
        m.disk(p + up(0.054), 0.82, 0.048, RIM);
        for i in 0..12 {
            m.disk(p + radial(i as f32 * TAU / 12.) * 0.75, 0.042, 0.205, IRON);
        }
    }
    // Wall sleeve, bypass and inspection wheel on the accessible deck.
    let cap = v(x, 5.49, -21.35);
    cylinder(m, cap, cap - Vec3::Z * 0.36, 0.86, 28, BRONZE);
    let p = v(x + 1.28, 0., -20.38);
    m.disk(p - up(4.4), 0.118, 8., PINE);
    for h in [0.36, 1.49, 2.68, 3.5] {
        m.disk(p + up(h), 0.179, 0.1, RIM);
    }
    cylinder(
        m,
        p + up(3.58),
        p + up(3.58) - Vec3::X * 0.81,
        0.119,
        16,
        PINE,
    );
    let hub = p + v(0., 1.02, 0.31);
    cylinder(m, hub - Vec3::Z * 0.32, hub, 0.079, 14, BRONZE);
    let rim = |i: usize| {
        let t = i as f32 * TAU / 24.;
        hub + v(t.cos(), t.sin(), 0.) * 0.29
    };
    for i in 0..24 {
        m.beam(rim(i), rim(i + 1), 0.045, CLAY);
        if i % 6 == 0 {
            m.beam(hub, rim(i), 0.036, RIM);
        }
    }
    // Quarter torus from the jacket of the pipe into the pier.
    let at = |i: usize, j: usize| {
        let a = i as f32 * FRAC_PI_2 / 12.;
        let b = j as f32 * TAU / 24.;
        v(x, 4.3, -21.72)
            + v(0.69 * b.cos(), 0., 0.)
            + v(0., a.sin(), a.cos()) * (1.19 + 0.69 * b.sin())
    };
    for i in 0..12 {
        for j in 0..24 {
            m.quad(
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                ENAMEL,
            );
        }
    }
}

// The four sloping fields meet above the centre of the map. Only their
// undersides are drawn, and each belongs to the same cut as its arcade.
fn ceiling(m: &mut Batch) {
    let at = |i: i32, j: i32| {
        let angle = j as f32 * FRAC_PI_2 / 9.;
        let r = 22. * angle.cos();
        v(i as f32 * r / 10., 14.1 + 7.3 * angle.sin(), -r)
    };
    for i in -10..10 {
        for j in 0..9 {
            let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let mid = (a + b + c + d) * 0.25;
            let ring = [a, b, c, d].map(|pt| pt.lerp(mid, 0.16));
            for k in 0..4 {
                let outer = [a, b, c, d];
                let next = (k + 1) % 4;
                m.quad([outer[k], outer[next], ring[next], ring[k]], STONEWORK);
            }
            m.quad(ring, if i % 4 == 0 { BRONZE } else { ASH });
        }
    }
}

// Each pool of light covers a whole bay of caged lamps.
pub(in crate::city::fittings) fn lights() -> impl Iterator<Item = Vec3> {
    (-2..=2).map(|i| v(i as f32 * BAY, 5.74, -19.16))
}

fn sockets(x: f32) -> impl Iterator<Item = Vec3> {
    (-2..=2)
        .map(move |j| v(x + j as f32 * 1.37, 6.21, -20.82))
        .chain([-1., 1.].map(|s| v(x + s * 4.065, 5.54, -19.97)))
}

pub(in crate::city::fittings) fn lamps() -> Mesh {
    let mut glow = Batch::enamel();
    for light in lights() {
        for p in sockets(light.x) {
            glow.drum(p, 0.144, 0.188, 0.34, 10, IVORY);
        }
    }
    glow.mesh()
}
