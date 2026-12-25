//! One pitch of the gallery beyond the playable deck. The cutaway keeps
//! the plinth or retaining wall and removes both the machinery and lamps.
use super::*;

pub(in super::super) fn bay(
    low: &mut Batch,
    high: &mut Batch,
    lit: &mut Batch,
    p: Vec3,
    area: Area,
    j: i32,
) {
    let q = p - Vec3::Z * 2.;
    if area == Area::Halls {
        low.block(q + up(0.29), v(3.32, 0.42, 1.87), 0., CAST);
        low.block(q + up(0.53), v(3.38, 0.06, 1.96), 0., BRASS);
        for i in -4..=4 {
            low.block(
                q + v(i as f32 * 0.348, 0.295, 0.94),
                v(0.218, 0.257, 0.036),
                0.,
                GREEN,
            );
        }
        hall(high, lit, q);
    } else {
        low.block(q + v(0., 0.23, 1.28), v(3.45, 0.3, 0.26), 0., EARTH);
        low.block(q + v(0., 0.401, 1.28), v(3.45, 0.05, 0.32), 0., SHADE);
        dig(high, lit, q, j);
    }
}

// Return the wall to the diagonal at the corners. Each half leaves with
// its own edge so that a quarter turn never exposes the end of the set.
pub(in super::super) fn corners(m: &mut Batch, area: Area) {
    for sign in [-1., 1.] {
        let front = if area == Area::Halls { -15.55 } else { -15.1 };
        let a = v(sign * 12.075, 0., front);
        let b = v(-sign * front, 0., front);
        let colour = if area == Area::Halls {
            CAST
        } else {
            STONE.tint(0x663c32)
        };
        m.quad(
            if sign > 0. {
                [a, b, b + up(8.), a + up(8.)]
            } else {
                [b, a, a + up(8.), b + up(8.)]
            },
            colour,
        );
        m.block(a + up(3.84), v(0.426, 7.68, 1.63), 0., DARK);
        for k in 0..3 {
            let y = up(2.45 * k as f32 + 0.146);
            m.beam(a + y, b + y, 0.167, DARK);
            m.beam(a + y, b + y + up(2.45), 0.096, SHADE);
        }
    }
}

fn hall(m: &mut Batch, lit: &mut Batch, p: Vec3) {
    let stone = STONE.tint(0x938778);
    m.block(p + v(0., 5., -1.74), v(3.45, 10., 0.35), 0., DARK);
    m.block(p + v(0., 5.38, -0.83), v(3.45, 1.52, 1.22), 0., stone);
    for side in [-1., 1.] {
        let post = p + v(1.49 * side, 0., -0.83);
        m.block(post + up(3.5), v(0.464, 6., 1.22), 0., stone);
        m.beam(
            post + up(3.26),
            post + v(-side * 1.18, 4.71, 0.),
            0.413,
            stone,
        );
        m.block(post + up(3.28), v(0.47, 0.13, 1.27), 0., BRASS);
        m.block(post + v(0., 4.33, 0.91), v(0.258, 0.25, 1.03), 0., CAST);
        let guide = p + v(side * 0.863, 0.56, 0.);
        m.disk(guide, 0.184, 2.24, BRASS);
        m.disk(guide, 0.253, 0.41, GREEN);
        m.disk(guide + up(1.84), 0.244, 0.49, GREEN);
    }
    m.disk(p + up(0.56), 0.803, 0.35, CAST);
    m.disk(p + up(0.91), 0.677, 0.08, STEEL);
    m.disk(p + up(0.99), 0.522, 0.046, BRASS);
    m.ring(p + up(1.036), 0.376, 0.052, 0.017, CAST);
    m.disk(p + up(1.36), 0.615, 0.14, BRASS);
    m.drum(p + up(1.5), 0.608, 0.32, 0.32, 28, BRASS);
    m.disk(p + up(1.82), 0.321, 0.87, STEEL);
    m.block(p + up(2.645), v(1.76, 0.49, 0.58), 0., GREEN);
    m.disk(p + up(2.19), 0.566, 0.84, CAST);
    for h in [2.22, 2.95] {
        m.disk(p + up(h), 0.584, 0.057, BRASS);
    }
    m.disk(p + up(3.03), 0.321, 0.214, GREEN);
    let truss = p + v(0., 4.32, 0.46);
    for h in [0., 0.61] {
        m.block(truss + up(h), v(3.45, 0.106, 0.24), 0., GREEN);
    }
    let node = |i: i32| truss + v(i as f32 * 0.555, if i % 2 == 0 { 0.61 } else { 0. }, 0.);
    for i in -3..3 {
        m.beam(node(i), node(i + 1), 0.071, BRASS);
    }
    let lamp = truss + v(1.277, -1.49, 0.);
    m.disk(lamp, 0.025, 1.49, DARK);
    m.drum(lamp, 0.296, 0.094, 0.166, 20, CAST);
    lit.drum(lamp - up(0.219), 0.116, 0.222, 0.219, 16, LIGHT);
}

fn dig(m: &mut Batch, lit: &mut Batch, p: Vec3, j: i32) {
    // Adjacent pitches share the same seam heights at their edges.
    let rock = [
        0x703e35, 0xab5537, 0xdf8a52, 0x613831, 0x382f37, 0x984738, 0xc47042, 0x794335,
    ];
    let seam = |i: i32, k: i32| {
        let x = (4 * j + i) as f32;
        let y = k as f32;
        p + v(
            i as f32 * 0.8625,
            y * 1.12 + 0.52 * (0.39 * x + 0.41 * y).sin() + 0.13 * (x * y).cos() - 0.22,
            -1.12 + 0.31 * (1.8 * x + y).sin() + 0.23 * (x - 2.7 * y).cos(),
        )
    };
    for (k, shade) in rock.into_iter().enumerate() {
        let k = k as i32;
        for i in -2..2 {
            let [a, b, c, d] = [
                seam(i, k),
                seam(i + 1, k),
                seam(i + 1, k + 1),
                seam(i, k + 1),
            ];
            m.quad([a, b, c, c], STONE.tint(shade));
            m.quad([a, c, d, d], STONE.tint(shade));
        }
    }
    let post = p + v(1.26, 0.08, 0.91);
    m.block(post + up(1.51), v(0.153, 3.02, 0.144), 0., IVORY);
    for i in 0..7 {
        m.block(
            post + up(0.18 + i as f32 * 0.431),
            v(0.161, 0.216, 0.152),
            0.,
            SEAL,
        );
    }
    m.block(post + up(3.03), v(0.53, 0.31, 0.269), 0., DARK);
    lit.block(post + v(0., 3.03, 0.139), v(0.451, 0.217, 0.047), 0., LIGHT);
    if j.abs() != 2 {
        // Spoil heaps break up the foot of the rock wall.
        for i in -2..=2 {
            let a = (i * j) as f32;
            let q = p + v(i as f32 * 0.518, 0.08, 0.17 + 0.35 * a.cos());
            m.drum(
                q,
                0.581,
                0.271,
                0.539 + 0.31 * a.sin(),
                5,
                if i % 2 == 0 { EARTH } else { SHADE },
            );
        }
        return;
    }
    let cage = p + v(-0.214, if j > 0 { 0.617 } else { 1.447 }, 0.364);
    for y in [0., 1.79] {
        m.block(cage + up(y), v(1.73, 0.151, 1.267), 0., BRASS);
        m.block(cage + up(y + 0.076), v(1.66, 0.052, 1.21), 0., DARK);
    }
    m.block(p + v(0., 6.52, 0.36), v(3.45, 0.25, 0.36), 0., DARK);
    for side in [-1., 1.] {
        m.block(
            p + v(side * 1.49, 6.52, -0.56),
            v(0.218, 0.27, 2.1),
            0.,
            DARK,
        );
        let cable = cage + v(0.61 * side, 1.87, 0.);
        m.beam(cable, p + v(0.61 * side - 0.214, 6.52, 0.364), 0.049, DARK);
        for z in [-0.548, 0.548] {
            let bar = cage + v(0.78 * side, 0., z);
            m.beam(bar, bar + up(1.79), 0.105, BRASS);
        }
    }
    for i in -3..=3 {
        let bar = cage + v(i as f32 * 0.19, 0., 0.548);
        m.beam(bar, bar + up(1.79), 0.038, BRASS);
    }
    m.block(cage + v(0., 0.725, 0.55), v(1.55, 0.116, 0.114), 0., BRASS);
    lit.block(cage + up(1.656), v(1.26, 0.054, 0.124), 0., LIGHT);
}
