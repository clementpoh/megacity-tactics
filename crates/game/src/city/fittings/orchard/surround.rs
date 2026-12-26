use super::*;
const DIM: Paint = GLASS.tint(0x121d23);
const JOINT: Paint = GLASS.tint(0x2a3f48);

#[derive(Component)]
pub(crate) enum Backdrop {
    Platform,
    Works,
    Outlet,
    /// The unlit gallery floor, seen from the concourse before anyone has a view of it.
    Well,
    WestWall,
    EastWall,
}

impl Backdrop {
    fn visible(&self, view: &crate::View, rig: &crate::camera::CameraRig) -> Visibility {
        let (x, y) = rig.screen_forward();
        let shown = match self {
            Self::Platform => view.0.shows(1) && y < 0.12,
            Self::Works => !view.0.shows(1) && y < 0.12,
            Self::Outlet => x > -0.18,
            Self::EastWall => view.0.shows(1) && x > -0.18,
            Self::WestWall => view.0.shows(1) && x < 0.18,
            Self::Well => view.0.shows(1),
        };
        if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    }
}

// Only the north facade rises above the deck. Cut it when the player
// orbits behind it, and keep the dry public deck out of the gallery view.
pub(crate) fn backdrop(
    mut commands: Commands,
    sim: Option<Res<crate::battle_view::BattleSim>>,
    rig: Res<crate::camera::CameraRig>,
    view: Res<crate::View>,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Res<crate::MapAssets>,
    mut existing: Query<(Entity, &Backdrop, &mut Visibility)>,
) {
    let active = sim.is_some_and(|s| s.is_orchard());
    if !existing.is_empty() {
        for (id, part, mut vis) in &mut existing {
            if active {
                vis.set_if_neq(part.visible(&view, &rig));
            } else {
                commands.entity(id).despawn();
            }
        }
        return;
    }
    if !active {
        return;
    }
    for (part, name, level, mesh) in [
        (Backdrop::Platform, "West platform", 1, platform()),
        (Backdrop::Works, "Irrigation header", 0, gallery()),
        (Backdrop::Outlet, "Service passage", 0, outlet()),
        (Backdrop::Well, "Light well", 0, well()),
        (Backdrop::WestWall, "West well wall", 0, well_wall(-1.)),
        (Backdrop::EastWall, "East well wall", 0, well_wall(1.)),
    ] {
        commands.spawn((
            Name::new(name),
            part.visible(&view, &rig),
            part,
            Transform::from_xyz(0., Storey::Hall.base(level), 0.),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(assets.fittings.finish.clone()),
        ));
    }
}

fn platform() -> Mesh {
    let mut m = Batch::enamel();
    let w = f32::from(plan::WIDTH);
    // Track, terraced street and opposite arcade extend beyond the playable section.
    m.block(v(9., -0.09, -3.4), v(48., 0.47, 6.8), 0., STONE);
    for z in [-1.66, -0.88] {
        m.block(v(9., 0.177, z), v(48., 0.085, 0.064), 0., IRON);
    }
    m.block(v(w / 2., 1.43, -6.3), v(42., 3.16, 0.26), 0., NAVY);
    for j in -2..=8 {
        let x = j as f32 * 3.;
        for h in [0.15, 2.68] {
            m.block(v(x, h + 0.12, -3.28), v(0.76, 0.24, 0.76), 0., IVORY);
            m.disk(v(x, h, -3.28), 0.44, 0.064, BRONZE);
        }
        m.drum(v(x, 0.38, -3.28), 0.29, 0.246, 2.35, 14, STONE);
        for k in 0..12 {
            m.disk(
                v(x, 0.4, -3.28) + radial(k as f32 * TAU / 12.) * 0.256,
                0.04,
                2.26,
                IVORY,
            );
        }
        for k in 0..14 {
            let pt = |i: f32| {
                let a = i * PI / 14.;
                v(x + 1.5 + 1.48 * a.cos(), 2.71 + 1.32 * a.sin(), -3.28)
            };
            m.beam(pt(k as f32), pt((k + 1) as f32), 0.33, IVORY);
        }
        m.block(v(x + 1.5, 0.37, -4.9), v(2.88, 0.54, 0.99), 0., SHADE);
        for i in 0..3 {
            m.tree(
                v(x + 0.44 + i as f32, 0.64, -4.9),
                1.7 + 0.4 * (i % 2) as f32,
                i,
            );
        }
        m.block(v(x, 4.28, -3.3), v(3., 0.32, 1.2), 0., STONE);
        m.block(v(x, 4.12, -2.68), v(3., 0.091, 0.14), 0., BRASS);
    }
    for i in 0..3 {
        tram(&mut m, v(-3. + i as f32 * 3.85, 0., -1.27));
    }
    for x in [7., 13., 19.] {
        let post = v(x, 0.16, -0.22);
        m.disk(post, 0.066, 2.35, BRONZE);
        let pt = |t: f32| post + v(6. * t, 2.28 - 1.5 * t * (1. - t), 0.);
        for i in 0..14 {
            let a = pt(i as f32 / 14.);
            let b = pt((i + 1) as f32 / 14.);
            m.beam(a, b, 0.014, BRONZE);
            let tip = (a + b) * 0.5 - up(0.33);
            m.quad([a, tip, b, b], [TRAM, RED, SUN, IVORY][i % 4]);
        }
    }
    for h in [2.36, 2.45] {
        m.block(v(9., h, -1.27), v(45., 0.021, 0.021), 0., BRONZE);
    }
    for x in [-0.36, w + 0.36] {
        for y in [1.2, 6.7] {
            m.block(v(x, 0.26, y), v(0.7, 0.44, 2.25), 0., STONE);
            m.block(v(x, 0.48, y), v(0.74, 0.05, 2.28), 0., BRONZE);
            for i in -3..=3 {
                m.tree(
                    v(x, 0.5, y + i as f32 * 0.31),
                    0.58 + (i % 2) as f32 * 0.1,
                    3,
                );
            }
        }
    }
    m.shade_vertices(|p| 0.63 + 0.37 * (p.y / 2.15).clamp(0., 1.));
    m.mesh()
}

fn tram(m: &mut Batch, p: Vec3) {
    m.block(p + up(0.52), v(3.77, 0.61, 1.29), 0., TRAM);
    m.block(p + up(1.19), v(3.73, 0.83, 1.26), 0., IVORY);
    m.block(p + up(1.64), v(3.81, 0.119, 1.377), 0., REED);
    m.block(p + up(1.72), v(3.32, 0.106, 1.1), 0., COPPER);
    for h in [0.29, 0.717] {
        m.block(p + up(h), v(3.79, 0.042, 1.307), 0., BRASS);
    }
    for i in -3..=3 {
        let x = i as f32 * 0.507;
        m.block(p + v(x, 1.2, 0.), v(0.455, 0.658, 1.281), 0., BRONZE);
        m.block(
            p + v(x, 1.2, 0.),
            v(0.39, 0.579, 1.302),
            0.,
            GLASS.tint(0x315059),
        );
        m.block(p + v(x, 1.36, 0.), v(0.403, 0.023, 1.32), 0., BRASS);
    }
    m.block(p + v(-0.51, 0.875, 0.659), v(0.939, 1.29, 0.061), 0., IRON);
    for x in [-0.92, -0.1] {
        m.disk(p + v(x, 0.216, 0.709), 0.026, 1.3, BRASS);
    }
    for i in 0..3 {
        m.block(
            p + v(-0.51, 0.198 + 0.064 * i as f32, 0.78 - 0.055 * i as f32),
            v(0.82, 0.06, 0.21),
            0.,
            SHADE,
        );
    }
    for z in [-0.334, 0.334] {
        m.block(p + v(1.88, 1.18, z), v(0.058, 0.61, 0.516), 0., NAVY);
        m.block(p + v(1.897, 0.52, z), v(0.065, 0.168, 0.145), 0., SUN);
        let b = p + v(0.53, 2.064, z);
        m.beam(p + v(0., 1.76, z), b, 0.041, IRON);
        m.beam(b, p + v(-0.22, 2.36, z), 0.036, IRON);
    }
    m.block(p + v(-0.22, 2.374, 0.), v(0.08, 0.04, 1.), 0., IRON);
}

// A sealed wall beyond the back row. The pipe collars line up with the
// masonry piers, with a lamp in the middle of each bay.
fn gallery() -> Mesh {
    let mut m = Batch::enamel();
    let w = f32::from(plan::WIDTH);
    m.block(v(w / 2., 1.1, 1.96), v(w, 2.65, 0.46), 0., IRON);
    for h in [0.12, 2.3] {
        m.block(v(w / 2., h, 2.46), v(w, 0.16, 0.9), 0., SHADE);
    }
    for i in 0..=6 {
        let x = i as f32 * 3.;
        m.block(v(x, 1.1, 2.51), v(0.39, 2.18, 0.56), 0., SHADE);
        for h in [0.31, 1.41] {
            m.block(v(x, h, 2.51), v(0.56, 0.23, 0.75), 0., STONE);
            m.block(v(x, h + 0.113, 2.51), v(0.59, 0.037, 0.77), 0., BRONZE);
        }
        if i == 6 {
            break;
        }
        let bay = x + 1.5;
        for j in 0..16 {
            let a = |k: f32| {
                v(
                    bay + 1.5 * (k * PI / 16.).cos(),
                    1.46 + 0.74 * (k * PI / 16.).sin(),
                    2.58,
                )
            };
            m.beam(a(j as f32), a((j + 1) as f32), 0.248, STONE);
        }
        for j in [-1., 1.] {
            let pipe = v(bay + j * 0.94, 0.15, 2.38);
            m.disk(pipe, 0.098, 1.81, BRONZE);
            for h in [0.4, 0.91, 1.47] {
                m.disk(pipe + up(h), 0.13, 0.057, SHADE);
            }
        }
        m.block(v(bay, 1.66, 2.36), v(0.93, 0.18, 0.28), 0., BRONZE);
        m.block(v(bay, 1.66, 2.52), v(0.76, 0.1, 0.1), 0., LIGHT);
    }
    for (y, r) in [(0.48, 0.15), (0.84, 0.08), (1.08, 0.05)] {
        m.block(
            v(w / 2., y, 2.71),
            v(w, r * 2., r * 2.),
            0.,
            COPPER.tint(0x895337),
        );
        for i in 0..12 {
            m.block(
                v(i as f32 * 1.5 + 0.4, y, 2.71),
                v(0.067, r * 2.46, r * 2.46),
                0.,
                SHADE,
            );
        }
    }
    m.shade_vertices(|p| 0.63 + 0.37 * (p.y / 2.15).clamp(0., 1.));
    m.mesh()
}

// A dim paved floor under the whole gallery. Seen cells are drawn over it. It gives
// away the depth and extent of the room, never the pool, the pumps or the people.
fn well() -> Mesh {
    let mut m = Batch::enamel();
    let (w, d) = (f32::from(plan::WIDTH), f32::from(plan::DEPTH));
    let y = -0.42;
    m.block(v(w / 2., y, (3. + d) / 2.), v(w, 0.1, d - 3.), 0., DIM);
    for x in 0..=plan::WIDTH {
        m.block(
            v(f32::from(x), y + 0.05, (3. + d) / 2.),
            v(0.03, 0.02, d - 3.),
            0.,
            JOINT,
        );
    }
    for z in 3..=plan::DEPTH {
        m.block(
            v(w / 2., y + 0.05, f32::from(z)),
            v(w, 0.02, 0.03),
            0.,
            JOINT,
        );
    }
    m.mesh()
}

// Retaining walls join the street to the gallery floor on either side of the opening,
// outside the playable cells. The lit arches show how far down the floor is.
fn well_wall(side: f32) -> Mesh {
    let mut m = Batch::enamel();
    let d = f32::from(plan::DEPTH);
    let x = if side < 0. {
        0.
    } else {
        f32::from(plan::WIDTH)
    };
    let rise = Storey::Hall.base(1);
    let at = |out: f32, h: f32, z: f32| v(x + side * out, h, z);
    for bay in 0..6 {
        let z = 3. + bay as f32 * 2.;
        // The service passage leaves through the east wall.
        let gate = side > 0. && bay == 4;
        if !gate {
            m.block(
                at(0.42, rise / 2. - 0.2, z),
                v(0.5, rise + 0.4, 2.),
                0.,
                STONE,
            );
            m.block(at(0.16, 0.85, z), v(0.04, 1.2, 1.), 0., NAVY);
            m.block(at(0.14, 1.52, z), v(0.05, 0.12, 0.7), 0., LIGHT);
        } else {
            m.block(at(0.42, rise - 0.3, z), v(0.5, 0.6, 2.), 0., STONE);
        }
        for end in [-1., 1.] {
            m.block(
                at(0.2, rise / 2., z + end * 0.93),
                v(0.2, rise, 0.14),
                0.,
                IVORY,
            );
        }
    }
    // The street carries on at concourse height, with a kerb around the opening.
    m.block(at(1.1, rise + 0.03, d / 2.), v(2., 0.22, d), 0., STONE);
    m.block(
        at(0.2, rise + 0.17, (8. + d) / 2.),
        v(0.24, 0.08, d - 8.),
        0.,
        BRASS,
    );
    m.mesh()
}

fn outlet() -> Mesh {
    let mut m = Batch::enamel();
    let p = plan::EXITS[2];
    let base = v(f32::from(p.x) + 1., 0., f32::from(p.y) + 0.5);
    m.block(base + v(1.5, 0.04, 0.), v(3., 0.22, 1.25), 0., IRON);
    for s in [-1., 1.] {
        for i in 0..4 {
            let foot = base + v(0.09 + i as f32 * 0.92, 0.12, s * 0.57);
            m.block(foot + up(0.71), v(0.16, 1.43, 0.16), 0., REED);
            m.block(
                foot + up(1.44) - Vec3::Z * s * 0.29,
                v(0.21, 0.17, 0.74),
                0.,
                BRONZE,
            );
            m.block(
                foot + up(1.447) - Vec3::Z * s * 0.32,
                v(0.22, 0.077, 0.55),
                0.,
                LIGHT,
            );
        }
    }
    m.mesh()
}
