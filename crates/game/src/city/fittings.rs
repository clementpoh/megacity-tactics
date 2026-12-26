//! Reusable pieces for tactical interiors. Each mesh replaces a single intact
//! wall or prop and disappears with that cell under fog or destruction.
use super::geometry::*;
use crate::{Look, Shade, Shape};
use bevy::prelude::*;
use sim::sites::{Architecture, Area, Location};
mod amarant;
pub(crate) mod basins;
mod bureau;
pub(crate) mod caisson;
mod depths;
#[cfg(test)]
mod drops;
mod factory;
mod glasshouse;
mod hardware;
mod identity;
pub(crate) use hardware::Detail;
pub(crate) mod market;
mod materials;
#[cfg(test)]
mod measure;
pub(crate) mod motion;
pub(crate) mod orchard;
mod panorama;
mod plants;
use super::texture::Finish as Skin;
mod remains;
mod reserve;
pub(crate) mod residence;
pub(crate) mod senate;
#[cfg(test)]
mod solidity;
mod surround;
mod tiles;
pub(crate) mod traces;
mod vertical;
mod ward;
mod waterworks;
mod wellspring;
mod work;
use std::collections::BTreeMap;

use crate::visual::{Debris, Model, Surface, Visual};
use sim::grid::{GridPos, TileGrid};

// Each entry defines a cached mesh and its wear surface. The compiler checks
// the construction match whenever an entry is added.
macro_rules! catalogue {
    ($($piece:ident => ($height:expr, $debris:ident)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(crate) enum Piece { $($piece),+ }
        impl Piece {
            const ALL: &'static [Self] = &[$(Self::$piece),+];
            fn surface(self) -> Surface {
                match self {
                    $(Self::$piece => Surface {height: $height, debris: Debris::$debris}),+
                }
            }
            fn name(self) -> &'static str {
                match self { $(Self::$piece => stringify!($piece)),+ }
            }
        }
    };
}
catalogue! {
    Shutter => (1.46, Metal),
    LiftPad => (0.174, Metal),
    Column => (1.43, Chips),
    Pier => (1.30, Metal),
    Seat => (0.535, Timber),
    Counter => (work::CABINET, Timber),
    Planter => (0.533, Chips),
    Console => (work::CABINET, Chips),
    Stacks => (1.28, Timber),
    Cot => (0.725, Timber),
    Machine => (0.878, Metal),
    Bars => (1.31, Metal),
    Window => (1.344, Glass),
    Sofa => (0.57, Timber),
    Stall => (0.625, Produce),
    Partition => (1.3245, Timber),
    Fern => (0.45, Timber),
    Ledger => (work::CABINET, Timber),
    WardGlass => (1.344, Glass),
    PrescriptionDesk => (work::TOP, Glass),
    Ward => (0.611, Chips),
    Theatre => (0.611, Chips),
    ParcelTable => (factory::TOP, Metal),
    Rollers => (0.807, Metal),
    Press => (1.012, Metal),
    Pallet => (0.695, Timber),
    Cable => (0.823, Metal),
    Dispensary => (work::TOP, Glass),
    LaboratoryBench => (work::TOP, Glass),
    Baking => (work::TOP, Timber),
    Cloth => (work::TOP, Timber),
    Kitchen => (work::TOP, Timber),
    BondPress => (reserve::TOP, Chips),
    Typewriter => (reserve::TOP, Timber),
    CustodyBox => (reserve::TOP, Metal),
    SlideBench => (amarant::TOP, Glass),
    SeedTray => (amarant::RIM, Timber),
    CropBed => (amarant::RIM, Chips),
    Herbarium => (1.36, Glass),
    WeddingPress => (depths::BED, Metal),
    FreightCrate => (depths::LID, Timber),
    ShiftMeter => (wellspring::TOP, Chips),
    SealedReel => (wellspring::FLANGE, Metal),
    WaterGauge => (waterworks::FACE, Metal),
    SampleRack => (waterworks::TRAY, Glass),
    Dial => (work::TOP + 0.076, Chips),
    Orrery => (work::TOP + 0.076, Chips),
    Bonds => (work::TOP, Chips),
    MaskedCamera => (panorama::TOP, Chips),
    SignalRack => (panorama::TOP, Metal),
    StudioCamera => (work::TOP, Chips),
    Relay => (work::TOP, Metal),
    Candles => (work::TOP, Timber),
    Files => (work::TOP, Timber),
    Tea => (work::TOP, Timber),
    Citrus => (0.54, Timber),
    CitrusCart => (0.54, Metal),
    DutyDesk => (0.67, Metal),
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
pub(crate) fn ribbon(tier: sim::policing::Tier) -> u32 {
    use sim::policing::Tier::*;
    match tier {
        CivicMinimum => 0x64e0c3,
        Bronze => 0xe5814d,
        Silver => 0xdbeaff,
        Gold => 0xffc445,
    }
}
pub(crate) fn uniform(id: sim::grid::FactionId) -> Color {
    color(livery(id).1)
}

const NAVY: Paint = GLASS.tint(0x193a48);
const OAK: Paint = SHADE.tint(0x8c4a2c);
const RED: Paint = CLAY.tint(0xb3432f);
fn mesh(kind: Piece) -> (Mesh, Option<Mesh>) {
    let mut moving = Batch::enamel();
    let mut m = Batch::enamel();
    let v = Vec3::new;
    m.block(up(0.075), v(1., 0.15, 1.), 0., STONE);
    match kind {
        WardGlass => ward::glass(&mut m),
        PrescriptionDesk => ward::prescriptions(&mut m),
        Ward | Theatre => work::bed(&mut m, kind == Theatre),
        ParcelTable => factory::table(&mut m, &mut moving),
        Rollers | Press => work::conveyor(&mut m, &mut moving, kind == Press),
        Cable => work::reel(&mut m),
        Pallet => work::freight(&mut m),
        Dispensary => work::bench(&mut m, work::Top::Bottles, work::PLUM),
        LaboratoryBench => work::bench(&mut m, work::Top::Microscope, work::PLUM),
        Baking => work::bench(&mut m, work::Top::Bread, OAK),
        Cloth => work::bench(&mut m, work::Top::Bolts, OAK),
        Kitchen => work::bench(&mut m, work::Top::Kitchen, OAK),
        Citrus | CitrusCart => orchard::citrus(&mut m, kind == CitrusCart),
        DutyDesk => orchard::radio(&mut m),
        Tea => work::bench(&mut m, work::Top::Tea, OAK),
        BondPress => reserve::bonds(&mut m, &mut moving),
        Typewriter => reserve::letters(&mut m, &mut moving),
        CustodyBox => reserve::packets(&mut m, &mut moving),
        SlideBench => amarant::microscope(&mut m, &mut moving),
        SeedTray => amarant::packets(&mut m, &mut moving),
        CropBed => amarant::planter(&mut m),
        Herbarium => amarant::case(&mut m),
        WeddingPress => depths::press(&mut m, &mut moving),
        FreightCrate => depths::freight(&mut m, &mut moving),
        ShiftMeter => wellspring::meter(&mut m, &mut moving),
        SealedReel => wellspring::reel(&mut m),
        WaterGauge => waterworks::gauge(&mut m, &mut moving),
        SampleRack => waterworks::samples(&mut m),
        Dial => work::bench(&mut m, work::Top::Dial, work::OCHRE),
        Orrery => work::bench(&mut m, work::Top::Orrery, OAK),
        Bonds => work::bench(&mut m, work::Top::Bonds, BRASS),
        Files => work::bench(&mut m, work::Top::Files, OAK),
        MaskedCamera => panorama::camera(&mut m, &mut moving),
        SignalRack => panorama::rack(&mut m, &mut moving),
        StudioCamera => work::bench(&mut m, work::Top::Camera, WATER),
        Relay => work::bench(&mut m, work::Top::Relay, WATER),
        Candles => work::bench(&mut m, work::Top::Candles, OAK),
        Ledger => work::cabinet(&mut m, work::Top::Ledger, OAK),
        Console => work::cabinet(&mut m, work::Top::Monitor, NAVY),
        Counter => work::cabinet(&mut m, work::Top::Register, OAK),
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
        Fern => plants::fern(&mut m, &mut moving),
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
        Planter => plants::planter(&mut m, &mut moving),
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
            m.disk(up(0.83), 0.22, 0.022, NAVY);
            moving.disk(up(0.852), 0.068, 0.026, BRASS);
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.;
                moving.block(
                    radial(a) * 0.128 + up(0.864),
                    v(0.065, 0.018, 0.162),
                    a + 0.27,
                    if i == 0 { IVORY } else { COPPER },
                );
            }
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
    (m.mesh(), moving.surfaces().next().map(|(_, mesh)| mesh))
}
pub(crate) struct Fittings {
    market: market::Market,
    apartment: residence::Apartment,
    junction: caisson::Junction,
    pilot: Handle<Mesh>,
    chamber: senate::Furniture,
    nursery: glasshouse::Nursery,
    bench_light: Handle<Mesh>,
    case_glass: Handle<StandardMaterial>,
    hardware: hardware::Hardware,
    remains: remains::Remains,
    palette: materials::Materials,
    spans: vertical::Spans,
    desks: BTreeMap<Architecture, Handle<Mesh>>,
    floors: tiles::Floors,
    models: BTreeMap<Piece, Handle<Mesh>>,
    moving: BTreeMap<Piece, Handle<Mesh>>,
    finish: Handle<StandardMaterial>,
    polished: Handle<StandardMaterial>,
    worn: Handle<StandardMaterial>,
}
impl Fittings {
    pub(crate) fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        mut images: Option<&mut Assets<Image>>,
        server: Option<&AssetServer>,
    ) -> Self {
        let mut models = BTreeMap::new();
        let mut moving = BTreeMap::new();
        for &piece in Piece::ALL {
            let (frame, part) = mesh(piece);
            models.insert(piece, meshes.add(frame));
            if let Some(part) = part {
                moving.insert(piece, meshes.add(part));
            }
        }
        Self {
            market: market::Market::new(meshes),
            apartment: residence::Apartment::new(meshes, materials),
            pilot: meshes.add(panorama::pilot()),
            junction: caisson::Junction::new(meshes, materials),
            chamber: senate::Furniture::new(meshes, materials),
            bench_light: meshes.add(amarant::light()),
            case_glass: materials.add(StandardMaterial {
                base_color: Color::srgba(0.79, 0.98, 1., 0.24),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.13,
                ..default()
            }),
            nursery: glasshouse::Nursery::new(meshes, materials, images.as_deref_mut(), server),
            hardware: hardware::Hardware::new(meshes),
            remains: remains::Remains::new(meshes),
            palette: materials::Materials::new(materials, images),
            spans: vertical::Spans::new(meshes),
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
            models,
            moving,
            polished: materials.add(StandardMaterial {
                perceptual_roughness: 0.34,
                metallic: 0.08,
                ..default()
            }),
            worn: materials.add(StandardMaterial {
                base_color: Color::srgb(0.93, 0.90, 0.86),
                perceptual_roughness: 0.89,
                ..default()
            }),
            finish: materials.add(StandardMaterial {
                perceptual_roughness: 0.56,
                ..default()
            }),
        }
    }
    // Reuse the crest tile as a small enamel plate on a cabinet front.
    // The badge belongs to the cell, so fog and destruction remove it too.
    pub(crate) fn install(
        &self,
        entity: &mut EntityCommands,
        fit: Fitting,
        site: Option<Location>,
        pos: GridPos,
        grid: &TileGrid,
        detail: Detail,
    ) {
        self.hardware.install(entity, detail, self.finish.clone());
        let (mut mesh, mut paint) = self.draw(fit, pos, grid, detail.rails);
        if let Fitting::Floor(site) = fit
            && let Some(yaw) = vertical::brace_yaw(grid, pos)
        {
            let storey = crate::view::Storey::for_area(site.area());
            entity.with_child((
                self.spans.get(storey, vertical::Span::Brace),
                MeshMaterial3d(self.palette.piece(Skin::Steel)),
                Transform::from_rotation(Quat::from_rotation_y(yaw)),
                crate::CellLevel(pos.z + 1),
                crate::cutaway::Extension(pos),
            ));
        }
        // Only the visible stair landing carries light into the well.
        // A cut, lost sight or destruction hides the lamp with its parent.
        if fit == Fitting::Landing
            && let Some(site) = site
        {
            let rise = crate::view::Storey::for_area(site.area()).rise();
            let warm = site.floor() < 0 || site.area().architecture() == Architecture::Residential;
            entity.with_child((
                PointLight {
                    color: color(if warm { 0xffb263 } else { 0xffe8be }),
                    intensity: 23500. * rise,
                    range: rise + 1.8,
                    radius: 0.25,
                    ..default()
                },
                Transform::from_xyz(0., -0.23, -0.35),
            ));
        }
        if let Some(site) = site
            && matches!(fit, Fitting::Furniture(_) | Fitting::Desk(_))
        {
            if pos.z > 0 {
                // A gallery furnishing replaces the cell's floor part. Keep
                // its deck and outside railing attached to the same root.
                entity.with_child(self.draw(Fitting::Floor(site), pos, grid, detail.rails));
            }
            paint.0 = match fit {
                Fitting::Furniture(Column) => self.palette.piece(Skin::Marble),
                Fitting::Furniture(
                    Pier | Shutter | LiftPad | Bars | Machine | Press | Rollers | ParcelTable
                    | Cable | Relay,
                ) => self.palette.piece(Skin::Steel),
                Fitting::Furniture(
                    Partition | Counter | Stacks | Pallet | Ledger | Kitchen | Seat,
                ) => self.palette.piece(Skin::Oak),
                Fitting::Furniture(
                    Ward | Theatre | LaboratoryBench | Dispensary | Planter | SampleRack,
                ) => self.palette.piece(Skin::Porcelain),
                _ => match identity::finish(site) {
                    identity::Finish::Plain => self.finish.clone(),
                    identity::Finish::Inlaid => self.polished.clone(),
                    identity::Finish::Patched => self.worn.clone(),
                },
            };
        }
        if matches!(fit, Fitting::Furniture(Counter | Ledger | Console))
            && let Some(owner) = grid.get(pos).and_then(|part| part.owner)
            && let Some(crest) = self.floors.crest(owner)
        {
            entity.with_child((
                crest,
                MeshMaterial3d(self.finish.clone()),
                Transform::from_xyz(0., 0.39, 0.34)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.22, 0.08, 0.22)),
            ));
        }
        if fit == Fitting::Furniture(SignalRack) {
            entity.with_child((
                Mesh3d(self.pilot.clone()),
                MeshMaterial3d(self.junction.lit.clone()),
                bevy::light::NotShadowCaster,
            ));
        }
        let custom = match site.map(|s| s.area()) {
            Some(Area::Market) => self.market.install(entity, fit, pos, &self.finish),
            Some(Area::Residence) => self.apartment.install(entity, fit, pos),
            Some(Area::Assembly) => self.chamber.install(entity, fit, pos),
            Some(Area::Tunnels) => self.junction.install(entity, fit, pos),
            _ => None,
        };
        if let Some(frame) = custom {
            mesh = Mesh3d(frame);
            paint.0 = self.finish.clone();
        } else if let Fitting::Furniture(piece) = fit {
            if site.is_some_and(|s| s.area() == Area::Glasshouse)
                && let Some(frame) = self.nursery.install(entity, piece, pos, &self.finish)
            {
                mesh = Mesh3d(frame);
                paint.0 = if piece == Window {
                    self.palette.piece(Skin::Porcelain)
                } else {
                    self.worn.clone()
                };
            } else if let Some(part) = self.moving.get(&piece) {
                if piece == SlideBench {
                    entity.with_child((
                        Mesh3d(self.bench_light.clone()),
                        MeshMaterial3d(self.junction.lit.clone()),
                        bevy::light::NotShadowCaster,
                    ));
                }
                entity.with_child((
                    motion::Moving::Fitting(piece),
                    Mesh3d(part.clone()),
                    paint.clone(),
                ));
            }
        }
        entity.insert((mesh, paint));
    }

    fn draw(
        &self,
        fit: Fitting,
        pos: GridPos,
        grid: &TileGrid,
        rails: Option<u8>,
    ) -> (Mesh3d, MeshMaterial3d<StandardMaterial>) {
        let mesh = match fit {
            Fitting::Foot => self.spans.foot.clone(),
            Fitting::Landing => self.spans.landing.clone(),
            Fitting::Furniture(piece) => self.models[&piece].clone(),
            Fitting::Desk(style) => self.desks[&style].clone(),
            Fitting::Floor(site) => self.floors.tile(site, pos, grid, rails),
            Fitting::Basin(edges) => self.floors.basin(edges),
            Fitting::OrchardFloor => self.floors.orchard(pos, rails),
        };
        let material = match fit {
            Fitting::Floor(site) if self.floors.is_inlay(site, &mesh) => self.polished.clone(),
            Fitting::Floor(site)
                if site.area() == Area::Glasshouse
                    && pos.z == 0
                    && tiles::edges(pos, |q| !basins::contains(site, grid, q)) != 0 =>
            {
                self.palette.damp(pos)
            }
            Fitting::Floor(site) => self.palette.floor(site, pos),
            Fitting::OrchardFloor if pos.z == 1 => self.palette.piece(Skin::Marble),
            Fitting::OrchardFloor | Fitting::Basin(_) => self.palette.piece(Skin::Concrete),
            Fitting::Foot | Fitting::Landing => self.palette.piece(Skin::Steel),
            _ => self.finish.clone(),
        };
        (Mesh3d(mesh), MeshMaterial3d(material))
    }

    pub(crate) fn extension(
        &self,
        storey: crate::view::Storey,
        base: Fitting,
        overhead: bool,
    ) -> Option<(Mesh3d, MeshMaterial3d<StandardMaterial>)> {
        use vertical::Span;
        let span = match base {
            Fitting::Foot => Span::Stair,
            Fitting::Furniture(Column) if overhead || storey == crate::view::Storey::Monumental => {
                Span::Fluted
            }
            Fitting::Furniture(Pier) if overhead => Span::Steel,
            _ => return None,
        };
        Some((
            self.spans.get(storey, span),
            MeshMaterial3d(self.palette.piece(match span {
                Span::Fluted => Skin::Marble,
                Span::Steel | Span::Stair | Span::Brace => Skin::Steel,
            })),
        ))
    }
}

/// Which map is being drawn. The renderer and the solidity check share this, so
/// the check always sees the models that a player sees.
#[derive(Clone, Copy)]
pub(crate) struct Plan<'a> {
    pub site: Option<Location>,
    pub orchard: bool,
    pub early_ward: bool,
    pub office: bool,
    pub storey: crate::view::Storey,
    pub original: &'a TileGrid,
}
impl Plan<'_> {
    pub(crate) fn resolve(&self, pos: GridPos, look: Look) -> Option<Visual> {
        if self.orchard && matches!(look, Look::Part(Shape::Slab | Shape::Block | Shape::Low, _)) {
            Some(orchard::visual(self.original, pos, self.storey))
        } else if let Some(fit) = self.authored(pos, look) {
            Some(Visual {
                model: Model::Built(fit),
                detail: default(),
                rotation: Quat::IDENTITY,
            })
        } else {
            Visual::resolve(self.site, pos, self.original, look, self.storey)
        }
    }

    fn authored(&self, pos: GridPos, look: Look) -> Option<Fitting> {
        if self.early_ward {
            early_ward(pos, self.original, look)
        } else if self.office {
            bureau::fitting(pos, self.original, look)
        } else {
            None
        }
    }

    /// The model for a cell's part, with its working hardware in the state seen.
    pub(crate) fn fit_out(
        &self,
        pos: GridPos,
        look: Look,
        detail: impl FnOnce() -> Detail,
    ) -> Option<Visual> {
        let mut visual = self.resolve(pos, look)?;
        if (self.orchard || self.site.is_some()) && !matches!(look, Look::Part(Shape::Heap, _)) {
            visual.detail = detail();
            if let Some(site) = self.site {
                if let Model::Built(fit) = visual.model {
                    visual.detail.story(site, pos, fit);
                }
                if visual.detail.replaces() {
                    visual.model = Model::Built(Fitting::Floor(site));
                    visual.rotation = Quat::IDENTITY;
                }
            }
        }
        Some(visual)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn install(
        &self,
        fittings: &Fittings,
        kit: &mut orchard::Kit,
        meshes: &mut Assets<Mesh>,
        entity: &mut EntityCommands,
        pos: GridPos,
        fit: Fitting,
        detail: Detail,
    ) {
        let next = pos.z + 1;
        let under_deck = self.original.get(GridPos { z: next, ..pos }).is_some();
        if next < self.original.dims().2
            && let Some(extension) = fittings.extension(self.storey, fit, under_deck)
        {
            entity.with_child((
                extension,
                crate::CellLevel(next),
                crate::cutaway::Extension(pos),
            ));
        }
        fittings.install(entity, fit, self.site, pos, self.original, detail);
        if self.orchard {
            kit.install(entity, fittings, meshes, pos, fit, detail);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fitting {
    Foot,
    Landing,
    Furniture(Piece),
    Desk(Architecture),
    Floor(Location),
    Basin(u8),
    OrchardFloor,
}
/// The authored hospital has its own footprint, outside the generated section plans.
pub(crate) fn early_ward(pos: GridPos, grid: &TileGrid, look: Look) -> Option<Fitting> {
    let fit = match look {
        Look::Part(Shape::Low, _) => Fitting::Furniture(match (pos.x, pos.y) {
            (5 | 7, 2 | 8) => Ward,
            (10, _) => Dispensary,
            (12, 1) => LaboratoryBench,
            _ => Seat,
        }),
        Look::Part(Shape::Block, _) => Fitting::Furniture(match (pos.x, pos.y) {
            (14, 5) => Shutter,
            (2 | 4, 0..=1) => Stacks,
            _ => Partition,
        }),
        Look::Part(Shape::Slab, _) if !grid.is_exit(pos) => Fitting::Floor(Location::EAST_WARD),
        _ => return None,
    };
    Some(fit)
}

impl Fitting {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Foot => "stairs",
            Self::Landing => "landing",
            Self::Furniture(piece) => piece.name(),
            Self::Desk(_) => "desk",
            Self::Floor(_) => "floor",
            Self::Basin(_) => "basin",
            Self::OrchardFloor => "orchard paving",
        }
    }

    pub(crate) fn surface(self) -> Surface {
        let (height, debris) = match self {
            Self::Foot | Self::Landing => (0.20, Debris::Chips),
            Self::Furniture(piece) => return piece.surface(),
            Self::Desk(_) => (0.67, Debris::Timber),
            Self::Basin(_) => (basins::BED, Debris::Chips),
            Self::OrchardFloor => (0.165, Debris::Chips),
            Self::Floor(site) => (
                0.165,
                if site.area() == Area::Residence {
                    Debris::Timber
                } else {
                    Debris::Chips
                },
            ),
        };
        Surface { height, debris }
    }

    pub(crate) fn resolve(
        site: Option<Location>,
        pos: GridPos,
        grid: &TileGrid,
        look: Look,
    ) -> Option<Self> {
        use Area::*;
        match look {
            Look::Part(Shape::Slab, Shade::Stairs) => return Some(Self::Foot),
            Look::Part(Shape::Slab, Shade::Floor | Shade::WoodFloor)
                if pos.z > 0
                    && grid
                        .get(GridPos {
                            z: pos.z - 1,
                            ..pos
                        })
                        .is_some_and(|p| p.kind == sim::grid::PartKind::Stairs) =>
            {
                return Some(Self::Landing);
            }
            _ => {}
        }
        let site = site?;
        let area = site.area();
        if matches!(look, Look::Part(Shape::Block | Shape::Low | Shape::Slab, _))
            && grid.device(pos).is_some()
        {
            return Some(Self::Floor(site));
        }
        if pos == traces::desk(site) && matches!(look, Look::Part(Shape::Low, _)) {
            return Some(
                traces::desk_model(site).map_or(Self::Desk(area.architecture()), Self::Furniture),
            );
        }
        if matches!(look, Look::Part(Shape::Slab | Shape::Block | Shape::Low, _))
            && let Some(f) = grid
                .fixture(pos)
                .filter(|f| !matches!(f, sim::grid::Fixture::Device(_)))
            && (matches!(look, Look::Part(Shape::Slab, _)) == matches!(f, sim::grid::Fixture::Lift))
        {
            use sim::grid::Fixture;
            let piece = match f {
                Fixture::Console { .. } => Console,
                Fixture::Device(_) => return None,
                Fixture::Door => Shutter,
                Fixture::Lift => LiftPad,
                Fixture::Vent => Machine,
            };
            return Some(Self::Furniture(piece));
        }
        if matches!(
            look,
            Look::Part(Shape::Slab, Shade::Floor | Shade::WoodFloor)
        ) && !grid.is_exit(pos)
        {
            if market::junction(site) && pos.z == 0 {
                // Clear the raised kerb and street furniture across the lift
                // and fruit stalls. Retain the rest of the original plaza.
                return market::apron(pos).then_some(Self::Floor(site));
            }
            if basins::contains(site, grid, pos) {
                return Some(Self::Basin(basins::edges(site, grid, pos)));
            }
            return Some(Self::Floor(site));
        }

        let piece = match look {
            Look::Part(Shape::Block, Shade::Wood)
                if matches!(area, Shop | Market) && site.wing() == sim::sites::Wing::Service =>
            {
                Stacks
            }
            Look::Part(Shape::Block, Shade::Glass) if area == Hospital => WardGlass,
            Look::Part(Shape::Block, Shade::Glass) if area == Glasshouse => Window,
            Look::Part(Shape::Block, Shade::Glass) if area == Laboratory => Herbarium,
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
        Some(Self::Furniture(piece))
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
    fn catalogue_has_unique_meshes_and_measured_wear_surfaces() {
        let mut meshes = Assets::default();
        let fittings = Fittings::new(&mut meshes, &mut Assets::default(), None, None);
        let mut seen = std::collections::HashMap::new();
        for (id, mesh) in meshes.iter() {
            let data = mesh
                .attributes()
                .map(|(attr, values)| (attr.name, values.get_bytes()))
                .collect::<Vec<_>>();
            let indices = mesh.indices().unwrap().iter().collect::<Vec<_>>();
            assert!(
                seen.insert((data, indices), id).is_none(),
                "duplicate mesh {id:?}"
            );
        }
        for &piece in Piece::ALL {
            let height = std::iter::once(&fittings.models[&piece])
                .chain(fittings.moving.get(&piece))
                .flat_map(|id| {
                    meshes
                        .get(id)
                        .unwrap()
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap()
                })
                .map(|v| v[1])
                .fold(0., f32::max);
            let surface = piece.surface();
            let row = format!(
                "| {piece:?} | {height:.4} | {:.4} | {:?} |",
                surface.height, surface.debris
            );
            assert!(
                include_str!("../../../../docs/design/fittings.md")
                    .lines()
                    .any(|line| line == row),
                "update fittings.md with {row}"
            );

            assert!(
                piece.surface().height <= height + 0.001,
                "{piece:?} {height}"
            );
            assert_eq!(piece.surface().debris == Debris::Produce, piece == Stall);
        }
    }

    #[test]
    fn all_sections_clear_the_tallest_agent_and_fit_their_stairs() {
        use crate::view::Storey;
        use sim::grid::GridPos;
        let mut meshes = Assets::default();
        let assets = Fittings::new(&mut meshes, &mut Assets::default(), None, None);
        let mut counts = BTreeMap::new();
        let mut bounds = BTreeMap::new();
        let mut extent = |mesh: &Mesh3d| {
            *bounds.entry(mesh.id()).or_insert_with(|| {
                let mesh = meshes.get(mesh.id()).unwrap();
                let positions = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                positions
                    .iter()
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                        (lo.min(p[1]), hi.max(p[1]))
                    })
            })
        };
        // Helmet crown at the top of the idle clip, scaled about the soles.
        let helmet = 0.843 * 1.052;
        for site in Building::all().flat_map(Building::locations) {
            let storey = Storey::for_area(site.area());
            *counts.entry(storey).or_insert(0) += 1;
            let state = site.mission(
                site.building().owner(sim::prototype_map::DISTRICT_OWNER),
                0,
                17,
            );
            let grid = state.grid();
            let mut stairs = 0;
            for (p, part) in grid.iter() {
                let Some(part) = part else { continue };
                let above = GridPos { z: p.z + 1, ..p };
                if part.kind == PartKind::Stairs {
                    stairs += 1;
                    assert_eq!(
                        Fitting::resolve(
                            Some(site),
                            above,
                            grid,
                            Look::Part(Shape::Slab, Shade::Floor)
                        ),
                        Some(Fitting::Landing)
                    );
                    let foot = Fitting::resolve(
                        Some(site),
                        p,
                        grid,
                        Look::Part(Shape::Slab, Shade::Stairs),
                    )
                    .unwrap();
                    let (flight, _) = assets.extension(storey, foot, true).unwrap();
                    let (_, high) = extent(&flight);
                    assert!(
                        (high - storey.floor(1) - 0.43).abs() < 0.025,
                        "{site:?} {high}"
                    );
                    continue;
                }
                let Some(deck) = grid.get(above) else {
                    continue;
                };
                let (shape, shade) = crate::part_look(deck);
                let fit = match deck.kind {
                    PartKind::Prop | PartKind::Wall => Fitting::Floor(site),
                    _ => {
                        Fitting::resolve(Some(site), above, grid, Look::Part(shape, shade)).unwrap()
                    }
                };
                let (mesh, _) = assets.draw(fit, above, grid, None);
                let bottom = storey.base(1) + extent(&mesh).0;
                let clearance = bottom - storey.floor(0);
                assert!(clearance > helmet + 0.39, "{site:?} {p:?} {clearance}");
                let (shape, shade) = crate::part_look(part);
                if let Some(fit) = Fitting::resolve(Some(site), p, grid, Look::Part(shape, shade)) {
                    let (model, _) = assets.draw(fit, p, grid, None);
                    assert!(extent(&model).1 <= bottom, "{site:?} {p:?}");
                    if let Fitting::Furniture(piece) = fit
                        && let Some(part) = assets.moving.get(&piece)
                    {
                        assert!(
                            extent(&Mesh3d(part.clone())).1 + 0.03 <= bottom,
                            "{site:?} {piece:?}"
                        );
                    }
                }
            }
            assert_eq!(stairs > 0, site.levels() > 1);
        }
        assert_eq!(counts.len(), Storey::ALL.len());
        assert_eq!(counts.values().sum::<i32>(), 958);
    }

    #[test]
    fn every_section_preserves_its_story_workplaces_and_utilities() {
        let mut used = BTreeSet::new();
        let mut scenes = BTreeSet::new();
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
                let visual = crate::Visual::resolve(
                    Some(site),
                    p,
                    grid,
                    Look::Part(shape, shade),
                    crate::view::Storey::for_area(site.area()),
                )
                .unwrap();
                match visual.model {
                    crate::Model::Built(Fitting::Furniture(piece)) => {
                        used.insert(piece);
                        assert_eq!(visual.surface().debris, piece.surface().debris);
                    }
                    crate::Model::Scene(scene) => {
                        scenes.insert(scene);
                    }
                    _ => {}
                }
                let fitting = || Fitting::resolve(Some(site), p, grid, Look::Part(shape, shade));
                if grid.fixture(p).is_some() {
                    assert!(fitting().is_some(), "{site:?} {p:?}");
                    continue;
                }
                if part.embedded.is_some() {
                    assert!(fitting().is_none(), "{site:?} {p:?}");
                    let broken = Look::Part(Shape::Heap, Shade::Rubble);
                    let storey = crate::view::Storey::for_area(site.area());
                    let visual = crate::Visual::resolve(Some(site), p, grid, broken, storey);
                    if let crate::Model::Scene(scene) = visual.unwrap().model {
                        scenes.insert(scene);
                    }
                    continue;
                }
                if part.kind != PartKind::Prop {
                    continue;
                }
                assert!(
                    Fitting::resolve(Some(site), p, grid, Look::Part(Shape::Heap, Shade::Rubble))
                        .is_none()
                );
                if p == desk {
                    match site.area() {
                        Area::Studio => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(MaskedCamera)))
                        }
                        Area::Transmission => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(SignalRack)))
                        }
                        Area::Factory => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(ParcelTable)))
                        }
                        Area::Banking => assert_eq!(fitting(), Some(Fitting::Furniture(BondPress))),
                        Area::Offices => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(Typewriter)))
                        }
                        Area::Vault => assert_eq!(fitting(), Some(Fitting::Furniture(CustodyBox))),
                        Area::Laboratory => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(SlideBench)))
                        }
                        Area::Beds => assert_eq!(fitting(), Some(Fitting::Furniture(SeedTray))),
                        Area::Halls => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(WeddingPress)))
                        }
                        Area::Excavation => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(FreightCrate)))
                        }
                        Area::Control => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(ShiftMeter)))
                        }
                        Area::Substation => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(SealedReel)))
                        }
                        Area::Reservoir => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(WaterGauge)))
                        }
                        Area::Treatment => {
                            assert_eq!(fitting(), Some(Fitting::Furniture(SampleRack)))
                        }
                        _ => assert!(fitting().is_some()),
                    }
                    continue;
                }
                if let Some(model) = work::prop(site, p, grid) {
                    assert_eq!(fitting(), Some(Fitting::Furniture(model)));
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
        // The standalone prototype also uses the authored deck and kerb.
        let prototype = sim::prototype_map::prototype_map();
        for (p, part) in prototype.iter() {
            if let Some(part) = part {
                let (shape, shade) = crate::part_look(part);
                for look in [
                    Look::Part(shape, shade),
                    Look::Part(Shape::Heap, Shade::Rubble),
                ] {
                    let visual = crate::Visual::resolve(
                        None,
                        p,
                        &prototype,
                        look,
                        crate::view::Storey::default(),
                    )
                    .unwrap();
                    if let crate::Model::Scene(scene) = visual.model {
                        scenes.insert(scene);
                    }
                }
            }
        }
        // Unaddressed maps have no room kit. Exercise their generic prop
        // fallback through the actual resolver, including the two materials
        // that always receive furniture in campaign sections.
        for shade in [Shade::Glass, Shade::Wall] {
            let p = GridPos { x: 1, y: 1, z: 0 };
            let v = crate::Visual::resolve(
                None,
                p,
                &prototype,
                Look::Part(Shape::Low, shade),
                crate::view::Storey::default(),
            )
            .unwrap();
            let crate::Model::Scene(scene) = v.model else {
                panic!("standalone prop")
            };
            scenes.insert(scene);
        }
        // Standalone studies use the same catalogue but have no campaign address.
        let orchard = sim::orchard::mission(sim::orchard::Party::Four);
        let grid = orchard.grid();
        for (p, part) in grid.iter() {
            let Some(part) = part else { continue };
            let visual = orchard::visual(grid, p, crate::view::Storey::Hall);
            if let crate::Model::Built(Fitting::Furniture(piece)) = visual.model {
                used.insert(piece);
            } else {
                assert!(
                    !matches!(part.kind, PartKind::Prop | PartKind::Wall),
                    "{p:?}"
                );
            }
        }
        assert_eq!(used, Piece::ALL.iter().copied().collect());
        assert_eq!(scenes, crate::Scenery::ALL.into_iter().collect());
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
