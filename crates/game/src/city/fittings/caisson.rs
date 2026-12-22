//! The lift junction. The booth and clock use existing destructible cells.
//! The long drop and the founding vaults live outside the playable floor.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
mod clock;
pub use clock::ClockPart;
pub(super) mod shaft;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const IRON: Paint = NAVY.tint(0x28282b);
const BRONZE: Paint = BRASS.tint(0x815335);
const RIM: Paint = BRASS.tint(0xd99647);
pub(super) const OCHRE: Paint = SUN.tint(0xe09c36);
const PINE: Paint = COPPER.tint(0x164638);
const ENAMEL: Paint = COPPER.tint(0x418675);
const AMBER: Paint = LIGHT.tint(0xffdf87);

// Cylinders also run horizontally here, across windows and between pipes.
fn cylinder(m: &mut Batch, a: Vec3, b: Vec3, r: f32, n: usize, c: Paint) {
    let axis = (b - a).normalize();
    let x = axis.any_orthonormal_vector() * r;
    let y = axis.cross(x);
    let at = |i: usize| {
        let t = i as f32 * TAU / n as f32;
        x * t.cos() + y * t.sin()
    };
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        m.quad([a + p, a + q, b + q, b + p], c);
        m.quad([a, a + q, a + p, a], c);
        m.quad([b, b + p, b + q, b], c);
    }
}

pub(super) struct Junction {
    desk: clock::Desk,
    side: Handle<Mesh>,
    front: [Handle<Mesh>; 3],
    lamps: Handle<Mesh>,
    pub(super) lit: Handle<StandardMaterial>,
}

impl Junction {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut lamps = Batch::enamel();
        for sign in [-1., 1.] {
            for z in [-0.291, 0., 0.291] {
                cylinder(
                    &mut lamps,
                    v(sign * 0.459, 0.672, z),
                    v(sign * 0.479, 0.672, z),
                    0.074,
                    20,
                    IVORY,
                );
            }
        }
        Self {
            desk: clock::Desk::new(meshes, materials),
            side: meshes.add(booth(None)),
            front: [-1., 0., 1.].map(|offset| meshes.add(booth(Some(offset)))),
            lamps: meshes.add(lamps.mesh()),
            lit: materials.add(StandardMaterial {
                emissive: LinearRgba::rgb(4., 1.85, 0.41),
                ..default()
            }),
        }
    }

    pub(super) fn install(
        &self,
        entity: &mut EntityCommands,
        fit: Fitting,
        p: GridPos,
    ) -> Option<Handle<Mesh>> {
        match fit {
            Fitting::Desk(_) => Some(self.desk.install(entity)),
            // The only walls on the first gantry are the three sides of
            // the meter booth. The two wings mirror across the aisle.
            Fitting::Furniture(Pier) if p.z == 1 && (7..=11).contains(&p.y) => {
                if p.y == 7 || p.y == 11 {
                    return Some(self.side.clone());
                }
                if p.y == 9 {
                    entity.with_child((
                        Name::new("Meter booth lamps"),
                        Mesh3d(self.lamps.clone()),
                        MeshMaterial3d(self.lit.clone()),
                    ));
                    let side = if p.x < 12 { -1. } else { 1. };
                    entity.with_child((
                        PointLight {
                            color: color(0xffab41),
                            intensity: 11600.,
                            range: 1.84,
                            radius: 0.31,
                            ..default()
                        },
                        Transform::from_xyz(side * 0.89, 0.43, 0.),
                    ));
                }
                Some(self.front[usize::from(p.y - 8)].clone())
            }
            _ => None,
        }
    }
}

// One self-contained panel per wall. End caps remain visible when the
// neighbouring cell breaks. The glass is opaque just like the wall behind it.
fn booth(offset: Option<f32>) -> Mesh {
    let mut m = Batch::enamel();
    m.block(up(0.064), v(1., 0.172, 1.), 0., IRON);
    for (y, h, w, c) in [
        (0.155, 0.07, 0.96, BRONZE),
        (0.205, 0.034, 0.948, RIM),
        (0.355, 0.273, 0.872, BRONZE),
        (0.505, 0.039, 0.933, RIM),
        (0.55, 0.058, 0.96, PINE),
        (0.817, 0.493, 0.806, GLASS.tint(0x846441)),
        (1.08, 0.073, 0.96, PINE),
        (1.135, 0.047, 0.99, BRONZE),
        (1.164, 0.021, 0.998, RIM),
    ] {
        m.block(up(y), v(w, h, w), 0., c);
    }
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2;
        let face = |x, y, z| tangent(a) * x + up(y) + radial(a) * z;
        for x in [-0.443, -0.146, 0.146, 0.443] {
            m.block(face(x, 0.808, 0.42), v(0.056, 0.515, 0.093), a, PINE);
        }
        for x in [-0.296, 0., 0.296] {
            // The edge of the lowered blind varies between bays.
            let shade = if x == 0. { 0.068 } else { 0.113 };
            m.block(
                face(x, 0.918 - shade * 0.5, 0.428),
                v(0.224, shade, 0.014),
                a,
                SHADE.tint(0xb28d50),
            );
            m.block(
                face(x, 0.915 - shade, 0.438),
                v(0.222, 0.014, 0.015),
                a,
                BRONZE,
            );
            m.block(
                face(x, 0.752, 0.412),
                v(0.229, 0.333, 0.018),
                a,
                GLASS.tint(if x == 0. { 0xffda87 } else { 0xeeb96e }),
            );
            m.block(face(x, 1.005, 0.412), v(0.23, 0.086, 0.018), a, AMBER);
            m.block(face(x, 0.617, 0.426), v(0.225, 0.047, 0.013), a, SHADE);
            m.block(face(x, 1.004, 0.432), v(0.019, 0.092, 0.021), a, PINE);
        }
        m.block(face(0., 0.945, 0.428), v(0.905, 0.034, 0.046), a, PINE);
        if offset == Some(0.) && k % 2 == 1 {
            m.block(face(0., 0.664, 0.435), v(0.927, 0.207, 0.036), a, BRONZE);
            m.block(face(0., 0.773, 0.445), v(0.946, 0.023, 0.036), a, RIM);
            for z in [-0.291, 0., 0.291] {
                let p = v(0., 0.672, z);
                cylinder(
                    &mut m,
                    p + radial(a) * 0.431,
                    p + radial(a) * 0.461,
                    0.098,
                    20,
                    RIM,
                );
                for j in [-0.023, 0.023] {
                    m.block(
                        p + radial(a) * 0.484 + up(j),
                        v(0.012, 0.009, 0.139),
                        0.,
                        BRONZE,
                    );
                    m.block(
                        p + radial(a) * 0.484 + Vec3::Z * j,
                        v(0.012, 0.139, 0.009),
                        0.,
                        BRONZE,
                    );
                }
            }
        } else {
            m.block(face(0., 0.353, 0.439), v(0.767, 0.212, 0.018), a, RIM);
            m.block(face(0., 0.353, 0.451), v(0.723, 0.18, 0.014), a, BRONZE);
        }
    }
    roof(&mut m, offset);
    m.mesh()
}

fn roof(m: &mut Batch, offset: Option<f32>) {
    let point = |i: usize, s: f32| {
        let t = i as f32 / 12. - 0.5;
        let q = if let Some(d) = offset {
            (t + d) / 1.5
        } else {
            2. * t
        };
        let y = 1.173 + 0.263 * (1. - q * q).max(0.).sqrt();
        if offset.is_some() {
            v(0.481 * s, y, 0.967 * t)
        } else {
            v(-0.967 * t, y, 0.481 * s)
        }
    };
    let foot = |pt: Vec3| v(pt.x, 1.166, pt.z);
    // Close the two seams of every barrel section, including cut ends.
    for (i, sign) in [(0, 1.), (12, -1.)] {
        let a = point(i, sign);
        let b = point(i, -sign);
        m.quad([foot(a), foot(b), b, a], BRONZE);
    }
    for i in 0..12 {
        let [a, b, c, d] = [
            point(i, -1.),
            point(i + 1, -1.),
            point(i + 1, 1.),
            point(i, 1.),
        ];
        m.quad([a, b, c, d], OCHRE);
        for (p, q) in [(a, b), (c, d)] {
            m.quad([foot(p), foot(q), q, p], OCHRE);
            m.beam(p, q, 0.024, BRONZE);
        }
        if i == 3 || i == 9 {
            m.beam(a, d, 0.019, RIM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(mesh: Mesh, within: impl Fn(Vec3) -> bool) {
        let vertices = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(!vertices.is_empty());
        for &xyz in vertices {
            let p = Vec3::from_array(xyz);
            assert!(p.is_finite() && within(p), "{p:?}");
        }
    }

    #[test]
    fn caisson_panels_and_desk_fit_the_cutaway_and_their_cells() {
        for mesh in [
            clock::desk(),
            booth(None),
            booth(Some(-1.)),
            booth(Some(0.)),
            booth(Some(1.)),
        ] {
            check(mesh, |p| {
                p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (-0.114..=1.46).contains(&p.y)
            });
        }
    }
    #[test]
    fn caisson_shaft_stays_outside_the_floor_and_above_the_galleries() {
        for (gate, lift) in [(0.5, Some(-3.)), (0.5, Some(3.)), (-0.5, None), (0.5, None)] {
            let mut base = Batch::enamel();
            let mut wall = Batch::enamel();
            shaft::build(&mut base, &mut wall, gate, lift);
            check(base.mesh(), |p| p.z <= -12.);
            check(wall.mesh(), |p| p.z <= -12. || p.y >= 14.);
        }
    }
}
