//! A bank of empty theatre boxes and a line of open reflectors.
//! The upper parts and their lamps share the far-wall cutaway.
use super::*;

pub(in super::super) fn bay(
    low: &mut Batch,
    high: &mut Batch,
    lit: &mut Batch,
    p: Vec3,
    area: Area,
    j: i32,
) {
    let q = p - Vec3::Z * 2.1;
    if area == Area::Studio {
        low.block(q + up(0.28), v(3.34, 0.406, 2.69), 0., IVORY);
        low.block(q + up(0.488), v(3.39, 0.065, 2.74), 0., GOLD);
        low.block(q + up(0.522), v(3.22, 0.023, 2.559), 0., RED.tint(0x80273b));
        balcony(high, lit, q);
    } else {
        low.block(q + up(0.27), v(3.33, 0.384, 2.22), 0., INK);
        low.block(q + up(0.475), v(3.39, 0.085, 2.27), 0., TEAL);
        for h in [0.21, 0.397] {
            low.beam(q + v(-1.725, h, 1.27), q + v(1.725, h, 1.27), 0.125, GOLD);
        }
        reflector(high, lit, q, j);
    }
}

fn balcony(m: &mut Batch, lit: &mut Batch, p: Vec3) {
    let wine = RED.tint(0x782535);
    m.block(p + v(0., 2.34, -1.23), v(3.41, 3.66, 0.198), 0., wine);
    for s in [-1., 1.] {
        for i in 0..4 {
            let x = s * (1.067 + 0.152 * i as f32);
            m.disk(
                p + v(x, 0.49, -0.815),
                0.11,
                3.78,
                if i % 2 == 0 { RED } else { wine },
            );
        }
        m.disk(p + v(s * 1.613, 0.49, 0.), 0.098, 3.645, IVORY);
    }
    let arch = |k: i32| {
        let a = k as f32 * PI / 24.;
        p + v(1.611 * a.cos(), 4.107 + 0.956 * a.sin(), 0.)
    };
    for i in 0..24 {
        m.beam(arch(i), arch(i + 1), 0.165, IVORY);
    }
    for i in 1..12 {
        m.beam(p + up(4.11), arch(2 * i), 0.046, GOLD);
    }
    m.block(p + up(4.099), v(3.38, 0.133, 0.31), 0., IVORY);
    for tier in [0., 1.735] {
        let deck = p + up(0.528 + tier);
        m.block(deck + v(0., 0.37, 0.05), v(3.15, 0.75, 1.536), 0., wine);
        for i in -2..=2 {
            let seat = deck + v(i as f32 * 0.538, 0.818, 0.04);
            m.block(seat, v(0.47, 0.15, 0.45), 0., RED);
            m.block(seat + v(0., 0.17, -0.168), v(0.436, 0.445, 0.12), 0., CORAL);
            for s in [-1., 1.] {
                m.block(
                    seat + v(s * 0.244, 0.083, 0.075),
                    v(0.045, 0.212, 0.362),
                    0.,
                    GOLD,
                );
            }
        }
        // Three screens follow the bowed edge of each box.
        for i in -1..=1 {
            let x = i as f32;
            let frame = deck + v(x * 1.04, 0.411, 1.19 - 0.163 * x * x);
            let yaw = x * 0.306;
            for (z, w, h, d, c) in [
                (0., 1.068, 0.827, 0.457, GOLD),
                (0.235, 0.971, 0.716, 0.059, INK),
                (0.271, 0.875, 0.603, 0.022, CYAN),
            ] {
                m.block(frame + radial(yaw) * z, v(w, h, d), yaw, c);
            }
            let eye = frame + radial(yaw) * 0.286;
            let point = |k: i32, s: f32| {
                let t = k as f32 / 8.;
                eye + tangent(yaw) * 0.348 * t + up(s * 0.192 * (1. - t * t))
            };
            for k in -8..8 {
                m.quad(
                    [
                        point(k, -1.),
                        point(k + 1, -1.),
                        point(k + 1, 1.),
                        point(k, 1.),
                    ],
                    IVORY,
                );
            }
            for (r, z, c) in [(0.145, 0.004, TEAL), (0.059, 0.008, IVORY)] {
                let centre = eye + radial(yaw) * z;
                let edge = |k: i32| {
                    let a = TAU * k as f32 / 20.;
                    centre + tangent(yaw) * (a.cos() * r) + up(a.sin() * r)
                };
                for k in 0..20 {
                    m.quad([centre, edge(k), edge(k + 1), centre], c);
                }
            }
            if tier > 0. {
                lit.disk(frame - up(0.449), 0.082, 0.041, IVORY);
            }
        }
    }
}

fn reflector(m: &mut Batch, lit: &mut Batch, p: Vec3, j: i32) {
    for s in [-1., 1.] {
        let post = p + v(1.524 * s, 0.501, -0.46);
        for dx in [-0.124, 0.124] {
            m.block(post + v(dx, 1.944, 0.), v(0.069, 3.91, 0.233), 0., NAVY);
        }
        for i in 0..10 {
            let a = post + up(i as f32 * 0.392);
            for dx in [-0.124, 0.124] {
                m.beam(a + Vec3::X * dx, a + v(-dx, 0.392, 0.), 0.041, TEAL);
            }
        }
        m.block(post + up(3.902), v(0.383, 0.169, 0.374), 0., GOLD);
        lit.block(
            post + v(0., 3.902, 0.198),
            v(0.271, 0.076, 0.025),
            0.,
            IVORY,
        );
    }
    m.block(p + v(0., 4.166, -0.46), v(3.45, 0.149, 0.256), 0., NAVY);
    m.disk(p + up(0.515), 0.541, 0.132, GOLD);
    m.drum(p + up(0.645), 0.379, 0.194, 0.723, 16, BRASS);
    m.disk(p + up(1.31), 0.304, 0.097, INK);
    let centre = p + up(2.013);
    let tilt = Quat::from_rotation_y(j.signum() as f32 * 0.27) * Quat::from_rotation_x(-0.52);
    let axis = tilt * Vec3::Z;
    // Give the dish a shallow bowl. Its front and back meet at a rolled rim.
    let bowl = |i: i32, r: f32| {
        let a = i as f32 * TAU / 32.;
        centre + tilt * v(r * a.cos(), r * a.sin(), 0.344 * r * r)
    };
    for i in 0..32 {
        for band in 0..4 {
            let r = band as f32 * 0.291;
            let a = bowl(i, r);
            let b = bowl(i, r + 0.291);
            let c = bowl(i + 1, r + 0.291);
            let d = bowl(i + 1, r);
            m.quad([a, b, c, d], IVORY);
            m.quad([d, c, b, a], GOLD);
            if i % 4 == 0 {
                m.beam(a, b, 0.017, SHADE);
            }
        }
        m.beam(bowl(i, 1.164), bowl(i + 1, 1.164), 0.066, BRASS);
    }
    for s in [-1., 1.] {
        m.beam(
            p + up(1.35),
            centre + tilt * v(s * 0.573, 0., 0.092),
            0.118,
            GOLD,
        );
    }
    let focus = centre + axis * 1.14;
    for i in [1, 12, 23] {
        m.beam(bowl(i, 1.059), focus, 0.033, GOLD);
    }
    m.beam(centre, focus, 0.085, BRASS);
    m.beam(focus - axis * 0.182, focus + axis * 0.066, 0.158, GOLD);
    m.beam(focus + axis * 0.066, focus + axis * 0.164, 0.072, CYAN);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn balconies_and_dishes_clear_the_grid_and_cut_back_to_the_plinth() {
        let outside = |p: Vec3| p.x.abs() <= 1.7251 && p.z < -12. && p.z > -16.;
        for area in [Area::Studio, Area::Transmission] {
            for j in [-3, -2, -1, 1, 2, 3] {
                let (mut low, mut high, mut lit) =
                    (Batch::enamel(), Batch::enamel(), Batch::enamel());
                bay(&mut low, &mut high, &mut lit, Vec3::NEG_Z * 12., area, j);
                measure::check(&low.mesh(), |p| outside(p) && p.y < 0.6);
                measure::check(&high.mesh(), outside);
                measure::check(&lit.mesh(), outside);
            }
        }
    }
}
