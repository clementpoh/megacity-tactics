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
const LAMP: Paint = IVORY.tint(0xffdf83);

#[derive(Component)]
pub(crate) struct Edge(Option<Vec3>);

#[derive(Component)]
pub(crate) struct Tram(Vec3);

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
    mut last: Local<Option<(Location, sim::objectives::Task)>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Res<crate::MapAssets>,
    mut edges: Query<(Entity, &Edge, &mut Visibility)>,
) {
    let dispatch = sim
        .as_ref()
        .and_then(|s| Some((s.location()?, s.start().battle()?.objective().task())));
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
    let Some((site, task)) = dispatch else { return };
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
    let mat = palette.piece(match site.area().architecture() {
        Works if site.area() == Area::Tunnels => Skin::Marble,
        Works => Skin::Concrete,
        Residential => Skin::Oak,
        Garden | Arcade => Skin::Porcelain,
        Civic => Skin::Marble,
    });
    // Work lamps mark the depth of the shafts. The garden has a cool
    // daylight wash and the flats are lit by amber stairwell lamps.
    let (tint, power) = if site.floor() < 0 {
        (0xff812b, 98000.)
    } else {
        match site.area().architecture() {
            Garden => (0x8effbc, 58000.),
            Residential => (0xffaf59, 78000.),
            Arcade => (0xffca71, 48000.),
            _ => (0xffe7bb, 34000.),
        }
    };
    let (tint, power) = match site.area() {
        Area::Glasshouse => (0xaeebe7, 26000.),
        Area::Hospital => (0xc9ebff, 66000.),
        Area::Factory => (0xffad56, 82000.),
        _ => (tint, power),
    };
    let brightness = match identity::finish(site) {
        identity::Finish::Inlaid => 1.16,
        identity::Finish::Patched => 0.83,
        identity::Finish::Plain => 1.,
    };
    // Keep the lobby lamps under the first gallery, even in the flats.
    let rise = crate::view::Storey::for_area(site.area()).rise();
    for (x, z) in [
        (f32::from(site.entrance()) + 1., 2.),
        (12., 12.),
        (18., 17.),
    ] {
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
    let car = (!matches!(site.area(), Area::Assembly | Area::Tunnels))
        .then(|| meshes.add(tram(site.floor() < 0, livery(owner))));
    let lamps = (site.area() == Area::Tunnels).then(|| meshes.add(caisson::shaft::lamps()));
    for i in 0..4 {
        let yaw = FRAC_PI_2 * i as f32;
        let transform = Transform::from_xyz(12., 0., 12.).with_rotation(Quat::from_rotation_y(yaw));
        let gate = if matches!(i, 0 | 3) { 0.5 } else { -0.5 };
        let mut base = Batch::enamel();
        let mut high = Batch::enamel();
        if i == 0 {
            // A neutral shadow plane conceals the void under unseen cells.
            base.block(up(-0.24), v(24., 0.32, 24.), 0., DARK);
            threshold(&mut base, site, owner);
            traces::incident(&mut base, site, task);
        }
        edge(
            &mut base,
            &mut high,
            site,
            gate,
            i,
            address.wrapping_add(i * 7),
        );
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
            rails(&mut high);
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
fn edge(base: &mut Batch, high: &mut Batch, site: Location, gate: f32, quarter: u32, address: u32) {
    let north = quarter == 0;
    let hue = tiles::trim(site.area());
    let wall = if site.floor() < 0 {
        IRON
    } else {
        SHADE.tint(0xb6a086)
    };
    base.block(v(0., -0.19, -12.09), v(24., 0.51, 0.18), 0., BRASS);
    if north {
        lift_bank(high, site, gate);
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
    if site.area() == Area::Glasshouse {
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
        if lift {
            base.block(p + v(0., -0.36, -2.32), v(3.46, 0.41, 4.6), 0., IRON);
        } else {
            base.block(p + v(0., -0.18, -2.32), v(3.45, 0.52, 4.55), 0., wall);
            base.block(p + v(0., 0.095, -0.31), v(3.4, 0.035, 0.16), 0., hue);
            if site.area() == Area::Glasshouse {
                glasshouse::bay(base, high, p, j);
            } else {
                bay(base, high, p, site.area(), j);
            }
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

fn bay(m: &mut Batch, roof: &mut Batch, p: Vec3, area: Area, j: i32) {
    let style = area.architecture();
    let hue = tiles::trim(area);
    let wall = match style {
        Works => IRON,
        Garden => COPPER,
        Residential => OAK,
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
    if matches!(area, Area::Hospital | Area::Factory) && j.abs() != 2 {
        work_bay(m, roof, p, area, j);
        return;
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
        Residential => {
            m.block(p + v(0., 0.11, -2.35), v(2.37, 0.04, 2.28), 0., hue);
            m.block(p + v(-0.79, 0.31, -2.13), v(0.94, 0.47, 1.83), 0., OAK);
            m.block(
                p + v(-0.79, 0.57, -2.13),
                v(0.93, 0.19, 1.78),
                0.,
                if j % 2 == 0 { GLASS } else { CLAY },
            );
            m.block(p + v(-0.79, 0.71, -2.77), v(0.79, 0.21, 0.43), 0., IVORY);
            m.disk(p + v(0.65, 0.1, -1.84), 0.13, 0.46, OAK);
            m.disk(p + v(0.65, 0.56, -1.84), 0.53, 0.09, STONE);
            m.disk(p + v(0.46, 0.65, -1.84), 0.075, 0.14, RED);
            m.tree(p + v(1.14, 0.08, -3.), 1.21, j.unsigned_abs() as usize);
            roof.block(q + v(0., 2.31, 1.51), v(3.07, 0.032, 0.035), 0., OAK);
            for k in 0..4 {
                roof.block(
                    q + v(k as f32 * 0.57 - 0.82, 2.03, 1.51),
                    v(0.49, 0.59, 0.04),
                    0.,
                    [CLAY, IVORY, COPPER, SUN][k],
                );
            }
        }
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

fn work_bay(m: &mut Batch, roof: &mut Batch, p: Vec3, area: Area, j: i32) {
    if area == Area::Hospital {
        let bed = p + v(-0.28, 0., -2.2);
        m.block(bed + up(0.34), v(0.97, 0.49, 1.86), 0., IRON);
        m.block(bed + up(0.64), v(1.06, 0.16, 2.04), 0., IVORY);
        m.block(bed + v(0., 0.747, -0.69), v(0.84, 0.17, 0.5), 0., STONE);
        m.block(
            bed + v(0., 0.748, 0.24),
            v(1.07, 0.085, 1.37),
            0.,
            work::PLUM,
        );
        m.block(bed + v(0., 0.797, 0.6), v(1.08, 0.03, 0.12), 0., IVORY);
        let tray = bed + v(1., 0., -0.56);
        m.block(tray + up(0.45), v(0.62, 0.74, 0.62), 0., IVORY);
        m.disk(tray + up(0.83), 0.128, 0.231, COPPER);
        roof.block(p + v(-1.26, 2.38, -2.11), v(0.066, 0.07, 2.83), 0., BRASS);
        for i in 0..if j > 0 { 6 } else { 11 } {
            roof.block(
                p + v(
                    -1.26 + (i % 2) as f32 * 0.055,
                    1.4,
                    -3.32 + i as f32 * 0.231,
                ),
                v(0.09, 1.93, 0.24),
                0.,
                if i % 2 == 0 { COPPER } else { GLASS },
            );
        }
    } else {
        m.block(p + v(0., 0.45, -1.85), v(3.4, 0.68, 1.13), 0., IRON);
        for i in 0..12 {
            m.block(
                p + v(i as f32 * 0.28 - 1.54, 0.8, -1.85),
                v(0.205, 0.1, 1.09),
                0.,
                SHADE,
            );
        }
        let parcel = p + v(j as f32 * 0.24, 1.18, -1.85);
        m.block(parcel, v(0.91, 0.65, 0.71), 0., CLAY);
        m.block(parcel, v(0.12, 0.67, 0.72), 0., STONE);
        for s in [-1., 1.] {
            roof.block(p + v(s * 1.48, 1.62, -1.86), v(0.19, 3.15, 0.32), 0., IRON);
        }
        roof.block(p + v(0., 3.04, -1.86), v(3.46, 0.32, 0.42), 0., LIGHT);
        roof.block(p + v(0., 2.76, -1.86), v(0.69, 0.32, 0.48), 0., IRON);
        roof.disk(p + v(0., 2.17, -1.86), 0.058, 0.47, BRASS);
        roof.disk(p + v(0., 2.09, -1.86), 0.32, 0.13, CLAY);
    }
}

fn rails(rail: &mut Batch) {
    let p = v(0., 3.36, -16.46);
    rail.block(p, v(64., 0.36, 1.24), 0., IRON);
    for x in [-11., -4., 4., 11.] {
        rail.block(p + v(x, -6., 0.), v(0.28, 12., 0.43), 0., IRON);
    }
}
fn tram(underground: bool, stripe: Paint) -> Mesh {
    let mut m = Batch::enamel();
    let p = v(0., 3.36, -16.46);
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
