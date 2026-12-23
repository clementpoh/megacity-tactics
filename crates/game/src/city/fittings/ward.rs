//! East Ward. The prescription counter, beds and ribbed glass belong to the
//! grid. The full-height privacy curtains belong to the outer gallery.
use super::*;
use std::f32::consts::FRAC_PI_2;

pub(super) const PETROL: Paint = GLASS.tint(0x125453);
pub(super) const MINT: Paint = COPPER.tint(0x79c3ab);
const IRON: Paint = NAVY.tint(0x364047);
const LINEN: Paint = IVORY.tint(0xfff9ed);
const HONEY: Paint = LIGHT.tint(0xffda80);

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) fn paving(m: &mut Batch, tile: Paint, aisle: bool) {
    m.block(up(0.055), v(1., 0.15, 1.), 0., PETROL);
    m.block(up(0.142), v(0.992, 0.036, 0.992), 0., tile);
    if aisle {
        for s in [-1., 1.] {
            m.block(v(s * 0.344, 0.162, 0.), v(0.177, 0.008, 1.), 0., PETROL);
            m.block(v(s * 0.242, 0.162, 0.), v(0.025, 0.008, 1.), 0., MINT);
        }
    }
}

// An opaque silk-glass partition, readable from either side and from above.
pub(super) fn glass(m: &mut Batch) {
    m.block(up(0.73), v(0.94, 1.14, 0.94), 0., MINT);
    for (y, h, c) in [
        (0.23, 0.16, PETROL),
        (0.63, 0.06, IVORY),
        (1.29, 0.108, IVORY),
    ] {
        m.block(up(y), v(0.99, h, 0.99), 0., c);
    }
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        let p = radial(a) * 0.471;
        for j in -4..=4 {
            m.block(
                p + up(0.947) + tangent(a) * (j as f32 * 0.1),
                v(0.049, 0.574, 0.018),
                a,
                GLASS.tint(0xb7dfd3),
            );
        }
        m.block(p + up(0.445), v(0.66, 0.237, 0.024), a, PETROL);
        m.block(
            p + tangent(a) * 0.464 + up(0.734),
            v(0.057, 1.12, 0.056),
            a,
            IVORY,
        );
    }
    m.block(up(1.35), v(0.84, 0.012, 0.84), 0., PETROL);
    for x in [-0.29, 0.29] {
        m.block(v(x, 1.36, 0.), v(0.048, 0.008, 0.84), 0., MINT);
    }
}

pub(super) fn bed_ends(m: &mut Batch) {
    for z in [-0.456, 0.456] {
        let h = if z < 0. { 0.803 } else { 0.696 };
        for j in -3..=3 {
            let p = v(j as f32 * 0.097, 0.44, z);
            m.disk(
                p,
                if j == 3 || j == -3 { 0.019 } else { 0.009 },
                h - 0.44,
                IRON,
            );
        }
        m.block(v(0., h, z), v(0.612, 0.031, 0.034), 0., IRON);
    }
}

pub(super) fn prescriptions(m: &mut Batch) {
    let top = up(work::TOP);
    m.block(up(0.346), v(0.86, 0.39, 0.73), 0., PETROL);
    for side in [-1., 1.] {
        for x in [-0.21, 0.21] {
            for h in [0.282, 0.447] {
                m.block(v(x, h, side * 0.369), v(0.403, 0.152, 0.037), 0., MINT);
                m.block(v(x, h, side * 0.394), v(0.129, 0.028, 0.026), 0., BRASS);
            }
        }
    }
    m.block(top - up(0.032), v(0.946, 0.064, 0.854), 0., IVORY);
    for x in [-0.31, -0.054, 0.202] {
        let b = top + v(x, 0., -0.153);
        let amber = CLAY.tint(0xa34a19);
        m.disk(b, 0.109, 0.27, amber);
        m.disk(b + up(0.009), 0.111, 0.024, IRON);
        m.disk(b + up(0.096), 0.111, 0.131, STONE);
        m.drum(b + up(0.27), 0.109, 0.053, 0.049, 16, amber);
        m.disk(b + up(0.319), 0.053, 0.032, amber);
        m.disk(b + up(0.35), 0.065, 0.038, BRASS);
        m.ring(b + up(0.357), 0.068, 0.01, 0.009, SHADE);
    }
    let q = top + v(0.083, 0., 0.207);
    m.block(q + up(0.015), v(0.24, 0.03, 0.334), 0., PETROL);
    for i in 0..5 {
        m.block(
            q + up(0.034 + i as f32 * 0.007),
            v(0.204, 0.006, 0.287),
            i as f32 * 0.021,
            if i % 2 == 0 { LINEN } else { STONE },
        );
    }
    m.block(q + v(0., 0.076, -0.124), v(0.086, 0.018, 0.039), 0., BRASS);
    m.disk(q + v(0., 0.085, -0.124), 0.021, 0.022, BRASS);
    // The same wavering stroke on the top form and the one over the edge.
    let loose = top + v(0.332, 0.004, 0.299);
    m.block(loose, v(0.187, 0.008, 0.261), 0., LINEN);
    m.block(
        loose + v(0., -0.069, 0.13),
        v(0.187, 0.14, 0.006),
        0.,
        LINEN,
    );
    for p in [loose + up(0.005), q + up(0.067)] {
        for z in [-0.063, -0.044, -0.025] {
            m.block(p + v(0., 0., z), v(0.123, 0.002, 0.005), 0., SHADE);
        }
        for i in 0..6 {
            m.block(
                p + v(-0.049 + 0.019 * i as f32, 0.001, 0.052),
                v(0.027, 0.003, 0.006),
                if i % 2 == 0 { 0.68 } else { -0.68 },
                work::PLUM,
            );
        }
    }
    let ink = top + v(-0.331, 0., 0.178);
    m.disk(ink, 0.073, 0.119, work::PLUM);
    m.ring(ink + up(0.119), 0.061, 0.012, 0.023, work::PLUM);
    m.disk(ink + up(0.121), 0.049, 0.001, NAVY);
    m.disk(ink + v(0.039, 0., 0.111), 0.014, 0.002, work::PLUM);
    let nib = top + v(-0.174, 0.013, 0.349);
    m.beam(nib, nib + v(0.013, 0., -0.048), 0.015, BRASS);
    m.beam(
        nib + v(0.013, 0., -0.048),
        nib + v(0.082, 0., -0.303),
        0.025,
        NAVY,
    );
}

// Distance along the brass rail from the wall, around the bed and back.
// A short straight run between the two quarter circles leaves room for a cart.
const RUN: f32 = 2.04;
const R: f32 = 0.56;
const TURN: f32 = R * FRAC_PI_2;
const HALF_RAIL: f32 = RUN + TURN + 0.58;
fn rail(t: f32) -> Vec3 {
    let mid = HALF_RAIL;
    let d = mid - (t - mid).abs();
    let mut p = if d < RUN {
        v(-1.14, 2.36, -3.43 + d)
    } else if d < RUN + TURN {
        v(-0.58, 2.36, -1.39) + radial((d - RUN) / R - FRAC_PI_2) * R
    } else {
        v(d - mid, 2.36, -0.83)
    };
    if t > mid {
        p.x = -p.x;
    }
    p
}

fn screen(m: &mut Batch, p: Vec3, panels: usize) {
    let length = 2. * HALF_RAIL;
    for i in 0..56 {
        let point = |k: usize| p + rail(length * k as f32 / 56.);
        m.beam(point(i), point(i + 1), 0.034, BRASS);
        if matches!(i, 1 | 18 | 28 | 38 | 55) {
            m.disk(point(i), 0.016, 0.39, BRASS);
        }
    }
    for i in 0..panels {
        let pleat = |k: usize| {
            let t = k as f32 * 0.105;
            let along = (rail(t + 0.01) - rail(t)).normalize();
            p + rail(t) + along.cross(Vec3::Y) * if k.is_multiple_of(2) { 0.041 } else { -0.041 }
        };
        let (a, b) = (pleat(i), pleat(i + 1));
        let yaw = (a.z - b.z).atan2(b.x - a.x);
        let c = (a + b) * 0.5;
        let w = a.distance(b) + 0.006;
        m.block(
            c - up(1.01),
            v(w, 1.87, 0.023),
            yaw,
            if i % 2 == 0 {
                MINT
            } else {
                COPPER.tint(0x55a997)
            },
        );
        for y in [0.13, 1.87] {
            m.block(c - up(y), v(w, 0.046, 0.028), yaw, IVORY);
        }
        if i % 2 == 0 {
            m.beam(a - up(0.11), p + rail(i as f32 * 0.105), 0.026, BRASS);
        }
    }
}

fn cot(m: &mut Batch, p: Vec3) {
    m.block(p + up(0.53), v(1.06, 0.09, 2.03), 0., IRON);
    m.block(p + up(0.64), v(1.05, 0.15, 2.), 0., IVORY);
    m.block(p + v(0., 0.774, -0.67), v(0.87, 0.15, 0.48), -0.04, LINEN);
    m.block(p + v(0., 0.742, 0.32), v(1.09, 0.08, 1.34), 0., MINT);
    m.block(p + v(0., 0.788, -0.28), v(1.105, 0.046, 0.161), 0., LINEN);
    for x in [-0.535, 0.535] {
        m.block(p + v(x, 0.59, 0.32), v(0.036, 0.324, 1.34), 0., MINT);
    }
    for z in [-1.03, 1.03] {
        let y = if z < 0. { 1.054 } else { 0.947 };
        for x in [-0.52, 0.52] {
            m.disk(p + v(x, 0.09, z), 0.065, 0.065, IRON);
            m.disk(p + v(x, 0.155, z), 0.028, y - 0.155, IRON);
        }
        m.block(p + v(0., y, z), v(1.075, 0.047, 0.047), 0., IRON);
        for k in -3..=3 {
            m.disk(p + v(k as f32 * 0.131, 0.535, z), 0.014, y - 0.535, IRON);
        }
    }
}

const GLOBE: Vec3 = v(0., 1.54, -3.15);

// Light the two inner bays, or the outer pair beside the lift bank. Keep the light
// inside the gallery and hide it on the same cut as the curtains.
pub(super) fn sconces(lift_bank: bool) -> [Vec3; 2] {
    let offset = if lift_bank { 3. } else { 1. };
    [-offset, offset].map(|j| v(j * 3.45, 0.13, -11.69) + GLOBE)
}

pub(super) fn bay(low: &mut Batch, high: &mut Batch, p: Vec3, j: i32) {
    low.block(p + v(0., 0.097, -2.06), v(3.444, 0.03, 3.23), 0., IVORY);
    // Soft pooled shade under the iron bed. The gallery casts no shadows into the map.
    low.block(
        p + v(0., 0.115, -2.21),
        v(1.33, 0.006, 2.32),
        0.,
        STONE.tint(0xc8cabb),
    );
    for x in [-1.31, 1.31] {
        low.block(p + v(x, 0.114, -2.06), v(0.05, 0.004, 3.23), 0., MINT);
    }
    let back = p + v(0., 0., -3.59);
    high.block(back + up(1.43), v(3.45, 2.86, 0.16), 0., IVORY);
    high.block(back + v(0., 0.592, 0.093), v(3.45, 1.18, 0.052), 0., MINT);
    high.block(
        back + v(0., 0.163, 0.131),
        v(3.45, 0.112, 0.035),
        0.,
        PETROL,
    );
    high.block(back + v(0., 2.82, 1.55), v(3.45, 0.16, 3.35), 0., IVORY);
    high.block(back + v(0., 2.72, 3.12), v(3.45, 0.07, 0.102), 0., PETROL);
    // A strip of ribbed skylight gives the far edge a rhythm at map scale.
    high.block(back + v(0., 2.917, 1.39), v(3.18, 0.055, 1.56), 0., PETROL);
    for i in -2..=2 {
        high.block(
            back + v(i as f32 * 0.618, 2.958, 1.39),
            v(0.572, 0.038, 1.44),
            0.,
            GLASS.tint(0xb2d8d7),
        );
    }
    for x in [-1.56, 1.56] {
        high.block(back + v(x, 1.45, 1.54), v(0.146, 2.68, 0.12), 0., MINT);
        high.block(back + v(x, 2.63, 1.55), v(0.195, 0.223, 3.32), 0., IVORY);
    }
    // A pearl of warm light in each empty bay, below the line of the curtain rail.
    high.block(back + v(0., 1.79, 0.12), v(0.17, 0.28, 0.102), 0., PETROL);
    high.disk(back + v(0., 1.812, 0.44), 0.073, 0.062, BRASS);
    high.disk(back + v(0., 1.67, 0.194), 0.051, 0.26, BRASS);
    high.beam(
        back + v(0., 1.87, 0.18),
        back + v(0., 1.87, 0.456),
        0.05,
        BRASS,
    );
    let light = p + GLOBE;
    for k in 0..8 {
        let radius = |i: usize| 0.156 * (1. - (i as f32 * 0.25 - 1.).powi(2)).sqrt().max(0.01);
        high.band(
            light + up(0.038 * k as f32),
            radius(k),
            radius(k + 1),
            0.038,
            12,
            if k == 7 { BRASS } else { HONEY },
        );
    }
    screen(
        high,
        p,
        match j.abs() {
            1 => 11,
            2 => 29,
            _ => 20,
        },
    );
    cot(low, p + v(0., 0., -2.21));
    let t = p + v(0.89, 0., -2.84);
    low.block(t + up(0.418), v(0.53, 0.61, 0.57), 0., PETROL);
    low.block(t + up(0.75), v(0.58, 0.064, 0.6), 0., LINEN);
    for h in [0.285, 0.567] {
        low.block(t + v(0., h, 0.29), v(0.47, 0.25, 0.025), 0., MINT);
        low.block(t + v(0., h, 0.313), v(0.113, 0.033, 0.034), 0., BRASS);
    }
    let jar = t + v(-0.063, 0.782, -0.04);
    let glaze = if j == 2 { work::PLUM } else { GLASS };
    low.drum(jar, 0.079, 0.092, 0.136, 12, glaze);
    low.drum(jar + up(0.136), 0.092, 0.041, 0.053, 12, glaze);
    low.disk(jar + up(0.189), 0.041, 0.082, glaze);
    low.disk(t + v(0.13, 0.782, 0.09), 0.057, 0.134, LINEN);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn within(mesh: &Mesh, check: impl Fn(Vec3) -> bool) {
        for point in mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
        {
            let p = Vec3::from_array(*point);
            assert!(p.is_finite() && check(p), "{p:?}");
        }
    }

    #[test]
    fn ward_fittings_fit_the_grid_and_only_low_beds_survive_the_gallery_cut() {
        for piece in [WardGlass, PrescriptionDesk, Ward] {
            within(&mesh(piece).0, |p| {
                p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.46).contains(&p.y)
            });
        }
        for j in [-3, -2, -1, 1, 2, 3] {
            let (mut low, mut high) = (Batch::enamel(), Batch::enamel());
            bay(&mut low, &mut high, v(0., 0., -12.), j);
            within(&low.mesh(), |p| {
                p.z < -12. && p.y < 1.1 && p.x.abs() <= 1.725
            });
            within(&high.mesh(), |p| p.z < -12. && p.x.abs() <= 1.725);
        }
    }
}
