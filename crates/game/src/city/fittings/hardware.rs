//! Small shared meshes for the mechanisms a player can operate. Remember
//! the visible state with the cell, never the hidden mechanisms behind it.
use super::*;
use crate::mechanisms::Moving;
use serde::{Deserialize, Serialize};
use sim::grid::{Device, Fixture, PartKind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Detail {
    pub rails: Option<u8>,
    model: Option<Kit>,
    across: bool,
    trace: Option<Kit>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Kit {
    Door,
    Secure,
    Open,
    Trolley,
    Drum,
    OilDrum,
    Intercom,
    Switch,
    Off,
    Pull,
    Keypad,
    Hydrant,
    Drain,
    Gathered,
    Screen,
    Hoist,
    Empty,
    Hatch,
    Bridge,
    Deck,
    Trap,
    Rack,
    Occupied,
    Tickets,
    Post,
    Leaf(bool, bool),
    Fabric,
}
use Kit::*;
impl Detail {
    pub fn observe(g: &TileGrid, p: GridPos) -> Self {
        if !g.fitted() {
            return Self::default();
        }
        let rails = (p.z > 0).then(|| tiles::edges(p, |q| g.rail_hp(p, q) == 0));
        let mut across = false;
        let model = match g.device(p) {
            Some(Device::Door | Device::Locked) => {
                across = sim::grid::neighbours_on_level(p)
                    .any(|q| q.y == p.y && sim::path::is_standable(g, q));
                Some(if g.get(p).is_some_and(|s| s.kind == PartKind::Floor) {
                    Open
                } else if g.walk_door(p) {
                    Door
                } else {
                    Secure
                })
            }
            Some(Device::Barrel) => {
                let oil = g
                    .get(p)
                    .and_then(|part| part.embedded)
                    .is_some_and(|e| e.system == sim::grid::EmbeddedSystem::OilBarrel);
                Some(if oil { OilDrum } else { Drum })
            }
            Some(Device::Sprinkler(q)) => Some(if g.sprinkler_ready(q) { Pull } else { Off }),
            Some(Device::Cart) => Some(Trolley),
            Some(Device::Address) => Some(Intercom),
            Some(Device::Shutoff(line)) => Some(if g.switched(line) { Off } else { Switch }),
            Some(Device::Keypad(_)) => Some(Keypad),
            Some(Device::Hydrant) => Some(Hydrant),
            Some(Device::Drain) => Some(Drain),
            Some(Device::Curtain) => Some(if g.screened(p) { Screen } else { Gathered }),
            Some(Device::Load(_)) => Some(if g.switched(p) { Empty } else { Hoist }),
            Some(Device::Hatch(_)) => Some(Hatch),
            Some(Device::Bridge(_)) => Some(Bridge),
            Some(Device::Shelf(_)) => Some(Rack),
            None if p.z > 0 => g.fixtures().iter().find_map(|&(_, f)| match f {
                Fixture::Device(Device::Bridge(q)) if p == q => Some(Deck),
                Fixture::Device(Device::Hatch(q)) if p == q => Some(Trap),
                _ => None,
            }),
            None => None,
        };
        Self {
            rails,
            model,
            across,
            trace: None,
        }
    }
    pub fn story(&mut self, site: Location, pos: GridPos, fit: Fitting) {
        if self.model.is_some() {
            return;
        }
        self.trace = match fit {
            Fitting::Furniture(Ward) if (pos.x + pos.y * 3).is_multiple_of(7) => Some(Occupied),
            Fitting::Furniture(Files)
                if site.area() == Area::Concourse && pos == site.reception() =>
            {
                Some(Tickets)
            }
            Fitting::Furniture(Ledger)
                if site.area() == Area::Archives && pos == site.reception() =>
            {
                Some(Post)
            }
            _ => None,
        }
    }
    pub(crate) fn open(self) -> Option<bool> {
        match self.model? {
            Open | Gathered => Some(true),
            Door | Secure | Screen => Some(false),
            _ => None,
        }
    }
    /// The same door standing open. Play can open any door that starts shut.
    #[cfg(test)]
    pub(super) fn opened(self) -> Option<Self> {
        matches!(self.model, Some(Door | Secure)).then_some(Self {
            model: Some(Open),
            ..self
        })
    }
    pub(crate) fn rack(self) -> bool {
        self.model == Some(Rack)
    }
    pub fn replaces(self) -> bool {
        matches!(
            self.model,
            Some(Door | Secure | Trolley | Drum | OilDrum | Hoist | Empty | Rack)
        )
    }
}
pub(super) struct Hardware(BTreeMap<Kit, Handle<Mesh>>);
impl Hardware {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self(
            [
                Door,
                Secure,
                Trolley,
                Drum,
                OilDrum,
                Intercom,
                Switch,
                Pull,
                Off,
                Keypad,
                Hydrant,
                Drain,
                Screen,
                Hoist,
                Empty,
                Hatch,
                Bridge,
                Deck,
                Trap,
                Rack,
                Occupied,
                Tickets,
                Post,
                Fabric,
                Leaf(false, false),
                Leaf(false, true),
                Leaf(true, false),
                Leaf(true, true),
            ]
            .into_iter()
            .map(|k| (k, meshes.add(make(k))))
            .collect(),
        )
    }
    pub fn install(&self, e: &mut EntityCommands, d: Detail, finish: Handle<StandardMaterial>) {
        if let Some(k) = d.model.or(d.trace) {
            let yaw = if d.across {
                std::f32::consts::FRAC_PI_2
            } else {
                0.
            };
            let rotation = Quat::from_rotation_y(yaw);
            let mut mount = |kit: Kit, motion: Option<Moving>| {
                let pose = motion.map_or(Transform::from_rotation(rotation), |part| {
                    part.pose(
                        rotation,
                        if d.open() == Some(true) { 1. } else { 0. },
                        Vec3::ZERO,
                    )
                });
                let mut commands = e.commands();
                let mut child = commands.spawn((
                    Mesh3d(self.0[&kit].clone()),
                    MeshMaterial3d(finish.clone()),
                    pose,
                ));
                if let Some(part) = motion {
                    child.insert(part);
                }
                let id = child.id();
                e.add_child(id);
            };
            // Changing the pose of the leaves or fabric keeps the same frame.
            let frame = match k {
                Open => Door,
                Gathered => Screen,
                _ => k,
            };
            mount(frame, (k == Rack).then_some(Moving::Shelf));
            match k {
                Door | Secure | Open => {
                    for right in [false, true] {
                        mount(
                            Leaf(k == Secure, right),
                            Some(Moving::Leaf(if right { 1. } else { -1. })),
                        );
                    }
                }
                Screen | Gathered => mount(Fabric, Some(Moving::Fabric)),
                _ => {}
            }
        }
    }
}
fn make(k: Kit) -> Mesh {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    match k {
        Occupied => {
            m.block(v(-0.22, 0.76, -0.42), v(0.041, 0.63, 0.04), 0., BRASS);
            m.block(v(-0.22, 1.09, -0.42), v(0.36, 0.14, 0.07), 0., NAVY);
            m.block(v(-0.22, 1.09, -0.42), v(0.29, 0.078, 0.081), 0., LIGHT);
            m.disk(v(-0.22, 1.16, -0.42), 0.067, 0.042, LIGHT);
        }
        Tickets => {
            for x in [-0.26, 0., 0.26] {
                let p = v(x, work::TOP + 0.018, 0.36);
                m.block(p, v(0.221, 0.035, 0.158), 0., IVORY);
                for (n, c) in "38".chars().enumerate() {
                    for i in 0..15 {
                        if surround::glyph(c) & (1 << (14 - i)) != 0 {
                            m.block(
                                p + v(
                                    ((n * 4 + i % 3) as f32 - 3.) * 0.023,
                                    0.021,
                                    (i / 3) as f32 * 0.023 - 0.046,
                                ),
                                v(0.021, 0.008, 0.021),
                                0.,
                                NAVY,
                            );
                        }
                    }
                }
            }
        }
        Post => {
            for i in 0..3 {
                let p = v(
                    -0.15 + 0.07 * i as f32,
                    work::CABINET + 0.01 + i as f32 * 0.025,
                    -0.185,
                );
                m.block(p, v(0.39, 0.022, 0.19), 0.16 * i as f32, IVORY);
                m.disk(p + v(0.09, 0.013, 0.), 0.042, 0.02, RED);
            }
        }
        Door | Secure | Open => {
            for x in [-0.44, 0.44] {
                m.block(v(x, 0.72, 0.), v(0.11, 1.12, 0.27), 0., IVORY);
            }
            m.block(up(1.29), v(1., 0.09, 0.28), 0., BRASS);
            m.block(
                up(1.28),
                v(0.32, 0.044, 0.29),
                0.,
                if k == Secure { RED } else { LIGHT },
            );
        }
        Leaf(secure, right) => {
            let x = if right { 0.195 } else { -0.195 };
            m.block(v(x, 0.7, 0.), v(0.38, 1.11, 0.14), 0., NAVY);
            m.block(
                v(x, 0.92, 0.),
                v(0.26, 0.32, 0.16),
                0.,
                if secure { RED } else { COPPER },
            );
            m.block(v(x * 0.4, 0.57, 0.), v(0.036, 0.2, 0.23), 0., BRASS);
        }
        Rack | Trolley => {
            for x in [-0.36, 0.36] {
                for z in [-0.22, 0.22] {
                    m.disk(v(x, 0.16, z), 0.055, 0.09, NAVY);
                    let h = if k == Rack { 0.84 } else { 0.39 };
                    m.block(v(x, 0.23 + h * 0.5, z), v(0.04, h, 0.04), 0., BRASS);
                }
            }
            for i in 0..if k == Rack { 4 } else { 2 } {
                let y = 0.26 + i as f32 * 0.26;
                m.block(
                    up(y),
                    v(0.83, 0.049, 0.55),
                    0.,
                    if k == Rack { OAK } else { NAVY },
                );
                for j in 0..if k == Rack { 6 } else { 2 } {
                    let x = if k == Rack {
                        -0.28 + j as f32 * 0.103
                    } else {
                        -0.18 + j as f32 * 0.34
                    };
                    let w = if k == Rack { 0.09 } else { 0.29 };
                    m.block(
                        v(x, y + 0.12, 0.),
                        v(w, 0.19, 0.37),
                        0.,
                        [COPPER, IVORY, RED][(i + j) % 3],
                    );
                    m.block(v(x, y + 0.14, 0.), v(w * 0.7, 0.04, 0.38), 0., BRASS);
                }
            }
        }
        Drum | OilDrum | Hydrant => {
            let (p, r, h) = if k != Hydrant {
                (up(0.16), 0.3, 0.58)
            } else {
                (v(-0.33, 0.16, -0.3), 0.105, 0.41)
            };
            m.disk(p, r, h, if k == OilDrum { SHADE } else { RED });
            for y in [0.04, h * 0.5, h - 0.04] {
                m.disk(p + up(y), r + 0.012, 0.024, BRASS);
            }
            m.disk(p + up(h), r * 0.44, 0.04, NAVY);
            if k == Hydrant {
                m.block(p + up(0.28), v(0.31, 0.09, 0.09), 0., IVORY);
            }
        }
        Trap | Drain | Deck => {
            let w = if k == Drain { 0.45 } else { 0.93 };
            m.block(up(0.18), v(w, 0.018, w), 0., NAVY);
            for i in -3..=3 {
                m.block(
                    v(w * i as f32 * 0.13, 0.194, 0.),
                    v(w * 0.08, 0.014, w * 0.9),
                    0.,
                    if k == Deck { COPPER } else { BRASS },
                );
            }
            if k == Trap {
                m.ring(up(0.203), 0.28, 0.032, 0.01, IVORY);
            }
        }
        Screen | Gathered => {
            m.block(v(0., 1.2, -0.39), v(0.99, 0.045, 0.04), 0., BRASS);
            for x in [-0.45, 0.45] {
                m.block(v(x, 0.68, -0.39), v(0.034, 1.04, 0.04), 0., IVORY);
            }
        }
        Fabric => {
            for i in 0..12 {
                let p = v(-0.43 + i as f32 * 0.078, 0.73, -0.39);
                let yaw = if i % 2 == 0 { 0.39 } else { -0.39 };
                m.block(p, v(0.09, 0.9, 0.025), yaw, COPPER);
                m.block(p + up(0.32), v(0.09, 0.055, 0.032), yaw, IVORY);
            }
        }
        Hoist | Empty => {
            m.block(up(0.75), v(0.15, 1.19, 0.21), 0., NAVY);
            m.block(up(1.35), v(0.87, 0.1, 0.18), 0., BRASS);
            m.block(up(0.4), v(0.5, 0.48, 0.51), 0., COPPER);
            if k == Hoist {
                for x in [-0.31, 0.31] {
                    m.beam(v(x, 1.34, 0.), v(x, 1.06, 0.), 0.025, BRASS);
                }
                m.block(up(0.93), v(0.76, 0.25, 0.54), 0., OAK);
                for x in [-0.29, 0.29] {
                    m.block(v(x, 0.93, 0.), v(0.06, 0.26, 0.56), 0., BRASS);
                }
            }
        }
        Intercom | Switch | Off | Pull | Keypad | Hatch | Bridge => {
            let p = v(-0.32, 0., -0.33);
            m.disk(p + up(0.15), 0.145, 0.06, BRASS);
            m.block(p + up(0.42), v(0.068, 0.51, 0.074), 0., NAVY);
            let paint = match k {
                Off | Pull => RED,
                Switch => BRASS,
                Keypad => work::PLUM,
                Bridge => COPPER,
                Hatch => work::OCHRE,
                _ => IVORY,
            };
            m.block(p + up(0.7), v(0.26, 0.27, 0.15), 0., paint);
            m.block(
                p + up(0.73),
                v(0.19, 0.09, 0.16),
                0.,
                if k == Off { NAVY } else { LIGHT },
            );
            if k == Intercom {
                for y in [0.88, 0.94, 1.] {
                    m.disk(p + up(y), 0.134, 0.04, NAVY);
                }
                m.disk(p + up(1.04), 0.154, 0.044, COPPER);
            } else if matches!(k, Switch | Off) {
                m.ring(p + up(0.87), 0.12, 0.03, 0.03, paint);
            }
        }
    }
    m.mesh()
}
