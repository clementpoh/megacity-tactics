//! The tray and spares are one piece of furniture. The key and steam ribbons
//! are children, so a cutaway or damage never leaves a floating clue.
use super::*;

const GLAZE: Paint = IVORY.tint(0xfff9e1);
const SAUCERS: [Vec3; 2] = [v(-0.174, 0.708, -0.037), v(0.169, 0.708, -0.081)];
const RIM: f32 = 0.186;

/// The film can move the key. Its transform is fixed in the playable mission.
#[derive(Component)]
pub struct FlatKey;

impl FlatKey {
    pub fn rest() -> Transform {
        Transform::from_xyz(0.015, 0.709, 0.152).with_rotation(Quat::from_rotation_y(0.26))
    }
}

pub(super) struct Service {
    key: Handle<Mesh>,
    brass: Handle<StandardMaterial>,
    mist: Handle<Mesh>,
    vapour: Handle<StandardMaterial>,
}

impl Service {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut ribbon = Batch::enamel();
        let edge = |i: usize, s: f32| {
            let t = i as f32 / 24.;
            v(
                0.026 * (7.9 * t).sin() + s * (0.002 + 0.012 * (PI * t).sin()),
                0.243 * t,
                0.014 * (5.7 * t).sin(),
            )
        };
        for i in 0..24 {
            ribbon.quad(
                [edge(i, -1.), edge(i, 1.), edge(i + 1, 1.), edge(i + 1, -1.)],
                IVORY,
            );
        }
        Self {
            key: meshes.add(key()),
            brass: materials.add(StandardMaterial {
                metallic: 0.42,
                perceptual_roughness: 0.24,
                ..default()
            }),
            mist: meshes.add(ribbon.mesh()),
            vapour: materials.add(StandardMaterial {
                base_color: Color::srgba(1., 0.97, 0.91, 0.22),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            }),
        }
    }
    pub(super) fn serve(&self, entity: &mut EntityCommands) {
        entity.with_child((
            FlatKey,
            Mesh3d(self.key.clone()),
            MeshMaterial3d(self.brass.clone()),
            FlatKey::rest(),
        ));
        for i in 0..4 {
            entity.with_child((
                motion::Moving::TeaSteam(i),
                Mesh3d(self.mist.clone()),
                MeshMaterial3d(self.vapour.clone()),
                bevy::light::NotShadowCaster,
                steam(i, 0.),
            ));
        }
    }
}

pub(crate) fn steam(i: u8, t: f32) -> Transform {
    let phase = t * 1.95 + f32::from(i) * 2.41;
    let root =
        SAUCERS[usize::from(i / 2)] + v(0.018 * phase.sin(), RIM - 0.012, 0.014 * phase.cos());
    Transform::from_translation(root)
        .with_rotation(
            Quat::from_rotation_z(0.166 * phase.cos()) * Quat::from_rotation_y(0.8 * phase.sin()),
        )
        .with_scale(v(0.86 + 0.34 * phase.cos(), 0.85 + 0.22 * phase.sin(), 1.))
}

fn key() -> Mesh {
    let mut m = Batch::enamel();
    let p = v(0.065, 0., 0.);
    m.ring(p, 0.039, 0.013, 0.012, BRONZE);
    m.ring(p + up(0.011), 0.039, 0.012, 0.003, GOLD);
    m.block(v(-0.036, 0.006, 0.), v(0.132, 0.012, 0.024), 0., GOLD);
    m.block(v(-0.039, 0.012, -0.005), v(0.122, 0.002, 0.004), 0., BRONZE);
    for (i, l) in [0.026, 0.013, 0.021].into_iter().enumerate() {
        m.block(
            v(-0.095 + i as f32 * 0.022, 0.006, 0.011 + l * 0.5),
            v(0.014, 0.012, l),
            0.,
            GOLD,
        );
    }
    m.mesh()
}

fn tray(m: &mut Batch, y: f32) {
    let p = up(y);
    m.block(p, v(0.804, 0.018, 0.536), 0., TEAL);
    for s in [-1., 1.] {
        for (dy, h, c) in [(0.012, 0.032, BLUE), (0.031, 0.006, GOLD)] {
            m.block(p + v(0.394 * s, dy, 0.), v(0.018, h, 0.536), 0., c);
            m.block(p + v(0., dy, 0.259 * s), v(0.772, h, 0.018), 0., c);
        }
    }
}

fn cup(m: &mut Batch, p: Vec3, side: f32) {
    m.drum(p, 0.113, 0.133, 0.012, 32, CREAM);
    m.ring(p + up(0.013), 0.128, 0.006, 0.002, GOLD);
    let shell = |y: f32| {
        let t = (y - 0.02) / 0.166;
        0.051 + 0.043 * (1. - (1. - t).powi(4))
    };
    m.disk(p + up(0.011), 0.052, 0.01, GLAZE);
    for k in 0..10 {
        let h = (RIM - 0.02) / 10.;
        let y = 0.02 + k as f32 * h;
        m.band(p + up(y), shell(y), shell(y + h), h, 40, GLAZE);
    }
    m.ring(p + up(RIM - 0.018), 0.09, 0.008, 0.019, GLAZE);
    m.drum(
        p + up(RIM - 0.02),
        0.087,
        0.087,
        0.009,
        40,
        OAK.tint(0x984922),
    );
    m.ring(p + up(RIM - 0.011), 0.084, 0.003, 0.001, OAK.tint(0xd08a48));
    let handle = |i: usize| {
        let a = i as f32 * PI / 16.;
        p + v(
            side * (0.087 + 0.063 * a.sin() - 0.009 * a.cos()),
            0.104 - 0.049 * a.cos(),
            0.,
        )
    };
    for i in 0..16 {
        m.beam(handle(i), handle(i + 1), 0.014, GLAZE);
    }
}

pub(crate) fn shelf() -> Mesh {
    let mut m = Batch::enamel();
    m.block(up(0.074), v(1., 0.148, 1.), 0., HONEY);
    for s in [-1., 1.] {
        m.block(v(s * 0.438, 0.399, 0.), v(0.048, 0.506, 0.622), 0., OAK);
        m.block(
            v(s * 0.438, 0.401, 0.307),
            v(0.054, 0.506, 0.024),
            0.,
            HONEY,
        );
    }
    for y in [0.194, 0.427, 0.644] {
        m.block(up(y), v(0.92, 0.052, 0.626), 0., OAK);
        m.block(v(0., y, 0.307), v(0.926, 0.036, 0.026), 0., HONEY);
    }
    m.block(v(0., 0.399, -0.315), v(0.92, 0.48, 0.025), 0., BRONZE);
    for i in 0..5 {
        tray(&mut m, 0.231 + i as f32 * 0.032);
    }
    m.block(up(0.681), v(0.972, 0.034, 0.708), 0., HONEY);
    tray(&mut m, 0.699);
    for p in SAUCERS {
        cup(&mut m, p, p.x.signum());
    }
    m.mesh()
}
