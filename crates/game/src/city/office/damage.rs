//! Raid aftermath. The campaign remembers which room was lost, not individual fittings.
use super::*;

pub(super) fn wrecked(room: Room) -> Batch {
    let mut m = Batch::default();
    // Split plaster at the back and a bent service pipe above the break.
    let (x, fall) = match room {
        Room::Quarters => (0.83, 1.06),
        Room::Workshop => (-1.22, 0.45),
        Room::Laboratory => (-0.35, 1.23),
        Room::Containment => (0.05, 0.67),
    };
    let scar = v(x, 1.97, -1.308);
    let side = x.signum();
    let point = |dx, dy| scar + v(dx * side, dy, 0.);
    // Taper the main fracture and fork it at two of the bends.
    for (from, bend, end, w) in [
        (scar, point(0.21, 0.32), point(0.12, 0.51), 0.06),
        (point(0.12, 0.51), point(0.34, 0.67), point(0.4, 0.9), 0.031),
        (scar, point(-0.32, -0.18), point(-0.29, -0.34), 0.052),
        (
            point(-0.29, -0.34),
            point(-0.6, -0.48),
            point(-0.75, -0.78),
            0.035,
        ),
        (
            point(0.21, 0.32),
            point(0.53, 0.39),
            point(0.91, 0.27),
            0.031,
        ),
        (
            point(-0.32, -0.18),
            point(-0.64, 0.05),
            point(-0.95, 0.08),
            0.025,
        ),
    ] {
        m.beam(from, bend, w, IRON);
        m.beam(bend, end, w * 0.63, IRON);
    }
    for s in [-1., 1.] {
        let joint = v(s * 1.41, 2.65, -0.83);
        m.beam(v(s * 2.55, 2.65, -0.83), joint, 0.092, BRASS);
        let drop = if s == side { fall } else { 0.13 };
        let end = v(s * (0.24 + 0.45 * drop), 2.65 - drop, -0.62);
        m.beam(joint, end, 0.092, BRASS);
        m.beam(end.lerp(joint, 0.08), end, 0.132, IRON);
    }
    match room {
        Room::Quarters => {
            // One end of the upper bunk has dropped onto the mattress.
            for z in [-0.55, 0.38] {
                m.disk(v(-2., 0.15, z), 0.051, 1.96, TEAL);
                m.disk(v(0.24, 0.15, z), 0.051, 0.72, TEAL);
                m.beam(v(-2., 0.37, z), v(0.24, 0.37, z), 0.1, IRON);
                m.beam(v(-2., 1.7, z), v(0.24, 0.8, z), 0.12, IRON);
                m.beam(v(-2., 2., z), v(0.24, 1.1, z), 0.047, TEAL);
            }
            for j in 0..9 {
                let t = j as f32 / 9.;
                m.block(
                    v(-1.9 + 2.24 * t, 1.72 - 0.9 * t, -0.09),
                    v(0.17, 0.066, 1.),
                    0.,
                    OAK,
                );
            }
            m.block(v(-0.88, 0.52, -0.09), v(2.24, 0.24, 1.), 0., LINEN);
            m.block(v(-0.49, 0.64, -0.09), v(1.49, 0.11, 1.04), 0., TEAL);
            details::trunk(&mut m, v(1.65, 0.15, 0.04), DARK);
            m.block(v(1.3, 0.26, 0.84), v(1.16, 0.21, 0.79), 0.33, LINEN);
        }
        Room::Workshop | Room::Laboratory => {
            let lab = room == Room::Laboratory;
            let top = if lab { TILE } else { OAK };
            // A split worktop still rests on the left pair of legs.
            for z in [-0.49, 0.35] {
                m.block(v(-1.96, 0.58, z), v(0.16, 0.86, 0.16), 0., IRON);
            }
            for j in 0..4 {
                let p = v(0., 0., j as f32 * 0.28 - 0.49);
                m.beam(p + v(-2.17, 1., 0.), p + v(0.71, 0.25, 0.), 0.23, top);
            }
            m.block(
                v(1.58, 0.56, -0.52),
                v(1.27, 0.82, 1.),
                0.,
                if lab { IVORY } else { DARK },
            );
            m.block(v(1.58, 1., -0.52), v(1.41, 0.1, 1.12), 0., top);
            if lab {
                for i in 0..4 {
                    let jar = v(1.12 + i as f32 * 0.28, 1.05, -0.52);
                    m.drum(
                        jar,
                        0.14,
                        0.055,
                        0.26,
                        12,
                        if i % 2 == 0 { TILE } else { CLAY },
                    );
                    m.disk(jar + up(0.26), 0.05, 0.17, IVORY);
                }
                m.disk(v(0.95, 0.159, 0.35), 0.58, 0.01, TILE);
                m.block(v(1.89, 1.95, -1.11), v(0.09, 1.13, 0.22), 0., BRASS);
                m.beam(v(1.89, 2.47, -1.11), v(0.58, 1.66, -1.11), 0.093, TEAL);
            } else {
                m.block(v(1.43, 1.77, -1.17), v(1.58, 1.11, 0.14), 0., DARK);
                for x in [0.91, 1.22, 1.84] {
                    m.block(v(x, 1.77, -1.06), v(0.07, 0.63, 0.066), 0., BRASS);
                    m.block(v(x, 2.05, -1.06), v(0.22, 0.12, 0.11), 0., IRON);
                }
                rooms::dial(&mut m, v(1.23, 0.45, 0.2), 0.291);
                m.ring(v(0.98, 0.165, 0.72), 0.24, 0.035, 0.051, BRASS);
            }
        }
        Room::Containment => {
            // Jagged glass left in the collars. Both tanks are dark and drained.
            for s in [-1., 1.] {
                let p = v(s * rooms::TANK_X, 0.15, 0.1);
                m.disk(p, 0.89, 0.18, IRON);
                m.drum(p + up(0.18), 0.84, 0.74, 0.15, 24, BRASS);
                m.ring(p + up(0.33), 0.74, 0.065, 0.11, IRON);
                for j in 0..24 {
                    let edge = |k: usize| {
                        let a = TAU * k as f32 / 24.;
                        let foot = p + radial(a) * 0.67 + up(0.38);
                        let h = (0.14 + 0.55 * (1. - a.cos()) + 0.13 * ((k * 5) % 4) as f32)
                            * (1. + 0.24 * s);
                        (foot, foot + up(h))
                    };
                    let (a, b) = edge(j);
                    let (d, c) = edge(j + 1);
                    m.quad([a, d, c, b], GLASS);
                    m.quad([b, c, d, a], GLASS);
                    m.beam(b, c, 0.022, IVORY);
                }
            }
            m.ring(v(1.61, 0.16, 0.83), 0.61, 0.076, 0.081, BRASS);
        }
    }
    // Splinters, masonry and a red-and-ivory cordon across the cut.
    for j in 0..23 {
        let x = (j * 13 % 23) as f32 * 0.2 - 2.2;
        let z = 0.57 + (j * 7 % 11) as f32 * 0.063;
        let h = 0.046 + 0.032 * (j % 4) as f32;
        m.block(
            v(x, 0.15 + h * 0.5, z),
            v(h * 2.1, h, 0.13),
            j as f32 * 0.71,
            [STONE, DARK, IRON, IVORY][j % 4],
        );
    }
    for x in [-2.17, 2.17] {
        m.disk(v(x, 0.15, 1.29), 0.19, 0.067, IRON);
        m.disk(v(x, 0.19, 1.29), 0.038, 0.9, IRON);
        m.disk(v(x, 1.06, 1.29), 0.066, 0.065, BRASS);
    }
    for j in 0..21 {
        let at = |i: usize| {
            let t = i as f32 / 21.;
            v(4.34 * t - 2.17, 0.99 - 0.24 * (PI * t).sin(), 1.29)
        };
        m.beam(
            at(j),
            at(j + 1),
            0.086,
            if j % 2 == 0 { RED } else { IVORY },
        );
    }
    let beacon = v(1.84, 2.28, 0.68);
    m.disk(beacon, 0.025, 0.61, IRON);
    m.disk(beacon, 0.149, 0.081, IRON);
    m.disk(beacon - up(0.21), 0.122, 0.21, RED);
    m.disk(beacon - up(0.14), 0.128, 0.064, LIGHT);
    m.disk(beacon - up(0.24), 0.138, 0.03, IRON);
    m
}
