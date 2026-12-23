//! Orchard Row has two kinds of scenery. Fittings are children of a cell,
//! so fog, cutaways and destruction own them. The tram and outer arcade
//! are beyond the map, with no collision, path or sight implications.
use super::*;
use crate::{
    view::Storey,
    visual::{Model, Visual},
};
use sim::{
    grid::PartKind,
    orchard::{self as plan, Fitting as Object},
};
use std::f32::consts::{PI, TAU};
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const BRONZE: Paint = OAK.tint(0x86502b);
const REED: Paint = COPPER.tint(0x23614e);
const TRAM: Paint = GLASS.tint(0x227f80);
const ORANGE: Paint = SUN.tint(0xff790b);
const IRON: Paint = NAVY.tint(0x323936);

fn shoes(p: GridPos) -> bool {
    p.z == 0 && p.y == 12 && (6..=10).contains(&p.x)
}

pub(super) fn inspect(p: GridPos) -> Option<&'static str> {
    match plan::fitting(p) {
        Some(Object::Register) => {
            Some("Public log · All five workers signed out at 06:42, to the second.")
        }
        Some(Object::Radio) => {
            Some("Duty radio · The same cough plays twice. Then a different voice answers.")
        }
        Some(Object::Trolley) => {
            Some("Founding Day · The porter has brought out the first orange tree.")
        }
        Some(Object::Valve) => Some("Steam control · Screen the water from the queue above."),
        _ if shoes(p) => Some("Five pairs of work shoes. All dry."),
        _ if p.x == plan::LIFT.x && p.y == plan::LIFT.y => Some(
            "Inspection lift · The crew signed out the key. It was back on its hook this morning.",
        ),
        _ => None,
    }
}

pub(crate) fn visual(g: &TileGrid, p: GridPos, storey: Storey) -> Visual {
    let fit = if g.permanent_pool(p) {
        Fitting::Basin(tiles::edges(p, |q| g.permanent_pool(q)))
    } else if g.get(p).is_some_and(|part| part.kind == PartKind::Stairs) {
        Fitting::Foot
    } else if p.z == 1 && plan::STAIRS.contains(&GridPos { z: 0, ..p }) {
        Fitting::Landing
    } else if p.x == plan::LIFT.x && p.y == plan::LIFT.y {
        // The map decides whether the lift is a platform or a closed shaft.
        // Only the shaft may be drawn with sides.
        Fitting::Furniture(if plan::shuttered(g) { Shutter } else { LiftPad })
    } else {
        match plan::fitting(p) {
            Some(Object::Tree) => Fitting::Furniture(Citrus),
            Some(Object::Trolley) => Fitting::Furniture(CitrusCart),
            Some(Object::Radio) => Fitting::Furniture(DutyDesk),
            Some(Object::Pier) => Fitting::Furniture(Column),
            Some(Object::Stall) => Fitting::Furniture(Stall),
            Some(Object::Register) => Fitting::Furniture(Ledger),
            Some(Object::Pump) => Fitting::Furniture(Machine),
            Some(Object::Valve) => Fitting::Furniture(Console),
            _ => Fitting::OrchardFloor,
        }
    };
    Visual {
        model: Model::Built(fit),
        detail: default(),
        rotation: if fit == Fitting::Foot {
            Quat::from_rotation_y(storey.stair_rotation())
        } else {
            Quat::IDENTITY
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Trim {
    Car,
    Shaft,
    Pair,
    Screen,
    Pipe,
    Exit,
    Orange,
    KeyRack,
    Stripe,
    Arrival,
    Steps,
}

#[derive(Default)]
pub(crate) struct Kit {
    trim: BTreeMap<Trim, Handle<Mesh>>,
    mist: Option<Handle<Mesh>>,
}

impl Kit {
    pub(crate) fn install(
        &mut self,
        e: &mut EntityCommands,
        assets: &Fittings,
        meshes: &mut Assets<Mesh>,
        p: GridPos,
        fit: Fitting,
        detail: Detail,
    ) {
        use Trim::*;
        let piece = match plan::fitting(p) {
            Some(Object::Radio) => KeyRack,
            Some(Object::Pump) => Pipe,
            _ if fit == Fitting::Furniture(LiftPad) => Car,
            _ if fit == Fitting::Furniture(Shutter) => Shaft,
            _ if fit == Fitting::Landing => Steps,
            _ if p.z == 1 && p.y == 0 => Stripe,
            _ if p.z == 1 && p.y == 4 && (8..=11).contains(&p.x) => Arrival,
            _ if shoes(p) => Pair,
            _ if plan::grille(p) && detail.rails.is_some_and(|mask| mask & 1 != 0) => Screen,
            _ if plan::EXITS.contains(&p) => Exit,
            _ if p == (GridPos { x: 7, y: 10, z: 0 }) => Orange,
            _ => return,
        };
        let mesh = self.trim.entry(piece).or_insert_with(|| {
            let mut m = Batch::enamel();
            match piece {
                Car => lift(&mut m),
                Shaft => {
                    lift(&mut m);
                    shutters(&mut m);
                }
                KeyRack => {
                    m.block(v(0., 1.04, -0.295), v(0.83, 0.29, 0.05), 0., OAK);
                    for x in [-0.36, 0.36] {
                        m.disk(v(x, 0.68, -0.295), 0.018, 0.4, BRONZE);
                    }
                    for i in -2..=2 {
                        m.disk(v(i as f32 * 0.15, 1.018, -0.241), 0.022, 0.056, BRASS);
                    }
                    m.block(v(0.15, 0.937, -0.217), v(0.027, 0.177, 0.02), 0., BRASS);
                    m.block(v(0.17, 0.874, -0.217), v(0.06, 0.034, 0.02), 0., BRASS);
                }
                Steps => {
                    for x in [-0.415, 0.415] {
                        m.disk(v(x, 0.18, -0.406), 0.039, 0.71, BRONZE);
                        m.disk(v(x, 0.88, -0.406), 0.068, 0.132, LIGHT);
                        m.disk(v(x, 1.012, -0.406), 0.075, 0.03, BRONZE);
                    }
                }
                Stripe | Arrival => {
                    let z = if piece == Stripe { -0.33 } else { 0.43 };
                    m.block(
                        v(0., 0.168, z),
                        v(1., 0.006, 0.085),
                        0.,
                        if piece == Stripe { BRASS } else { REED },
                    );
                    for j in -2..=2 {
                        m.block(
                            v(j as f32 * 0.2, 0.17, z),
                            v(0.06, 0.006, 0.06),
                            PI / 4.,
                            IVORY,
                        );
                    }
                }
                Pair => {
                    for x in [-0.095, 0.095] {
                        let a = v(x, 0.166, 0.);
                        m.block(a + up(0.013), v(0.15, 0.03, 0.31), 0., IRON);
                        m.block(a + up(0.053), v(0.144, 0.065, 0.294), 0., BRONZE);
                        m.disk(a + v(0., 0.08, 0.079), 0.074, 0.077, OAK);
                        m.disk(a + v(0., 0.157, 0.079), 0.054, 0.003, IRON);
                        for z in [-0.064, -0.028, 0.] {
                            m.block(a + v(0., 0.088, z), v(0.079, 0.01, 0.01), 0., SHADE);
                        }
                    }
                }
                Screen => {
                    for i in -4..=4 {
                        m.block(
                            v(i as f32 * 0.11, 0.309, 0.469),
                            v(0.023, 0.24, 0.026),
                            0.,
                            BRASS,
                        );
                    }
                }
                Pipe => {
                    m.disk(v(0.32, 0.19, -0.28), 0.12, 1.09, IRON);
                    for h in [0.69, 0.99, 1.24] {
                        m.disk(v(0.32, h, -0.28), 0.15, 0.06, BRONZE);
                    }
                    m.beam(v(0.32, 1.27, -0.28), v(0.32, 1.27, 0.45), 0.19, COPPER);
                    m.disk(v(0.32, 1.23, 0.41), 0.115, 0.16, BRONZE);
                }
                Exit => {
                    for dx in [-0.3, 0., 0.3] {
                        m.block(v(dx, 0.17, 0.), v(0.22, 0.018, 0.8), 0., BRASS);
                    }
                }
                Orange => fruit(&mut m, up(basins::WATERLINE + 0.019), 0.065),
            }
            meshes.add(m.mesh())
        });
        e.with_child((Mesh3d(mesh.clone()), MeshMaterial3d(assets.finish.clone())));
        if matches!(piece, Car | Shaft | KeyRack | Pipe | Steps) {
            e.with_child((
                PointLight {
                    color: color(0xffc16a),
                    intensity: if p.z == 0 { 35000. } else { 8200. },
                    range: 3.8,
                    radius: 0.22,
                    ..default()
                },
                Transform::from_xyz(0., 1.38, 0.52),
            ));
        }
    }
}

// Four corner posts carry the lintel. The platform is open on every side, as it
// is on the map. The amber fan faces the queue.
fn lift(m: &mut Batch) {
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let post = v(x * 0.445, 0.18, z * 0.38 - 0.045);
        m.disk(post, 0.04, 1.46, BRONZE);
        m.disk(post, 0.06, 0.07, BRASS);
    }
    m.block(v(0., 1.46, 0.265), v(0.78, 0.36, 0.13), 0., REED);
    for y in [1.25, 1.63] {
        m.block(v(0., y, -0.047), v(1., 0.059, 0.83), 0., BRONZE);
    }
    for s in [-1., 0., 1.] {
        let a = v(s * 0.054, 1.31, 0.368);
        let b = v(s * 0.186, 1.59 - 0.04 * s.abs(), 0.368);
        m.beam(a, b, 0.091, BRONZE);
        m.beam(
            a + Vec3::Z * 0.026,
            b + Vec3::Z * 0.026,
            0.066,
            LIGHT.tint(0xffeb95),
        );
    }
    m.block(v(0., 1.671, -0.047), v(0.9, 0.055, 0.74), 0., COPPER);
    m.ring(v(0., 1.706, -0.047), 0.255, 0.034, 0.02, BRASS);
}

// Out of service. Ribbed jade shutters fill all four sides of the frame.
fn shutters(m: &mut Batch) {
    for s in [-1., 1.] {
        let x = s * 0.43;
        // Cover the plain frame of the shutter model underneath.
        m.block(v(x, 0.91, -0.02), v(0.15, 1.44, 0.74), 0., REED);
        for j in 0..7 {
            m.disk(
                v(x + s * 0.07, 0.19, -0.32 + j as f32 * 0.098),
                0.014,
                1.42,
                COPPER,
            );
        }
        // Closed doors at the front, with a brass seam between the leaves.
        m.block(v(s * 0.187, 0.73, 0.3), v(0.36, 1.1, 0.07), 0., REED);
        m.block(v(s * 0.187, 0.78, 0.34), v(0.23, 0.72, 0.018), 0., COPPER);
    }
    m.block(v(0., 0.73, 0.32), v(0.022, 1.1, 0.07), 0., BRASS);
    m.block(v(0., 0.89, -0.425), v(0.82, 1.4, 0.055), 0., BRONZE);
    for i in -6..=6 {
        m.block(
            v(i as f32 * 0.053, 0.86, -0.459),
            v(0.012, 1.34, 0.022),
            0.,
            BRASS,
        );
    }
}

fn fruit(m: &mut Batch, p: Vec3, r: f32) {
    m.band(p - up(r), r * 0.37, r, r, 8, ORANGE);
    m.drum(p, r, r * 0.45, r, 8, SUN.tint(0xff9e15));
    m.block(p + up(r), v(r, 0.018, r * 0.52), 0.5, JADE);
}

// A deep green crown, so the oranges stand out.
const GROVE: usize = 1;

pub(super) fn citrus(m: &mut Batch, trolley: bool) {
    let h = if trolley { 0.87 } else { 1.22 };
    m.drum(up(0.21), 0.249, 0.3, 0.31, 12, OAK);
    for y in [0.24, 0.47] {
        m.disk(up(y), if y < 0.3 { 0.27 } else { 0.31 }, 0.037, BRONZE);
    }
    m.disk(up(0.518), 0.29, 0.018, IRON);
    m.tree(up(0.528), h, GROVE);
    // Hang the fruit on the outside of each clump, among its leaves.
    for (j, (mid, r)) in Batch::crown(h, GROVE).into_iter().enumerate() {
        let outward = mid.x.atan2(mid.z);
        for i in 0..4 {
            let a = if j == 0 {
                i as f32 * TAU / 4. + 0.4
            } else {
                outward + (i as f32 - 1.5) * 0.72
            };
            let y = [0.12, -0.3, 0.34, -0.12][(i + j) % 4];
            let p = up(0.528) + mid + radial(a) * r * 0.99 + up(r * y);
            fruit(m, p, 0.056);
        }
    }
    if trolley {
        m.block(up(0.211), v(0.62, 0.04, 0.67), 0., IRON);
        for x in [-0.26, 0.26] {
            m.beam(v(x, 0.215, -0.29), v(x, 0.86, -0.47), 0.04, BRONZE);
            m.block(v(x, 0.244, -0.31), v(0.07, 0.154, 0.154), 0., IRON);
        }
        m.block(v(0., 0.86, -0.47), v(0.56, 0.045, 0.045), 0., OAK);
    }
}

pub(super) fn radio(m: &mut Batch) {
    m.block(up(0.39), v(0.9, 0.45, 0.61), 0., OAK);
    m.block(up(0.64), v(0.97, 0.06, 0.67), 0., SHADE);
    m.block(v(-0.14, 0.82, 0.), v(0.48, 0.3, 0.23), 0., BRONZE);
    for y in [0.77, 0.815, 0.86, 0.905] {
        m.block(v(-0.2, y, 0.12), v(0.26, 0.022, 0.02), 0., IRON);
    }
    m.block(v(0.027, 0.866, 0.12), v(0.098, 0.088, 0.03), 0., SUN);
    m.beam(v(-0.27, 0.96, 0.), v(-0.44, 1.29, 0.), 0.018, IRON);
    m.disk(v(0.28, 0.67, 0.1), 0.083, 0.132, IVORY);
    m.disk(v(0.28, 0.802, 0.1), 0.073, 0.005, OAK);
}

mod surround;
pub(crate) use surround::backdrop;

// The same small feathered mesh serves every wisp. Particle positions
// stay in cell space so visibility and lifetime follow the observed cloud.
#[derive(Component)]
pub(crate) struct Wisp(f32);
impl Kit {
    pub(crate) fn steam(
        &mut self,
        entity: &mut EntityCommands,
        meshes: &mut Assets<Mesh>,
        material: &Handle<StandardMaterial>,
        p: GridPos,
    ) {
        let mesh = self.mist.get_or_insert_with(|| {
            let mut mesh = Plane3d::default()
                .mesh()
                .size(1., 1.)
                .subdivisions(12)
                .build();
            let vertices = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .expect("plane has positions");
            let colors = vertices
                .iter()
                .map(|[x, _, z]| {
                    let opacity = (1. - 4. * (x * x + z * z)).max(0.).powi(2);
                    [0.89, 0.95, 1., opacity * 0.73]
                })
                .collect::<Vec<_>>();
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
            meshes.add(mesh)
        });
        for i in 0..10 {
            entity.with_child((
                Wisp(f32::from(p.x) * 1.43 + i as f32 * 0.71),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                bevy::light::NotShadowCaster,
            ));
        }
    }
}
pub(crate) fn drift(
    time: Res<Time>,
    rig: Res<crate::camera::CameraRig>,
    mut clouds: Query<(&Wisp, &mut Transform)>,
) {
    let rotation = rig.transform((0., 0.)).rotation * Quat::from_rotation_x(PI / 2.);
    for (w, mut t) in &mut clouds {
        let age = (time.elapsed_secs() * 0.34 + w.0).fract();
        let angle = w.0 * 7.9 + age * 1.57;
        t.translation = v(angle.sin() * 0.34, age * 1.13 - 0.46, angle.cos() * 0.26);
        t.rotation = rotation;
        t.scale = Vec3::splat((PI * age).sin() * (1.15 + 0.4 * age));
    }
}
