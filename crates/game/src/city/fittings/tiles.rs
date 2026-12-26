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

// The continuous runner and the matching bays carry colour farther than
// the small crest. Use a darker textile where the enamel is very bright.
pub(super) fn trim(area: Area) -> Paint {
    use Area::*;
    match area {
        Tunnels => caisson::OCHRE,
        Halls => depths::GREEN,
        Excavation => depths::EARTH,
        Assembly => RED.tint(0x871833),
        Concourse => RED.tint(0xb23522),
        Archives => RED.tint(0x652039),
        Shop => GLASS.tint(0x155958),
        Banking | Offices | Vault => livery(sim::sites::RESERVE),
        Observatory | Control | Substation => livery(sim::prototype_map::POWER_UTILITY),
        Reservoir | Treatment | Aqueduct => livery(sim::prototype_map::WATER_MONOPOLY),
        Security | Detention => livery(sim::sites::PAX),
        Studio => GLASS.tint(0x087888),
        Transmission => livery(sim::sites::PANORAMA),
        Hospital => ward::PETROL,
        Laboratory => work::PLUM,
        Beds => amarant::POT,
        Nave | Access => GLASS.tint(0x637782),
        Factory => factory::BLUE,
        _ => accent(area.architecture()),
    }
}

fn paving(m: &mut Batch, style: Architecture, variant: u8, hue: Paint) {
    let v = Vec3::new;
    let path = variant == 2;
    let base = match style {
        _ if path => hue,
        Civic => [STONE, IVORY, STONE, IVORY][variant as usize],
        Garden => [STONE.tint(0xa3c3a7), STONE.tint(0xb3d6bc), IVORY, COPPER][variant as usize],
        Works => [
            NAVY.tint(0x445963),
            NAVY.tint(0x536770),
            NAVY.tint(0x79868a),
            NAVY,
        ][variant as usize],
        Residential => [OAK.tint(0xd79f6a), OAK.tint(0xe8b579), hue, OAK][variant as usize],
        Arcade => [CLAY.tint(0xc18966), STONE.tint(0xdfaa7b), STONE, CLAY][variant as usize],
    };
    m.block(up(0.055), v(1., 0.15, 1.), 0., NAVY);
    m.block(up(0.142), v(0.99, 0.036, 0.99), 0., base);
    if style == Residential && variant != 3 {
        for j in 0..4 {
            let x = j as f32 * 0.25 - 0.375;
            let board = if path { OAK.tint(0xe3aa71) } else { base };
            m.block(
                v(x, 0.16, 0.),
                v(0.244, 0.012, 0.989),
                0.,
                [board, OAK.tint(0xdba16f), board, OAK.tint(0xf1c688)][j],
            );
        }
        if path {
            m.block(up(0.168), v(0.257, 0.006, 1.), 0., hue);
            for x in [-0.14, 0.14] {
                m.block(v(x, 0.168, 0.), v(0.018, 0.006, 1.), 0., BRASS);
            }
        }
    } else if path {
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
            if style == Works { NAVY } else { BRASS },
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
        // An edge beam gives the raised deck a readable underside.
        m.block(p + up(-0.073), v(1., 0.066, 0.054), yaw, NAVY);
        m.block(p + up(-0.105), v(1., 0.018, 0.058), yaw, BRASS);
        // Inlaid edge stripe, triangular brackets and shoe plates tie the
        // railing to the edge beam without lowering the headroom underneath.
        let along = tangent(yaw);
        if style == Residential {
            for j in -2..=2 {
                m.block(
                    p + along * (0.199 * j as f32) + up(0.296),
                    v(0.019, 0.263, 0.022),
                    yaw,
                    BRASS,
                );
            }
            m.block(p + up(0.423), v(1., 0.048, 0.045), yaw, BRASS);
            m.block(p + up(0.192), v(1., 0.057, 0.042), yaw, accent(style));
            continue;
        }
        let inset = if style == Works { LIGHT } else { BRASS };
        m.block(p * 0.77 + up(0.166), v(1., 0.004, 0.038), yaw, inset);
        m.block(p * 0.70 + up(0.166), v(1., 0.004, 0.019), yaw, NAVY);
        for sign in [-1., 1.] {
            m.beam(
                p + up(0.287),
                p + along * (0.31 * sign) + up(0.18),
                0.025,
                inset,
            );
        }
        m.block(p + up(0.191), v(0.125, 0.07, 0.096), yaw, NAVY);
        let rail = if style == Works { LIGHT } else { BRASS };
        m.block(
            p + up(0.09),
            v(1., 0.19, 0.084),
            yaw,
            if style == Civic { NAVY } else { accent(style) },
        );
        m.block(p + up(0.43), v(1., 0.04, 0.046), yaw, rail);
        m.block(p + up(0.31), v(1., 0.023, 0.027), yaw, rail);
        m.block(p + up(0.29), v(0.043, 0.28, 0.043), yaw, NAVY);
    }
}
// Bit order matches radial(): +Z, +X, -Z, -X.
pub(super) fn edges(p: GridPos, connected: impl Fn(GridPos) -> bool) -> u8 {
    let mut mask = 0;
    for (i, (dx, dy)) in [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().enumerate() {
        let q = GridPos {
            x: p.x.wrapping_add_signed(dx),
            y: p.y.wrapping_add_signed(dy),
            ..p
        };
        if !connected(q) {
            mask |= 1 << i;
        }
    }
    mask
}

pub(super) struct Floors {
    basins: [Handle<Mesh>; 16],
    tiles: BTreeMap<(Architecture, u8), Handle<Mesh>>,
    crests: BTreeMap<sim::grid::FactionId, Handle<Mesh>>,
    runners: BTreeMap<(Runner, u32), Handle<Mesh>>,
    repairs: BTreeMap<Architecture, Handle<Mesh>>,
}

// Cache by the geometry used in paving and the trim colour. Several
// architectural styles share the same brass runner.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Runner {
    Portico,
    Spines,
    Channel,
    Trellis,
    Grille,
    Rays,
    Check,
    Braid,
    Industrial,
    Inlay,
    Mosaic,
    Twin,
    Conveyor,
    Gauge,
    Drain,
    Meter,
    Conduits,
    Teller,
    Carpet,
    VaultRivets,
    Orbit,
    Checkpoint,
    Sound,
    Relay,
    Ribs,
    Blanks,
    Survey,
    Slides,
    Leaves,
    Rosette,
}

fn runner(area: Area) -> (Runner, u32) {
    use Area::*;
    let shape = match area {
        Banking => Runner::Teller,
        Offices => Runner::Carpet,
        Vault => Runner::VaultRivets,
        Hospital => Runner::Twin,
        Market => Runner::Mosaic,
        Factory => Runner::Conveyor,
        Control => Runner::Meter,
        Substation => Runner::Conduits,
        Reservoir => Runner::Gauge,
        Treatment => Runner::Drain,
        Assembly => Runner::Braid,
        Observatory => Runner::Orbit,
        Security => Runner::Checkpoint,
        Studio => Runner::Sound,
        Transmission => Runner::Relay,
        Access => Runner::Ribs,
        Laboratory => Runner::Slides,
        Beds => Runner::Leaves,
        Halls => Runner::Blanks,
        Excavation => Runner::Survey,
        Plaza => Runner::Rosette,
        Concourse => Runner::Portico,
        Archives => Runner::Spines,
        Aqueduct => Runner::Channel,
        Glasshouse => Runner::Trellis,
        Detention => Runner::Grille,
        Nave => Runner::Rays,
        Shop => Runner::Check,
        Residence => Runner::Inlay,
        Tunnels => Runner::Industrial,
    };
    (shape, trim(area).1)
}
// Broad inlays on the approach to the lift. They belong to the floor mesh,
// so no independent marker survives a collapse or a change in fog.
fn inlay(m: &mut Batch, pattern: Runner, hue: Paint) -> bool {
    use Runner::*;
    let base = match pattern {
        Orbit => NAVY.tint(0x223656),
        Checkpoint | Sound | Ribs | Portico | Spines | Channel | Trellis | Grille | Rays
        | Check => hue,
        Relay => NAVY.tint(0x1e424c),
        Rosette => IVORY,
        _ => return false,
    };
    let v = Vec3::new;
    m.block(up(0.055), v(1., 0.15, 1.), 0., NAVY);
    m.block(up(0.142), v(0.99, 0.036, 0.99), 0., base);
    let bar = |m: &mut Batch, x, z, w, h, yaw, c| m.block(v(x, 0.164, z), v(w, 0.008, h), yaw, c);
    match pattern {
        Portico => {
            for side in [-1., 1.] {
                bar(m, side * 0.41, 0., 0.07, 1., 0., BRASS);
                for z in [-0.26, 0.26] {
                    bar(
                        m,
                        side * 0.21,
                        z,
                        0.17,
                        0.17,
                        std::f32::consts::FRAC_PI_4,
                        IVORY,
                    );
                }
            }
        }
        Spines => {
            for side in [-1., 1.] {
                for (i, length) in [0.22, 0.32, 0.18, 0.26].into_iter().enumerate() {
                    bar(
                        m,
                        side * (0.45 - length * 0.5),
                        i as f32 * 0.25 - 0.375,
                        length,
                        0.112,
                        0.,
                        if i == 1 { IVORY } else { BRASS },
                    );
                }
            }
        }
        Channel => {
            for side in [-1., 1.] {
                bar(m, side * 0.41, 0., 0.085, 1., 0., IVORY);
                for z in [-0.25, 0.25] {
                    bar(
                        m,
                        side * 0.138,
                        z,
                        0.275,
                        0.09,
                        -0.43 * side,
                        COPPER.tint(0x85e6dc),
                    );
                }
            }
        }
        Trellis => {
            for side in [-1., 1.] {
                bar(m, side * 0.42, 0., 0.042, 1., 0., BRASS);
                for z in [-0.25, 0.25] {
                    bar(m, side * 0.20, z, 0.11, 0.33, side * 0.69, LIME);
                }
            }
        }
        Grille => {
            for side in [-1., 1.] {
                bar(m, side * 0.355, 0., 0.065, 1., 0., BRASS);
            }
            for i in -1..=1 {
                bar(m, 0., i as f32 * 0.29, 0.62, 0.061, 0., IVORY);
            }
        }
        Rays => {
            for i in -2..=2 {
                let a = i as f32 * 0.49;
                bar(
                    m,
                    0.31 * a.sin(),
                    0.14 - 0.31 * a.cos(),
                    0.055,
                    0.32,
                    -a,
                    IVORY,
                );
            }
            m.disk(v(0., 0.161, 0.14), 0.12, 0.009, BRASS);
        }
        Check => {
            for i in -1..=1 {
                for j in -1..=1 {
                    if (i + j) % 2 == 0 {
                        bar(
                            m,
                            i as f32 * 0.31,
                            j as f32 * 0.31,
                            0.286,
                            0.286,
                            0.,
                            if i == 0 { BRASS } else { IVORY },
                        );
                    }
                }
            }
        }
        Orbit => {
            m.ring(up(0.161), 0.33, 0.036, 0.006, BRASS);
            m.disk(up(0.161), 0.121, 0.009, hue);
            m.disk(v(0.233, 0.169, 0.233), 0.065, 0.005, IVORY);
        }
        Checkpoint => {
            for x in [-0.325, 0.325] {
                bar(m, x, 0., 0.13, 1., 0., IVORY);
            }
            for z in [-0.18, 0.18] {
                bar(m, 0., z, 0.38, 0.10, 0., BRASS);
            }
        }
        Sound => {
            for (i, h) in [0.14, 0.29, 0.55, 0.24, 0.77, 0.42, 0.21]
                .into_iter()
                .enumerate()
            {
                bar(m, i as f32 * 0.12 - 0.36, 0., 0.068, h, 0., IVORY);
            }
        }
        Relay => {
            m.disk(up(0.161), 0.09, 0.008, IVORY);
            for side in [-1., 1.] {
                for offset in [0.19, 0.36] {
                    for z in [-1., 1.] {
                        bar(
                            m,
                            side * (offset + 0.04),
                            z * 0.132,
                            0.064,
                            0.28,
                            side * z * 0.34,
                            hue,
                        );
                    }
                }
            }
        }
        Ribs => {
            for side in [-1., 1.] {
                bar(m, 0.21 * side, 0., 0.08, 1., 0., IVORY);
                for z in [-0.25, 0.25] {
                    bar(m, 0.116 * side, z, 0.062, 0.235, side * 0.72, BRASS);
                }
            }
        }
        Rosette => {
            for j in 0..8 {
                let a = j as f32 * std::f32::consts::FRAC_PI_4;
                let p = radial(a) * 0.289;
                bar(m, p.x, p.z, 0.10, 0.24, a, hue);
            }
            m.disk(up(0.161), 0.105, 0.009, BRASS);
        }
        _ => unreachable!(),
    }
    true
}

impl Floors {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        let mut models = BTreeMap::new();
        for style in [Civic, Garden, Works, Residential, Arcade] {
            for key in 0..20 {
                let mut m = Batch::enamel();
                if key == 2 {
                    continue;
                }
                if key < 4 {
                    paving(&mut m, style, key, accent(style))
                } else {
                    balcony(&mut m, style, key - 4);
                    m.shade_vertices(|p| 0.48 + 0.52 * ((p.y + 0.09) / 0.26).clamp(0., 1.));
                }
                models.insert((style, key), meshes.add(m.mesh()));
            }
        }
        // Plain slabs under the machinery in the works buildings.
        for (key, stone) in [
            (20, 0xb8ac92),
            (21, 0xc2b698),
            (24, 0xddd1b9),
            (25, 0xebe2ce),
            (26, 0x8eb5a5),
            (27, 0x9cbfaf),
            (28, 0xe8d4a9),
            (29, 0xf3e4bf),
            (30, 0x51616b),
            (31, 0x485663),
            // The Reserve vault uses Works keys 32 and 33.
            (34, 0x8caba6),
            (35, 0x96b6ae),
            (36, 0xc07b55),
            (37, 0xb57050),
            (38, 0x577183),
            (39, 0x516879),
        ] {
            let mut m = Batch::enamel();
            m.block(up(0.055), Vec3::new(1., 0.15, 1.), 0., NAVY);
            m.block(
                up(0.142),
                Vec3::new(0.989, 0.036, 0.989),
                0.,
                STONE.tint(stone),
            );
            models.insert((Works, key), meshes.add(m.mesh()));
        }
        for (key, stone) in [(20, 0xf2d9b2), (21, 0xecd3aa)] {
            let mut m = Batch::enamel();
            market::paving(&mut m, STONE.tint(stone), false);
            models.insert((Arcade, key), meshes.add(m.mesh()));
        }
        models.insert((Arcade, 22), meshes.add(market::cross_lane()));
        for (key, colour) in [(20, IVORY), (21, STONE.tint(0xf6f1de))] {
            let mut m = Batch::enamel();
            ward::paving(&mut m, colour, false);
            models.insert((Garden, key), meshes.add(m.mesh()));
        }
        for (key, colour) in [(22, NAVY.tint(0x657b8b)), (23, NAVY.tint(0x6c8291))] {
            let mut m = Batch::enamel();
            factory::paving(&mut m, colour, false);
            models.insert((Works, key), meshes.add(m.mesh()));
        }
        for (area, base) in [(Area::Laboratory, 22), (Area::Beds, 24)] {
            for variant in 0..2 {
                let mut m = Batch::enamel();
                amarant::paving(&mut m, area, variant);
                models.insert((Garden, base + variant), meshes.add(m.mesh()));
            }
        }
        for (area, base) in [(Area::Banking, 20), (Area::Offices, 22), (Area::Vault, 32)] {
            for variant in 0..2 {
                let mut m = Batch::enamel();
                reserve::paving(&mut m, area, variant);
                models.insert((area.architecture(), base + variant), meshes.add(m.mesh()));
            }
        }
        for (key, colour) in [(24, 0xf4cd97), (25, 0xefc38d)] {
            let mut m = Batch::enamel();
            m.block(up(0.055), Vec3::new(1., 0.15, 1.), 0., SHADE);
            for i in -1..=1 {
                m.block(
                    Vec3::new(i as f32 / 3., 0.142, 0.),
                    Vec3::new(0.331, 0.036, 0.995),
                    0.,
                    OAK.tint(colour),
                );
            }
            models.insert((Civic, key), meshes.add(m.mesh()));
        }
        let mut runners = BTreeMap::new();
        for area in sim::sites::Building::all().flat_map(|b| b.areas().iter().copied()) {
            let key = runner(area);
            runners.entry(key).or_insert_with(|| {
                let mut m = Batch::enamel();
                if matches!(key.0, Runner::Teller | Runner::Carpet | Runner::VaultRivets) {
                    reserve::paving(&mut m, area, 2);
                } else if matches!(key.0, Runner::Meter | Runner::Conduits) {
                    wellspring::lane(&mut m, area);
                } else if matches!(key.0, Runner::Gauge | Runner::Drain) {
                    waterworks::lane(&mut m, area);
                } else if matches!(key.0, Runner::Blanks | Runner::Survey) {
                    depths::lane(&mut m, area);
                } else if matches!(key.0, Runner::Slides | Runner::Leaves) {
                    amarant::paving(&mut m, area, 2);
                } else if key.0 == Runner::Conveyor {
                    factory::paving(&mut m, factory::BLUE, true);
                } else if key.0 == Runner::Twin {
                    ward::paving(&mut m, IVORY, true);
                } else if key.0 == Runner::Mosaic {
                    market::paving(&mut m, STONE.tint(0xffe6bc), true);
                } else if !inlay(&mut m, key.0, trim(area)) {
                    paving(&mut m, area.architecture(), 2, trim(area));
                }
                if key.0 == Runner::Braid {
                    for side in [-1., 1.] {
                        for x in [0.317, 0.395] {
                            m.block(
                                Vec3::new(x * side, 0.163, 0.),
                                Vec3::new(0.012, 0.006, 1.),
                                0.,
                                BRASS,
                            );
                        }
                        for j in 0..8 {
                            let p = Vec3::new(0.356 * side, 0.165, j as f32 * 0.125 - 0.4375);
                            m.block(
                                p,
                                Vec3::new(0.028, 0.008, 0.028),
                                std::f32::consts::FRAC_PI_4,
                                STONE,
                            );
                        }
                    }
                }
                m.shade_vertices(|p| 1.12 - 0.54 * p.x.abs());
                meshes.add(m.mesh())
            });
        }
        let mut crests = BTreeMap::new();
        for site in sim::sites::Building::LANDMARKS {
            let id = site.owner(sim::prototype_map::DISTRICT_OWNER);
            let mut m = Batch::enamel();
            m.block(up(0.076), Vec3::new(1., 0.152, 1.), 0., SHADE);
            identity::plaque(&mut m, up(0.152), id);
            crests.insert(id, meshes.add(m.mesh()));
        }
        let repairs = [Civic, Garden, Works, Residential, Arcade]
            .map(|style| {
                let mut m = Batch::enamel();
                paving(&mut m, style, 1, accent(style));
                let v = Vec3::new;
                m.block(
                    up(0.168),
                    v(0.64, 0.013, 0.74),
                    0.,
                    if style == Works { SHADE } else { OAK },
                );
                // Overlapping scuffs on the access plate and oxidised bolt collars.
                for (z, length) in [(-0.16, 0.33), (-0.12, 0.21), (0.09, 0.28)] {
                    m.block(v(z * 0.5, 0.175, z), v(length, 0.002, 0.016), -0.28, SHADE);
                }
                for x in [-0.26, 0.26] {
                    for z in [-0.31, 0.31] {
                        m.disk(v(x, 0.174, z), 0.058, 0.003, NAVY);
                        m.disk(v(x, 0.175, z), 0.032, 0.006, BRASS);
                    }
                }
                (style, meshes.add(m.mesh()))
            })
            .into_iter()
            .collect();
        Self {
            basins: std::array::from_fn(|i| meshes.add(basins::mesh(i as u8))),
            tiles: models,
            runners,
            crests,
            repairs,
        }
    }
    pub(super) fn crest(&self, owner: sim::grid::FactionId) -> Option<Mesh3d> {
        self.crests.get(&owner).cloned().map(Mesh3d)
    }

    pub(super) fn orchard(&self, p: GridPos, rails: Option<u8>) -> Handle<Mesh> {
        let key = if p.z == 1 {
            (Civic, 4 + rails.unwrap_or(0))
        } else {
            let base = if matches!(p.y, 4 | 13) || matches!(p.x, 0 | 17) {
                0
            } else {
                20
            };
            (Works, base + ((p.x + p.y) % 2) as u8)
        };
        self.tiles[&key].clone()
    }

    pub(super) fn basin(&self, mask: u8) -> Handle<Mesh> {
        self.basins[mask as usize].clone()
    }

    pub(super) fn is_inlay(&self, site: Location, mesh: &Handle<Mesh>) -> bool {
        self.runners[&runner(site.area())] == *mesh
            || self.crests.values().any(|badge| badge == mesh)
    }

    pub(super) fn tile(
        &self,
        site: Location,
        p: GridPos,
        grid: &TileGrid,
        rails: Option<u8>,
    ) -> Handle<Mesh> {
        let n = site.entrance();
        let key = if p.z > 0 {
            4 + rails.unwrap_or_else(|| edges(p, |q| grid.get(q).is_some()))
        } else if market::junction(site) && market::apron(p) {
            if p.y == 3 && p.x > 0 {
                22
            } else {
                20 + ((p.x + p.y) % 2) as u8
            }
        } else if (p.x == n && p.y == 1 || p.x.is_multiple_of(8) && p.y % 5 == 3)
            && let Some(crest) = grid
                .get(p)
                .and_then(|part| part.owner)
                .and_then(|id| self.crests.get(&id))
        {
            return crest.clone();
        } else if p.x == 12 || p.x == n && p.y < 6 {
            return self.runners[&runner(site.area())].clone();
        } else if identity::finish(site) == identity::Finish::Patched
            && (p.x * 17 + p.y * 23 + site.floor().unsigned_abs()).is_multiple_of(37)
        {
            return self.repairs[&site.area().architecture()].clone();
        } else if p.x.is_multiple_of(4) && p.y % 5 == 3
            || identity::finish(site) == identity::Finish::Inlaid
                && p.x.abs_diff(n) == 1
                && p.y == 4
        {
            3
        } else {
            let base = match site.area() {
                Area::Market | Area::Hospital => 20,
                Area::Studio => 24,
                Area::Transmission => 38,
                Area::Factory => 22,
                Area::Reservoir => 24,
                Area::Treatment => 26,
                Area::Banking => 20,
                Area::Offices if site != Location::OFFICE => 22,
                Area::Vault => 32,
                Area::Laboratory => 22,
                Area::Beds => 24,
                Area::Control => 28,
                Area::Substation => 30,
                Area::Halls => 34,
                Area::Excavation => 36,
                _ => 0,
            };
            base + ((p.x + p.y) % 2) as u8
        };
        self.tiles[&(site.area().architecture(), key)].clone()
    }
}

#[test]
fn every_area_has_its_own_runner_and_the_inlays_fit_the_tile() {
    use std::collections::BTreeSet;
    let areas: BTreeSet<_> = sim::sites::Building::all()
        .flat_map(|b| b.areas().iter().copied())
        .collect();
    let shapes: BTreeSet<_> = areas.iter().map(|&area| runner(area).0).collect();
    assert_eq!(areas.len(), shapes.len());
    for area in areas {
        let mut m = Batch::enamel();
        if inlay(&mut m, runner(area).0, trim(area)) {
            let mesh = m.mesh();
            super::measure::check(&mesh, |p| {
                p.x.abs() <= 0.501 && p.z.abs() <= 0.501 && p.y < 0.19
            });
        }
    }
}
