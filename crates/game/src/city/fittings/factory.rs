//! Orchard Row. A single destructible roller table at the lift, echoed by
//! longer runs outside the grid. Only the outer frames rise above the cut.
use super::*;

pub(super) const BLUE: Paint = NAVY.tint(0x17448d);
const INK: Paint = NAVY.tint(0x132963);
const ORANGE: Paint = CLAY.tint(0xf05519);
const SILVER: Paint = STONE.tint(0xc8d9dd);
const KRAFT: Paint = CLAY.tint(0xe49b43);
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) fn paving(m: &mut Batch, paint: Paint, aisle: bool) {
    m.block(up(0.055), v(1., 0.15, 1.), 0., NAVY);
    m.block(up(0.142), v(0.984, 0.036, 0.984), 0., paint);
    if aisle {
        for s in [-1., 1.] {
            m.block(v(s * 0.408, 0.162, 0.), v(0.067, 0.008, 1.), 0., IVORY);
            m.block(v(s * 0.314, 0.162, 0.), v(0.093, 0.008, 0.36), 0., ORANGE);
        }
    }
}

// Axles run across the belt. The rails hide the open ends of each roller.
fn roller(m: &mut Batch, p: Vec3, r: f32, length: f32) {
    let edge = Vec3::Z * (0.5 * length);
    let point = |i: i32| {
        let (y, x) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        p + v(x * r, y * r, 0.)
    };
    for i in 0..8 {
        let (a, b) = (point(i), point(i + 1));
        m.quad(
            [a - edge, b - edge, b + edge, a + edge],
            match i {
                1 | 2 => SILVER,
                0 | 3 => NAVY.tint(0x648199),
                _ => NAVY,
            },
        );
    }
}

fn hub(m: &mut Batch, center: Vec3, r: f32, side: f32) {
    let rim = |i: i32| {
        let (y, x) = (side * i as f32 * std::f32::consts::TAU / 12.).sin_cos();
        v(x * r, y * r, 0.)
    };
    for (size, depth, c) in [(1., 0., ORANGE), (0.66, 0.014, INK), (0.39, 0.025, SILVER)] {
        let p = center + Vec3::Z * (side * depth);
        for i in 0..12 {
            let (a, b) = (p + rim(i) * size, p + rim(i + 1) * size);
            let back = Vec3::Z * (side * 0.045);
            m.quad([p, a, b, p], c);
            m.quad([a - back, b - back, b, a], c);
        }
    }
}

// Repeat the same misprinted seal at both ends of the waybill.
fn parcel(m: &mut Batch, origin: Vec3, scale: f32) {
    let at = |x, y, z| origin + v(x, y, z) * scale;
    m.block(at(0., 0.14, 0.), v(0.45, 0.28, 0.49) * scale, 0., KRAFT);
    for s in [-1., 1.] {
        let fold = at(0., 0.125, s * 0.246);
        for x in [-0.218, 0.218] {
            m.beam(at(x, 0.276, s * 0.246), fold, 0.008 * scale, OAK);
        }
    }
    m.block(
        at(-0.066, 0.142, 0.),
        v(0.061, 0.285, 0.499) * scale,
        0.,
        INK,
    );
    m.block(at(0., 0.142, 0.035), v(0.46, 0.29, 0.056) * scale, 0., BLUE);
    m.block(
        at(0.071, 0.285, -0.104),
        v(0.235, 0.007, 0.162) * scale,
        0.,
        IVORY,
    );
    for x in [0.027, 0.134] {
        m.disk(at(x, 0.289, -0.102), 0.041 * scale, 0.002 * scale, BLUE);
        m.disk(at(x, 0.292, -0.102), 0.028 * scale, 0.002 * scale, IVORY);
        m.block(
            at(x, 0.295, -0.102),
            v(0.089, 0.002, 0.012) * scale,
            -0.37,
            IVORY,
        );
    }
}

pub(super) const TOP: f32 = 0.92;
pub(super) fn table(m: &mut Batch, moving: &mut Batch) {
    for s in [-1., 1.] {
        for x in [-0.36, 0.36] {
            m.block(v(x, 0.34, s * 0.32), v(0.113, 0.38, 0.102), 0., BLUE);
            m.block(v(x, 0.171, s * 0.32), v(0.16, 0.042, 0.15), 0., INK);
        }
        m.block(v(0., 0.51, s * 0.386), v(0.996, 0.18, 0.081), 0., BLUE);
        m.block(v(0., 0.605, s * 0.386), v(1., 0.04, 0.084), 0., ORANGE);
        hub(m, v(-0.268, 0.518, s * 0.469), 0.145, s);
    }
    m.block(up(0.424), v(0.96, 0.066, 0.70), 0., INK);
    for i in 0..7 {
        roller(m, v((i - 3) as f32 * 0.142, 0.576, 0.), 0.064, 0.70);
    }
    parcel(moving, up(TOP - 0.28), 1.);
}

pub(super) fn bay(m: &mut Batch, high: &mut Batch, p: Vec3, j: i32) {
    let belt = p + v(0., 0., -1.85);
    for x in [-1.12, 1.12] {
        m.block(belt + v(x, 0.35, 0.), v(0.17, 0.56, 0.96), 0., BLUE);
    }
    m.block(belt + up(0.566), v(3.45, 0.15, 1.07), 0., INK);
    for i in 0..16 {
        roller(
            m,
            belt + v((i as f32 - 7.5) * 3.45 / 16., 0.754, 0.),
            0.097,
            1.11,
        );
    }
    for s in [-1., 1.] {
        m.block(
            belt + v(0., 0.674, 0.579 * s),
            v(3.45, 0.255, 0.093),
            0.,
            BLUE,
        );
        m.block(
            belt + v(0., 0.808, 0.579 * s),
            v(3.45, 0.034, 0.098),
            0.,
            SILVER,
        );
        hub(m, belt + v(-0.92, 0.641, 0.661 * s), 0.209, s);
    }
    parcel(m, belt + v(j as f32 * 0.171, 0.851, 0.), 1.72);

    // A braced frame, clerestory and enamel shade above each run.
    let foot = p + v(0., 0., -2.69);
    high.block(foot + up(3.04), v(3.45, 0.29, 0.32), 0., ORANGE);
    high.block(
        foot + v(0., 3.04, 0.17),
        v(2.83, 0.131, 0.024),
        0.,
        CLAY.tint(0xb73b13),
    );
    for s in [-1., 1.] {
        high.block(foot + v(1.524 * s, 1.5, 0.), v(0.24, 3., 0.29), 0., ORANGE);
        high.block(foot + v(1.524 * s, 0.32, 0.), v(0.34, 0.46, 0.4), 0., BLUE);
        high.beam(
            foot + v(1.51 * s, 2.24, 0.),
            foot + v(0.82 * s, 2.97, 0.),
            0.122,
            ORANGE,
        );
    }
    high.block(p + v(0., 1.47, -3.61), v(3.45, 2.88, 0.27), 0., NAVY);
    high.block(p + v(0., 0.39, -3.43), v(3.45, 0.65, 0.17), 0., SILVER);
    let pane = p + v(0., 1.64, -3.45);
    high.block(pane, v(2.94, 1.87, 0.048), 0., GLASS.tint(0xacd6e5));
    for i in -2..=2 {
        high.block(
            pane + v(i as f32 * 0.53, 0., 0.038),
            v(0.042, 1.88, 0.055),
            0.,
            NAVY,
        );
    }
    high.block(pane + v(0., 0.26, 0.038), v(2.96, 0.04, 0.06), 0., NAVY);
    // The pitched roof stops short of the tram line behind the panes.
    for s in [-1., 1.] {
        let peak = foot + up(4.07);
        let eave = foot + v(1.725 * s, 3.16, 0.);
        let span = v(0., 0., 1.13);
        let a = peak - span;
        let b = eave - span;
        let glass = GLASS.tint(0xc1dfe5);
        high.quad([a, b, b + span * 2., a + span * 2.], glass);
        high.quad([b, a, a + span * 2., b + span * 2.], glass);
        for z in [-1., 0., 1.] {
            high.beam(peak + span * z, eave + span * z, 0.094, NAVY);
        }
        high.beam(foot + up(3.16), peak.lerp(eave, 0.5), 0.055, NAVY);
    }
    high.block(foot + up(4.07), v(0.113, 0.115, 2.36), 0., NAVY);
    let shade = belt + up(2.09);
    high.block(foot + v(0., 3.04, 0.46), v(0.126, 0.13, 0.94), 0., BLUE);
    high.disk(shade + up(0.14), 0.021, 0.81, NAVY);
    high.drum(shade, 0.294, 0.082, 0.18, 16, IVORY);
    high.disk(shade - up(0.039), 0.256, 0.044, LIGHT.tint(0xffedb6));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertices(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .copied()
            .map(Vec3::from_array)
    }

    #[test]
    fn parcel_stays_on_its_tile_and_the_long_belts_stay_outside() {
        let (table, load) = mesh(ParcelTable);
        assert!(vertices(&table).all(|p| p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && p.y < 0.7));
        assert!(
            vertices(&load.unwrap()).all(|p| p.x.abs() + motion::TRAVEL <= 0.5
                && p.z.abs() < 0.345
                && (0.63..0.95).contains(&p.y))
        );

        for j in [-3, -2, -1, 1, 2, 3] {
            let (mut low, mut high) = (Batch::enamel(), Batch::enamel());
            bay(&mut low, &mut high, v(0., 0., -12.), j);
            assert!(vertices(&low.mesh()).all(|p| p.z < -12. && p.y < 1.4 && p.x.abs() <= 1.725));
            assert!(vertices(&high.mesh()).all(|p| p.z < -12. && p.z > -16.));
        }
    }
}
