//! Fixed replay encoding. Preserve field order for existing journals.
use super::{Cloud, MapPart, Surface, TileGrid};
use crate::replay::Fnv1a;

impl TileGrid {
    pub(crate) fn encode(&self, h: &mut Fnv1a) {
        let (w, d, l) = self.dims();
        h.write_u64(u64::from(w));
        h.write_u64(u64::from(d));
        h.write_u64(u64::from(l));
        // Exits are written only when a map lists some, so maps without them hash as they
        // did before exits existed.
        if !self.exits().is_empty() {
            h.write_u64(self.exits().len() as u64);
            for p in self.exits() {
                h.write_u64(u64::from(p.x));
                h.write_u64(u64::from(p.y));
                h.write_u64(u64::from(p.z));
            }
        }
        if !self.fixtures().is_empty() {
            use crate::grid::Fixture;
            h.write_u64(0x46495854555245);
            h.write_u64(self.fixtures().len() as u64);
            for &(p, fixture) in self.fixtures() {
                h.write_u64(position_code(p));
                h.write_u64(match fixture {
                    Fixture::Device(d) => d.code(),
                    Fixture::Door => 1,
                    Fixture::Lift => 2,
                    Fixture::Vent => 3,
                    Fixture::Console { .. } => 4,
                });
                if let Fixture::Device(d) = fixture
                    && let Some(q) = d.link()
                {
                    h.write_u64(position_code(q));
                }
                if let Fixture::Console { door } = fixture {
                    h.write_u64(position_code(door));
                }
            }
        }
        let t = &self.terrain;
        if t.enabled {
            h.write_u64(0x54455252);
        }
        if t.collapses && self.dims().2 > 1 {
            h.write_u64(0x46414c4c);
        }
        if t.spills {
            h.write_u64(0x5350494c4c);
        }
        if t.mains_off {
            h.write_u64(0x445259);
        }
        for (&p, &rounds) in &t.leaks {
            h.write_u64(7);
            h.write_u64(position_code(p));
            h.write_u64(u64::from(rounds));
        }
        for (tag, cells) in [
            (1, &t.pools),
            (2, &t.switches),
            (3, &t.outages),
            (6, &t.tripped),
            (8, &t.sealed),
        ] {
            for &p in cells {
                h.write_u64(tag);
                h.write_u64(position_code(p));
            }
        }
        for (&(a, b), &hp) in &t.rails {
            h.write_u64(4);
            h.write_u64(position_code(a));
            h.write_u64(position_code(b));
            h.write_u64(u64::from(hp));
        }
        for (&p, slab) in &t.folded {
            h.write_u64(5);
            h.write_u64(position_code(p));
            write_part(h, slab);
        }
        for (pos, part) in self.iter() {
            h.write_u64(u64::from(pos.x));
            h.write_u64(u64::from(pos.y));
            h.write_u64(u64::from(pos.z));
            match part {
                None => h.write_u64(0),
                Some(p) => {
                    h.write_u64(1);
                    write_part(h, p);
                }
            }
            h.write_u64(surface_code(self.surface(pos), self.cloud(pos)));
        }
    }
}
/// One word per cell for its surface and cloud: the surface in the low 32 bits, the
/// cloud in the high 32, each a kind plus its rounds left. A cell with neither is 0 and
/// plain water is 1, as before clouds and timed surfaces existed.
fn surface_code(surface: Option<Surface>, cloud: Option<Cloud>) -> u64 {
    let ground = match surface {
        None => 0,
        Some(Surface::Water) => 1,
        Some(Surface::ElectrifiedWater { rounds }) => 2 | u64::from(rounds) << 8,
        Some(Surface::Fire { rounds }) => 3 | u64::from(rounds) << 8,
        Some(Surface::Oil) => 4,
        Some(Surface::BurningOil { rounds }) => 5 | u64::from(rounds) << 8,
        Some(Surface::Foam { rounds }) => 6 | u64::from(rounds) << 8,
    };
    let air = match cloud {
        None => 0,
        Some(Cloud::Steam { rounds }) => 1 | u64::from(rounds) << 8,
        Some(Cloud::Gas { rounds }) => 2 | u64::from(rounds) << 8,
    };
    ground | air << 32
}

fn write_part(h: &mut Fnv1a, p: &MapPart) {
    h.write_u64(p.kind as u64);
    h.write_u64(p.material as u64);
    match p.owner {
        None => h.write_u64(0),
        Some(f) => {
            h.write_u64(1);
            h.write_u64(u64::from(f.0));
        }
    }
    h.write_u64(u64::from(p.value));
    h.write_u64(u64::from(p.hp));
    match p.embedded {
        None => h.write_u64(0),
        Some(e) => {
            h.write_u64(1);
            h.write_u64(e.system as u64);
            match e.owner {
                None => h.write_u64(0),
                Some(f) => {
                    h.write_u64(1);
                    h.write_u64(u64::from(f.0));
                }
            }
            h.write_u64(u64::from(e.value));
        }
    }
}

fn position_code(p: crate::grid::GridPos) -> u64 {
    (u64::from(p.z) << 32) | (u64::from(p.y) << 16) | u64::from(p.x)
}
