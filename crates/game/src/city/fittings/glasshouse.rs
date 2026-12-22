//! Seedling Walk. The partitions and plants stay on their destructible
//! sockets. The winter garden beyond the exits belongs to the edge cutaway.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const VERDIGRIS: Paint = COPPER.tint(0x175654);
const GILT: Paint = BRASS.tint(0xd89742);
const SOIL: Paint = OAK.tint(0x412e26);
const DARK_LEAF: Paint = JADE.tint(0x12543d);

mod details;

pub(super) struct Nursery {
    film: Handle<Mesh>,
    glass: [Handle<StandardMaterial>; 2],
    drops: Handle<Mesh>,
    water: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    trim: Handle<Mesh>,
    case: Handle<Mesh>,
    pots: [Handle<Mesh>; 2],
    foliage: [Handle<Mesh>; 4],
}

impl Nursery {
    pub(super) fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: Option<&mut Assets<Image>>,
    ) -> Self {
        Self {
            film: meshes.add(details::film()),
            glass: [0.26, 0.43].map(|alpha| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba(0.67, 0.93, 1., alpha),
                    alpha_mode: AlphaMode::Blend,
                    perceptual_roughness: 0.13,
                    reflectance: 0.84,
                    ..default()
                })
            }),
            drops: meshes.add(details::drops()),
            water: materials.add(StandardMaterial {
                perceptual_roughness: 0.12,
                emissive: LinearRgba::rgb(0.18, 0.39, 0.44),
                ..default()
            }),
            trim: meshes.add(details::trim()),
            metal: materials.add(images.map_or_else(
                || StandardMaterial {
                    metallic: 0.67,
                    perceptual_roughness: 0.31,
                    ..default()
                },
                |images| Skin::Brass.material(images),
            )),
            case: meshes.add(case()),
            pots: [false, true].map(|long| meshes.add(pot(long))),
            foliage: std::array::from_fn(|i| meshes.add(plant(i))),
        }
    }

    pub(super) fn install(
        &self,
        entity: &mut EntityCommands,
        piece: Piece,
        pos: GridPos,
        foliage_paint: &Handle<StandardMaterial>,
    ) -> Option<Handle<Mesh>> {
        let variety = usize::from((pos.y + pos.x / 2 + u16::from(pos.z)) % 2);
        let long = match piece {
            Window => {
                entity.with_child((
                    Mesh3d(self.film.clone()),
                    MeshMaterial3d(self.glass[variety].clone()),
                    bevy::light::NotShadowCaster,
                ));
                entity.with_child((
                    Mesh3d(self.trim.clone()),
                    MeshMaterial3d(self.metal.clone()),
                ));
                return Some(self.case.clone());
            }
            Fern => 0,
            Planter => {
                entity.with_child((
                    Name::new("Nursery drippers"),
                    motion::Moving::Irrigation,
                    Mesh3d(self.drops.clone()),
                    MeshMaterial3d(self.water.clone()),
                    Transform::from_scale(Vec3::splat(0.001)),
                    bevy::light::NotShadowCaster,
                ));
                1
            }
            _ => return None,
        };
        entity.with_child((
            motion::Moving::Fitting(piece),
            Mesh3d(self.foliage[2 * long + variety].clone()),
            MeshMaterial3d(foliage_paint.clone()),
        ));
        Some(self.pots[long].clone())
    }
}

// The valve opens for three drops every four seconds. The nozzles are
// 0.25 tiles above the bed. Gravity accelerates each drop into the soil.
pub(super) fn drip(t: f32) -> Transform {
    let cycle = t.rem_euclid(4.);
    let fall = (cycle % 0.42) / 0.32;
    let active = cycle < 1.26 && fall < 1.;
    if !active {
        return Transform::from_xyz(0., 0.51, 0.).with_scale(Vec3::splat(0.001));
    }
    Transform::from_xyz(0., 0.79 - 0.25 * fall * fall, 0.).with_scale(Vec3::new(1., 1. + fall, 1.))
}

// Opaline lower panes keep the sight boundary solid. The highlights and
// beads sit just inside the impact plane used by the crack overlay.
fn case() -> Mesh {
    let mut m = Batch::enamel();
    m.block(up(0.09), v(1., 0.18, 1.), 0., STONE);
    m.block(up(0.75), v(0.93, 1.14, 0.93), 0., GLASS.tint(0x215159));
    for (y, h, paint) in [
        (0.23, 0.14, VERDIGRIS),
        (1.02, 0.042, IVORY),
        (1.28, 0.076, VERDIGRIS),
    ] {
        m.block(up(y), v(0.998, h, 0.998), 0., paint);
    }
    m.block(up(1.331), v(0.89, 0.026, 0.89), 0., GLASS.tint(0x91ccd2));
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        let point = |x, y, z| tangent(a) * x + up(y) + radial(a) * z;
        m.block(point(0.46, 0.76, 0.46), v(0.078, 1.06, 0.078), a, IVORY);
        m.block(point(0., 0.79, 0.484), v(0.031, 0.95, 0.028), a, VERDIGRIS);
        m.block(point(0., 1.348, 0.22), v(0.035, 0.016, 0.45), a, IVORY);
        for x in [-0.22, 0.22] {
            m.block(
                point(x, 1.13, 0.475),
                v(0.41, 0.21, 0.001),
                a,
                GLASS.tint(0x75b7b6),
            );
            // Fine condensation at the cold top edge of each pane.
            for j in 0..13 {
                let len = 0.018 + ((j * 7 + i * 3) % 13) as f32 * 0.007;
                let dx = x + 0.029 * (j as f32 - 6.);
                let at = |delta, y| point(dx + delta, y, 0.473);
                m.quad(
                    [
                        at(-0.005, 1. - len),
                        at(0.004, 1. - len),
                        at(0.008, 1.),
                        at(-0.011, 1.),
                    ],
                    GLASS.tint(0x74adad),
                );
                let bead = at(0., 1. - len);
                m.drum(
                    bead - up(0.009),
                    0.004,
                    0.009,
                    0.009,
                    5,
                    GLASS.tint(0xd9faff),
                );
            }
        }
    }
    m.mesh()
}

fn pot(long: bool) -> Mesh {
    let mut m = Batch::enamel();
    m.block(up(0.075), v(1., 0.15, 1.), 0., STONE);
    if long {
        m.block(up(0.32), v(0.84, 0.34, 0.74), 0., IVORY);
        m.block(up(0.486), v(0.93, 0.086, 0.83), 0., VERDIGRIS);
        // Small patches where the glaze has worn away at the lip.
        for (x, width) in [(-0.41, 0.043), (-0.35, 0.013), (0.14, 0.054), (0.42, 0.028)] {
            m.block(v(x, 0.523, 0.412), v(width, 0.014, 0.009), 0., STONE);
        }
        // Keep the soil at the shared planter wear height so damage shows.
        m.block(up(0.527), v(0.84, 0.012, 0.74), 0., SOIL);
        // Bark chips and darker soil under the two outlets.
        for x in [-0.31, 0.31] {
            m.disk(v(x, 0.533, 0.255), 0.082, 0.001, SOIL.tint(0x291f20));
        }
        for i in 0..65 {
            let x = 0.012 * ((i * 23) % 67) as f32 - 0.39;
            let z = 0.010 * ((i * 41) % 71) as f32 - 0.35;
            let paint = [
                SOIL.tint(0x5c4534),
                SOIL.tint(0x73573c),
                SOIL.tint(0x2c2623),
            ];
            m.block(
                v(x, 0.535, z),
                v(0.027, 0.006, 0.013),
                i as f32 * 2.4,
                paint[i % 3],
            );
        }
        // Brass feed pipe with a pair of drippers.
        m.beam(v(-0.44, 0.57, 0.36), v(0.44, 0.57, 0.36), 0.035, GILT);
        for x in [-0.31, 0.31] {
            m.disk(v(x, 0.52, 0.36), 0.025, 0.32, VERDIGRIS);
            m.beam(v(x, 0.84, 0.36), v(x, 0.84, 0.255), 0.032, GILT);
            m.disk(v(x, 0.79, 0.255), 0.023, 0.062, GILT);
        }
    } else {
        m.drum(up(0.15), 0.27, 0.4, 0.26, 12, CLAY.tint(0xb6502d));
        m.disk(up(0.38), 0.41, 0.07, IVORY);
        m.disk(up(0.405), 0.414, 0.018, GILT);
        m.disk(up(0.45), 0.36, 0.01, SOIL);
    }
    // School collection slips, still waiting beside the pots.
    m.beam(v(0.17, 0.43, -0.28), v(0.17, 0.64, -0.28), 0.016, OAK);
    m.block(v(0.17, 0.62, -0.28), v(0.14, 0.083, 0.012), 0., IVORY);
    m.block(v(0.17, 0.64, -0.28), v(0.11, 0.012, 0.014), 0., work::PLUM);
    m.mesh()
}

// A folded blade has a bright ridge and a darker underside. Each whole
// rosette moves about the existing soil pivot, including its flowers.
fn rosette(m: &mut Batch, p: Vec3, radius: f32, height: f32, seed: usize) {
    let colors = [
        DARK_LEAF,
        JADE.tint(0x41843c),
        JADE.tint(0x77a632),
        JADE.tint(0x238367),
    ];
    for i in 0..15 {
        let angle = (i as f32 + seed as f32 * 0.53) * 2.4;
        let spread = 1. - (i % 5) as f32 * 0.16;
        let lean = 0.12 * (angle * 3.1).sin();
        let broad = if seed % 2 == 1 { 1.43 } else { 1.14 };
        let blade = |j: usize| {
            let t = j as f32 / 4.;
            let curl = t * (1.55 - (0.55 + 0.82 * spread) * t);
            let centre = p
                + radial(angle + lean * t) * radius * spread * t
                + up(height * curl * (1. + lean));
            let width = [0., 0.18, 0.24, 0.16, 0.][j] * radius * broad;
            [-1., 0., 1.].map(|side: f32| {
                centre + tangent(angle) * width * side - up(width * 0.42 * side.abs())
            })
        };
        let paint = colors[(i + seed) % 4];
        for j in 0..4 {
            let a = blade(j);
            let b = blade(j + 1);
            for k in 0..2 {
                let mut face = [a[k + 1], a[k], b[k], b[k + 1]];
                m.quad(face, paint);
                face.reverse();
                m.quad(face, DARK_LEAF);
            }
        }
    }
    if seed.is_multiple_of(2) {
        for i in 0..3 {
            let tip =
                p + radial(i as f32 * 2.1) * radius * 0.41 + up(height * (0.68 + i as f32 * 0.09));
            m.beam(p, tip, radius * 0.027, JADE);
            for j in 0..5 {
                let end = tip + (radial(j as f32 * TAU / 5.) + up(0.62)) * radius * 0.17;
                m.beam(
                    tip,
                    end,
                    radius * 0.096,
                    if seed == 0 {
                        work::PLUM.tint(0xd74376)
                    } else {
                        SUN
                    },
                );
            }
            m.disk(tip, radius * 0.064, radius * 0.15, BRASS);
        }
    }
}

fn plant(i: usize) -> Mesh {
    let mut m = Batch::enamel();
    if i < 2 {
        rosette(&mut m, up(0.46), 0.45, if i == 0 { 0.86 } else { 1.12 }, i);
    } else {
        for x in [-0.21, 0.21] {
            rosette(
                &mut m,
                v(x, 0.533, 0.),
                0.26,
                if i == 2 { 0.43 } else { 0.59 },
                i,
            );
        }
    }
    m.mesh()
}

// Parallel spans over the nursery and the adjoining bays. The outer spans
// cast into the hall at an angle, even when the near arcade is cut away.
pub(super) fn roof() -> Mesh {
    let mut m = Batch::enamel();
    let crown = |i: i32, z| {
        let x = i as f32 * 2.45;
        v(12. + x, 11.6 - 0.0105 * x * x, z)
    };
    for i in -7..=7 {
        m.beam(crown(i, -10.), crown(i, 28.), 0.098, IVORY);
    }
    for row in -2..=6 {
        let z = 4.6 * row as f32 + 1.8;
        for i in -7..7 {
            m.beam(crown(i, z), crown(i + 1, z), 0.185, IVORY);
            m.beam(crown(i, z + 0.35), crown(i + 1, z + 0.35), 0.066, IVORY);
        }
    }
    m.mesh()
}

// The barrel vault stops at the section boundary. Its front rib and the
// winter garden behind it disappear together on the camera side.
pub(super) fn arcade(m: &mut Batch, gate: f32) {
    // Further out, pale panes of the Canopy close the gaps between towers.
    // Wind the inside faces towards the walk so the reverse view stays open.
    for i in -5..5 {
        let a = i as f32 * 6.;
        let b = a + 6.;
        let point = |x, y| v(x, y, -30.);
        m.quad(
            [point(a, -12.), point(b, -12.), point(b, 26.), point(a, 26.)],
            GLASS.tint(0xc1e6e8),
        );
        m.beam(point(a, -12.), point(a, 26.), 0.15, IVORY);
    }
    for y in [3., 11., 19.] {
        m.beam(v(-30., y, -30.), v(30., y, -30.), 0.19, IVORY);
    }
    let origin = v(gate, 3.15, -12.46);
    let depth = Vec3::NEG_Z * 3.3;
    let radius = 3.72;
    let ray = |i: i32| {
        let a = i as f32 * std::f32::consts::PI / 24.;
        v(a.cos(), a.sin(), 0.)
    };
    for i in 0..24 {
        let a = ray(i);
        let b = ray(i + 1);
        let c = [0xa1dcd7, 0x83c6cc, 0x65adbb, 0xb4e6df][(i / 2 % 4) as usize];
        let left = origin + a * radius;
        let right = origin + b * radius;
        m.quad(
            [left, left + depth, right + depth, right],
            GLASS.tint(0x48919d),
        );
        m.quad([origin, left, right, origin], GLASS.tint(c));
        for (r, w, paint) in [
            (radius, 0.19, IVORY),
            (radius - 0.24, 0.068, GILT),
            (2.23, 0.067, VERDIGRIS),
            (1.15, 0.112, IVORY),
        ] {
            m.beam(origin + a * r, origin + b * r, w, paint);
        }
        if i % 2 == 0 {
            m.beam(origin + a * 0.38, left, 0.063, IVORY);
            m.beam(left, left + depth, 0.081, VERDIGRIS);
        }
    }
    // Brass sunburst at the spring line and a pendant above the public way.
    m.block(origin, v(7.64, 0.18, 0.34), 0., IVORY);
    m.block(origin + up(-0.12), v(7.58, 0.075, 0.36), 0., GILT);
    for i in 0..12 {
        let a = ray(2 * i);
        let b = ray(2 * i + 2);
        let q = origin + Vec3::Z * 0.2;
        m.quad([q, q + a * 0.64, q + b * 0.64, q], SUN);
        m.beam(q + a * 0.64, q + b * 0.64, 0.048, VERDIGRIS);
        m.beam(q + a * 0.74, q + a * 0.96, 0.048, GILT);
    }
    m.disk(origin - up(0.37), 0.056, 0.32, GILT);
    m.drum(origin - up(0.52), 0.25, 0.125, 0.19, 12, IVORY);
    m.disk(origin - up(0.59), 0.19, 0.072, SUN);

    // A second bank of glazing at the end of the connecting bridge.
    let end = v(gate, 0., -24.);
    m.block(end + up(4.5), v(4.1, 11., 0.25), 0., GLASS.tint(0xb5e5df));
    for x in -2..=2 {
        m.block(end + v(x as f32, 4.5, 0.18), v(0.086, 11., 0.12), 0., IVORY);
    }
    for side in [-1., 1.] {
        let foot = v(gate + side * radius, 0., -12.46);
        m.disk(foot, 0.4, 0.32, VERDIGRIS);
        m.drum(foot + up(0.32), 0.28, 0.21, 2.47, 16, IVORY);
        for h in [0.34, 2.75, 2.93] {
            m.disk(foot + up(h), 0.32, 0.115, GILT);
        }
        m.disk(foot + up(2.84), 0.37, 0.13, IVORY);
        for k in 0..6 {
            let a = k as f32 * 0.98;
            m.beam(
                foot + radial(a) * 0.28 + up(0.4),
                foot + radial(a) * 0.21 + up(2.75),
                0.039,
                STONE,
            );
        }
        // Plum standards carrying Amarant's six-petal flower.
        let flag = v(gate + side * 2.38, 1.98, -12.25);
        m.block(flag, v(0.83, 1.84, 0.048), 0., work::PLUM);
        for h in [-0.84, 0.9] {
            m.block(flag + up(h), v(0.86, 0.047, 0.065), 0., GILT);
        }
        m.block(flag + up(0.97), v(0.048, 0.13, 0.048), 0., GILT);
        let centre = flag + v(0., 0.29, 0.032);
        for j in 0..6 {
            let a = j as f32 * TAU / 6.;
            let petal = v(a.cos(), a.sin(), 0.);
            m.beam(centre + petal * 0.096, centre + petal * 0.267, 0.116, IVORY);
        }
        m.block(centre, v(0.117, 0.117, 0.053), 0., SUN);
        m.block(flag + v(0., -0.27, 0.03), v(0.024, 0.54, 0.024), 0., GILT);
        details::trailing(m, v(gate + side * 3.2, 2.98, -12.21), side);
        let pan = origin + v(side * 2.64, -1.53, -0.13);
        m.block(pan, v(2.02, 3.05, 0.11), 0., GLASS.tint(0x4d9297));
        for x in [-0.95, -0.33, 0.33, 0.95] {
            m.block(pan + v(x, 0., 0.08), v(0.055, 3., 0.09), 0., IVORY);
        }
        for h in [0.32, 1.02, 2.51] {
            m.block(
                pan + v(0., h - 1.62, 0.08),
                v(2.04, 0.07, 0.09),
                0.,
                VERDIGRIS,
            );
        }
    }
}

pub(super) fn bay(base: &mut Batch, high: &mut Batch, p: Vec3, j: i32) {
    let q = p + v(0., 0., -3.87);
    let h = if j.abs() == 1 { 3.18 } else { 4.36 };
    high.block(q + up(h / 2.), v(3.45, h, 0.09), 0., GLASS.tint(0x70b6bf));
    for i in -2_i32..=2 {
        let a = q + v(i as f32 * 0.853, 0., 0.065);
        high.block(a + up(h / 2.), v(0.07, h, 0.11), 0., IVORY);
        let b = a + up(h);
        let c = b + v(0., -0.85, 3.13);
        if i < 2 {
            let dx = Vec3::X * 0.854;
            high.quad(
                [b, c, c + dx, b + dx],
                GLASS.tint(if i % 2 == 0 { 0x70bfc3 } else { 0x599ba9 }),
            );
        }
        high.beam(b, c, 0.086, IVORY);
        if i.abs() == 2 && j.abs() > 1 {
            high.beam(c, c.with_y(0.), 0.095, IVORY);
        }
    }
    for y in [0.47, 1.62, h - 0.08] {
        high.block(q + v(0., y, 0.13), v(3.45, 0.073, 0.13), 0., VERDIGRIS);
    }
    high.block(q + v(0., h - 0.85, 3.13), v(3.45, 0.12, 0.16), 0., GILT);
    if j.abs() > 1 {
        for side in [-1., 1.] {
            details::trailing(high, p + v(1.1 * side, h - 0.91, -0.66), side);
        }
    }
    let bed = p + v(0., 0.09, -2.22);
    base.block(bed + up(0.17), v(3.24, 0.34, 1.88), 0., IVORY);
    base.block(bed + up(0.34), v(3.26, 0.06, 1.9), 0., VERDIGRIS);
    base.block(bed + up(0.37), v(3.06, 0.018, 1.7), 0., SOIL);
    for i in 0..4 {
        let root = bed + v(i as f32 * 0.74 - 1.11, 0.37, -0.13);
        let seed = (i + j.unsigned_abs()) as usize;
        rosette(high, root, 0.69, 1.32 + (seed % 3) as f32 * 0.48, seed);
        // Low ground cover stays visible when the tall specimens cut away.
        let front = root + v(0., 0.01, 0.59);
        for k in 0..9 {
            let a = k as f32 * 2.4;
            let tip = front + radial(a) * 0.36 + up(0.13 + 0.058 * (k % 3) as f32);
            let w = tangent(a) * 0.12;
            let mid = (front + tip) * 0.5 + up(0.09);
            base.quad(
                [front, mid - w, tip, mid + w],
                [JADE, GRASS, DARK_LEAF][(k + seed) % 3],
            );
        }
    }
    // Teak seats on the sheltered edge of each outer bed.
    if j.abs() == 3 {
        let seat = p + v(0., 0., -0.68);
        for x in [-0.92, 0.92] {
            base.block(seat + v(x, 0.21, 0.), v(0.093, 0.38, 0.47), 0., VERDIGRIS);
        }
        details::bench(base, seat + up(0.452), j > 0);
        for z in [-0.22, -0.075, 0.075, 0.22] {
            base.block(seat + v(0., 0.42, z), v(2.48, 0.063, 0.132), 0., OAK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .copied()
            .map(Vec3::from_array)
    }

    #[test]
    fn irrigation_accelerates_then_rests_inside_the_bed() {
        let y = |t| drip(t).translation.y;
        assert!(y(0.) > y(0.1));
        assert!(y(0.1) - y(0.2) > y(0.) - y(0.1));
        for t in [0.05, 0.47, 0.89] {
            assert!(y(t) > 0.77);
        }
        for t in [0.38, 0.81, 1.26, 3.99] {
            assert!(y(t) < 0.53);
        }
        assert_eq!(drip(0.), drip(4.));
    }

    #[test]
    fn nursery_fits_the_destroyed_cell_and_clears_the_gallery() {
        let ceiling = crate::view::Storey::for_area(Area::Glasshouse).rise() - 0.11;
        for mesh in [
            case(),
            details::film(),
            details::trim(),
            pot(false),
            pot(true),
            plant(0),
            plant(1),
            plant(2),
            plant(3),
        ] {
            for p in points(&mesh) {
                assert!(p.x.abs() <= 0.5 && p.z.abs() <= 0.5, "{p:?}");
                assert!((0.0..ceiling).contains(&p.y));
            }
        }
    }

    #[test]
    fn winter_garden_stays_beyond_the_playable_edge() {
        for gate in [-0.5, 0.5] {
            let mut high = Batch::enamel();
            let mut base = Batch::enamel();
            arcade(&mut high, gate);
            for j in [-3, -2, -1, 1, 2, 3] {
                bay(&mut base, &mut high, v(j as f32 * 3.45, 0., -12.), j);
            }
            for mesh in [base.mesh(), high.mesh()] {
                assert!(points(&mesh).all(|p| p.is_finite() && p.z <= -12.));
            }
        }
    }
}
