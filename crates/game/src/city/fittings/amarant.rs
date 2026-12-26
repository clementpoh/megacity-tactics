//! House Amarant. The same leaf is pressed behind glass in the laboratory
//! and growing through the packet seams on the terraces.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};
mod galleries;
pub(super) use galleries::bay;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const PLUM: Paint = work::PLUM;
const INK: Paint = NAVY.tint(0x362039);
const ENAMEL: Paint = IVORY.tint(0xfff5dd);
const JADE_GLASS: Paint = GLASS.tint(0x89ddd2);
const GOLD: Paint = BRASS.tint(0xe49828);
const BARK: Paint = OAK.tint(0x703723);
const GREEN: Paint = JADE.tint(0x1b6b49);
const BUD: Paint = LIME.tint(0xa4cb40);
pub(super) const POT: Paint = CLAY.tint(0xc3522b);
pub(super) const TOP: f32 = 0.49;
pub(super) const RIM: f32 = 0.535;

// Folded blade with a raised centre vein. Draw both sides on the free vines.
fn leaf(m: &mut Batch, p: Vec3, stem: Vec3, side: Vec3, paint: Paint) {
    let middle = p + stem * 0.46;
    let ridge = middle + side.cross(stem).normalize() * side.length() * 0.32;
    let tip = p + stem;
    for s in [-1., 1.] {
        let edge = middle + side * s;
        for [a, b, c] in [[p, edge, ridge], [ridge, edge, tip]] {
            m.quad([a, b, c, c], paint);
            m.quad([c, b, a, a], paint);
        }
    }
}

pub(super) fn paving(m: &mut Batch, area: Area, variant: u8) {
    let lab = area == Area::Laboratory;
    let lane = variant == 2;
    let tile = match (lab, lane) {
        (true, true) => PLUM,
        (false, true) => POT,
        (true, false) => STONE.tint([0xe1ceda, 0xeadde6][variant as usize]),
        (false, false) => STONE.tint([0xf3c68d, 0xeab77a][variant as usize]),
    };
    m.block(up(0.055), v(1., 0.15, 1.), 0., if lab { INK } else { BARK });
    m.block(up(0.142), v(0.989, 0.036, 0.989), 0., tile);
    if !lane {
        return;
    }
    for s in [-1., 1.] {
        m.block(
            v(s * 0.436, 0.164, 0.),
            v(0.036, 0.008, 1.),
            0.,
            if lab { BRASS } else { IVORY },
        );
        if lab {
            let p = v(s * 0.151, 0.164, s * 0.078);
            m.block(p, v(0.216, 0.008, 0.554), 0., ENAMEL);
            m.block(
                p + v(0., 0.006, s * 0.174),
                v(0.191, 0.005, 0.124),
                0.,
                JADE_GLASS,
            );
            m.disk(p + v(0., 0.004, -s * 0.066), 0.068, 0.007, PLUM);
        } else {
            let p = v(0., 0.162, s * 0.151);
            for sign in [-1., 1.] {
                let d = v(sign * 0.32, 0., -0.177);
                let w = v(0.041 * sign, 0., 0.087);
                let q = p + d * 0.47;
                let a = q - w;
                let b = q + w;
                let points = if sign > 0. {
                    [p, b, p + d, a]
                } else {
                    [p, a, p + d, b]
                };
                m.quad(points, IVORY);
            }
        }
    }
}

const AXLE: Vec3 = v(-0.11, TOP + 0.072, 0.072);
pub(super) fn index(t: f32) -> Transform {
    // Six stops per turn. Ease to a complete stop under the objective.
    let n = t * 1.2;
    let f = (n.fract() * 2. - 1.).max(0.);
    let r = Quat::from_rotation_y((n.floor() + f * f * (3. - 2. * f)) * TAU / 6.);
    Transform::from_translation(AXLE - r * AXLE).with_rotation(r)
}

fn slide(m: &mut Batch, p: Vec3, a: f32, label: Paint) {
    m.block(p + up(0.006), v(0.092, 0.012, 0.197), a, JADE_GLASS);
    let paper = p + radial(a) * 0.061;
    m.block(paper + up(0.014), v(0.084, 0.004, 0.062), a, label);
    for i in -1..=1 {
        m.block(
            paper + up(0.017) + radial(a) * 0.013 * i as f32,
            v(0.058, 0.002, 0.005),
            a,
            PLUM,
        );
    }
    let eye = p - radial(a) * 0.03;
    m.disk(eye + up(0.012), 0.033, 0.004, GOLD);
    m.disk(eye + up(0.016), 0.021, 0.004, INK);
    m.disk(eye + v(0.009, 0.02, 0.006), 0.006, 0.002, IVORY);
}

pub(super) fn microscope(m: &mut Batch, moving: &mut Batch) {
    m.block(up(0.303), v(0.871, 0.311, 0.707), 0., INK);
    for side in [-1., 1.] {
        for x in [-0.212, 0.212] {
            m.block(v(x, 0.306, side * 0.355), v(0.399, 0.219, 0.032), 0., PLUM);
            m.block(v(x, 0.355, side * 0.379), v(0.099, 0.017, 0.031), 0., BRASS);
        }
    }
    m.block(up(TOP - 0.04), v(0.926, 0.017, 0.766), 0., BRASS);
    m.block(up(TOP - 0.018), v(0.95, 0.036, 0.796), 0., PLUM);
    m.disk(AXLE - up(0.072), 0.132, 0.072, INK);
    moving.disk(AXLE, 0.28, 0.023, INK);
    moving.ring(AXLE + up(0.023), 0.272, 0.014, 0.009, BRASS);
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        slide(
            moving,
            AXLE + up(0.023) + radial(a) * 0.156,
            a,
            if i == 0 { GOLD } else { IVORY },
        );
    }
    for i in 0..2 {
        slide(m, v(0.241 + i as f32 * 0.126, TOP, 0.189), 0.18, IVORY);
    }
    // A cast ivory arm bends over the rear edge of the wheel.
    let base = AXLE + v(0., -0.072, -0.369);
    m.disk(base, 0.089, 0.056, ENAMEL);
    let arc = |i: i32| {
        let a = i as f32 * FRAC_PI_2 / 8.;
        base + v(0., 0.044 + 0.289 * a.sin(), 0.243 * (1. - a.cos()))
    };
    for i in 0..8 {
        m.beam(arc(i), arc(i + 1), 0.073, ENAMEL);
    }
    let head = AXLE + v(0., 0.159, -0.126);
    m.disk(head, 0.034, 0.051, INK);
    m.disk(head + up(0.051), 0.061, 0.134, ENAMEL);
    for h in [0.045, 0.174] {
        m.disk(head + up(h), 0.063, 0.013, BRASS);
    }
    for s in [-1., 1.] {
        let q = head + v(s * 0.023, 0.182, 0.);
        m.beam(q, q + v(s * 0.014, 0.049, -0.035), 0.036, BRASS);
        m.beam(
            q + v(s * 0.014, 0.049, -0.035),
            q + v(s * 0.02, 0.072, -0.052),
            0.041,
            INK,
        );
        m.beam(
            head + up(0.098),
            head + v(s * 0.093, 0.098, 0.),
            0.043,
            GOLD,
        );
    }
    let lamp = v(0.299, TOP, -0.211);
    m.disk(lamp, 0.108, 0.033, BRASS);
    m.disk(lamp, 0.016, 0.344, GOLD);
    m.beam(
        lamp + up(0.34),
        lamp + v(-0.076, 0.402, 0.074),
        0.027,
        BRASS,
    );
    m.drum(
        lamp + v(-0.076, 0.302, 0.074),
        0.13,
        0.044,
        0.103,
        20,
        BRASS,
    );
}

pub(super) fn light() -> Mesh {
    let mut m = Batch::enamel();
    m.disk(AXLE + up(0.023), 0.043, 0.014, IVORY);
    m.disk(v(0.223, TOP + 0.286, -0.137), 0.104, 0.016, IVORY);
    m.mesh()
}

// The planter and the harvest tray occupy different cells. A short side
// channel on the lip catches the same turquoise as the existing waterways.
pub(super) fn planter(m: &mut Batch) {
    m.block(up(0.308), v(0.808, 0.328, 0.651), 0., POT);
    m.block(up(0.461), v(0.913, 0.093, 0.776), 0., CLAY);
    m.block(up(0.515), v(0.8, 0.04, 0.657), 0., BARK);
    for s in [-1., 1.] {
        m.block(v(0., 0.508, s * 0.354), v(0.883, 0.012, 0.048), 0., WATER);
        for x in [-0.22, 0., 0.22] {
            let p = v(x, RIM, s * 0.117);
            for i in 0..5 {
                let a = i as f32 * TAU / 5. + x * 4.;
                leaf(
                    m,
                    p,
                    up(0.14 + s * 0.046) + radial(a) * 0.175,
                    tangent(a) * 0.065,
                    if i % 2 == 0 { GREEN } else { BUD },
                );
            }
            m.drum(p + up(0.096), 0.039, 0.066, 0.072, 8, GOLD);
            m.drum(p + up(0.168), 0.066, 0.034, 0.065, 8, SUN);
        }
    }
}

const SHOOT: Vec3 = v(-0.254, RIM + 0.064, -0.19);
pub(super) fn sway(t: f32) -> Transform {
    let r = Quat::from_rotation_z(0.097 * (t * 2.7).sin() + 0.03 * (t * 4.8).sin());
    Transform::from_translation(SHOOT - r * SHOOT).with_rotation(r)
}

pub(super) fn packets(m: &mut Batch, moving: &mut Batch) {
    m.block(up(0.298), v(0.844, 0.31, 0.714), 0., POT);
    m.block(up(0.449), v(0.939, 0.081, 0.811), 0., OAK);
    m.block(up(0.512), v(0.858, 0.046, 0.715), 0., BARK);
    for s in [-1., 1.] {
        m.block(v(s * 0.42, 0.549, 0.), v(0.044, 0.132, 0.743), 0., CLAY);
        m.block(v(0., 0.541, s * 0.347), v(0.826, 0.111, 0.043), 0., OAK);
        for x in [-0.363, 0.363] {
            m.block(v(x, 0.294, s * 0.364), v(0.044, 0.282, 0.03), 0., GOLD);
        }
    }
    for row in 0..2 {
        for i in -1..=1 {
            let p = v(i as f32 * 0.254, RIM, row as f32 * 0.308 - 0.154);
            for j in 0..4 {
                m.block(
                    p + up(0.008 + j as f32 * 0.016),
                    v(0.226, 0.016, 0.275),
                    0.,
                    if j % 2 == 0 { SHADE } else { IVORY },
                );
            }
            // Each envelope has a folded flap and a single uneven line of
            // root stitches. A green tip emerges from the back left packet.
            let fold = p + up(0.066);
            for s in [-1., 1.] {
                m.beam(fold + v(s * 0.105, 0., -0.126), fold, 0.006, SHADE);
            }
            let point = |k: i32| {
                fold + v(
                    k as f32 * 0.024,
                    if k % 2 == 0 { 0.009 } else { -0.005 },
                    -0.036 + 0.012 * (k as f32).sin(),
                )
            };
            for k in -4..4 {
                m.beam(point(k), point(k + 1), 0.012, BARK);
            }
            m.disk(p + v(0., 0.064, 0.068), 0.04, 0.007, PLUM);
            m.block(p + v(0., 0.073, 0.068), v(0.018, 0.004, 0.042), 0.42, IVORY);
        }
    }
    let branch = SHOOT + v(0.047, 0.166, 0.015);
    moving.beam(SHOOT, branch, 0.021, GREEN);
    moving.beam(branch, branch + v(-0.048, 0.133, 0.), 0.016, GREEN);
    leaf(
        moving,
        branch,
        v(0.25, 0.084, 0.023),
        v(0., 0.074, -0.089),
        GREEN,
    );
    leaf(
        moving,
        branch,
        v(-0.162, 0.067, 0.046),
        v(0., 0.064, -0.082),
        BUD,
    );
    leaf(
        moving,
        branch + v(-0.038, 0.102, 0.),
        v(0.135, 0.095, -0.04),
        v(0., 0.052, -0.063),
        BUD,
    );
}

// Solid backs on the playable cases preserve the sight-blocking silhouette.
pub(super) fn case(m: &mut Batch) {
    m.block(up(0.738), v(0.92, 1.15, 0.92), 0., PLUM);
    for h in [0.26, 1.27] {
        m.block(up(h), v(0.991, 0.137, 0.991), 0., INK);
    }
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        let p = radial(a) * 0.471 + up(0.76);
        m.block(p, v(0.814, 0.803, 0.021), a, JADE_GLASS);
        for side in [-1., 1.] {
            m.block(
                p + tangent(a) * 0.422 * side,
                v(0.043, 0.896, 0.053),
                a,
                BRASS,
            );
        }
        m.block(p + radial(a) * 0.015, v(0.53, 0.68, 0.013), a, ENAMEL);
        let root = p + radial(a) * 0.024 - up(0.25);
        m.beam(root, root + up(0.49), 0.008, GREEN);
        for j in 0..5 {
            let s = if j % 2 == 0 { 1. } else { -1. };
            let q = root + up(j as f32 * 0.081);
            m.beam(q, q + up(0.136) + tangent(a) * s * 0.141, 0.032, GREEN);
        }
    }
    m.block(up(1.34), v(0.861, 0.039, 0.861), 0., ENAMEL);
    m.block(up(1.364), v(0.601, 0.012, 0.374), 0., PLUM);
    for x in [-0.137, 0.137] {
        m.block(v(x, 1.374, 0.), v(0.192, 0.008, 0.291), 0., JADE_GLASS);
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
    fn slides_index_under_the_lens_and_the_shoot_stays_rooted() {
        let inside = |p: Vec3| {
            p.is_finite() && p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.).contains(&p.y)
        };
        assert!(points(&light()).all(inside));
        assert!(points(&mesh(CropBed).0).all(inside));
        for (piece, pivot, pose) in [
            (SlideBench, AXLE, index as fn(f32) -> Transform),
            (SeedTray, SHOOT, sway),
        ] {
            let (body, moving) = mesh(piece);
            let moving = moving.unwrap();
            assert!(points(&body).all(inside), "{piece:?}");
            for i in 0..=300 {
                let t = pose(i as f32 / 60.);
                assert!(t.transform_point(pivot).distance(pivot) < 1e-5);
                assert!(
                    points(&moving).all(|p| inside(t.transform_point(p))),
                    "{piece:?}"
                );
            }
        }
        for i in 0..6 {
            let mark = AXLE + radial((3. - i as f32) * TAU / 6.) * 0.126;
            let lens = AXLE - Vec3::Z * 0.126;
            for phase in [0., 0.25, 0.49] {
                let pose = index((i as f32 + phase) / 1.2);
                assert!(pose.transform_point(mark).distance(lens) < 1e-5);
            }
        }
    }

    #[test]
    fn cabinets_and_trellises_leave_only_low_sills_next_to_the_map() {
        for area in [Area::Laboratory, Area::Beds] {
            for j in [-3, -2, -1, 1, 2, 3] {
                let (mut low, mut high, mut lit) =
                    (Batch::enamel(), Batch::enamel(), Batch::default());
                bay(&mut low, &mut high, &mut lit, Vec3::NEG_Z * 12., area, j);
                let beyond =
                    |p: Vec3| p.is_finite() && p.z < -12. && p.z > -16. && p.x.abs() <= 1.7251;
                assert!(points(&low.mesh()).all(|p| beyond(p) && p.y < 0.6));
                assert!(points(&high.mesh()).all(beyond));
                let mut glass = false;
                for (finish, mesh) in lit.surfaces() {
                    assert!(points(&mesh).all(beyond));
                    glass |= finish == Skin::Windows;
                }
                assert_eq!(glass, area == Area::Laboratory);
            }
        }
    }
}
