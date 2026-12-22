//! The four stops on the elevated line. The platforms follow the rail's
//! curve, leaving room below for taxis and above for the moving cars.
use super::{
    geometry::*,
    skyline::{TRACK_Y, TRANSIT},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, PI};

pub(super) fn build(m: &mut Batch) {
    let trim = COPPER.tint(0x145b63);
    for r in [TRANSIT - 0.29, TRANSIT + 0.29] {
        m.ring(up(TRACK_Y - 0.128), r, 0.034, 0.077, trim);
        m.ring(up(TRACK_Y - 0.052), r, 0.038, 0.024, BRASS);
    }
    for i in [1, 3, 5, 7] {
        let a = FRAC_PI_4 * i as f32;
        station(m, a, trim);
    }
}

fn station(m: &mut Batch, a: f32, trim: Paint) {
    const BAYS: usize = 8;
    let edge = |i: usize| a + (i as f32 - 4.) * 0.045;
    let roof = |angle: f32, j: usize| {
        let arch = PI * j as f32 / 8.;
        radial(angle) * (TRANSIT - 0.35 + 0.86 * arch.cos())
            + up(TRACK_Y + 0.72 + 0.37 * arch.sin())
    };
    for i in 0..=BAYS {
        let b = edge(i);
        if i < BAYS {
            let mid = (b + edge(i + 1)) * 0.5;
            let platform = radial(mid) * (TRANSIT - 0.74) + up(TRACK_Y - 0.03);
            m.block(platform, Vec3::new(0.33, 0.17, 0.88), mid, IVORY);
            m.block(
                platform + radial(mid) * 0.38 + up(0.09),
                Vec3::new(0.33, 0.02, 0.055),
                mid,
                SUN,
            );
        }
        for j in 0..8 {
            let (p, q) = (roof(b, j), roof(b, j + 1));
            if i < BAYS {
                let paint = if (3..5).contains(&j) {
                    GLASS.tint(0x70cfd6)
                } else {
                    trim
                };
                m.quad(
                    [p, roof(edge(i + 1), j), roof(edge(i + 1), j + 1), q],
                    paint,
                );
            }
            if i.is_multiple_of(2) {
                m.beam(p, q, 0.044, BRASS);
            }
        }
        if !i.is_multiple_of(2) {
            continue;
        }
        // Cantilever the canopy from the platform. No supports cross the cars.
        let post = radial(b) * (TRANSIT - 0.93) + up(TRACK_Y);
        let head = post + up(0.7);
        m.beam(post, head, 0.066, IVORY);
        m.beam(roof(b, 8), roof(b, 0), 0.045, IVORY);
        m.beam(post + up(0.36), head + radial(b) * 0.53, 0.046, BRASS);
        if i < BAYS {
            for j in [0, 8] {
                m.beam(roof(b, j), roof(edge(i + 2), j), 0.066, IVORY);
            }
        }
    }
    // Paired lift shafts descend onto the canal crossings.
    for side in [-1., 1.] {
        let b = a + side * 0.034;
        let foot = radial(b) * 6.06;
        m.block(foot + up(1.09), Vec3::new(0.38, 1.65, 0.43), b, trim);
        for k in [-1., 1.] {
            m.block(
                foot + up(1.09) + tangent(b) * k * 0.17,
                Vec3::new(0.055, 1.65, 0.46),
                b,
                IVORY,
            );
        }
        m.block(foot + up(1.94), Vec3::new(0.47, 0.09, 0.52), b, BRASS);
    }
}
