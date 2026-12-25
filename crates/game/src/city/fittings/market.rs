//! Pump Street. Shopfronts live beyond the brass perimeter. Inside it
//! the original cells still own every counter, rack and moving part.
use super::*;
use std::f32::consts::{PI, TAU};
mod entrance;
mod scale;
mod street;
pub(super) use entrance::{apron, arch, booth, cross_lane, junction};
pub use scale::ScalePart;
pub(super) use scale::counter;
pub(super) use street::{bay, sky};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const CREAM: Paint = IVORY.tint(0xffefc7);
const GOLD: Paint = BRASS.tint(0xfbc369);
const BRONZE: Paint = BRASS.tint(0x925225);
const TEAL: Paint = COPPER.tint(0x186467);
const BLUE: Paint = GLASS.tint(0x48a5ac);
const TOMATO: Paint = CLAY.tint(0xe3492a);
const ORANGE: Paint = CLAY.tint(0xff901f);
const HONEY: Paint = OAK.tint(0xe1a361);
const PLUM: Paint = CLAY.tint(0x80335e);

pub(super) struct Market {
    scale: scale::Mechanism,
    produce: [Handle<Mesh>; 2],
    bakery: Handle<Mesh>,
    fabrics: Handle<Mesh>,
    rack: Handle<Mesh>,
    cart: Handle<Mesh>,
}
impl Market {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        let make = |piece| {
            let mut m = Batch::enamel();
            display(&mut m, piece);
            m.mesh()
        };
        Self {
            scale: scale::Mechanism::new(meshes),
            produce: [[ORANGE, PLUM], [JADE, SUN]].map(|colors| meshes.add(produce(colors))),
            bakery: meshes.add(make(Baking)),
            fabrics: meshes.add(make(Cloth)),
            rack: meshes.add(make(Stacks)),
            cart: meshes.add(make(Pallet)),
        }
    }
    pub(super) fn install(
        &self,
        entity: &mut EntityCommands,
        fit: Fitting,
        pos: GridPos,
        finish: &Handle<StandardMaterial>,
    ) -> Option<Handle<Mesh>> {
        let mesh = match fit {
            Fitting::Desk(_) => {
                self.scale.install(entity, finish);
                return None;
            }
            Fitting::Furniture(Stall) => &self.produce[usize::from((pos.x + pos.y) % 2)],
            Fitting::Furniture(Baking) => &self.bakery,
            Fitting::Furniture(Cloth) => &self.fabrics,
            Fitting::Furniture(Stacks) => &self.rack,
            Fitting::Furniture(Pallet) => &self.cart,
            _ => return None,
        };
        Some(mesh.clone())
    }
}

// Vertical circular face in the local XY plane.
fn circle(m: &mut Batch, p: Vec3, r: f32, c: Paint) {
    let at = |i: i32| {
        let a = i as f32 * TAU / 24.;
        p + v(a.cos() * r, a.sin() * r, 0.)
    };
    for i in 0..24 {
        m.quad([p, at(i), at(i + 1), p], c);
    }
}

fn cabinet(m: &mut Batch, h: f32) {
    m.block(up(0.074), v(1., 0.148, 1.), 0., HONEY);
    m.block(up((h + 0.108) / 2.), v(0.884, h - 0.184, 0.622), 0., OAK);
    for s in [-1., 1.] {
        for i in -1..=1 {
            m.block(
                v(i as f32 * 0.284, (h + 0.107) / 2., s * 0.314),
                v(0.253, h - 0.269, 0.012),
                0.,
                BRONZE,
            );
        }
        m.block(
            v(0., h - 0.118, s * 0.323),
            v(0.868, 0.024, 0.024),
            0.,
            HONEY,
        );
    }
    m.block(up(h - 0.043), v(0.916, 0.048, 0.691), 0., BRONZE);
    m.block(up(h - 0.019), v(0.96, 0.038, 0.708), 0., HONEY);
}

fn fruit(m: &mut Batch, p: Vec3, r: f32, c: Paint) {
    m.band(p - up(0.84 * r), 0.48 * r, r, 0.73 * r, 8, c);
    m.band(p - up(0.11 * r), r, 0.81 * r, 0.64 * r, 8, c);
    m.drum(p + up(0.53 * r), 0.81 * r, 0.38 * r, 0.31 * r, 8, c);
}

fn crate_of(m: &mut Batch, p: Vec3, c: Paint) {
    m.block(p + up(0.033), v(0.427, 0.066, 0.593), 0., OAK);
    for s in [-1., 1.] {
        m.block(
            p + v(0.201 * s, 0.063, 0.),
            v(0.024, 0.126, 0.588),
            0.,
            HONEY,
        );
        m.block(
            p + v(0., 0.067, 0.281 * s),
            v(0.422, 0.12, 0.027),
            0.,
            HONEY,
        );
    }
    for i in 0..3 {
        for j in 0..4 {
            let a = p + v((i as f32 - 1.) * 0.123, 0.116, (j as f32 - 1.5) * 0.13);
            fruit(m, a, 0.064, c);
            if j < 3 && i < 2 {
                let b = a + v(0.061, 0.087, 0.065);
                fruit(m, b, 0.062, c);
                if (i + j) % 2 == 0 {
                    m.leaf(
                        b + up(0.045),
                        v(0.065, 0.038, 0.018),
                        v(-0.01, 0., 0.026),
                        up(0.016),
                        JADE,
                    );
                }
            }
        }
    }
}

fn bread(m: &mut Batch, p: Vec3) {
    m.block(p + up(0.03), v(0.862, 0.06, 0.622), 0., OAK);
    for i in -2..=2 {
        let q = p + v(i as f32 * 0.168, 0.119, 0.);
        let c = if i % 2 == 0 {
            OAK.tint(0xd77824)
        } else {
            HONEY
        };
        for j in -3_i32..=3 {
            let z = j as f32;
            let h = 0.143 - 0.007 * z * z;
            m.block(q + Vec3::Z * (z * 0.079), v(h, h, 0.082), 0., c);
            if j % 2 == 0 {
                m.block(
                    q + v(0., h * 0.5, z * 0.079),
                    v(0.087, 0.007, 0.019),
                    -0.35,
                    CREAM,
                );
            }
        }
    }
}

fn cloth(m: &mut Batch, p: Vec3) {
    for (i, c) in [TEAL, BLUE, CREAM, TOMATO, PLUM].into_iter().enumerate() {
        let a = p + v(i as f32 * 0.17 - 0.34, 0., -0.188);
        let h = 0.19 + 0.057 * (i % 3) as f32;
        m.disk(a, 0.083, h, c);
        m.disk(a + up(h), 0.032, 0.006, OAK);
        m.disk(a + up(0.114), 0.084, 0.026, GOLD);
        for j in 0..3 {
            let b = p + v(i as f32 * 0.17 - 0.34, 0.026 + 0.052 * j as f32, 0.122);
            m.block(b, v(0.161, 0.049, 0.345), 0., c);
            m.block(b + v(0., 0., 0.148), v(0.162, 0.05, 0.018), 0., GOLD);
        }
    }
}

fn cart(m: &mut Batch, p: Vec3) {
    for s in [-1., 1.] {
        let hub = p + v(0.285 * s, 0.17, 0.271);
        for j in 0..16 {
            let rim = |k: i32| {
                let a = k as f32 * TAU / 16.;
                hub + v(a.cos() * 0.153, a.sin() * 0.153, 0.)
            };
            m.beam(rim(j), rim(j + 1), 0.024, BRONZE);
            if j % 2 == 0 {
                m.beam(hub, rim(j), 0.012, OAK);
            }
        }
        circle(m, hub + Vec3::Z * 0.018, 0.034, GOLD);
        m.block(
            p + v(0.285 * s, 0.146, -0.192),
            v(0.046, 0.292, 0.044),
            0.,
            OAK,
        );
    }
    m.block(p + up(0.29), v(0.934, 0.065, 0.54), 0., OAK);
    for j in 0..2 {
        let a = p + up(0.368 + 0.084 * j as f32);
        m.block(a, v(0.912, 0.071, 0.511), 0., HONEY);
        for x in [-0.34, 0.34] {
            m.block(a + v(x, 0., 0.263), v(0.046, 0.086, 0.018), 0., BRONZE);
        }
    }
    for i in -2..=2 {
        for j in [-1., 1.] {
            fruit(m, p + v(i as f32 * 0.174, 0.501, j * 0.117), 0.089, ORANGE);
        }
    }
}

fn produce(colors: [Paint; 2]) -> Mesh {
    let mut batch = Batch::enamel();
    let m = &mut batch;
    let top = Stall.surface().height;
    cabinet(m, top);
    let p = up(top);
    for (i, c) in colors.into_iter().enumerate() {
        crate_of(m, p + Vec3::X * (i as f32 * 0.45 - 0.225), c);
    }
    for s in [-1., 1.] {
        m.disk(v(s * 0.445, top, -0.29), 0.018, 0.716, TEAL);
    }
    street::awning(m, v(0., 1.36, -0.367), 0.964, 0.467, 0.091, 7);

    batch.mesh()
}

fn display(m: &mut Batch, piece: Piece) {
    if piece == Pallet {
        m.block(up(0.074), v(1., 0.148, 1.), 0., HONEY);
        cart(m, up(0.148));
        return;
    }
    let top = piece.surface().height;
    cabinet(m, top);
    let p = up(top);
    match piece {
        Baking => bread(m, p),
        Cloth => cloth(m, p),
        Stacks => {
            // Closed shutters on solid timber cells.
            for s in [-1., 1.] {
                for i in 0..10 {
                    m.block(
                        v(0., 0.234 + i as f32 * 0.094, 0.332 * s),
                        v(0.826, 0.088, 0.042),
                        0.,
                        TEAL,
                    );
                }
                for x in [-0.425, 0.425] {
                    m.block(v(x, 0.701, 0.327 * s), v(0.053, 1.058, 0.082), 0., GOLD);
                }
            }
            m.block(p, v(0.972, 0.035, 0.772), 0., TOMATO);
        }
        _ => unreachable!(),
    }
}

// A narrow blue lozenge between two warm bands marks each side of the lane.
// Leave the centre light so the action highlights have a quiet background.
pub(super) fn paving(m: &mut Batch, finish: Paint, border: bool) {
    m.block(up(0.055), v(1., 0.15, 1.), 0., NAVY);
    m.block(up(0.142), v(0.994, 0.036, 0.994), 0., finish);
    if border {
        for sign in [-1., 1.] {
            let p = Vec3::X * (0.354 * sign);
            m.block(p + up(0.162), v(0.204, 0.006, 1.), 0., CLAY);
            m.block(p + up(0.165), v(0.152, 0.005, 1.), 0., CREAM);
            for i in 0..5 {
                let q = p + v(0., 0.168, i as f32 * 0.2 - 0.4);
                let x = Vec3::X * 0.076;
                let z = Vec3::Z * 0.098;
                m.quad([q - x, q + z, q + x, q - z], TEAL);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertices(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(!positions.is_empty());
        positions.iter().copied().map(Vec3::from_array)
    }

    #[test]
    fn market_counters_and_mechanism_fit_a_single_cell() {
        let mut meshes = Assets::default();
        let market = Market::new(&mut meshes);
        let check = |p: Vec3| {
            assert!(
                p.is_finite()
                    && p.x.abs() <= 0.5
                    && p.z.abs() <= 0.5
                    && (0.0..=1.46).contains(&p.y),
                "{p:?}"
            )
        };
        vertices(&counter()).for_each(check);
        for id in market.produce.iter().chain([
            &market.bakery,
            &market.fabrics,
            &market.rack,
            &market.cart,
        ]) {
            vertices(meshes.get(id).unwrap()).for_each(check);
        }
        for (part, mesh) in market.scale.parts() {
            for step in 0..=20 {
                let t = step as f32 / 20.;
                let pose = part.pose(t, t);
                for vertex in vertices(meshes.get(mesh).unwrap()) {
                    let p = pose.transform_point(vertex);
                    check(p);
                    if matches!(part, ScalePart::Receipt) {
                        assert!(p.y > 0.67 || p.z > 0.354, "paper inside counter at {p:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn junction_cutaway_keeps_the_canvas_behind_the_goods_and_the_lift_clear() {
        let mut sign = Batch::enamel();
        arch(&mut sign, v(-9., 0., -12.));
        assert!(
            vertices(&sign.mesh())
                .all(|p| p.is_finite() && p.z <= -12. && ((p.x + 9.).abs() > 1.45 || p.y > 1.55))
        );
        for j in [-2, 2, 3] {
            let mut low = Batch::enamel();
            let mut high = Batch::enamel();
            booth(&mut low, &mut high, v(j as f32 * 3.45, 0., -12.), j);
            let low = low.mesh();
            for p in vertices(&low).chain(vertices(&high.mesh())) {
                assert!(p.is_finite() && p.z <= -12., "{p:?}");
                if j == -2 {
                    assert!(p.x > -9. + 1.76, "booth across lift at {p:?}");
                }
            }
            let shade: Vec<_> = vertices(&low).filter(|p| p.y > 1.1).collect();
            assert!(!shade.is_empty());
            assert!(shade.iter().all(|p| p.z < -13.5 && p.y < 1.91));
        }
    }

    #[test]
    fn market_shopfronts_stay_outside_play_and_leave_low_counters_at_the_cut() {
        let mut low = Batch::enamel();
        let mut high = Batch::enamel();
        sky(&mut high);
        for j in [-3, -2, -1, 1, 2, 3] {
            bay(&mut low, &mut high, v(j as f32 * 3.45, 0., -12.), j);
        }
        assert!(vertices(&high.mesh()).all(|p| p.is_finite() && p.z <= -12.));
        assert!(vertices(&low.mesh()).all(|p| p.is_finite() && p.z <= -12. && p.y < 1.1));
    }
}
