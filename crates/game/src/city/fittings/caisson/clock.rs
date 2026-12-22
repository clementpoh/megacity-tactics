//! The night shift clocked out twice. Both cards carry the same punches.
use super::*;

/// Both impressions and the lever are at rest in play. Only the capture
/// example moves them, and they share their desk's visibility and lifetime.
#[derive(Component)]
pub enum ClockPart {
    Lever,
    FirstStamp,
    SecondStamp,
}

pub(super) struct Desk {
    frame: Handle<Mesh>,
    stamp: Handle<Mesh>,
    lever: Handle<Mesh>,
    finish: Handle<StandardMaterial>,
}

const CLOCK: Vec3 = v(-0.263, 0.67, -0.125);
const HINGE: Vec3 = v(-0.075, 0.38, -0.081);
const CARDS: [Vec3; 2] = [v(-0.087, 0.673, 0.188), v(0.108, 0.673, 0.188)];

impl Desk {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut lever = Batch::enamel();
        lever.beam(Vec3::ZERO, v(0.165, 0.051, 0.), 0.017, RIM);
        lever.block(v(0.16, 0.052, 0.), v(0.058, 0.023, 0.031), 0., BRASS);
        let mut stamp = Batch::enamel();
        stamp.ring(Vec3::ZERO, 0.027, 0.003, 0.0015, RED);
        stamp.disk(Vec3::ZERO, 0.019, 0.0015, RED);
        Self {
            frame: meshes.add(desk()),
            stamp: meshes.add(stamp.mesh()),
            lever: meshes.add(lever.mesh()),
            finish: materials.add(StandardMaterial::default()),
        }
    }
    pub(super) fn install(&self, entity: &mut EntityCommands) -> Handle<Mesh> {
        entity.with_child((
            PointLight {
                color: color(0xffb350),
                intensity: 7600.,
                range: 1.86,
                radius: 0.16,
                ..default()
            },
            Transform::from_xyz(-0.23, 1.46, 0.25),
        ));
        entity.with_child((
            ClockPart::Lever,
            Mesh3d(self.lever.clone()),
            MeshMaterial3d(self.finish.clone()),
            Transform::from_translation(CLOCK + HINGE),
        ));
        for (card, stamp) in CARDS
            .into_iter()
            .zip([ClockPart::FirstStamp, ClockPart::SecondStamp])
        {
            entity.with_child((
                stamp,
                Mesh3d(self.stamp.clone()),
                MeshMaterial3d(self.finish.clone()),
                Transform::from_translation(card + v(0.045, 0.0035, 0.043)),
            ));
        }
        self.frame.clone()
    }
}

pub(super) fn desk() -> Mesh {
    let mut m = Batch::enamel();
    m.block(up(0.075), v(1., 0.15, 1.), 0., STONE);
    m.block(up(0.388), v(0.85, 0.476, 0.65), 0., PINE);
    for x in [-0.29, 0., 0.29] {
        m.block(v(x, 0.39, 0.33), v(0.26, 0.38, 0.027), 0., ENAMEL);
        m.block(v(x, 0.493, 0.354), v(0.107, 0.036, 0.03), 0., RIM);
    }
    m.block(up(0.62), v(0.976, 0.064, 0.88), 0., BRONZE);
    m.block(up(0.654), v(0.974, 0.02, 0.878), 0., RIM);
    for j in 0..7 {
        m.block(
            v(0., 0.66, (j as f32 - 3.) * 0.12),
            v(0.948, 0.02, 0.119),
            0.,
            OAK.tint([0x895333, 0x845134, 0x955b39][j % 3]),
        );
    }
    punch_clock(&mut m, CLOCK);
    for pos in CARDS {
        card(&mut m, pos);
    }
    mug(&mut m, v(0.326, 0.67, 0.134));
    jacket(&mut m);
    m.mesh()
}

fn punch_clock(m: &mut Batch, p: Vec3) {
    for (h, w, d, y, c) in [
        (0.04, 0.36, 0.302, 0.021, PINE),
        (0.036, 0.346, 0.296, 0.052, ENAMEL),
        (0.266, 0.316, 0.27, 0.197, ENAMEL),
        (0.286, 0.283, 0.238, 0.201, ENAMEL),
        (0.015, 0.227, 0.064, 0.348, BRONZE),
        (0.009, 0.194, 0.022, 0.356, IRON),
    ] {
        m.block(p + up(y), v(w, h, d), 0., c);
    }
    for x in [-0.14, 0.14] {
        cylinder(
            m,
            p + v(x, 0.327, -0.119),
            p + v(x, 0.327, 0.119),
            0.018,
            10,
            ENAMEL,
        );
    }
    let knob = p + HINGE;
    m.block(knob - up(0.027), v(0.082, 0.048, 0.037), 0., BRONZE);
    let face = p + v(0., 0.191, 0.134);
    for (d, r, c) in [
        (0.012, 0.116, BRONZE),
        (0.017, 0.111, RIM),
        (0.02, 0.101, IRON),
        (0.023, 0.097, IVORY),
    ] {
        cylinder(m, face, face + Vec3::Z * d, r, 40, c);
    }
    let ray = |i: f32| {
        let a = i * TAU / 60.;
        v(a.sin(), a.cos(), 0.)
    };
    for i in 0..12 {
        let n = ray(i as f32 * 5.);
        let q = face + Vec3::Z * 0.024;
        m.beam(q + n * 0.075, q + n * 0.09, 0.005, BRONZE);
    }
    for (i, len, d, w) in [(51., 0.059, 0.029, 0.011), (7., 0.084, 0.036, 0.006)] {
        let q = face + Vec3::Z * d;
        m.beam(q - ray(i) * 0.011, q + ray(i) * len, w, IRON);
    }
    cylinder(m, face, face + Vec3::Z * 0.043, 0.011, 16, RIM);
}

fn card(m: &mut Batch, p: Vec3) {
    let paper = IVORY.tint(0xffedc3);
    m.block(p + v(0., 0., 0.012), v(0.168, 0.006, 0.254), 0., paper);
    m.block(p + v(-0.012, 0., -0.127), v(0.144, 0.006, 0.024), 0., paper);
    let edge = p + v(0.06, 0.003, -0.115);
    m.quad(
        [edge, edge + v(0.024, 0., 0.), edge - v(0., 0., 0.024), edge],
        paper,
    );
    m.block(
        p + v(-0.003, 0.004, -0.109),
        v(0.161, 0.002, 0.021),
        0.,
        OCHRE,
    );
    m.block(p + v(0., 0.004, -0.087), v(0.154, 0.002, 0.003), 0., SHADE);
    for (row, mask) in [
        0b0000111, 0b0101000, 0b1010000, 0b0000001, 0b0000101, 0b0001000, 0b1100000, 0b0000011,
    ]
    .into_iter()
    .enumerate()
    {
        for col in 0..7 {
            if mask & (1 << col) != 0 {
                m.block(
                    p + v(
                        (col as f32 - 3.) * 0.020,
                        0.004,
                        -0.064 + row as f32 * 0.025,
                    ),
                    v(0.011, 0.002, 0.016),
                    0.,
                    IRON,
                );
            }
        }
    }
}

fn mug(m: &mut Batch, p: Vec3) {
    let glaze = STONE.tint(0xf7e8cb);
    m.drum(p, 0.065, 0.073, 0.091, 24, glaze);
    m.ring(p + up(0.09), 0.074, 0.008, 0.039, glaze);
    m.disk(p + up(0.091), 0.068, 0.002, OAK.tint(0xad6440));
    let at = |i: i32| {
        let a = i as f32 * PI / 12.;
        p + v(0.068 + 0.049 * a.sin(), 0.069 + 0.043 * a.cos(), 0.)
    };
    for i in 0..12 {
        m.beam(at(i), at(i + 1), 0.013, glaze);
    }
}

// A loose jacket hanging over the chair back behind the counter.
fn jacket(m: &mut Batch) {
    let p = v(0.235, 0., -0.389);
    let cloth = NAVY.tint(0x263956);
    for s in [-1., 1.] {
        m.block(
            p + v(s * 0.149, 0.53, 0.),
            v(0.032, 0.756, 0.05),
            0.,
            BRONZE,
        );
    }
    m.block(p + up(0.874), v(0.341, 0.113, 0.051), 0., OAK);
    for i in -8_i32..=8 {
        let x = i as f32 * 0.023;
        let fold = (i as f32 * 1.63).cos() * 0.009;
        let top = p + v(x, 0.982 - x.abs() * 0.32, 0.);
        let c = if i % 3 == 0 {
            NAVY.tint(0x374969)
        } else {
            cloth
        };
        m.beam(top + Vec3::Z * 0.051, top - Vec3::Z * 0.062, 0.029, c);
        m.beam(
            top - Vec3::Z * 0.062,
            p + v(x, 0.41 + fold, -0.071 + fold),
            0.028,
            c,
        );
        if i.abs() >= 3 {
            m.beam(
                top + Vec3::Z * 0.051,
                p + v(x * 1.05, 0.673, 0.083 + fold),
                0.028,
                c,
            );
        }
    }
    for s in [-1., 1.] {
        m.beam(
            p + v(s * 0.069, 0.962, 0.072),
            p + v(s * 0.118, 0.828, 0.093),
            0.04,
            NAVY.tint(0x43587a),
        );
        m.block(
            p + v(s * 0.134, 0.775, 0.099),
            v(0.074, 0.023, 0.008),
            0.,
            OCHRE,
        );
    }
}
