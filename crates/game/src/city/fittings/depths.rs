//! The two ends of Caisson's freight line. The stamped blanks and measuring
//! staffs repeat at the desk, in the paving and across the galleries.
use super::*;
use std::f32::consts::TAU;
mod galleries;
pub(super) use galleries::{bay, corners};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub(super) const GREEN: Paint = COPPER.tint(0x087765);
pub(super) const EARTH: Paint = CLAY.tint(0xb25535);
const CAST: Paint = COPPER.tint(0x12443e);
const DARK: Paint = NAVY.tint(0x192937);
const STEEL: Paint = STONE.tint(0xc0d3cc);
const SEAL: Paint = RED.tint(0xfa3520);
pub(super) const BED: f32 = 0.464;
pub(super) const LID: f32 = 0.717;

pub(super) fn lane(m: &mut Batch, area: Area) {
    let line = area == Area::Halls;
    m.block(
        up(0.066),
        v(1., 0.188, 1.),
        0.,
        if line { GREEN } else { DARK },
    );
    for s in [-1., 1.] {
        if line {
            m.block(v(s * 0.417, 0.164, 0.), v(0.049, 0.008, 1.), 0., BRASS);
            for z in [-0.25, 0.25] {
                m.disk(v(s * 0.314, 0.16, z), 0.033, 0.006, STEEL);
            }
        } else {
            m.block(v(s * 0.433, 0.164, 0.), v(0.104, 0.008, 1.), 0., EARTH);
            for i in -2..=2 {
                let w = if i == 0 { 0.243 } else { 0.097 };
                m.block(
                    v(s * (0.383 - w * 0.5), 0.164, i as f32 * 0.2),
                    v(w, 0.008, 0.047),
                    0.,
                    IVORY,
                );
            }
        }
    }
    if line {
        m.disk(up(0.16), 0.233, 0.006, CAST);
        m.ring(up(0.166), 0.18, 0.049, 0.006, SUN);
        m.disk(up(0.166), 0.084, 0.006, BRASS);
    }
}

// Die starts 12 cm above the blank and dwells briefly at the top.
const STROKE: f32 = 0.12;
pub(super) fn stroke(t: f32) -> Transform {
    Transform::from_translation(-up(STROKE * (0.5 + 0.5 * (t * 4.).cos()).powi(3)))
}

pub(super) fn press(m: &mut Batch, moving: &mut Batch) {
    m.block(up(0.289), v(0.87, 0.292, 0.693), 0., CAST);
    m.block(up(0.193), v(0.91, 0.073, 0.749), 0., DARK);
    for i in -3..=3 {
        m.block(
            v(i as f32 * 0.093, 0.32, 0.35),
            v(0.051, 0.127, 0.027),
            0.,
            GREEN,
        );
    }
    m.block(up(BED - 0.033), v(0.946, 0.066, 0.795), 0., GREEN);
    let p = v(-0.127, BED, -0.042);
    m.disk(p, 0.218, 0.041, DARK);
    m.disk(p + up(0.041), 0.164, 0.017, STEEL);
    for s in [-1., 1.] {
        let post = p + v(s * 0.255, 0., -0.119);
        m.disk(post, 0.074, 0.359, BRASS);
        m.disk(post, 0.091, 0.079, CAST);
        m.disk(post + up(0.359), 0.086, 0.115, GREEN);
        m.disk(post + up(0.474), 0.047, 0.018, SUN);
    }
    m.block(p + v(0., 0.412, -0.119), v(0.515, 0.106, 0.171), 0., GREEN);
    m.block(p + v(0., 0.412, -0.058), v(0.261, 0.106, 0.14), 0., GREEN);
    m.disk(p + up(0.33), 0.136, 0.154, CAST);
    m.disk(p + up(0.476), 0.131, 0.021, BRASS);
    let ram = p + up(0.058 + STROKE);
    moving.disk(ram, 0.14, 0.037, BRASS);
    moving.drum(ram + up(0.037), 0.139, 0.07, 0.057, 20, SUN);
    moving.disk(ram + up(0.094), 0.069, 0.201, STEEL);
    // Two wedding bands above a short arc of date punches.
    let pile = v(0.244, BED, 0.179);
    for i in 0..5 {
        let q = pile + up(i as f32 * 0.022);
        m.disk(q, 0.175, 0.004, DARK);
        m.disk(q + up(0.004), 0.176, 0.018, STEEL);
    }
    for side in [-1., 1.] {
        let centre = pile + v(side * 0.04, 0.11, 0.);
        m.ring(centre, 0.067, 0.025, 0.003, DARK);
        m.ring(
            centre + up(0.003 + side * 0.0005),
            0.067,
            0.014,
            0.004,
            BRASS,
        );
    }
    for i in -3..=3 {
        m.disk(
            pile + up(0.11) + radial(i as f32 * 0.031 * TAU) * 0.135,
            0.009,
            0.003,
            DARK,
        );
    }
    let cup = v(0.302, BED, -0.243);
    m.disk(cup, 0.096, 0.143, IVORY);
    m.ring(cup + up(0.14), 0.092, 0.014, 0.01, DARK);
    m.disk(cup + up(0.143), 0.084, 0.002, OAK.tint(0x722e12));
    m.block(cup + v(0.157, 0.081, 0.), v(0.023, 0.09, 0.029), 0., IVORY);
    for h in [0.036, 0.126] {
        m.block(cup + v(0.119, h, 0.), v(0.097, 0.022, 0.029), 0., IVORY);
    }
}

const PIN: Vec3 = v(0.107, 0.668, 0.419);
pub(super) fn swing(t: f32) -> Transform {
    let rot = Quat::from_rotation_z(0.23 * (3.6 * t).sin());
    Transform::from_translation(PIN - rot * PIN).with_rotation(rot)
}

pub(super) fn freight(m: &mut Batch, moving: &mut Batch) {
    let pine = OAK.tint(0xdb9b57);
    for x in [-0.32, 0.32] {
        m.block(v(x, 0.198, 0.), v(0.129, 0.103, 0.838), 0., DARK);
    }
    m.block(up(0.465), v(0.849, 0.46, 0.724), 0., OAK.tint(0x844423));
    for i in -2..=2 {
        let x = i as f32 * 0.169;
        m.block(v(x, LID - 0.021, 0.), v(0.164, 0.042, 0.733), 0., pine);
        for s in [-1., 1.] {
            m.block(v(x, 0.464, s * 0.37), v(0.164, 0.425, 0.022), 0., pine);
        }
    }
    for s in [-1., 1.] {
        m.block(v(s * 0.285, 0.49, 0.), v(0.064, 0.49, 0.781), 0., CAST);
        m.block(v(0., 0.297, s * 0.39), v(0.872, 0.078, 0.033), 0., OAK);
        // Survey staff strapped to the side of the crate.
        m.block(v(-0.36, 0.61, s * 0.328), v(0.103, 0.68, 0.082), 0., IVORY);
        for i in 0..4 {
            m.block(
                v(-0.36, 0.428 + i as f32 * 0.153, s * 0.328),
                v(0.105, 0.076, 0.087),
                0.,
                SEAL,
            );
        }
    }
    m.block(
        v(-0.073, LID + 0.006, 0.),
        v(0.113, 0.012, 0.754),
        0.,
        IVORY,
    );
    let wax = v(-0.073, LID + 0.012, 0.065);
    m.drum(wax, 0.152, 0.13, 0.039, 18, SEAL);
    m.ring(wax + up(0.039), 0.095, 0.019, 0.009, RED);
    for i in -1..=1 {
        m.block(
            wax + v(i as f32 * 0.036, 0.043, 0.),
            v(0.018, 0.008, 0.087),
            0.,
            RED,
        );
    }
    m.beam(wax + up(0.01), v(0.107, 0.741, 0.368), 0.014, DARK);
    m.beam(v(0.107, 0.741, 0.368), PIN, 0.014, DARK);
    moving.block(PIN - up(0.081), v(0.146, 0.238, 0.011), 0., IVORY);
    moving.block(PIN + v(0., 0., 0.009), Vec3::splat(0.027), 0., BRASS);
    let tip = PIN + v(0., -0.166, 0.009);
    moving.beam(tip, tip + up(0.13), 0.015, DARK);
    for s in [-1., 1.] {
        moving.beam(tip, tip + v(0.052 * s, 0.058, 0.), 0.015, DARK);
    }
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
    fn press_meets_the_blank_and_label_stays_pinned_in_one_cell() {
        let inside = |p: Vec3| {
            p.is_finite() && p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.).contains(&p.y)
        };
        for (piece, pose) in [
            (WeddingPress, stroke as fn(f32) -> Transform),
            (FreightCrate, swing),
        ] {
            let (body, part) = mesh(piece);
            let part = part.unwrap();
            assert!(vertices(&body).all(inside));
            for i in 0..=150 {
                let t = pose(i as f32 / 60.);
                assert!(vertices(&part).all(|p| inside(t.transform_point(p))));
                if piece == FreightCrate {
                    assert!(t.transform_point(PIN).distance(PIN) < 1e-6);
                }
            }
        }
        let die = mesh(WeddingPress).1.unwrap();
        let gap = |t| {
            vertices(&die)
                .map(|p| stroke(t).transform_point(p).y)
                .fold(1., f32::min)
                - BED
                - 0.058
        };
        assert!(gap(0.).abs() < 1e-6);
        assert!((gap(TAU / 8.) - STROKE).abs() < 1e-6);
    }

    #[test]
    fn caisson_galleries_and_lights_stay_beyond_the_deck() {
        for area in [Area::Halls, Area::Excavation] {
            for j in [-3, -2, -1, 1, 2, 3] {
                let (mut base, mut high, mut lit) =
                    (Batch::enamel(), Batch::enamel(), Batch::enamel());
                bay(&mut base, &mut high, &mut lit, Vec3::NEG_Z * 12., area, j);
                let fits =
                    |p: Vec3| p.is_finite() && p.x.abs() <= 1.7251 && p.z < -12. && p.z > -16.;
                assert!(vertices(&base.mesh()).all(|p| fits(p) && p.y < 0.6));
                assert!(vertices(&high.mesh()).all(fits), "{area:?} {j}");
                assert!(vertices(&lit.mesh()).all(fits));
            }
        }
    }
}
