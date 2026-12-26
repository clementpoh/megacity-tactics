//! Rendering and input for the tactical map.
//!
//! Game rules live in `sim`; this crate only draws them and reads input. Everything
//! is a plugin so it can be tested headless (AGENTS.md, "Architecture principles").

use bevy::prelude::*;
use std::collections::BTreeMap;

use sim::grid::{Cloud, EmbeddedSystem, GridPos, MapPart, Material, PartKind, Surface, TileGrid};

mod ambience;
pub use ambience::AmbiencePlugin;
mod atmosphere;
pub mod battle_input;
pub mod battle_view;
pub mod camera;
pub mod city;
pub mod combat_log;
pub mod controls;
pub mod cutaway;
mod destruction;
pub mod fog;
pub mod hover;
pub mod keycap;
mod knack_icons;
mod lighting;
mod mechanisms;
mod models;
pub mod playtest;
mod portraits;
pub mod symbols;
mod trial;
pub use models::{required_models, scenery_finish::scenery_textures};
pub mod results;
pub mod saves;
pub mod settings;
mod utilities;
pub mod view;
mod visual;
use visual::{Model, Visual};
mod hazards;
mod water;
use models::scenery::Scenery;
use utilities::{UtilityAssets, animate_utilities, charge_distances};
use view::LevelView;

/// Bevy resource wrapping the authoritative map. The newtype lives here, not in
/// `sim`, so `sim` stays free of Bevy (the orphan rule forbids implementing
/// `Resource` for `TileGrid` from this crate).
#[derive(Resource, Clone, Debug)]
pub struct MapGrid(pub TileGrid);

/// Which level the player is viewing. Wraps `sim`'s rule-checked view.
#[derive(Resource, Clone, Copy, Debug)]
pub struct View(pub LevelView);

/// Marks a spawned cell so its level visibility can be updated.
#[derive(Component, Clone, Copy, Debug)]
pub struct CellLevel(pub u8);

/// System sets of the map view, so other plugins can order themselves against it. Fog of
/// war (ADR 0013) runs after `Levels`: both write `Visibility`, and the fog systems fold the
/// level rule in, so the fog result must be written last.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub enum MapViewSet {
    Levels,
}

/// The grid cell a map entity draws (parts, surfaces and clouds, not unit markers), so fog
/// of war can hide the cells the squad has never seen (ADR 0013).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellPos(pub GridPos);

/// Horizontal size of one tile in world units.
const TILE: f32 = 1.0;

/// Draws a map and lets the player switch levels with PageUp and PageDown, or `,` and
/// `.`. The drawing follows `MapGrid`: replace it and the view redraws the cells
/// that changed. The battle keeps it in step with the simulation.
pub struct MapViewPlugin {
    pub grid: TileGrid,
    /// Where the camera starts, on the ground (x, z) in map cells.
    pub focus: (f32, f32),
}

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        let levels = self.grid.dims().2;
        app.insert_resource(MapGrid(self.grid.clone()))
            .init_resource::<lighting::Disturbance>()
            .add_systems(
                Update,
                (
                    lighting::observe,
                    lighting::section_light,
                    lighting::section_mood,
                )
                    .chain()
                    .after(MapViewSet::Levels)
                    .after(fog::apply_fog),
            )
            .init_resource::<destruction::Changes>()
            .add_systems(Startup, destruction::materials)
            .add_observer(atmosphere::bind)
            .add_observer(models::scenery_finish::bind)
            .add_systems(Update, models::scenery_finish::apply)
            .add_systems(
                Update,
                (
                    destruction::display,
                    (
                        destruction::animate,
                        atmosphere::animate,
                        (
                            city::fittings::motion::animate,
                            city::fittings::motion::lifts,
                            water::flow,
                            hazards::animate,
                            city::fittings::orchard::drift,
                            mechanisms::animate,
                        )
                            .run_if(not(resource_exists::<battle_view::BattlePaused>)),
                    ),
                )
                    .chain()
                    .after(MapViewSet::Levels)
                    .after(fog::apply_terrain_fog),
            )
            .insert_resource(MapBlueprint(self.grid.clone()))
            .insert_resource(View(LevelView::new(levels)))
            .init_resource::<DrawnCells>()
            .insert_resource(camera::CameraFocus(self.focus))
            .init_resource::<camera::CameraRig>()
            .insert_resource(camera::CameraTarget {
                rig: camera::CameraRig::default(),
                focus: self.focus,
            })
            .insert_resource(MapBounds {
                width: f32::from(self.grid.dims().0),
                depth: f32::from(self.grid.dims().1),
            })
            .add_systems(
                Startup,
                (lighting::setup_camera_and_light, map_assets).chain(),
            )
            .add_systems(
                Update,
                (
                    handle_level_keys
                        .run_if(not(any_with_component::<results::ReportBody>))
                        .in_set(battle_view::TacticalControls)
                        .run_if(battle_view::free)
                        .run_if(not(resource_exists::<battle_view::BattlePaused>)),
                    camera::move_camera
                        .run_if(not(any_with_component::<results::ReportBody>))
                        .in_set(battle_view::TacticalControls)
                        .run_if(battle_view::free)
                        .run_if(not(resource_exists::<battle_view::BattlePaused>)),
                    camera::ease_camera,
                    destruction::observe,
                    sync_map,
                    city::fittings::show_surround,
                    city::fittings::orchard::backdrop,
                    city::fittings::pass_trams
                        .run_if(not(resource_exists::<battle_view::BattlePaused>)),
                    animate_utilities,
                    water::drift,
                    apply_level_visibility,
                )
                    .chain()
                    .in_set(MapViewSet::Levels),
            );
    }
}

/// The starting layout supplies the original hardware when a cell has become rubble.
#[derive(Resource)]
struct MapBlueprint(TileGrid);

/// Where the game's shipped assets live: the crate's `assets` folder, fixed at compile time.
/// Bevy otherwise looks next to the binary, which hides every model when the game is run from
/// `target/debug` (ADR 0019 playtest).
///
/// Every app that loads these files asks for this path while it is being put together, so this
/// also makes the loader's threads before Bevy can make smaller ones.
pub fn asset_root() -> std::path::PathBuf {
    roomy_loader();
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}

/// Give the asset threads a deep stack. A model waits for its textures by running other loads
/// on the same thread, so enough models at once overflow the usual 2 MB and end the game.
fn roomy_loader() {
    use bevy::tasks::{IoTaskPool, TaskPoolBuilder, available_parallelism};
    IoTaskPool::get_or_init(|| {
        TaskPoolBuilder::new()
            // Bevy's own share: a quarter of the cores, from one to four.
            .num_threads(((available_parallelism() + 2) / 4).clamp(1, 4))
            .thread_name("IO Task Pool".into())
            .stack_size(16 * 1024 * 1024)
            .build()
    });
}

/// The map's size in cells, for clamping the camera's pan.
#[derive(Resource, Clone, Copy, Debug)]
pub struct MapBounds {
    pub width: f32,
    pub depth: f32,
}

/// What one drawn layer of a cell looks like. The map is redrawn from `MapGrid` by
/// comparing these, so a cell is respawned only when its look changes.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Look {
    Part(Shape, Shade),
    Surface(SurfaceShade),
    Steam,
    Gas,
}

/// Which layer of a cell a look belongs to: each cell draws at most one of each.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Layer {
    Part,
    Surface,
    Cloud,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Shape {
    /// A floor slab.
    Slab,
    /// A full-height wall block.
    Block,
    /// A waist-high prop.
    Low,
    /// A rough, thicker slab where a part was destroyed.
    Heap,
}

/// Colour of a part. City systems get their own colour, so the player can see which
/// walls carry water, power or gas.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Shade {
    Floor,
    WoodFloor,
    Stairs,
    Wall,
    Glass,
    Wood,
    Rubble,
    WaterMain,
    PowerConduit,
    GasLine,
    OilLine,
    Sprinkler,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum SurfaceShade {
    Water,
    Electrified,
    Fire,
    Oil,
    BurningOil,
    Foam,
}

/// Every look a cell should have now, by layer. Pure, so it is tested headless.
pub fn cell_looks(grid: &TileGrid, pos: GridPos) -> Vec<(Layer, Look)> {
    let mut out = Vec::new();
    if let Some(part) = grid.get(pos) {
        let (shape, shade) = part_look(part);
        out.push((Layer::Part, Look::Part(shape, shade)));
    }
    if let Some(surface) = grid.surface(pos) {
        let shade = match surface {
            Surface::Water => SurfaceShade::Water,
            Surface::ElectrifiedWater { .. } => SurfaceShade::Electrified,
            Surface::Fire { .. } => SurfaceShade::Fire,
            Surface::Oil => SurfaceShade::Oil,
            Surface::BurningOil { .. } => SurfaceShade::BurningOil,
            Surface::Foam { .. } => SurfaceShade::Foam,
        };
        out.push((Layer::Surface, Look::Surface(shade)));
    }
    if let Some(cloud) = grid.cloud(pos) {
        let look = match cloud {
            Cloud::Steam { .. } => Look::Steam,
            Cloud::Gas { .. } => Look::Gas,
        };
        out.push((Layer::Cloud, look));
    }
    out
}

/// Shape and shade for a part.
pub fn part_look(part: &MapPart) -> (Shape, Shade) {
    let system = part.embedded.map(|e| match e.system {
        // Tanks share their utility's shade until they have a model of their own.
        EmbeddedSystem::WaterMain | EmbeddedSystem::WaterTank => Shade::WaterMain,
        EmbeddedSystem::PowerConduit => Shade::PowerConduit,
        EmbeddedSystem::GasLine | EmbeddedSystem::GasTank => Shade::GasLine,
        EmbeddedSystem::OilLine | EmbeddedSystem::OilBarrel => Shade::OilLine,
        EmbeddedSystem::Sprinkler => Shade::Sprinkler,
    });
    match part.kind {
        PartKind::Floor if part.material == Material::Wood => (Shape::Slab, Shade::WoodFloor),
        PartKind::Floor => (Shape::Slab, Shade::Floor),
        PartKind::Stairs => (Shape::Slab, Shade::Stairs),
        PartKind::Rubble => (Shape::Heap, Shade::Rubble),
        PartKind::Wall | PartKind::Prop => {
            let shape = if part.kind == PartKind::Wall {
                Shape::Block
            } else {
                Shape::Low
            };
            let shade = system.unwrap_or(match part.material {
                Material::Glass => Shade::Glass,
                Material::Wood => Shade::Wood,
                Material::Concrete | Material::Metal => Shade::Wall,
            });
            (shape, shade)
        }
    }
}

/// The entities drawn for each cell's layers, with the look each one shows.
#[derive(Resource, Default, Debug)]
pub struct DrawnCells(BTreeMap<(GridPos, Layer), (Look, Option<Visual>, Entity)>);

impl DrawnCells {
    /// The look drawn for one layer of a cell, if any.
    pub fn look(&self, pos: GridPos, layer: Layer) -> Option<Look> {
        self.0.get(&(pos, layer)).map(|(look, _, _)| *look)
    }

    /// The resolved model selected for the part in this cell.
    pub fn model(&self, pos: GridPos) -> Option<&'static str> {
        self.0.get(&(pos, Layer::Part))?.1.map(Visual::name)
    }
}

/// Shared authored scenery and the runtime water, fire and steam overlays.
#[derive(Resource)]
struct MapAssets {
    fittings: city::fittings::Fittings,
    scenery: Option<AssetServer>,
    scenes: BTreeMap<Scenery, Handle<WorldAsset>>,
    surface: Handle<Mesh>,
    pools: water::Pools,
    hazards: hazards::Hazards,
    cloud: Handle<Mesh>,
    effects: BTreeMap<Look, Handle<StandardMaterial>>,
    utilities: UtilityAssets,
    atmosphere: atmosphere::Details,
}

fn map_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    server: Option<Res<AssetServer>>,
    worlds: Option<Res<Assets<WorldAsset>>>,
) {
    // Headless map tests can run without world serialization.
    let scenery = worlds.and_then(|_| server.map(|s| s.clone()));
    let flat = |c: Color, alpha: f32| StandardMaterial {
        base_color: c.with_alpha(alpha),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    };
    let fittings = city::fittings::Fittings::new(
        &mut meshes,
        &mut materials,
        images.as_deref_mut(),
        scenery.as_ref(),
    );
    let pools = water::Pools::new(&mut meshes, &mut materials, images.as_deref_mut());
    let effects = [
        (Look::Surface(SurfaceShade::Water), water::material(images)),
        (
            Look::Surface(SurfaceShade::Electrified),
            flat(Color::srgb(0.28, 0.79, 0.93), 0.76),
        ),
        (
            Look::Surface(SurfaceShade::Fire),
            flat(Color::srgb(1.0, 0.3, 0.0), 0.95),
        ),
        (
            Look::Surface(SurfaceShade::Oil),
            StandardMaterial {
                base_color: Color::srgba(0.05, 0.035, 0.045, 0.93),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.3,
                reflectance: 0.2,
                ..default()
            },
        ),
        (
            Look::Surface(SurfaceShade::BurningOil),
            flat(Color::srgb(0.58, 0.10, 0.02), 0.97),
        ),
        (
            Look::Surface(SurfaceShade::Foam),
            StandardMaterial {
                base_color: Color::srgb(0.93, 0.96, 0.95),
                perceptual_roughness: 0.95,
                ..default()
            },
        ),
        (Look::Steam, flat(Color::srgb(0.97, 0.97, 0.97), 0.42)),
        (Look::Gas, flat(Color::srgb(0.80, 0.77, 0.22), 0.16)),
    ]
    .into_iter()
    .map(|(look, material)| (look, materials.add(material)))
    .collect();
    commands.insert_resource(MapAssets {
        fittings,
        scenery,
        scenes: BTreeMap::new(),
        surface: meshes.add(
            Mesh::from(Cuboid::new(TILE * 0.96, TILE * 0.04, TILE * 0.96))
                .with_generated_tangents()
                .expect("surface boxes have indexed triangles, normals and UVs"),
        ),
        cloud: meshes.add(Cuboid::new(TILE * 0.95, TILE * 0.9, TILE * 0.95)),
        effects,
        pools,
        hazards: hazards::Hazards::new(&mut meshes, &mut materials),
        atmosphere: atmosphere::Details::new(&mut meshes, &mut materials),
        utilities: UtilityAssets::new(&mut meshes, &mut materials),
    });
}

type DispatchKey = (Option<sim::sites::Location>, u64);

/// Redraw the map from `MapGrid` whenever it changes: destroyed parts become rubble,
/// and water, live wires, fire and steam appear and clear. Only cells whose look
/// changed are respawned.
fn sync_map(
    mut commands: Commands,
    (grid, memory): (Res<MapGrid>, Option<Res<fog::FogMemory>>),
    (blueprint, sim): (Res<MapBlueprint>, Option<Res<battle_view::BattleSim>>),
    assets: Option<ResMut<MapAssets>>,
    mut drawn: ResMut<DrawnCells>,
    (mut last_site, mut history): (Local<Option<DispatchKey>>, Local<mechanisms::History>),
    (mut orchard, mut meshes): (Local<city::fittings::orchard::Kit>, ResMut<Assets<Mesh>>),
) {
    let Some(mut assets) = assets else { return };
    if !drawn.0.is_empty() && !grid.is_changed() {
        return;
    }
    let site = sim.as_ref().and_then(|battle| battle.location());
    let storey = sim
        .as_ref()
        .map(|battle| battle.storey())
        .unwrap_or_default();
    // Cells with identical collision properties can carry different furnishings.
    let is_orchard = sim.as_ref().is_some_and(|s| s.is_orchard());
    let early_ward = sim
        .as_ref()
        .and_then(|s| s.battle())
        .is_some_and(|b| b.early_ward().is_some());
    let office = sim
        .as_ref()
        .and_then(|s| s.battle())
        .is_some_and(|b| b.raid().is_some());
    let dispatch = sim
        .as_ref()
        .filter(|_| site.is_some() || is_orchard || early_ward || office)
        .map(|s| (site, s.generation()));
    if *last_site != dispatch {
        for (_, _, entity) in drawn.0.values() {
            commands.entity(*entity).despawn();
        }
        drawn.0.clear();
        *last_site = dispatch;
    }
    let original = sim
        .as_ref()
        .map_or(&blueprint.0, |battle| battle.start().grid());
    let plan = city::fittings::Plan {
        site,
        orchard: is_orchard,
        early_ward,
        office,
        storey,
        original,
    };
    let resolve = |pos, look| plan.resolve(pos, look);
    let mut wanted = BTreeMap::new();
    for (pos, _) in grid.0.iter() {
        let live;
        let looks = match memory.as_ref().and_then(|f| f.layers(pos)) {
            Some(remembered) => remembered,
            None => {
                live = cell_looks(&grid.0, pos);
                &live
            }
        };
        for &(layer, look) in looks {
            let model = if layer == Layer::Part {
                plan.fit_out(pos, look, || {
                    memory
                        .as_ref()
                        .and_then(|m| m.detail(pos))
                        .unwrap_or_else(|| city::fittings::Detail::observe(&grid.0, pos))
                })
            } else {
                resolve(pos, look)
            };
            wanted.insert((pos, layer), (look, model));
        }
    }
    let broken: BTreeMap<_, _> = wanted
        .iter()
        .filter_map(|(&(pos, layer), &(look, _))| {
            if layer != Layer::Part || look != Look::Part(Shape::Heap, Shade::Rubble) {
                return None;
            }
            match drawn.look(pos, Layer::Part) {
                Some(Look::Part(_, shade @ (Shade::WaterMain | Shade::PowerConduit))) => {
                    Some((pos, shade))
                }
                _ => None,
            }
        })
        .collect();
    let flooding = broken.values().any(|&shade| shade == Shade::WaterMain);
    let already_live = drawn.0.iter().filter_map(|(&(pos, _), &(look, _, _))| {
        (flooding && look == Look::Surface(SurfaceShade::Electrified)).then_some(pos)
    });
    let wave = charge_distances(
        &grid.0,
        broken
            .iter()
            .filter_map(|(&pos, &shade)| (shade == Shade::PowerConduit).then_some(pos))
            .chain(already_live),
    );
    let mut changes = history.changes(
        &grid.0,
        &drawn,
        memory.as_deref(),
        sim.as_ref().map_or(0, |s| s.generation()),
    );
    drawn.0.retain(|key, (look, model, entity)| {
        let keep = wanted.get(key) == Some(&(*look, *model));
        if !keep {
            if changes.get(key).is_some_and(mechanisms::Travel::departing)
                && let Some(motion) = changes.remove(key)
            {
                commands.entity(*entity).insert(motion);
            } else {
                commands.entity(*entity).despawn();
            }
        }
        keep
    });
    // Keep the original scene alive alongside its cached finishes.
    // Unused fallback scenes are never requested.
    let assets = &mut *assets;
    for (key, (look, model)) in wanted {
        if drawn.0.contains_key(&key) {
            continue;
        }
        let (pos, layer) = key;
        let pool = matches!(
            look,
            Look::Surface(SurfaceShade::Water | SurfaceShade::Electrified)
        ) && (is_orchard && original.permanent_pool(pos)
            || site.is_some_and(|s| city::fittings::basins::contains(s, original, pos)));
        let height = storey.base(pos.z)
            + match look {
                Look::Part(_, _) => 0.0,
                Look::Surface(_) if pool => city::fittings::basins::WATERLINE,
                Look::Surface(_) => TILE * 0.22,
                Look::Steam | Look::Gas => TILE * 0.7,
            };
        let position = Transform::from_xyz(
            f32::from(pos.x) * TILE + TILE / 2.0,
            height,
            f32::from(pos.y) * TILE + TILE / 2.0,
        );
        let transform = model.map_or(position, |model| position.with_rotation(model.rotation));
        let mut entity = commands.spawn((
            transform,
            Visibility::Inherited,
            CellLevel(pos.z),
            CellPos(pos),
        ));
        if let Some(Visual {
            model: Model::Built(fit),
            detail,
            ..
        }) = model
        {
            plan.install(
                &assets.fittings,
                &mut orchard,
                &mut meshes,
                &mut entity,
                pos,
                fit,
                detail,
            );
        } else if let Some(Visual {
            model: Model::Scene(model),
            ..
        }) = model
        {
            if look == Look::Part(Shape::Heap, Shade::Rubble)
                && let Some(part) = original.get(pos)
                && part.kind != PartKind::Rubble
            {
                let (shape, shade) = part_look(part);
                if let Some(intact) = resolve(pos, Look::Part(shape, shade)) {
                    assets
                        .fittings
                        .ruins(&mut entity, intact, transform.rotation);
                }
            }
            if let Some(server) = &assets.scenery {
                let scene = assets
                    .scenes
                    .entry(model.base())
                    .or_insert_with(|| models::scene(server, model.base().name()));
                entity.insert(WorldAssetRoot(scene.clone()));
                if model.base() != model {
                    entity.insert(models::scenery_finish::Variant(model));
                }
                assets.atmosphere.dress(&mut entity, model, transform);
            }
        } else if is_orchard && look == Look::Steam {
            orchard.steam(&mut entity, &mut meshes, &assets.effects[&look], pos);
        } else {
            let mesh = match look {
                _ if pool => assets.pools.sheet(pos),
                Look::Steam | Look::Gas => &assets.cloud,
                _ => &assets.surface,
            };
            if pool
                && look == Look::Surface(SurfaceShade::Water)
                && let Some(site) = site
            {
                assets.pools.current(
                    &mut entity,
                    pos,
                    city::fittings::basins::edges(site, original, pos),
                );
            }
            entity.insert((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(if pool && look == Look::Surface(SurfaceShade::Water) {
                    assets.pools.material.clone()
                } else {
                    assets.effects[&look].clone()
                }),
            ));
            assets.hazards.dress(&mut entity, look, pos);
        }
        if let Some(motion) = changes.remove(&key) {
            entity.insert(motion);
        }
        let entity = entity.id();
        match (layer, broken.get(&pos), look) {
            (Layer::Part, Some(Shade::WaterMain), _) => {
                assets.utilities.burst(&mut commands, entity, pos)
            }
            (Layer::Part, Some(Shade::PowerConduit), _) => {
                assets.utilities.spark(&mut commands, entity, pos)
            }
            (_, _, Look::Surface(SurfaceShade::Electrified)) => assets.utilities.live_water(
                &mut commands,
                entity,
                pos,
                wave.get(&pos).copied().unwrap_or(0),
            ),
            _ => {}
        }
        drawn.0.insert((pos, layer), (look, model, entity));
    }
}

/// PageUp and PageDown change the viewed level. So do the floor buttons on the HUD, and `,`
/// and `.` for keyboards without those keys (laptops). `,` is the `<` key and `.` the `>` key,
/// the old roguelike signs for up and down stairs.
///
/// The automatic view has no floor of its own, so the first step from it counts from the
/// active agent's floor, or from any standing agent's while someone else acts.
#[allow(clippy::too_many_arguments)]
pub fn handle_level_keys(
    keys: controls::Keyboard,
    scroll: Option<Res<bevy::input::mouse::AccumulatedMouseScroll>>,
    mut wheel: Local<f32>,
    mut view: ResMut<View>,
    sim: Option<Res<battle_view::BattleSim>>,
    target: Option<ResMut<camera::CameraTarget>>,
    memory: Option<Res<fog::FogMemory>>,
    hud: Option<Res<battle_view::HudInput>>,
) {
    use controls::Bind::*;
    let delta = scroll.map_or(0., |s| camera::wheel_steps(s.unit, s.delta));
    if !keys.held(Floors) || *wheel * delta < 0. {
        *wheel = 0.;
    }
    if keys.held(Floors) {
        *wheel += delta;
    }
    let mut steps = wheel.trunc().clamp(-5., 5.) as i32;
    *wheel = wheel.fract();
    if keys.pressed(Up) || keys.pressed(UpAlt) || hud.as_ref().is_some_and(|h| h.floor_up()) {
        steps = 1;
    } else if keys.pressed(Down)
        || keys.pressed(DownAlt)
        || hud.as_ref().is_some_and(|h| h.floor_down())
    {
        steps = -1;
    }
    if keys.pressed(Auto) {
        view.0 = view.0.automatic();
    } else if steps != 0 {
        let agent = sim.as_ref().and_then(|s| s.battle()).and_then(|b| {
            let squad =
                |u: &&sim::battle::Unit| u.side() == sim::battle::Side::Squad && u.down().is_none();
            b.active()
                .and_then(|id| b.unit(id))
                .filter(squad)
                .or_else(|| b.units().find(squad))
        });
        if let (None, Some(agent)) = (view.0.focused_level(), agent) {
            view.0 = view.0.at(agent.pos().z);
        }
        for _ in 0..steps.abs() {
            view.0 = if steps > 0 {
                view.0.up()
            } else {
                view.0.down()
            };
        }
    } else {
        return;
    }
    if let Some(mut target) = target {
        // Preserve the selected cut even if the upper decks are unexplored.
        // Looking toward an empty storey can put the entire squad off screen.
        let level = match (view.0.focused_level(), memory) {
            (Some(z), Some(memory)) => {
                let focus = Vec2::from(target.focus);
                memory.nearest_deck(z, focus).map_or(0, |at| {
                    let nearest = Vec2::new(f32::from(at.x) + 0.5, f32::from(at.y) + 0.5);
                    // Leave a deliberate pan alone when the deck is already near
                    // the centre. A wider view can afford a larger margin.
                    if focus.distance(nearest) > target.rig.distance() * 0.2 {
                        target.focus = nearest.into();
                    }
                    at.z
                })
            }
            (Some(z), None) => z,
            (None, _) => sim
                .as_ref()
                .and_then(|s| s.battle())
                .and_then(|b| b.unit(b.active()?))
                .filter(|u| u.side() == sim::battle::Side::Squad)
                .map_or(0, |u| u.pos().z),
        };
        target
            .rig
            .frame_level(sim.map(|s| s.storey()).unwrap_or_default(), level);
    }
}

/// Hide cells above the viewed level. Runs every frame; cheap for a map this size.
pub fn apply_level_visibility(view: Res<View>, mut cells: Query<(&CellLevel, &mut Visibility)>) {
    for (level, mut visibility) in &mut cells {
        let target = if view.0.shows(level.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != target {
            *visibility = target;
        }
    }
}
