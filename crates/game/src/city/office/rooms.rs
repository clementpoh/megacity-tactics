//! Dispatch, the caretaker's office, the sealed archive door, and the rooms the team can reclaim.
use super::*;

fn photo(m: &mut Batch, p: Vec3) {
    m.block(p, v(0.54, 0.364, 0.057), 0., DARK);
    m.block(p + v(0., 0., 0.034), v(0.49, 0.31, 0.02), 0., IVORY);
    m.block(p + v(0., 0., 0.05), v(0.43, 0.254, 0.018), 0., SHADE);
    for i in 0..6 {
        let face = p + v(
            (i as f32 - 2.5) * 0.063,
            0.024 + 0.035 * (i % 2) as f32,
            0.067,
        );
        round(m, face, 0.029, DARK);
        m.block(face - up(0.075), v(0.055, 0.094, 0.012), 0., IRON);
    }
}
fn plant(m: &mut Batch, p: Vec3) {
    m.drum(p, 0.142, 0.192, 0.264, 12, CLAY);
    m.disk(p + up(0.221), 0.2, 0.042, IVORY);
    m.fronds(p + up(0.24), Vec2::new(0.39, 0.53), 13, JADE);
}

fn face(m: &mut Batch, p: Vec3, r: f32) {
    round(m, p, r, IRON);
    round(m, p + Vec3::Z * 0.014, r * 0.94, GOLD);
    let c = p + Vec3::Z * 0.026;
    round(m, c, r * 0.86, TEAL);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let d = v(a.cos(), a.sin(), 0.) * r;
        m.beam(
            c + d * 0.67 + Vec3::Z * 0.012,
            c + d * 0.803 + Vec3::Z * 0.012,
            0.048 * r,
            GOLD,
        );
    }
}

pub(super) fn dial(m: &mut Batch, p: Vec3, r: f32) {
    face(m, p, r);
    let c = p + Vec3::Z * 0.026;
    let angle = if r > 0.25 { -0.92 } else { p.x * 3. };
    for hand in [v(angle.sin(), angle.cos(), 0.) * 0.48, v(0.37, 0.53, 0.)] {
        m.beam(
            c + Vec3::Z * 0.025,
            c + hand * r + Vec3::Z * 0.025,
            0.061 * r,
            IVORY,
        );
    }
}

pub(super) const TEA: Vec3 = v(0.551, 1.17, 0.71);

pub(super) fn dispatch() -> Batch {
    let mut m = Batch::default();
    // Oak pigeonholes, with the morning reports still jutting out.
    m.block(v(0., 0.99, -1.), v(1.95, 1.57, 0.46), 0., DARK);
    for j in 0..=5 {
        m.block(
            v(-0.95 + j as f32 * 0.38, 1.11, -0.751),
            v(0.04, 1.32, 0.15),
            0.,
            OAK,
        );
        m.block(
            v(0., 0.47 + j as f32 * 0.265, -0.746),
            v(1.94, 0.039, 0.21),
            0.,
            OAK,
        );
        if j == 5 {
            break;
        }
        for k in 0..5 {
            let n = j * 5 + k;
            if n % 3 == 1 {
                continue;
            }
            m.block(
                v(-0.765 + k as f32 * 0.38, 0.52 + j as f32 * 0.265, -0.714),
                v(0.27, 0.051 + 0.016 * (n % 4) as f32, 0.3),
                0.08 * (n % 3) as f32,
                LINEN,
            );
        }
    }
    dial(&mut m, v(0., 2.08, -1.11), 0.29);
    let map = v(-1.88, 1.83, -1.11);
    m.block(map, v(1.35, 0.88, 0.095), 0., DARK);
    m.block(map + Vec3::Z * 0.05, v(1.28, 0.79, 0.024), 0., LINEN);
    // Traced tram rings and the boulevard spokes beneath the pins.
    for r in [0.18, 0.32] {
        let on_ring = |k: usize| {
            let a = k as f32 * TAU / 32.;
            map + v(a.sin() * r * 1.72, a.cos() * r, 0.068)
        };
        for k in 0..32 {
            m.beam(on_ring(k), on_ring(k + 1), 0.012, TILE);
            if k % 4 == 0 && r > 0.2 {
                m.beam(map + Vec3::Z * 0.068, on_ring(k), 0.012, TILE);
            }
        }
    }
    for (x, y) in [(-0.6, 0.26), (-0.45, -0.19), (0.58, 0.17), (0.41, -0.23)] {
        m.beam(map + v(x, y, 0.08), map + v(0., 0., 0.08), 0.019, RED);
        round(&mut m, map + v(x, y, 0.102), 0.033, RED);
    }
    for x in [1.66, 1.88, 2.1] {
        m.disk(v(x, 0.35, -1.03), 0.047, 1.76, BRASS);
        m.beam(v(x, 2.11, -1.03), v(x, 2.11, -1.34), 0.09, BRASS);
    }
    m.block(v(1.88, 0.82, -0.82), v(1.35, 1.33, 0.48), 0., IRON);
    for i in 0..3 {
        dial(&mut m, v(1.59 + 0.29 * i as f32, 1.25, -0.55), 0.109);
    }
    m.block(v(0., 0.534, 0.54), v(4.29, 0.763, 0.85), 0., TEAL);
    for j in -30..=30 {
        m.block(
            v(j as f32 * 0.071, 0.56, 0.989),
            v(0.033, 0.68, 0.041),
            0.,
            if j % 10 == 0 { GOLD } else { TILE },
        );
    }
    m.block(v(0., 0.204, 0.99), v(4.32, 0.102, 0.083), 0., BRASS);
    m.block(v(0., 0.94, 0.54), v(4.4, 0.1, 0.98), 0., OAK);
    for x in [-1.91, 1.91] {
        let foot = v(x, 0.99, 0.59);
        m.disk(foot, 0.125, 0.051, BRASS);
        m.disk(foot, 0.026, 0.427, BRASS);
        m.block(foot + up(0.414), v(0.384, 0.064, 0.208), 0., LIGHT);
        m.block(foot + up(0.49), v(0.433, 0.132, 0.237), 0., TEAL);
    }
    photo(&mut m, v(-1.307, 1.17, 0.86));
    for j in 0..5 {
        m.block(
            v(-1.55, 1.016 + j as f32 * 0.048, 0.48),
            v(0.46, 0.046, 0.46),
            0.057 * j as f32,
            if j % 2 == 0 { IVORY } else { OAK },
        );
    }
    m.disk(v(0.551, 0.992, 0.71), 0.084, 0.179, LINEN);
    m.disk(TEA, 0.069, 0.006, DARK);
    m.block(v(0.91, 1., 0.56), v(0.55, 0.016, 0.41), -0.26, LINEN);
    plant(&mut m, v(2.38, 0.16, 0.86));
    crate_box(&mut m, v(-2.19, 0.16, 1.34), 0.71);
    details::dispatch(&mut m);
    m
}

/// Founding ledgers on open oak stacks. The caretaker's office and the dug
/// records stack share them.
pub(super) fn shelves(m: &mut Batch, columns: &[f32]) {
    for &x in columns {
        m.block(v(x, 1.32, -0.71), v(0.62, 2.31, 0.7), 0., DARK);
        for j in 0..6 {
            let y = 0.2 + j as f32 * 0.375;
            m.block(v(x, y, -0.34), v(0.62, 0.05, 0.15), 0., OAK);
            for k in -2..=2 {
                let colour = [TEAL, DARK, OAK, IRON, TEAL][(k + 2 + j) as usize % 5];
                let spine = v(x + k as f32 * 0.114, y + 0.182, -0.311);
                m.block(spine, v(0.101, 0.299, 0.23), 0., colour);
                m.block(spine + v(0., 0.06, 0.122), v(0.098, 0.04, 0.015), 0., SHADE);
            }
        }
    }
}

// The hanging lantern that once lit the archive door now lights the caretaker's desk.
fn lantern(m: &mut Batch) {
    let light = v(0., 3.034, -0.14);
    m.disk(light, 0.026, 0.434, BRASS);
    m.drum(light - up(0.12), 0.251, 0.085, 0.163, 8, BRASS);
    m.drum(light - up(0.48), 0.129, 0.199, 0.36, 8, LIGHT);
    m.drum(light - up(0.55), 0.085, 0.178, 0.083, 8, BRASS);
    for i in 0..8 {
        let d = radial(i as f32 * TAU / 8.);
        m.beam(
            light + d * 0.16 - up(0.48),
            light + d * 0.217 - up(0.105),
            0.025,
            BRASS,
        );
    }
}

/// The ground floor's right bay: where the archive keys are kept.
pub(super) fn caretaker() -> Batch {
    let mut m = Batch::default();
    shelves(&mut m, &[-2.226, -1.59, 1.59, 2.226]);
    lantern(&mut m);
    crest(&mut m, v(0., 2.02, -1.125));
    // The keys hang on a board within reach of the desk.
    let board = v(0.82, 1.5, -1.118);
    m.block(board, v(0.4, 0.52, 0.05), 0., DARK);
    for j in 0..6 {
        let hook = board
            + v(
                -0.12 + 0.12 * (j % 3) as f32,
                0.13 - 0.22 * (j / 3) as f32,
                0.04,
            );
        m.disk(hook, 0.012, 0.02, BRASS);
        if j != 4 {
            m.beam(hook, hook - up(0.11), 0.022, BRASS);
            round(&mut m, hook - up(0.12) + Vec3::Z * 0.012, 0.026, GOLD);
        }
    }
    // A broad oak desk facing the room, the chair behind it against the wall.
    let desk = v(0., 0.15, -0.3);
    m.block(desk + up(0.74), v(1.82, 0.07, 0.8), 0., OAK);
    for s in [-1., 1.] {
        m.block(desk + v(0.66 * s, 0.36, 0.), v(0.44, 0.7, 0.72), 0., DARK);
        for h in [0.2, 0.42, 0.62] {
            m.block(desk + v(0.66 * s, h, 0.365), v(0.36, 0.17, 0.02), 0., OAK);
            m.block(desk + v(0.66 * s, h, 0.38), v(0.09, 0.025, 0.02), 0., BRASS);
        }
    }
    let chair = v(0., 0.15, -0.95);
    m.block(chair + up(0.45), v(0.52, 0.07, 0.48), 0., DARK);
    m.block(chair + v(0., 0.85, -0.22), v(0.52, 0.72, 0.06), 0., TEAL);
    for (x, z) in [(-0.22, -0.2), (0.22, -0.2), (-0.22, 0.2), (0.22, 0.2)] {
        m.block(chair + v(x, 0.22, z), v(0.045, 0.45, 0.045), 0., DARK);
    }
    let top = desk + up(0.775);
    details::ledgers(&mut m, top + v(-0.55, 0., -0.18));
    details::files(&mut m, top + v(0.15, 0., 0.08), 2);
    m.disk(top + v(0.62, 0., -0.12), 0.08, 0.02, BRASS);
    m.beam(
        top + v(0.62, 0.01, -0.12),
        top + v(0.56, 0.36, -0.05),
        0.02,
        BRASS,
    );
    m.drum(top + v(0.56, 0.3, -0.05), 0.11, 0.04, 0.1, 10, TEAL);
    details::archive(&mut m);
    m
}

/// The old office crest painted on plaster: a rising sun over a fluted tower.
fn crest(m: &mut Batch, at: Vec3) {
    for i in 0..13 {
        let a = PI * i as f32 / 12.;
        let d = v(a.cos(), a.sin(), 0.);
        m.beam(at + d * 0.26, at + d * 0.5, 0.032, GOLD);
    }
    round(m, at + Vec3::Z * 0.004, 0.2, GOLD);
    round(m, at + Vec3::Z * 0.008, 0.15, SUN);
    for x in [-0.075, 0., 0.075] {
        m.block(at + v(x, -0.36, 0.014), v(0.05, 0.6, 0.012), 0., IVORY);
    }
    m.block(at + v(0., -0.07, 0.014), v(0.27, 0.035, 0.012), 0., STONE);
    m.block(at + v(0., -0.68, 0.014), v(0.33, 0.05, 0.012), 0., STONE);
}

/// The sealed archive door at the bottom of the dig.
pub(super) fn archive_door() -> Batch {
    let mut m = Batch::default();
    for (z, w, h, c) in [
        (-1., 1.98, 2.12, IRON),
        (-0.87, 1.86, 2.05, GOLD),
        (-0.82, 1.79, 2.01, TEAL),
        (-0.77, 1.67, 1.95, IRON),
    ] {
        m.block(v(0., h * 0.5 + 0.15, z), v(w, h, 0.108), 0., c);
    }
    for s in [-1., 1.] {
        m.block(v(s * 0.41, 1.117, -0.701), v(0.793, 1.91, 0.045), 0., TEAL);
        m.block(v(s * 0.41, 0.236, -0.66), v(0.79, 0.161, 0.065), 0., BRASS);
    }
    let seal = v(0., 1.1, -0.645);
    for i in 0..20 {
        let a = (i as f32 + 0.5) * TAU / 20.;
        let d = v(a.sin(), a.cos(), 0.);
        let end = (0.793 / d.x.abs()).min(if d.y > 0. { 0.945 } else { 0.771 } / d.y.abs());
        m.beam(seal + d * 0.28, seal + d * end, 0.027, GOLD);
    }
    for (i, (r, c)) in [
        (0.379, BRASS),
        (0.32, IRON),
        (0.281, GOLD),
        (0.232, RED),
        (0.192, RED.tint(0x8a1713)),
        (0.163, RED),
    ]
    .into_iter()
    .enumerate()
    {
        round(&mut m, seal + Vec3::Z * (0.029 + i as f32 * 0.012), r, c);
    }
    for j in 0..18 {
        let a = TAU * j as f32 / 18.;
        round(
            &mut m,
            seal + v(0.202 * a.cos(), 0.202 * a.sin(), 0.069),
            0.042 + 0.012 * (j % 3) as f32,
            RED,
        );
    }
    let die = seal + Vec3::Z * 0.102;
    let raised = RED.tint(0xff8662);
    round(&mut m, die + up(0.04), 0.059, raised);
    for x in [-0.041, 0., 0.041] {
        m.block(die + v(x, -0.06, 0.), v(0.018, 0.099, 0.018), 0., raised);
    }
    // Two caged sconces, low enough for the dug ceiling.
    for s in [-1., 1.] {
        let sconce = v(s * 1.3, 1.95, -1.2);
        m.block(sconce - up(0.12), v(0.12, 0.06, 0.2), 0., BRASS);
        m.drum(sconce - up(0.09), 0.06, 0.075, 0.2, 8, LIGHT);
        m.drum(sconce + up(0.11), 0.08, 0.02, 0.04, 8, BRASS);
    }
    m
}

pub(super) fn furnish(room: Room) -> Batch {
    let mut m = Batch::default();
    match room {
        Room::Quarters => quarters(&mut m),
        Room::Workshop => workshop(&mut m),
        Room::Laboratory => lab(&mut m),
        Room::Containment => containment(&mut m),
    }
    m
}

const LAST_BUNK: f32 = 1.91;

fn quarters(m: &mut Batch) {
    details::quarters(m);
    for (i, x) in [-1.92, -0.42, LAST_BUNK].into_iter().enumerate() {
        for y in [0.53, 1.53] {
            m.block(v(x, y, 0.), v(1.27, 0.1, 2.04), 0., IRON);
            m.block(v(x, y + 0.136, 0.), v(1.19, 0.172, 1.97), 0., LINEN);
            m.block(v(x, y + 0.25, -0.668), v(0.817, 0.11, 0.433), 0., IVORY);
            if i != 2 || y > 1. {
                m.block(
                    v(x, y + 0.2, 0.316),
                    v(1.218, 0.131, 1.38),
                    0.,
                    [TEAL, JADE, TEAL][i],
                );
                for z in [0.165, 0.262] {
                    m.block(v(x, y + 0.268, z), v(1.216, 0.018, 0.048), 0., LINEN);
                }
            }
        }
        for s in [-1., 1.] {
            for end in [-1., 1.] {
                m.disk(v(x + 0.603 * s, 0.152, end * 0.968), 0.041, 1.89, TEAL);
                m.disk(v(x + 0.603 * s, 2.041, end * 0.968), 0.059, 0.081, BRASS);
            }
            m.beam(
                v(x + 0.605 * s, 1.964, -0.96),
                v(x + 0.605 * s, 1.964, 0.96),
                0.044,
                TEAL,
            );
        }
        for j in 0..4 {
            m.block(
                v(x - 0.416, 0.749 + j as f32 * 0.213, 1.04),
                v(0.38, 0.042, 0.056),
                0.,
                BRASS,
            );
        }
        m.block(v(x - 0.23, 1.156, 1.04), v(0.044, 1.65, 0.044), 0., TEAL);
        if i < 2 {
            m.block(v(x, 0.302, 0.63), v(0.86, 0.242, 0.712), 0., OAK);
        }
    }
    plant(m, v(-2.11, 0.15, 1.29));
    photo(m, v(-2.12, 2.26, -1.188));
    plant(m, v(0.52, 0.15, 0.49));
    m.block(v(-1.17, 1.49, 0.), v(0.134, 2.83, 2.96), 0., PLASTER);
    m.block(v(-1.17, 1.49, 1.49), v(0.165, 2.83, 0.111), 0., DARK);
    for x in [-1.92, -0.42, LAST_BUNK] {
        let p = v(x, 2.13, -0.69);
        m.beam(p, p - Vec3::Z * 0.66, 0.059, BRASS);
        m.drum(p, 0.129, 0.06, 0.128, 12, BRASS);
        m.disk(p - up(0.034), 0.113, 0.042, LIGHT);
    }
    m.block(v(0.75, 1.16, -0.7), v(0.94, 2.02, 0.81), 0., DARK);
    m.block(v(0.75, 2.19, -0.7), v(1., 0.108, 0.91), 0., OAK);
    for s in [-1., 1.] {
        m.block(
            v(0.75 + s * 0.223, 1.16, -0.271),
            v(0.406, 1.83, 0.068),
            0.,
            OAK,
        );
        m.disk(v(0.75 + s * 0.109, 1., -0.218), 0.033, 0.281, BRASS);
    }
    pendant(m, 0.85, 2.391, TEAL);
    let reading = v(LAST_BUNK + 0.256, 1.39, -0.767);
    m.beam(reading, reading - Vec3::Z * 0.554, 0.043, BRASS);
    m.drum(reading, 0.112, 0.05, 0.092, 12, BRASS);
    m.disk(reading - up(0.033), 0.097, 0.038, LIGHT);
}

// Only campaigns that lost Tomas at Orchard Row keep his place (ADR 0054).
pub(super) fn keepsake() -> Batch {
    let mut m = Batch::default();
    m.block(
        v(LAST_BUNK + 0.078, 0.826, 0.65),
        v(0.823, 0.136, 0.659),
        0.,
        RED,
    );
    m.block(
        v(LAST_BUNK + 0.078, 0.9, 0.477),
        v(0.824, 0.022, 0.05),
        0.,
        LINEN,
    );
    photo(&mut m, v(LAST_BUNK + 0.124, 1.084, 0.586));
    m
}

fn workshop(m: &mut Batch) {
    details::workshop(m);
    m.block(v(0., 1.79, -1.16), v(2.51, 1.39, 0.18), 0., DARK);
    m.block(v(0., 1.79, -1.05), v(2.37, 1.27, 0.06), 0., OAK);
    for j in -4..=4 {
        let p = v(j as f32 * 0.249, 2.098 - 0.086 * (j % 2) as f32, -0.958);
        m.block(p - up(0.26), v(0.062, 0.614, 0.044), 0., IRON);
        m.block(
            p - up(0.515),
            v(0.079, 0.242, 0.072),
            0.,
            if j % 3 == 0 { RED } else { DARK },
        );
        if j % 2 == 0 {
            m.block(p, v(0.212, 0.11, 0.086), 0., IRON);
        } else {
            round(m, p, 0.087, IRON);
            round(m, p + Vec3::Z * 0.014, 0.042, OAK);
        }
    }
    m.block(v(0., 1.01, 0.45), v(2.88, 0.137, 1.03), 0., OAK);
    for x in [-1.213, 1.213] {
        for z in [0.08, 0.808] {
            m.block(v(x, 0.556, z), v(0.154, 0.82, 0.154), 0., DARK);
        }
    }
    m.block(v(0., 0.36, 0.45), v(2.57, 0.087, 0.94), 0., OAK);
    crate_box(m, v(-1.962, 0.15, 0.48), 0.848);
    for i in 0..4 {
        m.block(
            v(-0.657, 0.469 + i as f32 * 0.13, 0.61),
            v(0.789, 0.102, 0.643),
            0.,
            TEAL,
        );
        m.block(
            v(-0.657, 0.469 + i as f32 * 0.13, 0.94),
            v(0.28, 0.063, 0.04),
            0.,
            BRASS,
        );
    }
    m.block(v(0., 1.097, 0.61), v(0.807, 0.026, 0.5), -0.18, LINEN);
    for i in 0..3 {
        m.disk(
            v(-0.57 - i as f32 * 0.22, 1.081, 0.32),
            0.09,
            0.154 + 0.06 * i as f32,
            BRASS,
        );
    }
    // Drill press on the return bench.
    let p = v(1.53, 0.15, -0.78);
    m.block(p + up(0.4), v(0.885, 0.786, 0.88), 0., TEAL);
    m.block(p + up(0.83), v(0.95, 0.12, 0.96), 0., IRON);
    m.disk(p + up(0.86), 0.095, 1.19, BRASS);
    m.block(p + v(0., 1.928, 0.191), v(0.435, 0.27, 0.84), 0., TEAL);
    m.drum(p + v(0., 1.411, 0.444), 0.021, 0.102, 0.394, 10, IRON);
    m.block(p + v(0., 1.287, 0.32), v(0.54, 0.055, 0.63), 0., IRON);
    for x in [-1.35, -1.15] {
        m.disk(v(x, 0.15, -0.95), 0.096, 2.719, BRASS);
    }
    // Suspended work light, parts bins, and a small potbelly stove behind the press.
    for x in [-0.77, 0.77] {
        m.disk(v(x, 2.51, 0.06), 0.018, 0.38, IRON);
    }
    m.block(v(0., 2.51, 0.06), v(1.94, 0.099, 0.34), 0., DARK);
    m.block(v(0., 2.42, 0.06), v(1.8, 0.105, 0.26), 0., LIGHT);
    let bench = v(-1.96, 0.15, -0.69);
    m.block(bench + up(0.4), v(1.1, 0.8, 0.81), 0., DARK);
    for h in [0.84, 1.52, 2.08] {
        m.block(bench + up(h), v(1.15, 0.084, 0.9), 0., OAK);
        for j in -1..=1 {
            let p = bench + v(j as f32 * 0.351, h + 0.043, 0.08);
            m.disk(
                p,
                0.127,
                0.206 + 0.069 * ((j + 2) % 3) as f32,
                if j % 2 == 0 { TEAL } else { BRASS },
            );
            m.disk(p + up(0.11), 0.131, 0.057, LINEN);
        }
    }
    let stove = v(2.085, 0.15, 0.31);
    m.disk(stove, 0.48, 0.126, IRON);
    m.drum(stove + up(0.12), 0.405, 0.34, 0.86, 16, IRON);
    m.disk(stove + up(0.98), 0.43, 0.089, BRASS);
    m.disk(stove + up(1.05), 0.12, 1.72, IRON);
    m.block(stove + v(0., 0.61, 0.365), v(0.52, 0.44, 0.11), 0., BRASS);
    for j in -2..=2 {
        m.block(
            stove + v(0.083 * j as f32, 0.61, 0.428),
            v(0.053, 0.292, 0.029),
            0.,
            LIGHT,
        );
    }
}

fn lab(m: &mut Batch) {
    details::lab(m);
    let china = Paint(Finish::Porcelain, 0xfff8dc);
    for s in [-1., 1.] {
        // The return benches wrap around both walls of the laboratory.
        let p = v(2.16 * s, 0.15, -0.11);
        m.block(p + up(0.4), v(0.78, 0.8, 2.15), 0., china);
        m.block(p + up(0.84), v(0.83, 0.089, 2.22), 0., TEAL);
        for i in -1..=1 {
            let x = s * 2.16 + 0.276 * i as f32;
            let jar = v(x, 1.04, 0.36 * i as f32);
            m.drum(jar, 0.116, 0.055, 0.24, 12, TILE);
            m.disk(jar + up(0.24), 0.054, 0.17, IVORY);
            m.disk(v(x, 1.04, -0.96), 0.036, 1.22, BRASS);
        }
        m.block(v(s * 2.16, 2.24, -0.96), v(0.94, 0.08, 0.12), 0., BRASS);
    }
    for x in [-1.144, 0., 1.144] {
        m.block(v(x, 0.547, -0.81), v(1.08, 0.79, 0.735), 0., china);
        m.block(v(x, 0.953, -0.81), v(1.11, 0.079, 0.792), 0., TEAL);
        m.block(v(x, 1.956, -1.083), v(1.09, 0.581, 0.409), 0., OAK);
        for i in -2..=2 {
            let jar = v(x + 0.208 * i as f32, 1.765, -0.85);
            m.disk(jar, 0.083, 0.255, if i % 2 == 0 { TILE } else { CLAY });
            m.disk(jar + up(0.255), 0.086, 0.071, IVORY);
        }
        m.block(v(x, 1.716, -0.831), v(1.1, 0.096, 0.36), 0., OAK);
        m.block(v(x, 0.555, 0.712), v(0.971, 0.791, 0.673), 0., china);
        m.block(v(x, 0.98, 0.712), v(1.045, 0.084, 0.793), 0., TEAL);
        for j in 0..3 {
            m.block(
                v(x, 0.36 + 0.212 * j as f32, 1.067),
                v(0.29, 0.046, 0.04),
                0.,
                BRASS,
            );
        }
        pendant(m, x, 2.39, TEAL);
    }
    let p = v(0., 1.029, 0.69);
    m.disk(p, 0.253, 0.069, IRON);
    m.beam(p + v(0.14, 0., 0.), p + v(0.14, 0.625, 0.), 0.086, GOLD);
    m.block(p + v(-0.012, 0.284, 0.), v(0.46, 0.048, 0.354), 0., IRON);
    m.beam(
        p + v(-0.15, 0.429, 0.),
        p + v(0.117, 0.907, 0.),
        0.169,
        BRASS,
    );
    m.beam(p + v(0.094, 0.866, 0.), p + v(0.19, 1.04, 0.), 0.101, IRON);
    for x in [-1.28, -0.99, 0.985, 1.29] {
        let foot = v(x, 1.03, 0.75);
        m.drum(
            foot,
            0.135,
            0.043,
            0.266,
            12,
            if x > 0. { TILE } else { CLAY },
        );
        m.disk(foot + up(0.266), 0.044, 0.115, IVORY);
    }
}

pub(super) const TANK_X: f32 = 0.96;

pub(super) fn meter(j: i32) -> Vec3 {
    v(2.055 + 0.335 * j as f32, 1.46, 0.13)
}

fn containment(m: &mut Batch) {
    details::containment(m);
    // The service door and metering desk sit behind the two observation tanks.
    let door = v(-1.91, 1.15, -1.13);
    m.block(door, v(1.17, 2.08, 0.21), 0., IRON);
    m.block(
        door + Vec3::Z * 0.12,
        v(1.06, 1.98, 0.078),
        0.,
        BRASS.tint(0xa8824a),
    );
    let port = door + v(0., 0.42, 0.18);
    round(m, port, 0.277, IRON);
    round(m, port + Vec3::Z * 0.016, 0.192, GLASS);
    m.block(
        door + v(0.426, -0.068, 0.187),
        v(0.061, 0.347, 0.059),
        0.,
        IRON,
    );
    let desk = v(2.055, 0.15, -0.26);
    m.block(desk + up(0.48), v(1.01, 0.96, 1.01), 0., TEAL);
    m.block(desk + up(1.22), v(1.02, 0.64, 0.76), 0., IRON);
    for j in -1..=1 {
        let p = meter(j);
        face(m, p, 0.146);
        m.block(
            p - up(0.216),
            v(0.148, 0.073, 0.07),
            0.,
            if j == 0 { RED } else { LIGHT },
        );
    }
    m.beam(v(-2.49, 2.7, -0.62), v(2.49, 2.7, -0.62), 0.203, BRASS);
    for x in [-2.43, 2.43] {
        m.disk(v(x, 0.15, -0.62), 0.084, 2.55, BRASS);
    }
    for s in [-1., 1.] {
        let p = v(TANK_X * s, 0.15, 0.13);
        let bronze = BRASS.tint(0xbc8446);
        for h in [0.32, 0.412, 1.968, 2.113] {
            m.disk(p + up(h), 0.767, 0.031, IRON);
        }
        m.disk(p, 0.924, 0.142, IRON);
        m.drum(p + up(0.142), 0.893, 0.745, 0.198, 28, bronze);
        m.disk(
            p + up(0.34),
            0.67,
            1.706,
            Paint(Finish::TankGlass, 0x65e7cc),
        );
        for h in [0.346, 0.432, 1.919, 2.028] {
            m.disk(p + up(h), 0.754, 0.081, bronze);
        }
        for x in [-0.643, 0.643] {
            m.disk(p + v(x, 0.426, 0.25), 0.039, 1.56, IRON);
        }
        m.drum(p + up(2.09), 0.75, 0.31, 0.27, 28, bronze);
        m.disk(p + up(2.36), 0.139, 0.351, IRON);
        for j in 0..12 {
            let a = j as f32 * TAU / 12.;
            m.block(
                p + radial(a) * 0.844 + up(0.222),
                v(0.105, 0.248, 0.139),
                a,
                BRASS,
            );
            m.disk(p + radial(a) * 0.706 + up(2.107), 0.032, 0.041, IRON);
        }
        let pipe = v(s * 0.197, 0.153, -0.762);
        m.disk(pipe, 0.057, 2.696, BRASS);
        dial(m, pipe + v(0., 1.49 + s * 0.196, 0.099), 0.181);
        m.beam(pipe + up(0.487), p + up(0.487), 0.11, BRASS);
    }
}
