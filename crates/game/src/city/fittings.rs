//! Reusable pieces for tactical interiors. Each mesh replaces a single intact
//! wall or prop and disappears with that cell under fog or destruction.
use super::geometry::*;
use crate::{Look, Shade, Shape};
use bevy::prelude::*;
use sim::sites::{Architecture, Area, Location};
mod identity;
mod surround;
mod tiles;
pub(crate) mod traces;
mod work;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Piece {
    Shutter,
    LiftPad,
    Column,
    Pier,
    Seat,
    Counter,
    Planter,
    Console,
    Stacks,
    Cot,
    Machine,
    Bars,
    Window,
    Sofa,
    Stall,
    Partition,
    Fern,
    Ledger,
    Ward,
    Theatre,
    Dispensary,
    LaboratoryBench,
    Rollers,
    Press,
    Pallet,
    Cable,
    Baking,
    Cloth,
    Kitchen,
    Dial,
    Orrery,
    Bonds,
    StudioCamera,
    Relay,
    Candles,
    Files,
    Tea,
}
use Piece::*;
fn livery(id: sim::grid::FactionId) -> Paint {
    use sim::{
        prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
        sites::*,
    };
    match id {
        SENATE => IVORY,
        WATER_MONOPOLY => GLASS.tint(0x91cde5),
        POWER_UTILITY => BRASS,
        BIOTECH_HOUSE => work::PLUM,
        RESERVE => NAVY.tint(0x241f22),
        PAX => NAVY,
        PANORAMA => GLASS.tint(0x28cdd9),
        SKYWARD => STONE.tint(0xeeeeec),
        CAISSON => CLAY.tint(0xd28a32),
        _ => COPPER,
    }
}
pub(crate) fn uniform(id: sim::grid::FactionId) -> Color {
    color(livery(id).1)
}

const NAVY: Paint = GLASS.tint(0x193a48);
const OAK: Paint = SHADE.tint(0x8c4a2c);
const RED: Paint = CLAY.tint(0xb3432f);
fn mesh(kind: Piece) -> Mesh {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    m.block(up(0.075), v(1., 0.15, 1.), 0., STONE);
    match kind {
        Ward | Theatre | Dispensary | LaboratoryBench | Rollers | Press | Pallet | Cable
        | Baking | Cloth | Kitchen | Dial | Orrery | Bonds | StudioCamera | Relay | Candles
        | Files | Tea => work::draw(&mut m, kind),
        Shutter => {
            for x in [-0.43, 0.43] {
                m.block(v(x, 0.78, 0.), v(0.14, 1.3, 0.7), 0., NAVY);
            }
            for i in 0..9 {
                m.block(
                    up(0.22 + i as f32 * 0.13),
                    v(0.76, 0.117, 0.36),
                    0.,
                    if i == 5 { LIGHT } else { COPPER },
                );
            }
            m.block(up(1.4), v(1., 0.12, 0.71), 0., IVORY);
        }
        LiftPad => {
            m.block(up(0.154), v(0.98, 0.04, 0.98), 0., NAVY);
            m.ring(up(0.18), 0.4, 0.04, 0.01, LIGHT);
            for sign in [-1., 1.] {
                m.block(
                    v(0.11 * sign, 0.19, 0.),
                    v(0.07, 0.02, 0.34),
                    sign * 0.78,
                    BRASS,
                );
            }
        }
        Window | Partition => {
            let wood = kind == Partition;
            let frame = if wood { OAK } else { IVORY };
            m.block(
                up(0.72),
                v(1., 1.12, 0.95),
                0.,
                if wood {
                    STONE.tint(0xffce93)
                } else {
                    GLASS.tint(0x2e827a)
                },
            );
            if !wood {
                m.block(up(1.33), v(0.87, 0.028, 0.87), 0., GLASS);
                m.block(up(1.35), v(0.052, 0.015, 0.96), 0., IVORY);
            }
            for h in [0.23, 0.96, 1.29] {
                m.block(up(h), v(1., 0.069, 1.), 0., frame);
            }
            for a in 0..4 {
                let yaw = std::f32::consts::FRAC_PI_2 * a as f32;
                let p = radial(yaw) * 0.498;
                m.block(p + up(0.72), v(0.048, 1.13, 0.036), yaw, frame);
                if wood {
                    m.block(p + up(0.74), v(0.35, 0.29, 0.046), yaw, OAK);
                    m.block(
                        p + up(0.74) + radial(yaw) * 0.029,
                        v(0.29, 0.22, 0.02),
                        yaw,
                        COPPER,
                    );
                } else {
                    m.block(p + up(0.97), v(0.94, 0.05, 0.04), yaw, IVORY);
                    m.beam(
                        p + up(0.31) - tangent(yaw) * 0.44,
                        p + up(0.91) - tangent(yaw) * 0.21,
                        0.023,
                        IVORY,
                    );
                }
            }
        }
        Sofa => {
            m.block(up(0.32), v(0.96, 0.29, 0.72), 0., OAK);
            m.block(v(0., 0.56, 0.32), v(0.97, 0.48, 0.18), 0., COPPER);
            for x in [-0.23, 0.23] {
                m.block(
                    v(x, 0.49, -0.08),
                    v(0.44, 0.16, 0.61),
                    0.,
                    COPPER.tint(0x6eaaa2),
                );
                m.block(
                    v(x, 0.67, 0.15),
                    v(0.27, 0.26, 0.15),
                    x,
                    if x > 0. { CLAY } else { SUN },
                );
            }
        }
        Fern => {
            m.drum(up(0.15), 0.27, 0.41, 0.32, 10, CLAY);
            m.ring(up(0.45), 0.39, 0.053, 0.061, IVORY);
            m.tree(up(0.46), 0.91, 3);
            for j in 0..8 {
                let a = j as f32 * 2.4;
                m.drum(
                    radial(a) * 0.23 + up(0.45),
                    0.135,
                    0.026,
                    0.25 + (j % 3) as f32 * 0.063,
                    6,
                    if j % 2 == 0 { LIME } else { JADE },
                );
            }
        }
        Ledger => {
            m.block(up(0.39), v(0.78, 0.49, 0.64), 0., OAK);
            m.block(up(0.65), v(0.99, 0.075, 0.81), 0., SHADE);
            m.block(v(0.13, 0.704, 0.), v(0.36, 0.04, 0.45), 0.14, IVORY);
            m.disk(v(-0.31, 0.68, 0.16), 0.062, 0.24, BRASS);
            m.block(v(-0.31, 0.91, 0.13), v(0.26, 0.084, 0.17), 0., JADE);
        }
        Stall => {
            m.block(up(0.39), v(0.96, 0.47, 0.81), 0., OAK);
            for i in 0..4 {
                for j in 0..3 {
                    m.drum(
                        v(i as f32 * 0.205 - 0.31, 0.62, j as f32 * 0.19 - 0.29),
                        0.096,
                        0.061,
                        0.113,
                        7,
                        [CLAY, LIME, SUN, RED][i],
                    );
                }
            }
            for x in [-0.44, 0.44] {
                m.block(v(x, 0.91, 0.34), v(0.034, 0.72, 0.034), 0., BRASS);
            }
            for j in 0..7 {
                m.block(
                    v(j as f32 * 0.14 - 0.42, 1.27, 0.18),
                    v(0.141, 0.067, 0.55),
                    0.,
                    if j % 2 == 0 { CLAY } else { IVORY },
                );
            }
        }
        Column => {
            for (h, r, thick, c) in [
                (0.15, 0.47, 0.11, IVORY),
                (0.26, 0.39, 0.07, BRASS),
                (1.19, 0.35, 0.08, BRASS),
                (1.27, 0.46, 0.12, IVORY),
                (1.39, 0.44, 0.04, COPPER),
            ] {
                m.disk(up(h), r, thick, c);
            }
            m.drum(up(0.33), 0.32, 0.27, 0.86, 16, STONE);
            for (_, a) in super::skyline::angles(12) {
                m.beam(
                    up(0.33) + radial(a) * 0.32,
                    up(1.2) + radial(a) * 0.266,
                    0.047,
                    IVORY,
                );
            }
        }
        Pier => {
            m.block(up(0.73), v(0.78, 1.16, 0.78), 0., SHADE);
            for h in [0.25, 1.21] {
                m.block(up(h), v(0.96, 0.18, 0.96), 0., NAVY);
            }
            for s in [-1., 1.] {
                m.block(v(0., 0.75, s * 0.405), v(0.27, 0.88, 0.04), 0., BRASS);
            }
        }
        Seat => {
            for x in [-0.34, 0.34] {
                m.block(v(x, 0.31, 0.), v(0.08, 0.33, 0.65), 0., OAK);
            }
            m.block(up(0.48), v(0.88, 0.11, 0.76), 0., RED);
            m.block(v(0., 0.61, -0.33), v(0.9, 0.32, 0.102), 0., OAK);
            m.block(v(0., 0.793, -0.33), v(0.93, 0.06, 0.12), 0., BRASS);
        }
        Counter | Console => {
            m.block(
                up(0.38),
                v(0.84, 0.46, 0.68),
                0.,
                if kind == Counter { OAK } else { NAVY },
            );
            for h in [0.24, 0.57] {
                m.block(up(h), v(0.88, 0.042, 0.72), 0., BRASS);
            }
            m.block(up(0.648), v(0.97, 0.08, 0.84), 0., IVORY);
            m.block(
                v(-0.17, 0.706, 0.12),
                v(0.37, 0.042, 0.27),
                0.21,
                if kind == Console { NAVY } else { STONE },
            );
            if kind == Console {
                m.block(v(0., 0.77, -0.24), v(0.66, 0.23, 0.103), 0., NAVY);
                m.block(v(0., 0.79, -0.18), v(0.59, 0.143, 0.021), 0., WATER);
            } else {
                m.disk(v(0.28, 0.68, -0.13), 0.025, 0.14, BRASS);
                m.drum(v(0.28, 0.82, -0.13), 0.13, 0.073, 0.078, 10, JADE);
            }
        }
        Planter => {
            m.block(up(0.33), v(0.89, 0.36, 0.82), 0., IVORY);
            m.block(up(0.51), v(0.94, 0.045, 0.89), 0., COPPER);
            for i in 0..6 {
                let p = radial(i as f32 * 1.047) * 0.26 + up(0.53);
                m.drum(
                    p,
                    0.19,
                    0.105,
                    0.21 + 0.05 * (i % 3) as f32,
                    8,
                    [JADE, GRASS, LIME][i % 3],
                );
            }
        }
        Stacks => {
            m.block(up(0.72), v(0.92, 1.12, 0.57), 0., OAK);
            for s in [-1., 1.] {
                for j in 0..4 {
                    let h = 0.31 + j as f32 * 0.261;
                    for i in 0..7 {
                        m.block(
                            v(i as f32 * 0.118 - 0.354, h, s * 0.32),
                            v(0.101, 0.21, 0.11),
                            0.,
                            [RED, NAVY, SHADE, COPPER][(i + j) % 4],
                        );
                    }
                    m.block(v(0., h - 0.114, s * 0.32), v(0.94, 0.037, 0.18), 0., BRASS);
                }
            }
        }
        Cot => {
            m.block(up(0.39), v(0.63, 0.42, 0.64), 0., NAVY);
            m.block(up(0.61), v(0.85, 0.12, 0.98), 0., IVORY);
            m.block(v(0., 0.69, 0.12), v(0.83, 0.08, 0.69), 0., COPPER);
            m.block(v(0., 0.72, -0.32), v(0.68, 0.12, 0.27), 0., STONE);
        }
        Machine => {
            m.disk(up(0.15), 0.43, 0.57, NAVY);
            for h in [0.22, 0.64] {
                m.disk(up(h), 0.46, 0.058, CLAY);
            }
            m.drum(up(0.72), 0.42, 0.22, 0.11, 12, SHADE);
            m.disk(up(0.83), 0.18, 0.048, BRASS);
        }
        Bars => {
            m.block(up(0.73), v(0.98, 1.16, 0.41), 0., NAVY);
            for i in 0..6 {
                let x = i as f32 * 0.174 - 0.435;
                for s in [-1., 1.] {
                    m.disk(v(x, 0.15, s * 0.24), 0.04, 1.16, BRASS);
                }
            }
        }
    }
    m.mesh()
}
pub(crate) struct Fittings {
    desks: BTreeMap<Architecture, Handle<Mesh>>,
    floors: tiles::Floors,
    models: BTreeMap<Piece, Handle<Mesh>>,
    finish: Handle<StandardMaterial>,
}
impl Fittings {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            desks: [
                Architecture::Civic,
                Architecture::Garden,
                Architecture::Works,
                Architecture::Residential,
                Architecture::Arcade,
            ]
            .into_iter()
            .map(|style| (style, meshes.add(traces::model(style))))
            .collect(),
            floors: tiles::Floors::new(meshes),
            models: [
                Window,
                Partition,
                Stall,
                Sofa,
                Fern,
                Ledger,
                Column,
                Pier,
                Seat,
                Counter,
                Planter,
                Console,
                Stacks,
                Cot,
                Machine,
                Bars,
                Shutter,
                LiftPad,
                Ward,
                Theatre,
                Dispensary,
                LaboratoryBench,
                Rollers,
                Press,
                Pallet,
                Cable,
                Baking,
                Cloth,
                Kitchen,
                Dial,
                Orrery,
                Bonds,
                StudioCamera,
                Relay,
                Candles,
                Files,
                Tea,
            ]
            .into_iter()
            .map(|p| (p, meshes.add(mesh(p))))
            .collect(),
            finish: materials.add(StandardMaterial {
                perceptual_roughness: 0.56,
                ..default()
            }),
        }
    }
    pub(crate) fn for_cell(
        &self,
        site: Location,
        pos: sim::grid::GridPos,
        grid: &sim::grid::TileGrid,
        look: Look,
    ) -> Option<(Mesh3d, MeshMaterial3d<StandardMaterial>)> {
        use Area::*;
        let area = site.area();
        if pos == traces::desk(site) && matches!(look, Look::Part(Shape::Low, _)) {
            return Some((
                Mesh3d(match traces::desk_model(area) {
                    Some(piece) => self.models[&piece].clone(),
                    None => self.desks[&area.architecture()].clone(),
                }),
                MeshMaterial3d(self.finish.clone()),
            ));
        }
        if matches!(look, Look::Part(Shape::Slab | Shape::Block | Shape::Low, _))
            && let Some(f) = grid.fixture(pos)
            && (matches!(look, Look::Part(Shape::Slab, _)) == matches!(f, sim::grid::Fixture::Lift))
        {
            use sim::grid::Fixture;
            let piece = match f {
                Fixture::Console { .. } => Console,
                Fixture::Door => Shutter,
                Fixture::Lift => LiftPad,
                Fixture::Vent => Machine,
            };
            return Some((
                Mesh3d(self.models[&piece].clone()),
                MeshMaterial3d(self.finish.clone()),
            ));
        }
        if matches!(
            look,
            Look::Part(Shape::Slab, Shade::Floor | Shade::WoodFloor)
        ) && !grid.is_exit(pos)
        {
            if area == Market && site.wing() == sim::sites::Wing::Front && pos.z == 0 {
                return None;
            }
            return Some((
                Mesh3d(self.floors.tile(site, pos, grid)),
                MeshMaterial3d(self.finish.clone()),
            ));
        }

        let piece = match look {
            Look::Part(Shape::Block, Shade::Wood)
                if matches!(area, Shop | Market) && site.wing() == sim::sites::Wing::Service =>
            {
                Stacks
            }
            Look::Part(Shape::Block, Shade::Glass)
                if matches!(area, Glasshouse | Laboratory | Hospital) =>
            {
                Window
            }
            Look::Part(Shape::Block, Shade::Wood) if area == Residence => Partition,
            Look::Part(Shape::Block, Shade::Wall | Shade::Wood) => match area {
                Assembly | Concourse | Nave | Banking | Plaza | Aqueduct | Observatory => Column,
                Archives => Stacks,
                Detention => Bars,
                Security | Vault | Halls | Tunnels | Factory | Treatment => Pier,
                _ => return None,
            },
            Look::Part(Shape::Low, Shade::Wall | Shade::Wood | Shade::Glass) => {
                work::prop(site, pos, grid)?
            }
            _ => return None,
        };
        Some((
            Mesh3d(self.models[&piece].clone()),
            MeshMaterial3d(self.finish.clone()),
        ))
    }
}

pub(crate) use surround::{pass_trams, show_surround};

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{
        grid::{PartKind, RoomKind},
        sites::Building,
    };
    use std::collections::BTreeSet;

    #[test]
    fn every_section_preserves_its_story_workplaces_and_utilities() {
        let assets = Fittings::new(&mut Assets::default(), &mut Assets::default());
        let mut calls = BTreeSet::new();
        let mut details = BTreeSet::new();
        let mut areas = BTreeSet::new();
        let mut total = 0;
        for site in Building::all().flat_map(Building::locations) {
            total += 1;
            calls.insert(traces::call(site));
            details.insert(traces::detail(site));
            areas.insert(site.area());
            let state = site.mission(
                site.building().owner(sim::prototype_map::DISTRICT_OWNER),
                0,
                17,
            );
            let grid = state.grid();
            let desk = traces::desk(site);
            assert_eq!(
                grid.get(desk).map(|p| p.kind),
                Some(PartKind::Prop),
                "{site:?}"
            );
            assert!(grid.fixture(desk).is_none());
            let mut kit = BTreeSet::new();
            for (p, part) in grid.iter() {
                let Some(part) = part else { continue };
                let (shape, shade) = crate::part_look(part);
                let fitting = || assets.for_cell(site, p, grid, Look::Part(shape, shade));
                if grid.fixture(p).is_some() {
                    assert!(fitting().is_some(), "{site:?} {p:?}");
                    continue;
                }
                if part.embedded.is_some() {
                    assert!(fitting().is_none(), "{site:?} {p:?}");
                    continue;
                }
                if part.kind != PartKind::Prop {
                    continue;
                }
                assert!(
                    assets
                        .for_cell(site, p, grid, Look::Part(Shape::Heap, Shade::Rubble))
                        .is_none()
                );
                if p == desk {
                    assert!(fitting().is_some());
                    continue;
                }
                if let Some(model) = work::prop(site, p, grid) {
                    assert_eq!(fitting().unwrap().0.0, assets.models[&model]);
                    kit.insert(model);
                    match grid.room_at(site, p) {
                        Some(RoomKind::Bakery) => assert!(model == Baking),
                        Some(RoomKind::Textiles) => assert!(model == Cloth),
                        Some(RoomKind::Produce) => assert!(model == Stall),
                        _ => {}
                    }
                }
            }
            let required: &[Piece] = match site.area() {
                Area::Hospital => &[Ward, Theatre, Dispensary, LaboratoryBench, Seat],
                Area::Factory => &[Press, Rollers, Cable, Pallet],
                _ => &[],
            };
            assert!(required.iter().all(|piece| kit.contains(piece)), "{site:?}");
        }
        assert_eq!(total, 958);
        assert_eq!(areas.len(), 30);
        assert_eq!(calls.len(), areas.len());
        assert_eq!(details.len(), areas.len());
        assert_eq!(
            crate::playtest::areas()
                .map(|p| p.location.area())
                .collect::<BTreeSet<_>>(),
            areas
        );
    }
}
