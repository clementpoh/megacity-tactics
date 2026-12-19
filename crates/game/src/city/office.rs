//! A section through the founding office. The archive stays behind the old seal.
use super::{CityLayer, geometry::*, texture::Finish};
use bevy::prelude::*;
use sim::headquarters::{Room, RoomStatus};

const CENTRE: Vec3 = Vec3::new(0., 0., -185.);
const IRON: Paint = BRASS.tint(0x343c42);
const OAK: Paint = SHADE.tint(0x99532e);
const TEAL: Paint = COPPER.tint(0x286259);
const PLASTER: Paint = STONE.tint(0xceb998);

#[derive(Component)]
pub(super) struct Shutter(Room);
#[derive(Component)]
pub(super) struct Contents(Room);

pub(super) fn camera(size: Vec2) -> Transform {
    let panel = (size.x * 0.31).clamp(265., 372.) + 24.;
    let distance = (16.4 * size.y / (size.x - panel).max(1.)).max(13.6);
    let focus = CENTRE + Vec3::new(-panel * distance * 0.415 / size.y.max(1.), 0., 0.);
    Transform::from_translation(focus + Vec3::new(0., 0.128, 1.) * distance)
        .looking_at(focus, Vec3::Y)
}
pub(super) fn update(
    city: Res<CityLayer>,
    mut doors: Query<(&Shutter, &mut Visibility)>,
    mut rooms: Query<(&Contents, &mut Visibility), Without<Shutter>>,
) {
    if !city.is_changed() {
        return;
    }
    let open = |room| {
        city.campaign
            .headquarters()
            .status(room, city.campaign.day())
            == RoomStatus::Open
    };
    for (door, mut visible) in &mut doors {
        *visible = if open(door.0) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (room, mut visible) in &mut rooms {
        *visible = if open(room.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub(super) fn build(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    mut material: impl FnMut(Finish) -> Handle<StandardMaterial>,
) {
    let v = Vec3::new;
    let mut structure = Batch::default();
    structure.block(v(0., 0., -2.06), v(42., 30., 0.8), 0., IRON);
    for (i, room) in [None, None]
        .into_iter()
        .chain(Room::ALL.map(Some))
        .enumerate()
    {
        let p = v(
            if i % 2 == 0 { -2.81 } else { 2.81 },
            1.5 - 3. * (i / 2) as f32,
            0.,
        );
        let m = &mut structure;
        m.block(p + up(1.5) - Vec3::Z * 1.49, v(5.61, 3., 0.3), 0., PLASTER);
        m.block(p, v(5.63, 0.27, 3.2), 0., SHADE);
        m.block(p + v(0., 0., 1.62), v(5.62, 0.11, 0.13), 0., BRASS);
        m.block(p + up(3.), v(5.64, 0.3, 3.2), 0., IRON);
        for s in [-1., 1.] {
            let side = p + Vec3::X * 2.65 * s;
            m.block(side + up(1.50), v(0.28, 3., 3.24), 0., PLASTER);
            for h in [0.2, 2.66] {
                m.block(side + up(h), v(0.42, 0.21, 3.35), 0., SHADE);
            }
            m.beam(
                side + v(0., 2.1, 1.46),
                side + v(-s * 0.86, 2.87, 1.46),
                0.23,
                PLASTER,
            );
            for j in 0..3 {
                m.block(
                    p + v(2.26 * s, 1.46, -1.06 + j as f32 * 0.21),
                    v(0.115, 2.8, 0.115),
                    0.,
                    BRASS,
                );
            }
        }
        for j in -2..=2 {
            let x = j as f32 * 0.92;
            m.block(p + v(x, 2.47, -1.27), v(0.83, 0.38, 0.12), 0., TEAL);
            m.block(p + v(x, 2.47, -1.18), v(0.035, 0.38, 0.05), 0., BRASS);
        }
        m.block(p + up(2.72), v(2.43, 0.12, 0.47), 0., IRON);
        m.block(p + up(2.64), v(2.16, 0.05, 0.34), 0., LIGHT);
        commands.spawn((
            ChildOf(root),
            Transform::from_translation(CENTRE + p + v(0., 2.4, 0.64)),
            PointLight {
                intensity: 64000.,
                range: 4.2,
                color: Color::srgb(1., 0.74, 0.42),
                ..default()
            },
        ));
        if i == 0 {
            // Dispatch counter, pigeonholes and green-shaded desk lamps.
            for j in 0..7 {
                for k in 0..4 {
                    let drawer = p + v(j as f32 * 0.54 - 1.62, 0.39 + k as f32 * 0.44, -0.94);
                    m.block(drawer, v(0.52, 0.42, 0.58), 0., OAK);
                    m.block(drawer + Vec3::Z * 0.3, v(0.21, 0.065, 0.046), 0., BRASS);
                }
            }
            m.block(p + v(0., 0.51, 0.62), v(3.84, 0.77, 0.8), 0., TEAL);
            m.block(p + v(0., 0.93, 0.62), v(4., 0.093, 0.92), 0., OAK);
            for x in [-1.37, 1.37] {
                let foot = p + v(x, 0.97, 0.6);
                m.disk(foot, 0.034, 0.38, BRASS);
                m.drum(foot + up(0.38), 0.24, 0.14, 0.15, 12, JADE);
                m.block(
                    foot + v(-0.42, 0.039, 0.1),
                    v(0.36, 0.08, 0.51),
                    0.24,
                    IVORY,
                );
            }
            continue;
        }
        let mut shutter = Batch::default();
        for j in 0..12 {
            let x = j as f32 * 0.405 - 2.225;
            shutter.block(
                p + v(x, 1.48, 1.13),
                v(0.399, 2.65, 0.19),
                0.,
                if i == 1 { TEAL } else { IRON },
            );
        }
        for h in [0.34, 2.58] {
            shutter.block(p + v(0., h, 1.27), v(4.92, 0.09, 0.11), 0., BRASS);
        }
        for s in [-1., 1.] {
            shutter.beam(
                p + v(s * 1.97, 0.52, 1.34),
                p + v(-s * 1.97, 2.39, 1.34),
                0.12,
                if i == 1 { CLAY } else { SHADE },
            );
        }
        shutter.block(p + v(0., 1.48, 1.45), v(0.65, 0.65, 0.13), 0., BRASS);
        shutter.block(
            p + v(0., 1.48, 1.53),
            v(0.46, 0.46, 0.08),
            0.,
            if i == 1 { CLAY } else { TEAL },
        );
        for (finish, mesh) in shutter.surfaces() {
            let mut e = commands.spawn((
                ChildOf(root),
                Transform::from_translation(CENTRE),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material(finish)),
            ));
            if let Some(r) = room {
                e.insert(Shutter(r));
            }
        }
        if let Some(r) = room {
            let mut contents = Batch::default();
            furnish(&mut contents, p, r);
            for (finish, mesh) in contents.surfaces() {
                commands.spawn((
                    ChildOf(root),
                    Transform::from_translation(CENTRE),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material(finish)),
                    Contents(r),
                    Visibility::Hidden,
                ));
            }
        }
    }
    for (finish, mesh) in structure.surfaces() {
        commands.spawn((
            ChildOf(root),
            Transform::from_translation(CENTRE),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material(finish)),
        ));
    }
}
fn furnish(m: &mut Batch, p: Vec3, room: Room) {
    let v = Vec3::new;
    for x in [-1.34, 1.34] {
        let p = p + Vec3::X * x;
        match room {
            Room::Quarters => {
                for h in [0.48, 1.56] {
                    m.block(p + up(h), v(1.56, 0.12, 2.12), 0., IRON);
                    m.block(p + up(h + 0.14), v(1.42, 0.18, 2.), 0., TEAL);
                    m.block(p + v(0., h + 0.26, -0.69), v(1.15, 0.12, 0.45), 0., IVORY);
                }
                for s in [-1., 1.] {
                    m.block(p + v(s * 0.73, 1., 0.99), v(0.08, 1.85, 0.09), 0., BRASS);
                }
            }
            Room::Workshop => {
                m.block(p + up(0.59), v(1.84, 0.94, 1.38), 0., CLAY);
                m.block(p + up(1.11), v(2., 0.12, 1.52), 0., IRON);
                for j in 0..4 {
                    m.drum(
                        p + v(-0.65 + j as f32 * 0.43, 1.17, 0.),
                        0.18,
                        0.13,
                        0.38,
                        8,
                        BRASS,
                    );
                }
            }
            Room::Laboratory => {
                m.block(p + up(0.64), v(1.95, 1., 1.29), 0., IVORY);
                for j in 0..3 {
                    let f = p + v(j as f32 * 0.58 - 0.58, 1.14, 0.);
                    m.disk(f, 0.225, 0.8, GLASS);
                    m.disk(f + up(0.78), 0.24, 0.07, LIGHT);
                }
            }
            Room::Containment => {
                m.disk(p + up(0.1), 0.93, 0.27, IRON);
                m.disk(p + up(0.37), 0.77, 1.76, GLASS);
                for h in [0.48, 1.9, 2.12] {
                    m.disk(p + up(h), 0.89, 0.13, BRASS);
                }
                for (_, a) in super::skyline::angles(8) {
                    m.disk(p + up(0.38) + radial(a) * 0.78, 0.055, 1.74, IRON);
                }
            }
        }
    }
}
