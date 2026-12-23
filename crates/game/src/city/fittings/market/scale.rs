//! Mechanical fruit scale. The two movable parts share the scale's cell,
//! including when the display grid is cut away, remembered or destroyed.
use super::*;
const TICK_RADIUS: f32 = 0.327;
const PIVOT: Vec3 = v(0.026, 0.883, 0.082);
const SLOT: Vec3 = v(0.336, 0.814, 0.216);
const ENAMEL: Paint = JADE.tint(0x43877b);
const EDGE: Vec3 = v(0., -0.118, 0.141);
const INK: Paint = NAVY.tint(0x362523);

#[derive(Component, Clone, Copy)]
pub enum ScalePart {
    Needle,
    Receipt,
}

impl ScalePart {
    /// Deflection and paper feed, each from zero to one.
    pub fn pose(self, deflection: f32, feed: f32) -> Transform {
        match self {
            Self::Needle => Transform::from_translation(PIVOT + v(0., 0., 0.014))
                .with_rotation(Quat::from_rotation_z(0.425 - 0.85 * deflection)),
            Self::Receipt => {
                Transform::from_translation(SLOT + EDGE).with_scale(v(1., 0.18 + 0.82 * feed, 1.))
            }
        }
    }
}

pub(super) struct Mechanism {
    hand: Handle<Mesh>,
    paper: Handle<Mesh>,
}
impl Mechanism {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        let mut m = Batch::enamel();
        m.beam(v(0., 0.044, 0.), v(0., TICK_RADIUS - 0.009, 0.), 0.009, RED);
        m.block(up(0.13), v(0.014, 0.135, 0.012), 0., RED);
        Self {
            hand: meshes.add(m.mesh()),
            paper: meshes.add(receipt()),
        }
    }
    pub(super) fn parts(&self) -> [(ScalePart, &Handle<Mesh>); 2] {
        [
            (ScalePart::Needle, &self.hand),
            (ScalePart::Receipt, &self.paper),
        ]
    }
    pub(super) fn install(&self, entity: &mut EntityCommands, finish: &Handle<StandardMaterial>) {
        for (part, mesh) in self.parts() {
            entity.with_child((
                part,
                motion::Moving::Scale(part),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(finish.clone()),
                part.pose(0.9, 1.),
            ));
        }
    }
}

fn receipt() -> Mesh {
    let mut m = Batch::enamel();
    // Only the part hanging over the edge advances. The paper between
    // the rollers and the counter edge stays in contact with its guide.
    strip(&mut m, 6..17, -EDGE);
    m.mesh()
}

fn strip(m: &mut Batch, range: std::ops::Range<usize>, offset: Vec3) {
    let paper = |i: usize| {
        let t = i as f32;
        match i {
            0..=6 => v(0., -0.118 * (t / 6.).powi(2), 0.141 * t / 6.),
            7..=11 => v(0., -0.118 - 0.049 * (t - 6.), 0.141 + 0.004 * (t - 6.)),
            _ => {
                let a = (t - 11.) * 0.38;
                v(0., -0.363 - 0.049 * a.sin(), 0.161 + 0.049 * (1. - a.cos()))
            }
        }
    };
    for i in range {
        let (a, b) = (offset + paper(i), offset + paper(i + 1));
        let side = Vec3::X * 0.064;
        let normal = Vec3::X.cross(a - b).normalize();
        m.quad([a - side, b - side, b + side, a + side], CREAM);
        m.quad([a + side, b + side, b - side, a - side], CREAM);
        if i < 14 {
            for (x, w) in [(-0.024, 0.023 + 0.008 * (i % 3) as f32), (0.036, 0.017)] {
                let line = |s: f32, t: f32| a.lerp(b, t) + Vec3::X * (x + s * w) + normal * 0.001;
                m.quad(
                    [
                        line(-0.5, 0.4),
                        line(-0.5, 0.52),
                        line(0.5, 0.52),
                        line(0.5, 0.4),
                    ],
                    INK,
                );
            }
        }
    }
}

fn dial(m: &mut Batch) {
    let point = |a: f32, r: f32, z: f32| PIVOT + v(a.sin() * r, a.cos() * r, z);
    // Concentric sectors form the recessed face, glaze and brass lip.
    for (r, inner, width, z, c) in [
        (0.406, 0.015, 0.553, 0., TEAL),
        (0.396, 0.038, 0.53, 0.002, GOLD),
        (0.388, 0.043, 0.515, 0.004, ENAMEL),
        (0.373, 0.091, 0.479, 0.006, INK),
        (0.368, 0.098, 0.467, 0.008, CREAM),
    ] {
        for i in 0..32 {
            let a = (i as f32 / 16. - 1.) * width;
            let b = a + width / 16.;
            m.quad(
                [
                    point(a, inner, z),
                    point(b, inner, z),
                    point(b, r, z),
                    point(a, r, z),
                ],
                c,
            );
        }
    }
    let outline = |m: &mut Batch, a, b| {
        let rear = Vec3::Z * 0.098;
        m.quad([a, b, b - rear, a - rear], TEAL);
    };
    for i in 0..32 {
        let a = (i as f32 / 16. - 1.) * 0.553;
        let b = a + 0.553 / 16.;
        let back = |t, r| point(t, r, -0.098);
        m.quad(
            [
                back(a, 0.015),
                back(a, 0.406),
                back(b, 0.406),
                back(b, 0.015),
            ],
            ENAMEL,
        );
        outline(m, point(a, 0.406, 0.), point(b, 0.406, 0.));
    }
    for a in [-0.553, 0.553] {
        outline(m, point(a, 0.015, 0.), point(a, 0.406, 0.));
        outline(m, point(-a, 0.406, 0.), point(-a, 0.015, 0.));
    }
    for i in -20..=20 {
        let a = i as f32 * 0.0215;
        let major = i % 5 == 0;
        m.beam(
            point(a, TICK_RADIUS, 0.01),
            point(a, if major { 0.36 } else { 0.342 }, 0.01),
            if major { 0.004 } else { 0.002 },
            INK,
        );
    }
    for (z, r, c) in [
        (0.023, 0.089, TEAL),
        (0.025, 0.075, ENAMEL),
        (0.028, 0.057, GOLD),
        (0.03, 0.047, CREAM),
        (0.032, 0.01, BRONZE),
    ] {
        circle(m, PIVOT + Vec3::Z * z, r, c);
    }
}

fn bowl(m: &mut Batch) {
    let p = v(-0.246, 0.78, 0.03);
    m.disk(p, 0.054, 0.046, BRONZE);
    let p = p + up(0.045);
    m.disk(p, 0.077, 0.012, GOLD);
    for (y, r, s, h) in [(0., 0.077, 0.135, 0.028), (0.028, 0.135, 0.166, 0.05)] {
        let q = p + up(y);
        m.band(q, r, s, h, 32, BRONZE);
        m.band(q + up(h), s - 0.006, r - 0.006, -h, 32, GOLD);
    }
    m.ring(p + up(0.077), 0.163, 0.014, 0.008, GOLD);
}

pub(crate) fn counter() -> Mesh {
    let mut m = Batch::enamel();
    cabinet(&mut m, 0.67);
    for x in [-0.355, 0.131] {
        for z in [-0.11, 0.14] {
            m.disk(v(x, 0.67, z), 0.027, 0.032, INK);
        }
    }
    m.block(v(-0.112, 0.698, 0.014), v(0.578, 0.026, 0.337), 0., TEAL);
    m.block(v(-0.112, 0.74, 0.014), v(0.565, 0.08, 0.326), 0., ENAMEL);
    m.block(v(0.026, 0.845, 0.022), v(0.137, 0.132, 0.12), 0., TEAL);
    m.block(v(0.026, 0.785, 0.022), v(0.183, 0.022, 0.16), 0., GOLD);
    strip(&mut m, 0..6, SLOT);
    dial(&mut m);
    bowl(&mut m);
    m.block(v(0.336, 0.731, 0.108), v(0.232, 0.122, 0.249), 0., TEAL);
    for s in [-1., 1.] {
        let x = 0.336 + s * 0.107;
        m.block(v(x, 0.782, 0.124), v(0.021, 0.097, 0.209), 0., GOLD);
        m.block(v(x, 0.764, 0.238), v(0.019, 0.097, 0.017), 0., BRONZE);
    }
    m.beam(v(0.245, 0.804, 0.204), v(0.427, 0.804, 0.204), 0.018, INK);
    // Horizontal roll of paper behind the printer slot.
    for i in 0..24 {
        let roll = |k: i32, s: f32| {
            let a = k as f32 * TAU / 24.;
            v(
                0.336 + s * 0.074,
                0.827 + 0.062 * a.cos(),
                0.075 + 0.062 * a.sin(),
            )
        };
        m.quad(
            [roll(i, -1.), roll(i + 1, -1.), roll(i + 1, 1.), roll(i, 1.)],
            CREAM,
        );
    }
    m.block(v(0.336, 0.801, 0.122), v(0.159, 0.019, 0.188), 0., CREAM);
    for (x, z, a) in [(-0.31, -0.26, 0.16), (-0.208, -0.238, -0.29)] {
        m.block(v(x, 0.674, z), v(0.107, 0.006, 0.156), a, CREAM);
    }
    m.mesh()
}
