//! The East apartments. The closed blue doors belong to the surrounding
//! court. Inside the grid, only real doors should look like entrances.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
mod breakfast;
mod rooms;
pub use breakfast::FlatKey;
pub(super) use breakfast::{shelf, steam};
pub(super) struct Apartment {
    rooms: rooms::Rooms,
    service: breakfast::Service,
}
impl Apartment {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            rooms: rooms::Rooms::new(meshes),
            service: breakfast::Service::new(meshes, materials),
        }
    }
    pub(super) fn install(
        &self,
        entity: &mut EntityCommands,
        fit: Fitting,
        pos: GridPos,
    ) -> Option<Handle<Mesh>> {
        if matches!(fit, Fitting::Desk(_)) {
            self.service.serve(entity);
        }
        if let Fitting::Furniture(piece) = fit {
            return self.rooms.get(piece, pos);
        }
        None
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const BLUE: Paint = NAVY.tint(0x16485a);
const TILE: Paint = CLAY.tint(0xe79366);
const CREAM: Paint = IVORY.tint(0xffedce);
const HONEY: Paint = OAK.tint(0xd8a269);
const TEAL: Paint = COPPER.tint(0x29635d);
const BRONZE: Paint = BRASS.tint(0x945825);
const GOLD: Paint = BRASS.tint(0xffc677);

// The plane of a round lamp is vertical. Build a stepped, fluted lens.
fn roundel(m: &mut Batch, p: Vec3, r: f32, c: Paint) {
    let at = |i: usize| {
        let a = i as f32 * TAU / 24.;
        p + v(a.cos() * r, a.sin() * r, 0.)
    };
    for i in 0..24 {
        m.quad([p, at(i), at(i + 1), p], c);
    }
}

fn doorway(m: &mut Batch, p: Vec3, vacant: bool) {
    let block = |m: &mut Batch, x, y, z, w, h, d, c| m.block(p + v(x, y, z), v(w, h, d), 0., c);
    block(m, 0., 0.92, -0.11, 3.45, 1.86, 0.2, CREAM);
    block(m, 0., 0.09, 0., 3.45, 0.18, 0.07, HONEY);
    // Scalloped apricot tiles over each lintel.
    for i in -15_i32..=15 {
        let rows = match i.abs() {
            0 | 1 => 5,
            2 => 4,
            3 | 4 => 3,
            5 => 2,
            _ => 1,
        };
        for j in 0..rows {
            block(
                m,
                i as f32 * 0.111,
                1.323 + j as f32 * 0.109,
                0.,
                0.104,
                0.102,
                0.028,
                if (i + j) % 3 == 0 {
                    CLAY.tint(0xf2ae7e)
                } else {
                    TILE
                },
            );
        }
    }
    block(m, 0., 0.63, 0.024, 0.876, 1.29, 0.075, NAVY);
    block(m, 0., 0.626, 0.069, 0.769, 1.23, 0.037, BLUE);
    for s in [-1., 1.] {
        block(m, 0.323 * s, 0.63, 0.092, 0.016, 1.057, 0.012, TEAL);
        block(m, 0., 0.63 + 0.521 * s, 0.091, 0.647, 0.016, 0.012, TEAL);
    }
    block(m, -0.319, 0.535, 0.104, 0.064, 0.188, 0.014, BRONZE);
    m.disk(p + v(-0.32, 0.539, 0.137), 0.032, 0.049, GOLD);
    roundel(m, p + v(0., 0.822, 0.098), 0.016, GOLD);
    roundel(m, p + v(0., 0.822, 0.099), 0.009, NAVY);
    let light = p + v(0., 1.509, 0.022);
    roundel(m, light, 0.161, BRONZE);
    roundel(m, light + Vec3::Z * 0.004, 0.14, GOLD);
    roundel(m, light + Vec3::Z * 0.008, 0.124, LIGHT.tint(0xffefa8));
    for i in -4..=4 {
        let x = i as f32 * 0.024;
        block(
            m,
            x,
            1.509,
            0.032,
            0.008,
            2. * (0.0144 - x * x).sqrt(),
            0.005,
            IVORY,
        );
    }
    block(
        m,
        -0.669,
        0.836,
        0.013,
        0.226,
        0.099,
        0.015,
        if vacant { SHADE.tint(0xe1c59c) } else { GOLD },
    );
    if !vacant {
        block(m, -0.669, 0.836, 0.023, 0.185, 0.067, 0.009, BLUE);
    }
    for x in [-1.25, 1.25] {
        block(m, x, 0.825, 0.019, 0.665, 0.84, 0.054, BRONZE);
        block(
            m,
            x,
            0.825,
            0.052,
            0.598,
            0.774,
            0.023,
            GLASS.tint(0x81a59d),
        );
        for j in -2..=2 {
            block(
                m,
                x + j as f32 * 0.118,
                0.825,
                0.068,
                0.022,
                0.782,
                0.021,
                CREAM,
            );
        }
        block(m, x, 0.422, 0.097, 0.727, 0.055, 0.151, CREAM);
    }
}

fn box_garden(m: &mut Batch, p: Vec3) {
    m.block(p, v(0.84, 0.171, 0.23), 0., CLAY);
    m.block(p + up(0.072), v(0.889, 0.066, 0.26), 0., TILE);
    for i in 0..6 {
        let root = p + v(i as f32 * 0.144 - 0.36, 0.1, 0.05);
        let n = 3 + (i * 5) % 4;
        let at = |j: i32| {
            root + v(
                0.049 * ((i + j) as f32 * 1.94).sin(),
                0.097 - 0.08 * j as f32,
                0.131 + 0.02 * (j as f32).sin(),
            )
        };
        for j in 0..n {
            let q = at(j);
            if j > 0 {
                m.beam(at(j - 1), q, 0.012, TEAL);
            }
            let side = if (i + j) % 2 == 0 { 1. } else { -1. };
            m.leaf(
                q,
                v(0.101 * side, 0.072, 0.018),
                v(-0.042 * side, 0.057, 0.),
                Vec3::Z * 0.021,
                [JADE, GRASS, LIME][(i + j) as usize % 3],
            );
            if j == 0 || (i + j) % 5 == 0 {
                roundel(
                    m,
                    q + Vec3::Z * 0.031,
                    0.042,
                    if i % 2 == 0 { CLAY.tint(0xf45823) } else { SUN },
                );
                roundel(m, q + Vec3::Z * 0.032, 0.015, GOLD);
            }
        }
    }
}

fn railing(m: &mut Batch, p: Vec3) {
    for i in -9..=9 {
        m.block(
            p + v(i as f32 * 0.18, 0.271, 0.),
            v(0.018, 0.542, 0.018),
            0.,
            BRONZE,
        );
    }
    m.block(p + up(0.53), v(3.45, 0.05, 0.053), 0., GOLD);
    m.block(p + up(0.047), v(3.45, 0.026, 0.029), 0., BRONZE);
}

fn washing(m: &mut Batch, p: Vec3) {
    m.block(p + up(0.781), v(2.31, 0.014, 0.014), 0., BRONZE);
    for s in [-1., 1.] {
        m.disk(p + v(s * 1.15, 0., 0.), 0.023, 0.799, BRONZE);
        m.block(
            p + v(-0.58 + s * 0.214, 0.695, 0.),
            v(0.14, 0.174, 0.039),
            0.,
            SUN,
        );
    }
    for (x, c, h) in [(-0.58, SUN, 0.55), (0., CREAM, 0.42), (0.51, BLUE, 0.61)] {
        for i in 0..8 {
            let w = i as f32;
            m.block(
                p + v(
                    x + (w - 3.5) * 0.049,
                    0.78 - h * 0.5,
                    0.016 * (w * 2.).sin(),
                ),
                v(0.052, h + 0.02 * w.cos(), 0.034),
                0.,
                c,
            );
        }
        for side in [-1., 1.] {
            m.block(
                p + v(x + side * 0.144, 0.78, 0.036),
                v(0.022, 0.066, 0.029),
                0.,
                HONEY,
            );
        }
    }
    for j in 0..5 {
        m.block(
            p + v(0., 0.413 + j as f32 * 0.08, 0.036),
            v(0.398, 0.027, 0.008),
            0.,
            TILE,
        );
    }
}

// The low sill remains when the near architecture cuts away.
pub(super) fn landing(base: &mut Batch, wall: &mut Batch, p: Vec3, j: i32, vacant: bool) {
    for i in 0..12 {
        base.block(
            p + v(0., 0.086, -0.597 - i as f32 * 0.294),
            v(3.445, 0.027, 0.287),
            0.,
            if i % 3 == 0 {
                HONEY
            } else {
                OAK.tint(0xe7b982)
            },
        );
    }
    let q = p + v(0., 0.1, -2.67);
    if j.abs() == 2 {
        doorway(wall, q, vacant);
        wall.block(q + v(0., 1.874, 0.43), v(3.45, 0.137, 1.49), 0., CREAM);
        base.block(q + v(0., 0.012, 0.35), v(0.86, 0.022, 0.459), 0., TEAL);
        for s in [-1., 1.] {
            let foot = q + v(s * 1.62, 0., 0.51);
            wall.drum(foot, 0.099, 0.089, 1.85, 16, CREAM);
            wall.disk(foot + up(0.13), 0.109, 0.034, BRONZE);
        }
        box_garden(wall, q + v(1.22, 0.445, 0.23));
        if vacant {
            return;
        }
        for s in [-1., 1.] {
            let shoe = q + v(0.62 + 0.065 * s, 0., 0.23);
            base.block(shoe + up(0.034), v(0.107, 0.069, 0.207), 0.13 * s, BRONZE);
            base.disk(shoe + v(0., 0.068, -0.049), 0.039, 0.004, NAVY);
        }
    } else {
        // Narrow garden seats along the balustrade. Cut the trees and
        // clotheslines away but keep the cushions and flowers on the sill.
        let seat = q + v(0.32, 0., 0.04);
        base.block(seat + up(0.114), v(1.54, 0.228, 0.56), 0., OAK);
        base.block(seat + up(0.225), v(1.62, 0.049, 0.614), 0., HONEY);
        let cloth = if j > 0 { TEAL } else { TILE };
        for k in -1..=1 {
            let cushion = seat + v(k as f32 * 0.53, 0.297, 0.);
            base.block(cushion, v(0.516, 0.094, 0.572), 0., cloth);
            for x in [-0.213, 0.213] {
                base.block(cushion + v(x, 0.048, 0.), v(0.017, 0.005, 0.572), 0., CREAM);
            }
        }
        if j.abs() == 3 {
            box_garden(base, q + v(0.77, 0.15, 1.56));
        }
        let rail = q - Vec3::Z * 0.77;
        railing(wall, rail);
        if j == -1 {
            washing(wall, rail + v(0., 0., 0.06));
        } else {
            box_garden(wall, rail + v(0.72, 0.46, 0.12));
        }
        let pot = q + v(-1.14, 0., 0.45);
        wall.drum(pot, 0.19, 0.26, 0.385, 12, CLAY);
        wall.disk(pot + up(0.337), 0.279, 0.057, TILE);
        wall.tree(pot + up(0.38), 1.02, j.unsigned_abs() as usize);
    }
}

pub(super) fn opposite(m: &mut Batch, p: Vec3, j: i32) {
    for level in -1..=2 {
        let q = p + v(0., level as f32 * 1.96, -10.18);
        doorway(m, q, false);
        m.block(q + v(0., -0.073, 0.862), v(3.45, 0.153, 2.01), 0., CREAM);
        m.block(q + v(0., -0.089, 1.879), v(3.45, 0.028, 0.039), 0., TILE);
        let edge = q + Vec3::Z * 1.79;
        railing(m, edge);
        match (j + level).rem_euclid(4) {
            0 => washing(m, edge + Vec3::Z * 0.05),
            1 | 3 => box_garden(m, edge + v(-0.86, 0.46, 0.12)),
            _ => {}
        }
        m.block(q + v(1.654, 0.91, 0.861), v(0.137, 1.83, 0.187), 0., IVORY);
    }
    m.block(p + v(0., 5.824, -9.437), v(3.45, 0.167, 2.66), 0., CREAM);
}

// Layers of occupied terraces visible through the breaks between blocks.
pub(super) fn skyline(m: &mut Batch) {
    m.block(v(0., 5., -41.), v(82., 46., 0.27), 0., GLASS.tint(0xc2e2db));
    for side in [-1., 1.] {
        m.block(
            v(39. * side, 5., -26.6),
            v(0.3, 46., 29.),
            0.,
            GLASS.tint(0xb7d5ce),
        );
        for j in 0..4 {
            let q = v((31. + j as f32) * side, 0., -15.8 - 6. * j as f32);
            m.block(q, v(4., 21., 4.), 0., GLASS.tint(0x95b6ae));
            for level in -4..6 {
                let h = 1.94 * level as f32;
                m.block(q + up(h), v(5.4, 0.24, 5.4), 0., CREAM);
                m.block(
                    q + v(-2.4 * side, h + 0.31, 0.),
                    v(0.45, 0.426, 4.9),
                    0.,
                    GRASS,
                );
            }
        }
    }
    for i in -4_i32..=4 {
        let p = v(i as f32 * 6.75, -11., -30. - (i % 3) as f32);
        m.block(p + up(9.), v(4., 18., 2.), 0., GLASS.tint(0x91b6b4));
        for k in 0..9 + i.rem_euclid(3) {
            let a = p + up(1.94 * k as f32);
            m.block(a, v(5.46, 0.243, 3.74), 0., CREAM);
            m.block(a + v(0.28, 0.29, 1.79), v(4.26, 0.392, 0.436), 0., GRASS);
            m.block(a + up(0.904), v(4.12, 1.62, 2.34), 0., GLASS.tint(0x73989b));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(mesh: &Mesh, within: impl Fn(Vec3) -> bool) {
        let vertices = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(!vertices.is_empty());
        for &xyz in vertices {
            let p = Vec3::from_array(xyz);
            assert!(p.is_finite() && within(p), "{p:?}");
        }
    }

    #[test]
    fn residence_furniture_fits_the_cell_and_cutaway() {
        let mut meshes = Assets::default();
        rooms::Rooms::new(&mut meshes);
        meshes.add(shelf());
        for (_, mesh) in meshes.iter() {
            check(mesh, |p| {
                p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.46).contains(&p.y)
            });
        }
    }

    #[test]
    fn residence_court_stays_outside_the_playable_floor() {
        let mut base = Batch::enamel();
        let mut high = Batch::enamel();
        skyline(&mut high);
        for j in [-3, -2, -1, 1, 2, 3] {
            let p = v(j as f32 * 3.45, 0., -12.);
            landing(&mut base, &mut high, p, j, j == 2);
            opposite(&mut high, p, j);
        }
        check(&base.mesh(), |p| p.z <= -12. && p.y < 0.6);
        check(&high.mesh(), |p| p.z <= -12.);
    }
}
