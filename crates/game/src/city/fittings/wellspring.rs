//! Wellspring Authority. One fan meter at two scales, an unbroken seal
//! on the returned reel and different inlays above and below the city.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const SLATE: Paint = NAVY.tint(0x233743);
const EDGE: Paint = NAVY.tint(0x496071);
const AMBER: Paint = BRASS.tint(0xffb12e);
const WIRE: Paint = CLAY.tint(0xd86533);
const WAX: Paint = RED.tint(0xcf3018);
const PIVOT: Vec3 = Vec3::new(0., 0.586, 0.024);
const SLOPE: Vec3 = Vec3::new(0., 0.8, -0.6);
const NORMAL: Vec3 = Vec3::new(0., 0.6, 0.8);

pub(super) fn reading(t: f32) -> Transform {
    let angle = -0.48 + 0.18 * (1.38 * t).sin() + 0.011 * (11. * t).sin();
    let rotation = Quat::from_axis_angle(NORMAL, angle);
    Transform::from_translation(PIVOT - rotation * PIVOT).with_rotation(rotation)
}

// The face slopes back on the desk. The large wall versions stand upright.
fn fan(m: &mut Batch, pivot: Vec3, r: f32, rise: Vec3) {
    let n = Vec3::X.cross(rise);
    let point =
        |a: f32, d: f32, h: f32| pivot + r * (d * (Vec3::X * a.sin() + rise * a.cos()) + h * n);
    let arc = |i: i32| (i as f32 / 16. - 1.) * FRAC_PI_2;
    for i in 0..32 {
        let (a, b) = (arc(i), arc(i + 1));
        m.quad(
            [
                point(a, 1., 0.),
                point(b, 1., 0.),
                point(b, 1., -0.16),
                point(a, 1., -0.16),
            ],
            AMBER,
        );
        m.quad(
            [
                point(a, 1., -0.16),
                point(b, 1., -0.16),
                point(0., 0., -0.16),
                point(0., 0., -0.16),
            ],
            SLATE,
        );
        for (outer, inner, c) in [(1., 0.92, AMBER), (0.92, 0.86, SLATE), (0.86, 0., IVORY)] {
            m.quad(
                [
                    point(b, outer, 0.),
                    point(a, outer, 0.),
                    point(a, inner, 0.),
                    point(b, inner, 0.),
                ],
                c,
            );
        }
        if i % 4 == 2 {
            m.beam(point(a, 0.96, 0.), point(a, 0.96, 0.021), r * 0.036, IVORY);
        }
        if i > 0 {
            let (d, w) = if i % 4 == 0 {
                (0.62, 0.037)
            } else {
                (0.738, 0.016)
            };
            m.beam(point(a, d, 0.009), point(a, 0.827, 0.009), r * w, SLATE);
        }
    }
    // A brass rib follows the back of the case, visible from the lift.
    for i in 0..32 {
        m.beam(
            point(arc(i), 0.89, -0.164),
            point(arc(i + 1), 0.89, -0.164),
            0.033 * r,
            AMBER,
        );
    }
    for a in [-FRAC_PI_2, FRAC_PI_2] {
        m.beam(pivot, point(a, 1., 0.), 0.045 * r, AMBER);
    }
}

pub(super) const TOP: f32 = 0.538;
pub(super) fn meter(m: &mut Batch, hand: &mut Batch) {
    let v = Vec3::new;
    m.block(up(0.32), v(0.86, 0.34, 0.717), 0., SLATE);
    m.block(up(0.49), v(0.96, 0.096, 0.794), 0., EDGE);
    m.block(up(0.438), v(0.92, 0.021, 0.75), 0., AMBER);
    m.block(v(0., 0.55, -0.061), v(0.91, 0.084, 0.21), 0., SLATE);
    for s in [-1., 1.] {
        for i in -4..=4 {
            m.block(
                v(i as f32 * 0.091, 0.295, s * 0.36),
                v(0.031, 0.21, 0.028),
                0.,
                EDGE,
            );
        }
        m.beam(
            v(s * 0.203, 0.54, -0.256),
            v(s * 0.203, 0.759, -0.202),
            0.042,
            AMBER,
        );
    }
    fan(m, PIVOT, 0.46, SLOPE);
    // The second needle is graphite on enamel and cannot follow the hand.
    let mut last = PIVOT + NORMAL * 0.003;
    for (x, y) in [
        (-0.061, 0.084),
        (-0.12, 0.152),
        (-0.151, 0.205),
        (-0.214, 0.284),
    ] {
        let next = PIVOT + SLOPE * y + Vec3::X * x + NORMAL * 0.003;
        m.beam(last, next, 0.009, SLATE);
        last = next;
    }
    let hub = PIVOT + NORMAL * 0.025;
    hand.beam(hub, hub + SLOPE * 0.352, 0.022, WAX);
    let tip = hub + SLOPE * 0.374;
    let root = hub + SLOPE * 0.309;
    let half = Vec3::X * 0.024;
    hand.quad([root - half, root + half, tip, tip], WAX);
    m.beam(PIVOT, hub + NORMAL * 0.028, 0.077, SLATE);
    m.beam(hub + NORMAL * 0.027, hub + NORMAL * 0.038, 0.047, AMBER);
    for i in 0..6 {
        m.block(
            v(i as f32 * 0.078 - 0.384, TOP + 0.025, 0.253),
            v(0.066, 0.05, 0.152),
            0.,
            if i == 0 { AMBER } else { IVORY },
        );
    }
    for i in [0, 1, 3, 4] {
        m.block(
            v(i as f32 * 0.078 - 0.345, TOP + 0.06, 0.205),
            v(0.035, 0.035, 0.098),
            0.,
            SLATE,
        );
    }
    m.block(
        v(0.239, TOP + 0.004, 0.241),
        v(0.356, 0.008, 0.226),
        0.06,
        IVORY,
    );
    let tip = v(0.112, TOP + 0.024, 0.304);
    m.beam(tip, tip + v(0.267, 0., -0.114), 0.029, AMBER);
    m.beam(tip, tip + v(-0.036, 0., 0.015), 0.012, SLATE);
}

pub(super) const FLANGE: f32 = 0.819;
pub(super) fn reel(m: &mut Batch) {
    let v = Vec3::new;
    m.disk(up(0.15), 0.46, 0.096, AMBER);
    m.disk(up(0.246), 0.367, 0.488, SLATE);
    for i in 0..8 {
        let a = up(0.246 + i as f32 * 0.061);
        m.band(a, 0.37, 0.411, 0.03, 32, WIRE);
        m.band(a + up(0.03), 0.411, 0.37, 0.031, 32, CLAY.tint(0xff9b54));
    }
    m.disk(up(0.734), 0.464, 0.085, AMBER);
    m.ring(up(FLANGE), 0.428, 0.027, 0.008, SLATE);
    m.disk(up(FLANGE), 0.177, 0.039, EDGE);
    m.disk(up(FLANGE + 0.039), 0.107, 0.008, SLATE);
    for i in 0..6 {
        m.disk(
            up(FLANGE) + radial((i as f32 + 0.5) * TAU / 6.) * 0.29,
            0.089,
            0.006,
            SLATE,
        );
    }
    m.block(v(0., 0.828, 0.328), v(0.169, 0.011, 0.286), 0., IVORY);
    m.block(v(0., 0.747, 0.469), v(0.169, 0.174, 0.01), 0., IVORY);
    m.beam(v(0., 0.663, 0.469), v(0., 0.591, 0.406), 0.015, IVORY);
    m.disk(v(0., 0.834, 0.308), 0.073, 0.023, WAX);
    m.ring(v(0., 0.857, 0.308), 0.049, 0.01, 0.006, RED);
}

pub(super) fn lane(m: &mut Batch, area: Area) {
    let v = Vec3::new;
    m.block(up(0.066), v(1., 0.188, 1.), 0., SLATE);
    if area == Area::Control {
        for s in [-1., 1.] {
            m.block(v(s * 0.428, 0.163, 0.), v(0.04, 0.008, 1.), 0., AMBER);
        }
        // Four lobes meet at a brass pin, like the inlay in the gallery painting.
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                let at = |k: i32| {
                    let a = k as f32 * TAU / 20.;
                    let d = (1. - a.cos()) * 0.5;
                    up(0.164)
                        + v(
                            side * (d * 0.32 + a.sin() * 0.07),
                            0.,
                            end * (d * 0.42 - a.sin() * 0.068),
                        )
                };
                for i in 0..20 {
                    m.beam(at(i), at(i + 1), 0.019, AMBER);
                }
            }
        }
        m.disk(up(0.172), 0.044, 0.004, AMBER);
    } else {
        for x in [-0.251, 0., 0.251] {
            m.block(v(x, 0.162, 0.), v(0.16, 0.006, 1.), 0., WIRE);
            m.block(v(x + 0.033, 0.166, 0.), v(0.041, 0.004, 1.), 0., AMBER);
        }
        m.block(up(0.17), v(0.877, 0.007, 0.098), 0., EDGE);
        for s in [-1., 1.] {
            m.disk(v(s * 0.39, 0.174, 0.), 0.027, 0.005, IVORY);
        }
    }
}

pub(super) fn bay(low: &mut Batch, high: &mut Batch, p: Vec3, area: Area) {
    let v = Vec3::new;
    let gallery = area == Area::Control;
    let q = p - v(0., 0., 2.04);
    low.block(q + up(0.287), v(3.32, 0.414, 1.38), 0., SLATE);
    low.block(q + up(0.505), v(3.39, 0.058, 1.43), 0., AMBER);
    if gallery {
        for x in [-1.466, 1.466] {
            let col = q + v(x, 0.53, -0.42);
            high.disk(col, 0.19, 2.77, IVORY);
            for i in 0..12 {
                high.disk(col + radial(i as f32 * PI / 6.) * 0.18, 0.032, 2.73, STONE);
            }
            high.disk(col + up(2.57), 0.239, 0.135, AMBER);
        }
        high.block(q + v(0., 3.34, -0.42), v(3.45, 0.161, 0.586), 0., IVORY);
        high.block(q + v(0., 0.908, -0.15), v(2.73, 0.76, 0.638), 0., SLATE);
        // Two curved ribs meet just below the lintel.
        for s in [-1., 1.] {
            let at = |i: i32| {
                let a = i as f32 * FRAC_PI_2 / 12.;
                q + v(s * 1.466 * a.cos(), 2.08 + 1.19 * a.sin(), -0.42)
            };
            for i in 0..12 {
                high.beam(at(i), at(i + 1), 0.141, IVORY);
            }
        }
        let pivot = q + v(0., 1.31, 0.045);
        fan(high, pivot, 1.319, Vec3::Y);
        high.beam(
            pivot + Vec3::Z * 0.063,
            pivot + v(-0.38, 0.893, 0.063),
            0.066,
            WAX,
        );
        high.beam(pivot, pivot + Vec3::Z * 0.135, 0.179, AMBER);
        for i in -5..=5 {
            let key = q + v(i as f32 * 0.212, 0.578, 0.463);
            high.block(
                key + up(0.44) - Vec3::Z * 0.274,
                v(0.14, 0.095, 0.058),
                0.,
                AMBER,
            );
            low.block(
                key,
                v(0.171, 0.089, 0.33),
                0.,
                if i % 4 == 0 { AMBER } else { IVORY },
            );
        }
    } else {
        high.block(q + v(0., 1.126, -0.236), v(2.836, 1.187, 0.931), 0., SLATE);
        for i in -9..=9 {
            high.block(
                q + v(i as f32 * 0.147, 1.086, 0.291),
                v(0.082, 1.01, 0.394),
                0.,
                EDGE,
            );
        }
        high.block(q + v(0., 1.74, -0.206), v(2.92, 0.097, 1.246), 0., WIRE);
        for i in -1..=1 {
            let a = q + v(i as f32 * 0.916, 1.786, -0.12);
            high.disk(a, 0.112, 1.115, IVORY);
            for j in 0..6 {
                high.drum(a + up(j as f32 * 0.158), 0.267, 0.126, 0.104, 16, IVORY);
            }
            high.disk(a + up(1.012), 0.179, 0.159, AMBER);
            let lug = a + up(1.155);
            let elbow = lug - Vec3::Z * 1.48;
            high.beam(lug, elbow, 0.12, WIRE);
            high.beam(elbow, elbow - up(1.65), 0.12, WIRE);
            high.beam(elbow - up(1.65), elbow - up(1.65) + Vec3::Z, 0.12, WIRE);
            high.block(elbow, Vec3::splat(0.164), 0., AMBER);
            let line = q + v(0., 0.586, 0.512 + i as f32 * 0.146);
            low.beam(line - Vec3::X * 1.725, line + Vec3::X * 1.725, 0.108, WIRE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .copied()
            .map(Vec3::from_array)
    }

    #[test]
    fn wellspring_meters_and_reels_clear_the_aisle_in_every_pose() {
        let (desk, hand) = mesh(ShiftMeter);
        let in_cell = |p: Vec3| {
            p.is_finite() && p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.0).contains(&p.y)
        };
        assert!(points(&desk).all(in_cell));
        assert!(points(&mesh(SealedReel).0).all(in_cell));
        let hand = hand.unwrap();
        for i in 0..90 {
            let pose = reading(i as f32 * 0.07);
            assert!(pose.transform_point(PIVOT).distance(PIVOT) < 0.00001);
            for v in points(&hand) {
                let p = pose.transform_point(v);
                assert!(in_cell(p) && (p - PIVOT).dot(NORMAL) > 0.01, "{p:?}");
            }
        }
    }

    #[test]
    fn wellspring_bays_clear_the_grid_and_cut_to_the_worktop() {
        for area in [Area::Control, Area::Substation] {
            let (mut low, mut high) = (Batch::enamel(), Batch::enamel());
            bay(&mut low, &mut high, Vec3::NEG_Z * 12., area);
            let within = |p: Vec3| p.is_finite() && p.x.abs() <= 1.7251 && p.z < -12. && p.z > -16.;
            assert!(points(&low.mesh()).all(|p| within(p) && p.y < 0.65));
            assert!(points(&high.mesh()).all(within));
        }
    }
}
