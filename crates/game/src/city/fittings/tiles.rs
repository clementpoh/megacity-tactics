//! Shared cell meshes. A balcony rail belongs to its tile, so fog, floor
//! switching and destruction remove it together with the walking surface.
use super::*;
use sim::grid::{GridPos, TileGrid};
use sim::sites::Architecture::*;

pub(super) fn accent(style: Architecture) -> Paint {
    match style {
        Civic => RED.tint(0x99353b),
        Garden => COPPER.tint(0x19745d),
        Works => CLAY.tint(0xe76626),
        Residential => GLASS.tint(0x29717a),
        Arcade => RED.tint(0xcb4927),
    }
}

fn paving(m: &mut Batch, style: Architecture, variant: u8) {
    let v = Vec3::new;
    let hue = accent(style);
    let path = variant == 2;
    let base = match style {
        Civic if path => hue,
        Civic => [STONE, IVORY, STONE, IVORY][variant as usize],
        Garden => [STONE.tint(0xa3c3a7), STONE.tint(0xb3d6bc), IVORY, COPPER][variant as usize],
        Works => [
            NAVY.tint(0x445963),
            NAVY.tint(0x536770),
            NAVY.tint(0x79868a),
            NAVY,
        ][variant as usize],
        Residential => [OAK.tint(0xb56c41), OAK.tint(0xc58150), hue, OAK][variant as usize],
        Arcade => [CLAY.tint(0xc18966), STONE.tint(0xdfaa7b), STONE, CLAY][variant as usize],
    };
    m.block(up(0.055), v(1., 0.15, 1.), 0., NAVY);
    m.block(up(0.142), v(0.99, 0.036, 0.99), 0., base);
    if path {
        for x in [-0.42, 0.42] {
            m.block(
                v(x, 0.164, 0.),
                v(0.043, 0.012, 1.),
                0.,
                if style == Works { LIGHT } else { BRASS },
            );
        }
        m.block(
            up(0.164),
            v(0.11, 0.011, 0.11),
            std::f32::consts::FRAC_PI_4,
            if style == Works { NAVY } else { hue },
        );
    } else if variant == 3 {
        m.disk(up(0.161), 0.34, 0.007, hue);
        m.ring(up(0.169), 0.29, 0.021, 0.005, BRASS);
        for j in 0..6 {
            let a = j as f32 * std::f32::consts::TAU / 6.;
            m.block(
                up(0.174) + radial(a) * 0.153,
                v(0.07, 0.008, 0.14),
                a,
                IVORY,
            );
        }
    } else if style == Works {
        for i in 0..6 {
            m.block(
                v(0., 0.159, i as f32 * 0.12 - 0.3),
                v(0.72, 0.008, 0.041),
                0.,
                NAVY,
            );
        }
        for x in [-0.42, 0.42] {
            m.block(v(x, 0.16, 0.), v(0.048, 0.01, 0.68), 0., SHADE);
        }
    } else if style == Residential {
        for j in 0..4 {
            let x = j as f32 * 0.25 - 0.375;
            m.block(
                v(x, 0.16, 0.),
                v(0.239, 0.012, 0.984),
                0.,
                [base, OAK.tint(0xa76540), base, OAK.tint(0xd4945d)][j],
            );
        }
    } else if style == Garden || style == Arcade {
        for a in [0., std::f32::consts::FRAC_PI_2] {
            m.block(up(0.159), v(0.99, 0.006, 0.016), a, SHADE);
        }
    }
}
fn balcony(m: &mut Batch, style: Architecture, edges: u8) {
    let v = Vec3::new;
    m.block(up(0.045), v(1., 0.18, 1.), 0., NAVY);
    m.block(
        up(0.14),
        v(0.99, 0.05, 0.99),
        0.,
        match style {
            Works => GLASS.tint(0x698089),
            Residential => OAK.tint(0xc69161),
            Garden => COPPER,
            Arcade => SHADE,
            Civic => STONE,
        },
    );
    for i in 0..4 {
        if edges & (1 << i) == 0 {
            continue;
        }
        let yaw = std::f32::consts::FRAC_PI_2 * i as f32;
        let p = radial(yaw) * 0.47;
        let rail = if style == Works { LIGHT } else { BRASS };
        m.block(p + up(0.09), v(1., 0.19, 0.084), yaw, accent(style));
        m.block(p + up(0.43), v(1., 0.04, 0.046), yaw, rail);
        m.block(p + up(0.31), v(1., 0.023, 0.027), yaw, rail);
        m.block(p + up(0.29), v(0.043, 0.28, 0.043), yaw, NAVY);
    }
}
pub(super) struct Floors(BTreeMap<(Architecture, u8), Handle<Mesh>>);
impl Floors {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        let mut models = BTreeMap::new();
        for style in [Civic, Garden, Works, Residential, Arcade] {
            for key in 0..20 {
                let mut m = Batch::enamel();
                if key < 4 {
                    paving(&mut m, style, key)
                } else {
                    balcony(&mut m, style, key - 4)
                }
                models.insert((style, key), meshes.add(m.mesh()));
            }
        }
        Self(models)
    }
    pub(super) fn tile(&self, site: Location, p: GridPos, grid: &TileGrid) -> Handle<Mesh> {
        let n = site.entrance();
        let key = if p.z > 0 {
            let mut edges = 0;
            for (i, (dx, dy)) in [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate() {
                let q = GridPos {
                    x: p.x.wrapping_add_signed(dx),
                    y: p.y.wrapping_add_signed(dy),
                    ..p
                };
                if grid.get(q).is_none() {
                    edges |= 1 << i;
                }
            }
            4 + edges
        } else if p.x == 12 || p.x == n && p.y < 6 {
            2
        } else if p.x.is_multiple_of(4) && p.y % 5 == 3 {
            3
        } else {
            ((p.x + p.y) % 2) as u8
        };
        self.0[&(site.area().architecture(), key)].clone()
    }
}
