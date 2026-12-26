//! Outside the tactical grid. Work in the local coordinates of the north
//! wall, then rotate each edge around the map. Near ceilings cut away as
//! the camera moves. No off-grid surface has a CellPos or affects sight.
use super::*;
use sim::sites::Architecture::*;
use std::f32::consts::FRAC_PI_2;
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const IRON: Paint = NAVY.tint(0x34444e);
const DARK: Paint = NAVY.tint(0x152931);
const JOINT: Paint = NAVY.tint(0x324d57);
const LAMP: Paint = IVORY.tint(0xffdf83);

#[derive(Component)]
pub(crate) struct Edge(Option<Vec3>);

#[derive(Component)]
pub(crate) struct Tram(Vec3);

/// What to build around the map for the mission in play.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Scene {
    Section(Location, sim::objectives::Task),
    /// An authored map without a section surround or the Orchard Row backdrop.
    Bare(u16, u16),
}

fn scene(sim: &crate::battle_view::BattleSim) -> Option<Scene> {
    let start = sim.start();
    let battle = start.battle()?;
    if let Some(site) = sim.location() {
        return Some(Scene::Section(site, battle.objective().task()));
    }
    let (width, depth, _) = start.grid().dims();
    (!sim.is_orchard()).then_some(Scene::Bare(width, depth))
}

pub(crate) fn pass_trams(time: Res<Time>, mut cars: Query<(&Tram, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (line, mut transform) in &mut cars {
        let along = (t * 2.8 + line.0.x * 9.).rem_euclid(52.) - 26.;
        transform.translation = v(12., 0., 12.) + line.0 * along;
    }
}

pub(crate) fn show_surround(
    sim: Option<Res<crate::battle_view::BattleSim>>,
    rig: Res<crate::camera::CameraRig>,
    mut last: Local<Option<Scene>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Res<crate::MapAssets>,
    mut edges: Query<(Entity, &Edge, &mut Visibility)>,
) {
    let dispatch = sim.as_deref().and_then(scene);
    let (x, z) = rig.screen_forward();
    let visible = |normal: Option<Vec3>| {
        if normal.is_none_or(|n| n.dot(v(x, 0., z)) < 0.08) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    if *last == dispatch {
        for (_, edge, mut vis) in &mut edges {
            vis.set_if_neq(visible(edge.0));
        }
        return;
    }
    *last = dispatch;
    for (e, _, _) in &edges {
        commands.entity(e).despawn();
    }
    let (site, task) = match dispatch {
        None => return,
        Some(Scene::Section(site, task)) => (site, task),
        Some(Scene::Bare(width, depth)) => {
            let mut m = Batch::enamel();
            ground(&mut m, width, depth, true);
            foundation(&mut m, width, depth);
            commands.spawn((
                Name::new("Ground"),
                Edge(None),
                Mesh3d(meshes.add(m.mesh())),
                MeshMaterial3d(assets.fittings.finish.clone()),
                Transform::from_xyz(f32::from(width) / 2., 0., f32::from(depth) / 2.),
                bevy::light::NotShadowCaster,
            ));
            return;
        }
    };
    let owner = sim
        .as_ref()
        .and_then(|s| s.start().grid().get(traces::desk(site)))
        .and_then(|p| p.owner)
        .unwrap_or(sim::prototype_map::DISTRICT_OWNER);
    let address = site
        .key()
        .bytes()
        .fold(0_u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
    let palette = &assets.fittings.palette;
    let mat = match site.area().architecture() {
        _ if matches!(
            site.building(),
            sim::sites::Building::Reserve | sim::sites::Building::Panorama
        ) =>
        {
            assets.fittings.finish.clone()
        }
        Works if site.area() == Area::Tunnels => palette.vault(),
        Civic if site.floor() < 0 => palette.vault(),
        Works
            if matches!(
                site.area(),
                Area::Control | Area::Substation | Area::Halls | Area::Excavation
            ) =>
        {
            assets.fittings.finish.clone()
        }
        Works if site.area() == Area::Reservoir => palette.piece(Skin::Marble),
        Works if site.area() == Area::Treatment => palette.piece(Skin::Porcelain),
        Works => palette.piece(Skin::Concrete),
        Residential => assets.fittings.finish.clone(),
        Garden | Arcade
            if matches!(
                site.area(),
                Area::Hospital | Area::Market | Area::Laboratory | Area::Beds
            ) =>
        {
            assets.fittings.finish.clone()
        }
        Garden | Arcade => palette.piece(Skin::Porcelain),
        Civic => palette.piece(Skin::Marble),
    };
    // Work lamps mark the depth of the shafts. The garden has a cool
    // daylight wash and the flats are lit by amber stairwell lamps.
    let (tint, power) = if site.floor() < 0 {
        (0xffa04f, 265000.)
    } else {
        match site.area().architecture() {
            Garden => (0x8effbc, 58000.),
            Residential => (0xffaf59, 150000.),
            Arcade => (0xffca71, 94000.),
            _ => (0xffe7bb, 34000.),
        }
    };
    let (tint, power) = match site.area() {
        Area::Glasshouse => (0xaeebe7, 26000.),
        Area::Hospital => (0xc9ebff, 66000.),
        Area::Laboratory => (0xffedd6, 41000.),
        Area::Beds => (0xffd79d, 53000.),
        Area::Studio => (0xffcc9a, 65000.),
        Area::Transmission => (0xc8ebff, 62000.),
        Area::Factory => (0xffad56, 82000.),
        // Pax lights its cells white. Everywhere else below ground is amber.
        Area::Detention => (0xffe6c8, 230000.),
        _ => (tint, power),
    };
    let brightness = match identity::finish(site) {
        identity::Finish::Inlaid => 1.16,
        identity::Finish::Patched => 0.83,
        identity::Finish::Plain => 1.,
    };
    // Keep the lobby lamps under the first gallery, even in the flats.
    let rise = crate::view::Storey::for_area(site.area()).rise();
    // Below ground the lamps do the work, so they need two more pools.
    let shaft = [(5., 16.5), (19., 7.)]
        .into_iter()
        .filter(|_| site.floor() < 0);
    for (x, z) in [
        (f32::from(site.entrance()) + 1., 2.),
        (12., 12.),
        (18., 17.),
    ]
    .into_iter()
    .chain(shaft)
    {
        commands.spawn((
            PointLight {
                color: color(tint),
                intensity: power
                    * (rise / 3.).min(1.).powi(2)
                    * brightness
                    * (0.91 + (address % 19) as f32 * 0.01),
                range: 7.,
                radius: 0.34,
                ..default()
            },
            Transform::from_xyz(x, (rise - 0.34).min(2.81), z),
            Edge(None),
        ));
    }
    if site.area() == Area::Glasshouse {
        commands.spawn((
            Name::new("Glasshouse roof ribs"),
            Edge(None),
            Mesh3d(meshes.add(glasshouse::roof())),
            MeshMaterial3d(mat.clone()),
            bevy::camera::visibility::RenderLayers::layer(crate::lighting::ROOF_LAYER),
        ));
    }
    if site.area() == Area::Assembly {
        let (glass, ribs) = senate::skylight();
        commands.spawn((
            Name::new("Senate skylight"),
            Edge(None),
            Mesh3d(meshes.add(glass)),
            MeshMaterial3d(assets.fittings.chamber.daylight.clone()),
            bevy::light::NotShadowCaster,
        ));
        commands.spawn((
            Edge(None),
            Mesh3d(meshes.add(ribs)),
            MeshMaterial3d(mat.clone()),
            bevy::camera::visibility::RenderLayers::layer(crate::lighting::ROOF_LAYER),
        ));
    }
    // Keep the line clear of the upper balconies across the court.
    let track = v(
        0.,
        if site.area() == Area::Residence {
            5.8
        } else {
            3.36
        },
        -16.46,
    );
    let car = (!matches!(
        site.area(),
        Area::Assembly | Area::Tunnels | Area::Halls | Area::Excavation
    ))
    .then(|| meshes.add(tram(track, site.floor() < 0, livery(owner))));
    let lamps = (site.area() == Area::Tunnels).then(|| meshes.add(caisson::shaft::lamps()));
    // The three walls without the lift have identical displays. Keep one
    // set of buffers, but let each wall cut away independently as we turn.
    let shared = displays(site, &mut meshes);
    for i in 0..4 {
        let yaw = FRAC_PI_2 * i as f32;
        let transform = Transform::from_xyz(12., 0., 12.).with_rotation(Quat::from_rotation_y(yaw));
        let gate = if matches!(i, 0 | 3) { 0.5 } else { -0.5 };
        let mut base = Batch::enamel();
        let mut high = Batch::enamel();
        if i == 0 {
            ground(&mut base, 24, 24, site.levels() > 1);
            threshold(&mut base, site, owner);
            traces::incident(&mut base, site, task);
        }
        // Preserve the window finish for the transparent cabinet fronts.
        let mut lit = if site.area() == Area::Laboratory {
            Batch::default()
        } else {
            Batch::enamel()
        };
        edge(
            &mut base,
            &mut high,
            &mut lit,
            site,
            gate,
            i,
            address.wrapping_add(i * 7),
        );
        // Recess the lower shopfronts under the gallery without another
        // shadow pass. Leave the sill, seals and illuminated signs bright.
        recess(&mut high, rise);
        // Grazing light across the die faces and the rock seams. The lift
        // occupies the north wall and already has its own pool of light.
        if i != 0 && matches!(site.area(), Area::Halls | Area::Excavation) {
            let n = Some(radial(yaw));
            for x in [-5.16, 5.16] {
                commands.spawn((
                    PointLight {
                        color: color(0xffbe74),
                        intensity: 123000.,
                        range: 5.4,
                        radius: 0.48,
                        ..default()
                    },
                    Transform::from_translation(transform.transform_point(v(x, 3.06, -12.31))),
                    Edge(n),
                    visible(n),
                ));
            }
        }
        if site.area() == Area::Hospital {
            let n = Some(radial(yaw));
            for point in ward::sconces(i == 0) {
                commands.spawn((
                    PointLight {
                        color: color(0xffb650),
                        intensity: 8500.,
                        range: 1.63,
                        radius: 0.18,
                        ..default()
                    },
                    Transform::from_translation(transform.transform_point(point)),
                    Edge(n),
                    visible(n),
                ));
            }
        }
        if i != 0
            && let Some(displays) = &shared
        {
            for (mesh, upper, finish) in displays {
                let n = upper.then_some(radial(yaw));
                let material = match finish {
                    None => mat.clone(),
                    Some(Skin::Windows) => assets.fittings.case_glass.clone(),
                    Some(_) => assets.fittings.junction.lit.clone(),
                };
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    transform,
                    Edge(n),
                    visible(n),
                    bevy::light::NotShadowCaster,
                ));
            }
        }
        for (finish, mesh) in lit.surfaces() {
            let n = Some(radial(yaw));
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(
                    if finish == Skin::Windows && site.area() == Area::Laboratory {
                        assets.fittings.case_glass.clone()
                    } else {
                        assets.fittings.junction.lit.clone()
                    },
                ),
                transform,
                Edge(n),
                visible(n),
                bevy::light::NotShadowCaster,
            ));
        }
        if let Some(lamps) = &lamps {
            let n = Some(radial(yaw));
            commands.spawn((
                Mesh3d(lamps.clone()),
                MeshMaterial3d(assets.fittings.junction.lit.clone()),
                transform,
                Edge(n),
                visible(n),
                bevy::light::NotShadowCaster,
            ));
            for light in caisson::shaft::lights() {
                let pos = transform.transform_point(light);
                commands.spawn((
                    PointLight {
                        color: color(0xffa644),
                        intensity: 366000.,
                        range: 7.4,
                        radius: 0.75,
                        ..default()
                    },
                    Transform::from_translation(pos),
                    Edge(n),
                    visible(n),
                ));
            }
        } else if let Some(car) = &car
            && (i == 0 || i == 2)
        {
            // Across the light well, above the connecting bridge. The car cuts
            // away with the far wall and never casts shadows onto hidden cells.
            rails(&mut high, track);
            let n = Some(radial(yaw));
            commands.spawn((
                Mesh3d(car.clone()),
                MeshMaterial3d(palette.piece(Skin::Steel)),
                transform,
                Edge(n),
                visible(n),
                Tram(tangent(yaw)),
                bevy::light::NotShadowCaster,
            ));
        }
        for (mesh, n) in [(base.mesh(), None), (high.mesh(), Some(radial(yaw)))] {
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(mat.clone()),
                transform,
                Edge(n),
                visible(n),
                bevy::light::NotShadowCaster,
            ));
        }
    }
}

// Cut face of the city slab on standalone boards. Stay below the floor
// and outside the last tile. The pattern reads no unseen terrain.
fn foundation(m: &mut Batch, width: u16, depth: u16) {
    for i in 0..4 {
        let yaw = i as f32 * FRAC_PI_2;
        let (length, across) = if i % 2 == 0 {
            (width, depth)
        } else {
            (depth, width)
        };
        let normal = radial(yaw);
        let edge = normal * (f32::from(across) * 0.5 + 0.075);
        let span = f32::from(length);
        m.block(edge - up(0.68), v(span + 0.14, 1.18, 0.15), yaw, IRON);
        m.block(edge - up(0.13), v(span + 0.19, 0.10, 0.21), yaw, BRASS);
        for j in 0..length {
            let p = edge + tangent(yaw) * (f32::from(j) + 0.5 - span * 0.5);
            m.block(p + normal * 0.09 - up(0.61), v(0.84, 0.61, 0.04), yaw, DARK);
            m.block(
                p + normal * 0.134 - up(0.55),
                v(0.74, 0.24, 0.056),
                yaw,
                if j % 4 == 1 { LAMP } else { GLASS },
            );
            m.block(
                p + normal * 0.13 - up(0.76),
                v(0.84, 0.045, 0.07),
                yaw,
                COPPER,
            );
        }
    }
    m.shade_vertices(|p| 0.35 + 0.65 * (1.1 + p.y).clamp(0., 1.));
}

// A neutral shadow plane conceals the void under unseen cells. Joints one cell apart
// make it read as a floor below the open edges of any upper decks. They are the same
// everywhere and say nothing about unseen cells.
fn ground(m: &mut Batch, width: u16, depth: u16, paved: bool) {
    let (w, d) = (f32::from(width), f32::from(depth));
    m.block(up(-0.24), v(w, 0.32, d), 0., DARK);
    if !paved {
        return;
    }
    for x in 0..=width {
        let at = f32::from(x) - w / 2.;
        m.block(v(at, -0.08, 0.), v(0.03, 0.02, d), 0., JOINT);
    }
    for z in 0..=depth {
        let at = f32::from(z) - d / 2.;
        m.block(v(0., -0.08, at), v(w, 0.02, 0.03), 0., JOINT);
    }
}

fn threshold_x(site: Location) -> f32 {
    f32::from(site.entrance()) - 11.
}

// Numerals on both sides of the lift lintel identify the actual city floor.
fn threshold(m: &mut Batch, site: Location, owner: sim::grid::FactionId) {
    let hue = livery(owner);
    let p = v(threshold_x(site), 0., -12.);
    m.block(p + v(0., -0.12, -1.51), v(3.52, 0.47, 3.), 0., IRON);
    m.block(p + v(0., 0.13, -0.15), v(3.35, 0.045, 0.16), 0., LIGHT);
    for s in [-1., 1.] {
        m.block(p + v(1.68 * s, 0.4, -1.51), v(0.15, 0.85, 3.), 0., hue);
        m.block(p + v(1.68 * s, 0.87, -1.51), v(0.16, 0.062, 3.), 0., BRASS);
        m.block(p + v(0.81 * s, 0.83, -2.9), v(1.59, 1.6, 0.13), 0., hue);
        m.block(p + v(0.81 * s, 1.19, -2.9), v(1.23, 0.31, 0.16), 0., DARK);
    }
    m.block(p + v(0., 1.73, -2.9), v(3.56, 0.51, 0.35), 0., NAVY);
    m.block(p + v(0., 2., -2.9), v(3.61, 0.06, 0.4), 0., BRASS);
    jambs(m, p, site);
    // A second enamel plate lies flush on the sill, legible from above
    // even when the camera is looking over the entrance lintel.
    m.block(p + v(0., 0.13, -1.2), v(2.84, 0.03, 1.15), 0., DARK);
    for s in [-1., 1.] {
        m.block(
            p + v(s * 1.32, 0.15, -1.2),
            v(0.043, 0.023, 1.13),
            0.,
            BRASS,
        );
        m.block(
            p + v(0., 0.15, -1.2 + s * 0.52),
            v(2.62, 0.023, 0.042),
            0.,
            BRASS,
        );
    }
    identity::plaque(m, p + v(-0.86, 0.13, -2.22), owner);
    // Paired enamel seals. The owner is on the left, service on the right.
    let tier = site.area().protection();
    let badge = p + v(0.86, 0.13, -2.22);
    let ribbon = NAVY.tint(super::ribbon(tier));
    m.disk(badge, 0.41, 0.018, NAVY);
    m.ring(badge + up(0.018), 0.395, 0.034, 0.014, ribbon);
    let centre = badge + up(0.035);
    m.block(
        centre,
        v(0.34, 0.019, 0.34),
        std::f32::consts::FRAC_PI_4,
        IVORY,
    );
    m.block(
        centre + v(0., 0.002, -0.105),
        v(0.46, 0.019, 0.18),
        0.,
        IVORY,
    );
    let bars = match tier {
        sim::policing::Tier::CivicMinimum => 0,
        sim::policing::Tier::Bronze => 1,
        sim::policing::Tier::Silver => 2,
        sim::policing::Tier::Gold => 3,
    };
    for i in 0..bars {
        let stripe = centre + v(0., 0.02, (i as f32 - 1.) * 0.098);
        m.block(stripe, v(0.52, 0.022, 0.09), 0., NAVY);
        m.block(stripe + up(0.016), v(0.49, 0.018, 0.057), 0., ribbon);
    }
    let label = site.floor_label(0);
    for (k, c) in label.chars().enumerate() {
        let bits = glyph(c);
        for j in 0..15 {
            if bits & (1 << (14 - j)) != 0 {
                let x = (k as f32 * 4. + (j % 3) as f32 - label.len() as f32 * 2. + 1.) * 0.074;
                m.block(
                    p + v(-x * 1.89, 0.158, -1.2 + (2. - (j / 3) as f32) * 0.154),
                    v(0.132, 0.019, 0.144),
                    0.,
                    IVORY,
                );
                for side in [-1., 1.] {
                    m.block(
                        p + v(
                            x * side,
                            1.73 + (2. - (j / 3) as f32) * 0.074,
                            -2.9 + side * 0.18,
                        ),
                        v(0.071, 0.071, 0.026),
                        0.,
                        LAMP,
                    );
                }
            }
        }
    }
}
// Set the two entrances apart at squad scale. The public lift has fluted
// brass and frosted globes. The freight lift has ribbed steel and amber
// cages. Keep the entire assembly behind the first row of playable cells.
fn jambs(m: &mut Batch, p: Vec3, site: Location) {
    let public = site.wing() == sim::sites::Wing::Front;
    let paint = tiles::trim(site.area());
    for side in [-1., 1.] {
        let end = p + v(side * 1.68, 0., -0.30);
        m.block(end + up(0.50), v(0.36, 1., 0.42), 0., DARK);
        m.block(end + up(0.54), v(0.37, 0.61, 0.43), 0., paint);
        let cap = if public { BRASS } else { IRON };
        for h in [0.19, 0.93] {
            m.block(end + up(h), v(0.44, 0.094, 0.48), 0., cap);
        }
        if public {
            for i in -1..=1 {
                m.block(
                    end + v(i as f32 * 0.106, 0.54, 0.),
                    v(0.031, 0.63, 0.45),
                    0.,
                    BRASS,
                );
            }
            m.drum(end + up(0.98), 0.16, 0.084, 0.121, 8, BRASS);
            m.drum(end + up(1.10), 0.104, 0.19, 0.17, 8, LAMP);
            m.drum(end + up(1.27), 0.19, 0.115, 0.116, 8, IVORY);
            m.drum(end + up(1.386), 0.12, 0.031, 0.06, 8, BRASS);
        } else {
            for i in -1..=1 {
                m.block(
                    end + up(0.54 + i as f32 * 0.18),
                    v(0.40, 0.075, 0.45),
                    0.,
                    LIGHT,
                );
            }
            m.block(end + up(1.12), v(0.28, 0.25, 0.31), 0., LIGHT);
            m.block(end + up(1.27), v(0.38, 0.07, 0.39), 0., IRON);
            for x in [-0.12, 0.12] {
                m.block(end + v(x, 1.12, 0.), v(0.043, 0.26, 0.35), 0., IRON);
            }
        }
        // Inset panel and handrail along the outside of the car.
        let rail = p + v(side * 1.68, 0., -1.65);
        m.block(rail + up(0.49), v(0.17, 0.45, 2.18), 0., paint);
        for i in -2..=2 {
            m.block(
                rail + v(0., 0.49, i as f32 * 0.41),
                v(0.20, 0.49, 0.057),
                0.,
                cap,
            );
        }
    }
}

pub(super) fn glyph(c: char) -> u16 {
    match c {
        'F' => 0o74744,
        'B' => 0o65656,
        '0' => 0o75557,
        '1' => 0o26227,
        '2' => 0o71747,
        '3' => 0o71717,
        '4' => 0o55711,
        '5' => 0o74717,
        '6' => 0o74757,
        '7' => 0o71111,
        '8' => 0o75757,
        _ => 0o75717,
    }
}

// Keep the far end behind the camera-facing cut. A second bank of lifts
// continues below the cut floor and serves the lit galleries across the void.
fn lift_bank(m: &mut Batch, site: Location, gate: f32) {
    let rise = crate::view::Storey::for_area(site.area()).rise();
    let hue = tiles::trim(site.area());
    let back = if site.floor() < 0 { -16.3 } else { -21.6 };
    let span = -back - 12.;
    let top = rise * f32::from(site.levels());
    for x in [-1.43, 1.43] {
        m.block(
            v(gate + x, top * 0.5 - 4., back),
            v(0.24, top + 8., 0.62),
            0.,
            IRON,
        );
        m.block(
            v(gate + x, top * 0.5 - 4., back + 0.33),
            v(0.072, top + 8., 0.063),
            0.,
            BRASS,
        );
    }
    for z in 0..site.levels() {
        let h = f32::from(z) * rise;
        let q = v(gate, h, back);
        m.block(q + up(0.69), v(2.68, 1.48, 0.25), 0., DARK);
        for x in [-0.49, 0.49] {
            m.block(q + v(x, 0.65, 0.15), v(0.95, 1.31, 0.08), 0., hue);
        }
        m.block(q + up(-0.08), v(10., 0.21, 1.86), 0., IRON);
        let label = site.floor_label(z);
        for (n, c) in label.chars().enumerate() {
            for i in 0..15 {
                if glyph(c) & (1 << (14 - i)) != 0 {
                    let dx = (4 * n + i % 3) as f32 - 2. * label.len() as f32;
                    m.block(
                        q + v(dx * 0.065, 1.23 - (i / 3) as f32 * 0.065, 0.21),
                        v(0.059, 0.059, 0.021),
                        0.,
                        LAMP,
                    );
                }
            }
        }
        if z == 0 {
            continue;
        }
        let mid = v(gate, h, -12. - span * 0.5);
        m.block(mid, v(1.38, 0.12, span), 0., IRON);
        for x in [-0.64, 0.64] {
            m.block(mid + v(x, 0.39, 0.), v(0.052, 0.055, span), 0., hue);
            for i in 0..=4 {
                m.block(
                    mid + v(x, 0.21, span * (i as f32 * 0.25 - 0.5)),
                    v(0.06, 0.42, 0.06),
                    0.,
                    BRASS,
                );
            }
        }
    }
}
// The low sill uses the ordinary wall material. Only the upper windows,
// signs and foliage disappear when they come between camera and squad.
type DisplayMesh = (Handle<Mesh>, bool, Option<Skin>);

fn has_displays(area: Area) -> bool {
    matches!(
        area,
        Area::Glasshouse | Area::Laboratory | Area::Beds | Area::Studio | Area::Transmission
    )
}

fn display(base: &mut Batch, high: &mut Batch, lit: &mut Batch, p: Vec3, area: Area, j: i32) {
    match area {
        Area::Glasshouse => glasshouse::bay(base, high, p, j),
        Area::Laboratory | Area::Beds => amarant::bay(base, high, lit, p, area, j),
        Area::Studio | Area::Transmission => panorama::bay(base, high, lit, p, area, j),
        _ => unreachable!("display area"),
    }
}

fn displays(site: Location, meshes: &mut Assets<Mesh>) -> Option<Vec<DisplayMesh>> {
    let area = site.area();
    if !has_displays(area) {
        return None;
    }
    let mut base = Batch::enamel();
    let mut high = Batch::enamel();
    let mut lit = if area == Area::Laboratory {
        Batch::default()
    } else {
        Batch::enamel()
    };
    for j in [-3, -2, -1, 1, 2, 3] {
        display(
            &mut base,
            &mut high,
            &mut lit,
            v(j as f32 * 3.45, 0., -12.),
            area,
            j,
        );
    }
    recess(&mut high, crate::view::Storey::for_area(area).rise());
    let mut parts = vec![
        (meshes.add(base.mesh()), false, None),
        (meshes.add(high.mesh()), true, None),
    ];
    parts.extend(
        lit.surfaces()
            .map(|(finish, mesh)| (meshes.add(mesh), true, Some(finish))),
    );
    Some(parts)
}

fn recess(high: &mut Batch, rise: f32) {
    high.shade_vertices(|p| 0.58 + 0.42 * (p.y / rise).clamp(0., 1.));
}

fn edge(
    base: &mut Batch,
    high: &mut Batch,
    lit: &mut Batch,
    site: Location,
    gate: f32,
    quarter: u32,
    address: u32,
) {
    let north = quarter == 0;
    let hue = tiles::trim(site.area());
    let wall = if site.floor() < 0 {
        IRON
    } else {
        SHADE.tint(0xb6a086)
    };
    base.block(v(0., -0.19, -12.09), v(24., 0.51, 0.18), 0., BRASS);
    if matches!(
        site.area(),
        Area::Residence
            | Area::Hospital
            | Area::Factory
            | Area::Laboratory
            | Area::Beds
            | Area::Reservoir
            | Area::Treatment
            | Area::Control
            | Area::Studio
            | Area::Transmission
    ) || (site.building() == sim::sites::Building::Reserve && site.floor() > 0)
    {
        residence::skyline(high);
    } else if site.area() == Area::Market {
        market::sky(high);
    }
    if north {
        lift_bank(high, site, gate);
    }
    if north && market::junction(site) {
        market::arch(high, v(threshold_x(site), 0., -12.));
    }
    if site.area() == Area::Assembly {
        senate::chamber(base, high, gate, quarter);
        return;
    }
    if site.area() == Area::Tunnels {
        caisson::shaft::build(base, high, gate, north.then(|| threshold_x(site)));
        return;
    }
    // Passage out of the section, with a lintel and lamps beyond the exit.
    base.block(v(gate, -0.17, -18.), v(3., 0.52, 12.), 0., wall);
    for sign in [-1., 1.] {
        let x = gate + 1.45 * sign;
        base.block(v(x, 0.15, -18.), v(0.11, 0.44, 12.), 0., hue);
        for z in [-14., -17., -20.] {
            high.block(v(x, 1.38, z), v(0.19, 2.78, 0.22), 0., wall);
            high.block(v(x, 2.37, z + 0.12), v(0.21, 0.24, 0.08), 0., LAMP);
            if sign > 0. {
                high.block(v(gate, 2.8, z), v(3.05, 0.26, 0.24), 0., hue);
            }
        }
    }
    if matches!(site.area(), Area::Halls | Area::Excavation) {
        depths::corners(high, site.area());
    } else if site.area() == Area::Glasshouse {
        glasshouse::arcade(high, gate);
    } else if matches!(site.area().architecture(), Works | Garden) || site.area() == Area::Aqueduct
    {
        for side in [-1., 1.] {
            suspension(high, side, site);
        }
    }
    for j in [-3, -2, -1, 1, 2, 3] {
        let x = j as f32 * 3.45;
        let p = v(x, 0., -12.);
        let lift = north && (x - (f32::from(site.entrance()) - 11.)).abs() < 3.34;
        // Layers below the cut and the windowed tower across the light well.
        let depth = if site.outdoor() { 5. } else { 0.25 };
        base.block(p + v(0., -6.25, -depth - 2.), v(3.45, 12., 4.), 0., wall);
        for level in 0..if site.floor() < 0 { 0 } else { 6 } {
            let q = p + v(0., -1.15 - level as f32 * 2., -depth);
            base.block(q, v(3.21, 1.24, 0.12), 0., NAVY);
            for k in [-1., 0., 1.] {
                base.block(q + v(k, 0., 0.09), v(0.061, 1.36, 0.09), 0., SHADE);
            }
        }
        // A narrow pitch beside the lift, two full pitches round the corner.
        if market::junction(site) && matches!((quarter, j), (0, -2) | (1, 2 | 3)) {
            base.block(p + v(0., -0.18, -2.32), v(3.45, 0.52, 4.55), 0., wall);
            market::booth(base, high, p, j);
        } else if lift {
            base.block(p + v(0., -0.36, -2.32), v(3.46, 0.41, 4.6), 0., IRON);
        } else {
            base.block(p + v(0., -0.18, -2.32), v(3.45, 0.52, 4.55), 0., wall);
            base.block(p + v(0., 0.095, -0.31), v(3.4, 0.035, 0.16), 0., hue);
            if has_displays(site.area()) {
                if north {
                    display(base, high, lit, p, site.area(), j);
                }
            } else if site.building() == sim::sites::Building::Reserve {
                reserve::bay(base, high, lit, p, site.area(), j, quarter);
            } else if matches!(site.area(), Area::Control | Area::Substation) {
                wellspring::bay(base, high, p, site.area());
            } else if matches!(site.area(), Area::Halls | Area::Excavation) {
                depths::bay(base, high, lit, p, site.area(), j);
                continue;
            } else if matches!(site.area(), Area::Reservoir | Area::Treatment) {
                waterworks::bay(base, high, p, site.area());
            } else if site.area() == Area::Factory {
                factory::bay(base, high, p, j);
            } else if site.area() == Area::Hospital {
                ward::bay(base, high, p, j);
            } else if site.area() == Area::Market {
                market::bay(base, high, p, j);
            } else {
                bay(base, high, p, site.area(), j, quarter);
            }
        }
        if site.area() == Area::Residence {
            residence::opposite(high, p, j);
            continue;
        }
        if site.area() == Area::Market {
            continue;
        }
        let distance = if site.floor() < 0 {
            5.5
        } else {
            9. + (j as f32).abs() * 1.7
        };
        let end = p - v(0., 0., distance);
        let tint = if site.floor() < 0 {
            IRON
        } else {
            GLASS.tint(0x76969e)
        };
        if site.floor() < 0 {
            // Structural bracing in the parallel shaft. No daylight windows underground.
            high.block(end, v(3.46, 25., 1.5), 0., DARK);
            for k in -2..=2 {
                let a = end + v(0., k as f32 * 4., 1.);
                high.block(a, v(3.46, 0.35, 0.41), 0., IRON);
                for s in [-1., 1.] {
                    high.beam(
                        a + v(1.65 * s, 0., 0.),
                        a + v(-1.65 * s, 4., 0.),
                        0.19,
                        SHADE,
                    );
                    high.block(a + v(1.52 * s, 0.25, 0.12), v(0.18, 0.45, 0.22), 0., LIGHT);
                }
            }
            continue;
        }
        high.block(end, v(3.42, 25., 1.5), 0., tint);
        for k in -5..=5 {
            let q = end + v(0., k as f32 * 2.2, 0.78);
            high.block(q, v(3.34, 1.34, 0.14), 0., NAVY);
            high.block(q + up(0.75), v(3.46, 0.17, 0.38), 0., wall);
            for s in [-1., 1.] {
                high.block(q + v(1.46 * s, 0., 0.1), v(0.11, 2.2, 0.23), 0., wall);
                let window = (address % 97) as i32 + k * 13 + j * 7 + k * j + s as i32;
                if window.rem_euclid(7) < 3 {
                    let lit = if window % 3 == 0 {
                        GLASS.tint(0x9edbde)
                    } else {
                        LAMP
                    };
                    high.block(q + v(s * 0.73, 0.11, 0.08), v(1.22, 0.77, 0.05), 0., lit);
                    high.block(q + v(s * 0.64, 0.11, 0.12), v(0.056, 0.81, 0.06), 0., NAVY);
                }
            }
        }
    }
}
// The service line follows the far side of the light well. Each cable
// ends on a bracket, and leaves with the same cutaway as its supports.
fn suspension(m: &mut Batch, side: f32, site: Location) {
    let works = site.area().architecture() == Works;
    let rise = crate::view::Storey::for_area(site.area()).rise();
    let h = rise * f32::from(site.levels() - 1) + 0.65;
    let height = h.max(4.45);
    let coat = if works { IRON } else { COPPER };
    let foot = v(side * 6.9, 0., -15.98);
    let half = 4.86;
    for sign in [-1., 1.] {
        let post = foot + Vec3::X * (sign * half);
        m.block(post + up(height * 0.5), v(0.24, height, 0.29), 0., coat);
        m.block(post + up(height - 0.15), v(0.48, 0.28, 0.46), 0., BRASS);
        m.beam(
            post + up(height - 1.3),
            post + v(-sign * 1.22, height - 0.29, 0.),
            0.12,
            coat,
        );
    }
    m.block(foot + up(height - 0.29), v(half * 2., 0.16, 0.22), 0., coat);
    for (depth, sag) in [(0.14, 0.58), (0.23, 0.88)] {
        let cable = |t: f32| foot + v(half * t, height - 0.18 - sag * (1. - t * t), depth);
        for k in -8..8 {
            m.beam(
                cable(k as f32 / 8.),
                cable((k + 1) as f32 / 8.),
                0.041,
                DARK,
            );
        }
        if depth > 0.2 {
            for t in [-0.5, 0., 0.5] {
                let p = cable(t);
                m.beam(p, p - up(0.29), 0.042, IRON);
                m.drum(p - up(0.37), 0.19, 0.069, 0.11, 10, coat);
                m.disk(p - up(0.42), 0.14, 0.052, LAMP);
            }
        }
    }
}

fn cornice(roof: &mut Batch, sill: Vec3, area: Area) {
    let top = sill + up(2.81);
    if area == Area::Nave {
        // A ridge of blue glass with alternating gold and pale ribs.
        for sign in [-1., 1.] {
            let peak = top + up(1.36);
            let eave = top + Vec3::Z * (sign * 1.6);
            let dx = Vec3::X * (sign * 1.72);
            roof.quad(
                [eave - dx, eave + dx, peak + dx, peak - dx],
                GLASS.tint(0x448596),
            );
            for k in -2..=2 {
                let shift = Vec3::X * (k as f32 * 0.85);
                roof.beam(
                    eave + shift,
                    peak + shift,
                    0.088,
                    if k == 0 { BRASS } else { IVORY },
                );
            }
            let end = top + Vec3::X * (sign * 1.72);
            roof.beam(end, end + up(1.36), 0.097, IVORY);
            roof.block(eave, v(3.45, 0.18, 0.17), 0., COPPER);
        }
        roof.block(top + up(1.36), v(3.45, 0.11, 0.13), 0., BRASS);
    } else {
        roof.block(top, v(3.45, 0.24, 3.21), 0., STONE);
        roof.block(top + v(0., 0.19, 1.51), v(3.45, 0.15, 0.16), 0., RED);
        roof.block(top + v(0., 0.28, 1.51), v(3.45, 0.045, 0.2), 0., BRASS);
        for x in [-1.38, -0.69, 0., 0.69, 1.38] {
            roof.block(top + v(x, -0.15, 1.54), v(0.24, 0.16, 0.21), 0., IVORY);
        }
        roof.block(top + up(0.125), v(2.87, 0.021, 1.82), 0., SHADE);
        roof.block(top + up(0.143), v(2.76, 0.019, 1.71), 0., IVORY);
    }
}

fn bay(m: &mut Batch, roof: &mut Batch, p: Vec3, area: Area, j: i32, quarter: u32) {
    let style = area.architecture();
    let hue = tiles::trim(area);
    let wall = match style {
        Works => IRON,
        Garden => COPPER,
        Residential => return residence::landing(m, roof, p, j, quarter == 2 && j == 2),
        _ => STONE,
    };
    let q = p - v(0., 0., 3.8);
    roof.block(q + up(1.32), v(3.46, 2.61, 0.25), 0., wall);
    roof.block(
        q + v(0., 1.53, 0.15),
        v(2.86, 1.65, 0.11),
        0.,
        if style == Garden { GLASS } else { NAVY },
    );
    roof.block(q + v(0., 2.69, 0.56), v(3.46, 0.18, 1.73), 0., wall);
    roof.block(q + v(0., 2.58, 1.31), v(2.63, 0.08, 0.1), 0., LAMP);
    for side in [-1., 1.] {
        m.block(
            p + v(side * 1.65, 0.27, -2.4),
            v(0.105, 0.47, 2.95),
            0.,
            wall,
        );
        roof.block(
            q + v(side * 1.56, 1.31, 0.89),
            v(0.22, 2.62, 0.26),
            0.,
            wall,
        );
        roof.block(
            q + v(side * 0.49, 1.54, 0.23),
            v(0.062, 1.78, 0.1),
            0.,
            wall,
        );
    }
    // The gallery continues outside the playable footprint. Keep the centre
    // of the hall open to the galleries and cut the near arcade with the wall.
    if area == Area::Nave {
        let rise = crate::view::Storey::for_area(area).rise();
        let sill = p + v(0., rise, -2.19);
        roof.block(sill, v(3.45, 0.29, 3.21), 0., STONE);
        roof.block(sill + v(0., 0.16, 1.53), v(3.45, 0.054, 0.12), 0., BRASS);
        roof.block(sill + v(0., 1.42, -1.48), v(3.44, 2.62, 0.18), 0., NAVY);
        for x in [-1.12, 0., 1.12] {
            let a = sill + v(x, 0., -1.34);
            roof.block(a + up(1.5), v(0.94, 1.89, 0.12), 0., GLASS);
            roof.block(a + up(1.5), v(0.048, 1.91, 0.16), 0., BRASS);
            roof.block(a + up(1.97), v(0.95, 0.053, 0.16), 0., BRASS);
        }
        for i in 0..8 {
            roof.disk(
                sill + v(i as f32 * 0.43 - 1.51, 0.18, 1.42),
                0.041,
                0.45,
                IVORY,
            );
        }
        roof.block(sill + v(0., 0.62, 1.42), v(3.45, 0.061, 0.12), 0., BRASS);
        roof.drum(sill + v(-1.38, 0.14, 1.), 0.23, 0.153, 2.59, 16, IVORY);
        cornice(roof, sill, area);
    }
    // Break the rhythm of the street frontage with a shared recess
    // for tea, a maintenance bench or a delivery alcove.
    if matches!(j, -2 | 3) {
        match style {
            Residential | Civic => {
                m.block(p + v(0., 0.37, -3.01), v(2.72, 0.61, 0.74), 0., OAK);
                m.block(p + v(0., 0.71, -3.01), v(2.79, 0.09, 0.79), 0., STONE);
                for i in -1..=1 {
                    let a = p + v(i as f32 * 0.81, 0., -2.06);
                    m.disk(a + up(0.09), 0.076, 0.41, BRASS);
                    m.disk(a + up(0.5), 0.28, 0.09, hue);
                    m.disk(a + v(0., 0.76, -0.86), 0.081, 0.15, GLASS);
                }
                m.tree(p + v(1.18, 0.09, -1.08), 1.25, 3);
            }
            Works | Arcade => {
                for (i, (x, z)) in [(-0.89, -2.), (0., -2.), (0.79, -2.9), (-0.89, -2.92)]
                    .into_iter()
                    .enumerate()
                {
                    let a = p + v(x, 0.45, z);
                    m.block(a, v(0.81, 0.73, 0.81), 0., if i == 1 { hue } else { SHADE });
                    for dx in [-0.24, 0.24] {
                        m.block(a + Vec3::X * dx, v(0.064, 0.76, 0.85), 0., IRON);
                    }
                    m.block(a + up(0.39), v(0.24, 0.02, 0.17), 0.11, IVORY);
                }
                roof.block(q + v(0., 2.53, 1.89), v(3.4, 0.12, 2.91), 0., hue);
                for x in [-1.3, 1.3] {
                    roof.block(q + v(x, 1.31, 2.9), v(0.081, 2.48, 0.086), 0., IRON);
                }
            }
            Garden => {
                m.block(p + v(0., 0.23, -2.), v(2.93, 0.21, 2.49), 0., IVORY);
                m.block(p + v(0., 0.34, -2.), v(2.67, 0.04, 2.21), 0., WATER);
                for i in 0..6 {
                    let a =
                        p + v(0., 0.36, -2.) + radial(i as f32 * 2.4) * (0.24 + i as f32 * 0.14);
                    m.disk(a, 0.29, 0.022, JADE);
                    m.drum(a + up(0.03), 0.061, 0.16, 0.17, 6, CLAY);
                }
            }
        }
        return;
    }
    match style {
        Civic => {
            let c = p + v(-1.36, 0.09, -0.84);
            m.disk(c, 0.43, 0.21, STONE);
            roof.drum(c + up(0.21), 0.33, 0.25, 2.99, 16, IVORY);
            for h in [0.39, 2.91, 3.18] {
                roof.disk(c + up(h), 0.41, 0.12, BRASS);
            }
            roof.block(c + v(1.72, 3.39, 0.), v(3.47, 0.24, 0.95), 0., STONE);
            roof.block(c + v(1.72, 3.38, 0.49), v(3.45, 0.068, 0.04), 0., BRASS);
            roof.block(c + v(0.79, 2.33, 0.), v(0.81, 1.82, 0.09), 0., hue);
            roof.disk(c + v(0.8, 1.39, 0.), 0.14, 0.1, BRASS);
            m.block(p + v(0.25, 0.115, -2.3), v(1.75, 0.06, 2.83), 0., hue);
            for x in [-0.3, 0.43, 1.16] {
                m.block(p + v(x, 0.32, -2.53), v(0.68, 0.44, 0.76), 0., OAK);
                m.block(p + v(x, 0.65, -2.81), v(0.65, 0.51, 0.17), 0., hue);
                m.block(p + v(x, 0.53, -2.46), v(0.61, 0.09, 0.59), 0., hue);
            }
        }
        Garden => {
            for s in [-1., 1.] {
                let a = q + v(s * 1.55, 2.46, 0.24);
                roof.beam(a, a + v(-s * 1.55, 1.25, 0.), 0.12, COPPER);
                let b = p + v(s * 1.55, 0., -0.66);
                roof.beam(b, b + up(2.46), 0.087, IVORY);
                roof.beam(b + up(2.46), b + v(-s * 1.55, 3.71, 0.), 0.087, IVORY);
                roof.beam(b + up(2.46), a, 0.13, IVORY);
            }
            m.block(p + v(0., 0.23, -1.73), v(2.68, 0.33, 1.27), 0., IVORY);
            for k in 0..5 {
                let a = p + v(k as f32 * 0.53 - 1.06, 0.37, -1.72);
                m.tree(
                    a,
                    0.93 + (k % 2) as f32 * 0.49,
                    (j.unsigned_abs() + k) as usize,
                );
                m.drum(
                    a + v(0., 0.21, 0.39),
                    0.14,
                    0.09,
                    0.16,
                    7,
                    if k % 2 == 0 { CLAY } else { SUN },
                );
            }
        }
        Works => {
            let a = p + v(0., 0.1, -2.);
            m.disk(a, 1.23, 0.48, IRON);
            for h in [0.54, 1.65, 2.95] {
                roof.disk(a + up(h), 1.18, 0.14, hue);
            }
            roof.drum(a + up(0.6), 1.03, 0.73, 3.72, 16, NAVY);
            roof.drum(a + up(4.28), 0.78, 0.52, 0.34, 16, SHADE);
            for k in 0..10 {
                let t = k as f32 * std::f32::consts::TAU / 10.;
                roof.beam(
                    a + radial(t) * 1.02 + up(0.65),
                    a + radial(t) * 0.76 + up(4.27),
                    0.09,
                    BRASS,
                );
            }
            m.disk(a + up(0.47), 0.84, 0.09, NAVY);
            m.ring(a + up(0.57), 0.54, 0.09, 0.09, hue);
            for h in [0.23, 0.49] {
                m.block(
                    p + v(0., h, -0.51),
                    v(3.45, 0.2, 0.22),
                    0.,
                    if h < 0.4 { LIGHT } else { CLAY },
                );
            }
            roof.block(a + up(4.69), v(3.46, 0.49, 0.49), 0., hue);
        }
        Residential => unreachable!("residential bays have their own shell"),
        Arcade => {
            let fabric = if j % 2 == 0 { CLAY } else { COPPER };
            for i in 0..11 {
                let x = i as f32 * 0.3 - 1.5;
                let c = if i % 2 == 0 { fabric } else { IVORY };
                roof.beam(q + v(x, 2.44, 0.16), q + v(x, 1.93, 2.87), 0.301, c);
                roof.block(q + v(x, 1.74, 2.89), v(0.301, 0.39, 0.16), 0., c);
                m.block(q + v(x, 0.5, 2.33), v(0.302, 0.87, 0.91), 0., c);
                for k in 0..3 {
                    m.drum(
                        q + v(x, 0.91, 2.06 + k as f32 * 0.27),
                        0.147,
                        0.086,
                        0.18,
                        7,
                        [CLAY, JADE, SUN, RED][i / 3],
                    );
                }
            }
            roof.block(q + v(0., 3.22, 0.33), v(3.41, 0.89, 0.63), 0., fabric);
            for k in 0..4 {
                roof.block(
                    q + v(k as f32 * 0.65 - 0.97, 3.22, 0.67),
                    v(0.38, 0.48, 0.1),
                    0.,
                    LAMP,
                );
            }
        }
    }
}

fn rails(rail: &mut Batch, p: Vec3) {
    rail.block(p, v(64., 0.36, 1.24), 0., IRON);
    for x in [-11., -4., 4., 11.] {
        rail.block(p + v(x, -6., 0.), v(0.28, 12., 0.43), 0., IRON);
    }
}
fn tram(p: Vec3, underground: bool, stripe: Paint) -> Mesh {
    let mut m = Batch::enamel();
    for x in [-2.72, 0., 2.72] {
        let a = p + v(x, 0.91, 0.);
        m.block(
            a,
            v(2.59, 1.37, 1.21),
            0.,
            if underground { SHADE } else { IVORY },
        );
        m.block(a - up(0.39), v(2.62, 0.21, 1.24), 0., stripe);
        m.block(a + up(0.7), v(2.38, 0.11, 1.06), 0., GLASS);
        for i in -2..=2 {
            m.block(
                a + v(i as f32 * 0.49, 0.19, 0.),
                v(0.39, 0.52, 1.23),
                0.,
                if i == 0 { NAVY } else { LAMP },
            );
        }
    }
    m.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_slab_stays_below_the_board() {
        let mut m = Batch::enamel();
        foundation(&mut m, 14, 15);
        super::super::measure::check(&m.mesh(), |p| {
            p.y < 0. && (p.x.abs() >= 6.95 || p.z.abs() >= 7.45)
        });
    }

    #[test]
    fn shared_walls_have_one_uncut_sill_and_separate_glass() {
        use sim::sites::Building;
        let mut meshes = Assets::default();
        let mut seen = std::collections::BTreeSet::new();
        for site in Building::all().flat_map(Building::locations) {
            if !seen.insert(site.area()) {
                continue;
            }
            let Some(parts) = displays(site, &mut meshes) else {
                continue;
            };
            assert_eq!(parts.iter().filter(|(_, upper, _)| !*upper).count(), 1);
            assert_eq!(
                parts
                    .iter()
                    .any(|(_, _, skin)| *skin == Some(Skin::Windows)),
                site.area() == Area::Laboratory
            );
            for (mesh, upper, _) in parts {
                super::super::measure::check(meshes.get(&mesh).unwrap(), |p| {
                    // The nursery shift notice reaches 0.452 + 0.43 + 0.22.
                    let sill = if site.area() == Area::Glasshouse {
                        1.103
                    } else {
                        0.6
                    };
                    p.z <= -12. && (upper || p.y < sill)
                });
            }
        }
    }
}
