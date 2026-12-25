//! North Intake. The counter at the lift belongs to a single cell. Larger
//! machinery repeats its silhouette outside the playable floor.
use super::*;
use std::f32::consts::{PI, TAU};

const INK: Paint = NAVY.tint(0x142e54);
const BLUE: Paint = GLASS.tint(0x388fba);
const MILK: Paint = IVORY.tint(0xfff8e4);
const SEA: Paint = GLASS.tint(0x116660);
const TANK: Paint = GLASS.tint(0x429f94);
const VERMILION: Paint = CLAY.tint(0xe23a1b);
const COPPER_PIPE: Paint = CLAY.tint(0xba6339);
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) const FACE: f32 = 0.674;
pub(super) fn gauge(m: &mut Batch, moving: &mut Batch) {
    m.drum(up(0.15), 0.455, 0.375, 0.097, 32, INK);
    m.drum(up(0.247), 0.36, 0.36, 0.284, 32, BLUE);
    for j in 0..16 {
        let a = j as f32 * TAU / 16.;
        m.block(radial(a) * 0.36 + up(0.39), v(0.052, 0.28, 0.045), a, MILK);
    }
    m.drum(up(0.531), 0.385, 0.486, 0.09, 32, INK);
    m.drum(up(0.621), 0.486, 0.486, 0.046, 32, BRASS);
    m.drum(up(0.667), 0.446, 0.446, 0.007, 32, MILK);
    m.ring(up(0.666), 0.461, 0.035, 0.034, INK);
    m.ring(up(FACE), 0.322, 0.009, 0.004, BLUE);
    for i in 0..=24 {
        let a = 0.79 + i as f32 * (TAU - 1.58) / 24.;
        let (w, len) = if i % 4 == 0 {
            (0.035, 0.115)
        } else {
            (0.016, 0.048)
        };
        m.block(
            up(FACE + 0.003) + radial(a) * (0.416 - len * 0.5),
            v(w, 0.006, len),
            a,
            if i == 0 { VERMILION } else { INK },
        );
    }
    // A scratched signature next to the red zero, below the sweep of the hand.
    let mut last = v(0.021, FACE + 0.003, 0.25);
    for (x, z) in [
        (0.065, 0.20),
        (0.056, 0.27),
        (0.10, 0.232),
        (0.119, 0.262),
        (0.154, 0.226),
        (0.143, 0.27),
        (0.186, 0.214),
    ] {
        let next = v(x, FACE + 0.003, z);
        m.beam(last, next, 0.009, INK);
        last = next;
    }
    m.disk(up(FACE), 0.066, 0.062, INK);
    m.disk(up(FACE + 0.062), 0.037, 0.014, BRASS);
    moving.block(v(0., 0.704, -0.115), v(0.043, 0.018, 0.476), 0., VERMILION);
    moving.disk(v(0., 0.692, 0.107), 0.041, 0.026, VERMILION);
}

pub(super) const TRAY: f32 = 0.533;
pub(super) fn samples(m: &mut Batch) {
    m.block(up(0.32), v(0.85, 0.34, 0.73), 0., SEA);
    for s in [-1., 1.] {
        m.block(v(0., 0.317, 0.367 * s), v(0.695, 0.218, 0.024), 0., TANK);
        m.block(v(0., 0.37, 0.385 * s), v(0.24, 0.036, 0.04), 0., BRASS);
        m.block(
            v(0.439 * s, 0.566, 0.),
            v(0.045, 0.21, 0.71),
            0.,
            COPPER_PIPE,
        );
    }
    m.block(up(TRAY - 0.031), v(0.97, 0.062, 0.85), 0., MILK);
    for x in [-0.204, 0.204] {
        for z in [-0.189, 0.189] {
            let p = v(x, TRAY, z);
            m.disk(p, 0.168, 0.032, INK);
            m.disk(p + up(0.032), 0.138, 0.246, SEA);
            m.disk(p + up(0.076), 0.142, 0.116, MILK);
            for s in [-1., 1.] {
                for (x, y, w) in [(-0.04, 0.12, 0.079), (0.005, 0.152, 0.153)] {
                    m.block(p + v(x, y, s * 0.14), v(w, 0.013, 0.012), 0., INK);
                }
            }
            m.drum(p + up(0.278), 0.138, 0.072, 0.062, 12, TANK);
            m.disk(p + up(0.34), 0.073, 0.037, INK);
            m.disk(p + up(0.377), 0.095, 0.05, COPPER_PIPE);
            m.block(p + up(0.429), v(0.041, 0.006, 0.164), 0., MILK);
        }
    }
}

// The pool approach has a graduated edge. In the filter hall a perforated
// drain runs down the middle between two copper inlays.
pub(super) fn lane(m: &mut Batch, area: Area) {
    let pool = area == Area::Reservoir;
    m.block(up(0.055), v(1., 0.15, 1.), 0., NAVY);
    m.block(
        up(0.142),
        v(0.99, 0.036, 0.99),
        0.,
        if pool { INK } else { SEA },
    );
    for s in [-1., 1.] {
        m.block(
            v(0.419 * s, 0.164, 0.),
            v(0.057, 0.009, 1.),
            0.,
            if pool { BRASS } else { COPPER_PIPE },
        );
    }
    if pool {
        for i in 0..5 {
            let w = if i == 2 { 0.268 } else { 0.13 };
            m.block(
                v(0.39 - w / 2., 0.164, (i - 2) as f32 * 0.2),
                v(w, 0.009, 0.046),
                0.,
                MILK,
            );
        }
    } else {
        m.block(up(0.163), v(0.248, 0.008, 1.), 0., INK);
        for i in 0..5 {
            m.block(
                v(0., 0.169, (i - 2) as f32 * 0.2),
                v(0.26, 0.006, 0.045),
                0.,
                TANK,
            );
        }
    }
}

pub(super) fn bay(low: &mut Batch, high: &mut Batch, p: Vec3, area: Area) {
    let pool = area == Area::Reservoir;
    let back = p + v(0., 0., -3.48);
    high.block(
        back + up(1.67),
        v(3.45, 3.2, 0.22),
        0.,
        if pool { INK } else { SEA },
    );
    high.block(
        back + v(0., 2.3, 0.125),
        v(3.1, 1.57, 0.05),
        0.,
        GLASS.tint(0xb3ddeb),
    );
    for i in -2..=2 {
        high.block(
            back + v(i as f32 * 0.55, 2.3, 0.16),
            v(0.037, 1.59, 0.07),
            0.,
            NAVY,
        );
    }
    high.block(back + v(0., 2.41, 0.17), v(3.11, 0.047, 0.07), 0., NAVY);
    let base = p + v(0., 0., -1.91);
    if pool {
        // Short pale reflections break up the enamel trough below each arch.
        low.block(base + up(0.246), v(3.42, 0.329, 1.44), 0., INK);
        low.block(base + up(0.419), v(3.4, 0.024, 1.31), 0., BLUE);
        for (x, z, len) in [
            (-0.83, 0.37, 0.44),
            (-0.67, 0.29, 0.32),
            (0.51, -0.28, 0.61),
            (0.63, -0.22, 0.24),
            (0.98, 0.21, 0.57),
        ] {
            low.block(
                base + v(x, 0.432, z),
                v(len, 0.004, 0.026),
                0.,
                GLASS.tint(0x83cfdf),
            );
        }
        for s in [-1., 1.] {
            low.block(
                base + v(0., 0.46, 0.682 * s),
                v(3.45, 0.125, 0.127),
                0.,
                MILK,
            );
            low.block(
                base + v(0., 0.53, 0.682 * s),
                v(3.45, 0.023, 0.101),
                0.,
                BRASS,
            );
            let foot = base + v(s * 1.529, 0.431, 0.);
            high.disk(foot, 0.192, 1.38, MILK);
            high.disk(foot + up(1.26), 0.195, 0.106, BRASS);
        }
        arch(high, base + up(1.78));
        // The plinth sits in the trough beside the column.
        let base = base + v(-1.1, 0., 0.08);
        high.block(base + up(1.538), v(0.39, 2.21, 0.19), 0., MILK);
        high.block(base + v(0., 1.53, 0.1), v(0.34, 2.17, 0.036), 0., INK);
        for i in 0..16 {
            let w = if i % 4 == 0 { 0.27 } else { 0.132 };
            high.block(
                base + v(0.155 - w / 2., 0.548 + i as f32 * 0.13, 0.13),
                v(w, 0.037, 0.036),
                0.,
                MILK,
            );
        }
        high.block(
            base + v(0., 1.37, 0.14),
            v(0.48, 0.096, 0.065),
            0.,
            VERMILION,
        );
        high.disk(base + up(2.61), 0.229, 0.08, BRASS);
    } else {
        low.block(base + up(0.236), v(3.29, 0.30, 1.34), 0., SEA);
        high.block(base + up(2.844), v(2.20, 0.135, 0.135), 0., COPPER_PIPE);
        high.beam(base + up(2.844), back + up(2.844), 0.13, COPPER_PIPE);
        for x in [-1., 0., 1.] {
            let tank = base + v(x, 0., 0.);
            low.disk(tank + up(0.386), 0.491, 0.154, INK);
            low.disk(tank + up(0.54), 0.433, 0.044, MILK);
            low.disk(tank + up(0.584), 0.367, 0.016, NAVY);
            high.drum(tank + up(0.584), 0.419, 0.419, 1.49, 20, TANK);
            for i in 0..16 {
                let a = i as f32 * TAU / 16.;
                high.block(
                    tank + radial(a) * 0.421 + up(1.32),
                    v(0.061, 1.4, 0.05),
                    a,
                    SEA,
                );
            }
            for h in [0.61, 1.984] {
                high.disk(tank + up(h), 0.464, 0.09, MILK);
            }
            high.drum(tank + up(2.074), 0.452, 0.262, 0.246, 20, SEA);
            high.disk(tank + up(2.32), 0.085, 0.529, COPPER_PIPE);
            high.disk(tank + up(2.75), 0.119, 0.16, COPPER_PIPE);
            high.disk(tank + up(2.59), 0.106, 0.06, INK);
            let outlet = tank + v(0., 0.89, 0.578);
            high.beam(tank + up(0.89), outlet, 0.108, COPPER_PIPE);
            high.disk(outlet - up(0.504), 0.072, 0.558, COPPER_PIPE);
            high.disk(outlet - up(0.49), 0.107, 0.075, BRASS);
            high.disk(tank + up(2.37), 0.208, 0.086, BRASS);
        }
    }
}

// Continuous inner and outer faces keep daylight out of the joints.
fn arch(m: &mut Batch, spring: Vec3) {
    for i in 0..24 {
        let a = i as f32 * PI / 24.;
        let b = (i + 1) as f32 * PI / 24.;
        let point = |t: f32, r: f32, z: f32| spring + v(t.cos() * r, t.sin() * r, z);
        let band = |lo, hi, z| {
            [
                point(a, lo, z),
                point(a, hi, z),
                point(b, hi, z),
                point(b, lo, z),
            ]
        };
        m.quad(
            band(1.35, 1.71, 0.17),
            if i % 2 == 0 { MILK } else { STONE },
        );
        m.quad(band(1.48, 1.512, 0.173), BRASS);
        let mut rear = band(1.35, 1.71, -0.17);
        rear.reverse();
        m.quad(rear, MILK);
        for (r, depth, c) in [(1.35, 0.17, STONE), (1.71, -0.17, MILK)] {
            m.quad(
                [
                    point(a, r, -depth),
                    point(a, r, depth),
                    point(b, r, depth),
                    point(b, r, -depth),
                ],
                c,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(mesh: &Mesh, within: impl Fn(Vec3) -> bool) {
        for p in mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
        {
            let p = Vec3::from_array(*p);
            assert!(p.is_finite() && within(p), "{p:?}");
        }
    }

    #[test]
    fn the_hand_clears_the_face_and_only_low_scenery_survives_the_cut() {
        let (dial, hand) = mesh(WaterGauge);
        for fixed in [dial, mesh(SampleRack).0] {
            check(&fixed, |p| {
                p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && p.y <= 1.
            });
        }
        check(&hand.unwrap(), |p| {
            p.xz().length() < 0.4 && p.y > FACE + 0.006
        });
        for area in [Area::Reservoir, Area::Treatment] {
            let (mut low, mut high) = (Batch::enamel(), Batch::enamel());
            bay(&mut low, &mut high, v(0., 0., -12.), area);
            check(&low.mesh(), |p| {
                p.z < -12. && p.y < 0.61 && p.x.abs() <= 1.725
            });
            check(&high.mesh(), |p| {
                p.z < -12. && p.z > -16. && p.x.abs() <= 1.725
            });
        }
    }
}
