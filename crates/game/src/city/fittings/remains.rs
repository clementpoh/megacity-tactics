//! The original plan identifies a ruined cell even on reload or rediscovery.
//! Keep the centre open for the walking surface and the movement overlay.
use super::*;
use crate::{
    models::scenery::{Scenery, Utility},
    visual::{Model, Visual},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Ruin {
    SeatFrame,
    Boards,
    Pane,
    Casing,
    Soot,
}

impl Ruin {
    fn of(visual: Visual) -> Option<Self> {
        match visual.model {
            Model::Scene(Scenery::Utility(Utility::Power | Utility::Gas | Utility::Oil)) => {
                Some(Self::Soot)
            }
            Model::Scene(Scenery::Utility(Utility::Water | Utility::Foam)) => None,
            Model::Built(Fitting::Furniture(Sofa | Seat)) => Some(Self::SeatFrame),
            _ if visual.pane_depth().is_some() => Some(Self::Pane),
            Model::Built(Fitting::Furniture(_) | Fitting::Desk(_)) => match visual.surface().debris
            {
                Debris::Metal => Some(Self::Casing),
                Debris::Timber | Debris::Produce => Some(Self::Boards),
                _ => None,
            },
            _ => None,
        }
    }
    fn mesh(self) -> Mesh {
        let mut m = Batch::enamel();
        let v = Vec3::new;
        match self {
            Self::SeatFrame | Self::Boards => {
                for sign in [-1., 1.] {
                    m.beam(
                        v(sign * 0.34, 0.18, -0.41),
                        v(sign * 0.4, 0.24, 0.31),
                        0.073,
                        OAK,
                    );
                }
                m.beam(v(-0.41, 0.27, -0.34), v(0.24, 0.18, -0.31), 0.095, OAK);
                if self == Self::SeatFrame {
                    m.block(v(-0.13, 0.26, 0.315), v(0.44, 0.086, 0.23), 0.28, COPPER);
                    m.beam(v(0.29, 0.21, 0.32), v(0.38, 0.42, 0.26), 0.076, OAK);
                } else {
                    m.block(v(0.016, 0.245, 0.33), v(0.67, 0.047, 0.11), -0.13, SHADE);
                }
            }
            Self::Pane => {
                m.block(v(0., 0.207, -0.405), v(0.96, 0.06, 0.082), 0., IVORY);
                for i in 0..6 {
                    let x = -0.44 + i as f32 * 0.145;
                    let a = v(x, 0.233, -0.405);
                    let b = a + Vec3::X * 0.14;
                    let tip = a + v(0.04, 0.05 + ((i * 7) % 5) as f32 * 0.043, 0.018);
                    m.quad([a, b, tip, tip], GLASS.tint(0x8cd3d4));
                    m.quad([b, a, tip, tip], GLASS);
                    m.beam(a, tip, 0.012, IVORY);
                }
            }
            Self::Casing => {
                for sign in [-1., 1.] {
                    let p = v(0., 0.206, sign * 0.32);
                    m.block(p, v(0.59, 0.049, 0.18), sign * 0.23, NAVY);
                    for x in [-0.18, -0.06, 0.06, 0.18] {
                        m.block(
                            p + tangent(sign * 0.23) * x + up(0.032),
                            v(0.04, 0.021, 0.14),
                            sign * 0.23,
                            BRASS,
                        );
                    }
                }
                m.beam(v(-0.33, 0.21, 0.29), v(-0.4, 0.34, -0.21), 0.08, COPPER);
            }
            Self::Soot => {
                let char = NAVY.tint(0x372725);
                m.disk(up(0.139), 0.329, 0.014, char);
                for i in 0..11 {
                    let yaw = i as f32 * 2.4;
                    let length = 0.14 + 0.037 * (i % 4) as f32;
                    m.block(
                        radial(yaw) * 0.32 + up(0.144 + i as f32 * 0.0004),
                        v(0.048, 0.006, length),
                        yaw,
                        char,
                    );
                }
            }
        }
        m.mesh()
    }
}

pub(super) struct Remains(BTreeMap<Ruin, Handle<Mesh>>);
impl Remains {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        use Ruin::*;
        Self(
            [SeatFrame, Boards, Pane, Casing, Soot]
                .into_iter()
                .map(|r| (r, meshes.add(r.mesh())))
                .collect(),
        )
    }
}

impl Fittings {
    pub(crate) fn ruins(&self, entity: &mut EntityCommands, original: Visual, rotation: Quat) {
        let Some(kind) = Ruin::of(original) else {
            return;
        };
        let name = match kind {
            Ruin::Soot => "Scorch mark",
            Ruin::Pane => "Jagged glass",
            Ruin::SeatFrame => "Broken seat",
            Ruin::Boards => "Split boards",
            Ruin::Casing => "Bent casing",
        };
        entity.with_child((
            Name::new(name),
            Mesh3d(self.remains.0[&kind].clone()),
            MeshMaterial3d(self.worn.clone()),
            Transform::from_rotation(rotation.inverse() * original.rotation),
        ));
    }
}
