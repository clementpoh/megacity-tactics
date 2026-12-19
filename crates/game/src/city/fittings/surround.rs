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

pub(crate) fn show_surround(
    sim: Option<Res<crate::battle_view::BattleSim>>,
    rig: Res<crate::camera::CameraRig>,
    mut last: Local<Option<Location>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut edges: Query<(Entity, &Edge, &mut Visibility)>,
) {
    let site = sim.and_then(|s| s.location());
    let (x, z) = rig.screen_forward();
    let visible = |normal: Option<Vec3>| {
        if normal.is_none_or(|n| n.dot(v(x, 0., z)) < 0.08) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    if *last == site {
        for (_, edge, mut vis) in &mut edges {
            vis.set_if_neq(visible(edge.0));
        }
        return;
    }
    *last = site;
    for (e, _, _) in &edges {
        commands.entity(e).despawn();
    }
    let Some(site) = site else { return };
    let mat = materials.add(StandardMaterial {
        perceptual_roughness: 0.73,
        ..default()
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
    for (x, z) in [
        (f32::from(site.entrance()) + 1., 2.),
        (12., 12.),
        (18., 17.),
    ] {
        commands.spawn((
            PointLight {
                color: color(tint),
                intensity: power,
                range: 7.,
                radius: 0.34,
                ..default()
            },
            Transform::from_xyz(x, 2.81, z),
            Edge(None),
        ));
    }
    for i in 0..4 {
        let yaw = FRAC_PI_2 * i as f32;
        let transform = Transform::from_xyz(12., 0., 12.).with_rotation(Quat::from_rotation_y(yaw));
        let gate = if matches!(i, 0 | 3) { 0.5 } else { -0.5 };
        let mut base = Batch::enamel();
        let mut high = Batch::enamel();
        if i == 0 {
            // A neutral shadow plane conceals the void under unseen cells.
            base.block(up(-0.24), v(24., 0.32, 24.), 0., DARK);
            threshold(&mut base, site);
        }
        edge(&mut base, &mut high, site, gate, i == 0);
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

// Numerals on both sides of the lift lintel identify the actual city floor.
fn threshold(m: &mut Batch, site: Location) {
    let hue = tiles::accent(site.area().architecture());
    let p = v(f32::from(site.entrance()) - 11., 0., -12.);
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
    let label = site.floor_label(0);
    for (k, c) in label.chars().enumerate() {
        let bits = match c {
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
        };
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
fn edge(base: &mut Batch, high: &mut Batch, site: Location, gate: f32, north: bool) {
    let style = site.area().architecture();
    let hue = tiles::accent(style);
    let wall = if site.floor() < 0 {
        IRON
    } else {
        SHADE.tint(0xb6a086)
    };
    base.block(v(0., -0.19, -12.09), v(24., 0.51, 0.18), 0., BRASS);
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
            bay(base, high, p, style, j);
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
                if (k + j) % 3 == 0 {
                    high.block(q + v(s * 0.73, 0.23, 0.08), v(1.22, 0.51, 0.05), 0., LAMP);
                }
            }
        }
    }
}
fn bay(m: &mut Batch, roof: &mut Batch, p: Vec3, style: Architecture, j: i32) {
    let hue = tiles::accent(style);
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
                m.block(p + v(x, 0.65, -2.81), v(0.65, 0.51, 0.17), 0., RED);
                m.block(p + v(x, 0.53, -2.46), v(0.61, 0.09, 0.59), 0., RED);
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
