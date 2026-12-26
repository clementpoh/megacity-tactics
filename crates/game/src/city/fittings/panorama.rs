//! Panorama's two reception desks. The camera searches the empty balcony.
//! Only the disconnected channel responds to the closing music.
use super::*;
use std::f32::consts::{PI, TAU};
mod galleries;
pub(super) use galleries::bay;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const INK: Paint = NAVY.tint(0x142034);
const TEAL: Paint = GLASS.tint(0x087888);
const CYAN: Paint = WATER.tint(0x35e1ec);
const CORAL: Paint = RED.tint(0xea4937);
const GOLD: Paint = BRASS.tint(0xc87b29);
pub(super) const TOP: f32 = 0.47;

// Circular faces on the vertical instrument panels, looking towards +Z.
fn oval(m: &mut Batch, p: Vec3, w: f32, h: f32, c: Paint) {
    let edge = |i: i32| {
        let a = TAU * i as f32 / 24.;
        p + v(w * a.cos(), h * a.sin(), 0.)
    };
    for i in 0..24 {
        m.quad([p, edge(i), edge(i + 1), p], c);
    }
}

fn desk(m: &mut Batch, c: Paint) {
    m.block(up(0.282), v(0.84, 0.288, 0.69), 0., INK);
    for s in [-1., 1.] {
        m.block(v(0., 0.297, s * 0.348), v(0.754, 0.187, 0.025), 0., c);
        for x in [-0.296, 0.296] {
            m.block(v(x, 0.293, s * 0.365), v(0.027, 0.159, 0.014), 0., BRASS);
        }
    }
    m.block(up(TOP - 0.046), v(0.924, 0.022, 0.769), 0., GOLD);
    m.block(up(TOP - 0.018), v(0.946, 0.036, 0.789), 0., c);
}

const AXIS: Vec3 = v(0., TOP, -0.043);
pub(super) fn pan(t: f32) -> Transform {
    let r = Quat::from_rotation_y(0.42 * (1.36 * t).sin());
    Transform::from_translation(AXIS - r * AXIS).with_rotation(r)
}

pub(super) fn camera(m: &mut Batch, head: &mut Batch) {
    desk(m, TEAL);
    m.disk(AXIS, 0.191, 0.031, BRASS);
    m.drum(AXIS + up(0.031), 0.151, 0.095, 0.114, 16, INK);
    m.disk(AXIS + up(0.145), 0.137, 0.022, GOLD);
    for i in -3..=3 {
        let p = v(0.097 * i as f32, TOP, 0.286);
        m.block(p + up(0.016), v(0.072, 0.032, 0.097), 0., INK);
        m.block(
            p + up(0.034),
            v(0.063, 0.021, 0.083),
            0.,
            if i == 2 { CORAL } else { IVORY },
        );
    }
    for s in [-1., 1.] {
        for j in 0..3 {
            let p = v(s * 0.363, TOP, -0.241 + 0.146 * j as f32);
            m.disk(p, 0.052, 0.039, INK);
            m.disk(p + up(0.039), 0.037, 0.018, BRASS);
        }
    }
    let p = AXIS + up(0.308);
    head.block(p, v(0.381, 0.291, 0.407), 0., IVORY);
    head.block(p, v(0.389, 0.253, 0.338), 0., TEAL);
    for s in [-1., 1.] {
        for j in -3..=3 {
            head.block(
                p + v(s * 0.197, 0.016, j as f32 * 0.035),
                v(0.008, 0.122, 0.016),
                0.,
                INK,
            );
        }
    }
    // The objective projects on the opposite side from the viewfinder.
    let axis = Vec3::NEG_Z;
    for (from, to, r, c) in [
        (0.20, 0.284, 0.11, INK),
        (0.284, 0.307, 0.124, BRASS),
        (0.307, 0.372, 0.133, INK),
    ] {
        for i in 0..20 {
            let rim = |k: i32| {
                let a = TAU * k as f32 / 20.;
                p + v(a.cos(), a.sin(), 0.) * r
            };
            let (a, b) = (rim(i), rim(i + 1));
            head.quad(
                [
                    a + axis * from,
                    a + axis * to,
                    b + axis * to,
                    b + axis * from,
                ],
                c,
            );
            let tip = p + axis * to;
            head.quad([tip, b + axis * to, a + axis * to, tip], c);
        }
    }
    head.disk(p + up(0.144), 0.061, 0.022, INK);
    head.disk(p + up(0.166), 0.048, 0.044, RED.tint(0xff1d18));
    let screen = p + v(0., 0., 0.229);
    head.block(screen, v(0.307, 0.263, 0.059), 0., INK);
    let paper = screen + v(0., -0.011, 0.035);
    head.block(paper, v(0.246, 0.233, 0.009), 0., IVORY);
    for s in [-1., 1.] {
        oval(head, paper + v(s * 0.054, 0.024, 0.006), 0.031, 0.017, INK);
        head.beam(
            paper + v(s * 0.068, 0.078, 0.008),
            paper + v(s * 0.135, 0.119, 0.001),
            0.026,
            SHADE,
        );
    }
    let smile = |i: i32| {
        let t = i as f32 / 5.;
        paper + v(0.073 * t, 0.031 * t * t - 0.065, 0.006)
    };
    for i in -5..5 {
        head.beam(smile(i), smile(i + 1), 0.009, INK);
    }
}

const NEEDLE: Vec3 = v(0., 0.719, 0.075);
pub(super) fn music(t: f32) -> Transform {
    let angle = 0.49 * (6.4 * t).sin() + 0.23 * (16. * t).sin();
    let r = Quat::from_rotation_z(angle);
    Transform::from_translation(NEEDLE - r * NEEDLE).with_rotation(r)
}

pub(super) fn rack(m: &mut Batch, needle: &mut Batch) {
    desk(m, NAVY);
    m.block(v(0., 0.686, -0.137), v(0.896, 0.432, 0.326), 0., TEAL);
    m.block(v(0., 0.907, -0.137), v(0.922, 0.028, 0.35), 0., IVORY);
    for i in -1..=1 {
        let x = i as f32 * 0.289;
        // The operator sees the jack. The squad sees its lamp above the case.
        let cap = v(x, 0.925, -0.137);
        m.block(cap, v(0.26, 0.018, 0.269), 0., INK);
        for j in -2..=2 {
            let offset = j as f32 * 0.043;
            if i != 0 {
                m.block(cap + v(0., 0.011, offset), v(0.212, 0.006, 0.014), 0., TEAL);
            }
            m.block(
                v(x, 0.696 + offset, -0.302),
                v(0.216, 0.022, 0.012),
                0.,
                INK,
            );
        }
        let gauge = v(x, 0.768, 0.039);
        m.block(gauge, v(0.273, 0.211, 0.043), 0., INK);
        m.block(
            gauge + v(0., 0., 0.024),
            v(0.247, 0.183, 0.009),
            0.,
            if i == 0 { SUN } else { IVORY },
        );
        let pivot = NEEDLE + Vec3::X * x;
        for j in -3..=3 {
            let a = j as f32 * 0.26;
            let d = v(a.sin(), a.cos(), 0.);
            let q = pivot - v(0., 0., 0.005);
            m.beam(q + d * 0.102, q + d * 0.121, 0.007, INK);
        }
        if i == 0 {
            needle.beam(pivot, pivot + up(0.112), 0.011, RED);
        } else {
            m.beam(pivot, pivot + v(-0.078, 0.079, 0.), 0.01, INK);
        }
        oval(m, pivot + v(0., 0., 0.009), 0.018, 0.018, INK);
        let socket = v(x, 0.591, 0.027);
        oval(m, socket, 0.057, 0.057, BRASS);
        oval(m, socket + v(0., 0., 0.003), 0.036, 0.036, INK);
        if i == 0 {
            continue;
        }
        m.block(socket + v(0., 0., 0.047), v(0.048, 0.048, 0.097), 0., GOLD);
        let jack = v(x * 0.396, TOP, 0.215);
        m.disk(jack, 0.047, 0.051, GOLD);
        // Patch leads hang out towards the viewer and turn down into the deck.
        let cable = |k: i32| {
            let t = k as f32 / 16.;
            let u = 1. - t;
            let start = socket + v(0., 0., 0.087);
            start * u * u * u
                + (start + v(0., 0., 0.33)) * 3. * t * u * u
                + (jack + up(0.185)) * 3. * t * t * u
                + (jack + up(0.046)) * t * t * t
        };
        for k in 0..16 {
            m.beam(cable(k), cable(k + 1), 0.024, INK);
        }
    }
}

pub(super) fn pilot() -> Mesh {
    let mut m = Batch::enamel();
    m.block(v(0., 0.948, -0.137), v(0.202, 0.031, 0.168), 0., IVORY);
    m.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_and_meter_turn_on_their_mounts_inside_the_desk_cell() {
        let inside = |p: Vec3| p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.).contains(&p.y);
        measure::check(&pilot(), inside);
        for (piece, pivot, pose) in [
            (MaskedCamera, AXIS, pan as fn(f32) -> Transform),
            (SignalRack, NEEDLE, music),
        ] {
            let (body, moving) = mesh(piece);
            measure::check(&body, inside);
            let moving = moving.unwrap();
            for frame in 0..=300 {
                let t = pose(frame as f32 / 60.);
                assert!(t.transform_point(pivot).distance(pivot) < 1e-5);
                measure::check(&moving, |p| inside(t.transform_point(p)));
            }
        }
    }
}
