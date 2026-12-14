//! Rendering and input for the tactical map.
//!
//! Game rules live in `sim`; this crate only draws them and reads input. Everything
//! is a plugin so it can be tested headless (AGENTS.md, "Architecture principles").

use bevy::prelude::*;
use std::collections::BTreeMap;

use sim::grid::{EmbeddedSystem, GridPos, MapPart, Material, PartKind, Surface, TileGrid};

pub mod battle_input;
pub mod battle_view;
pub mod camera;
pub mod city;
pub mod fog;
mod models;
pub mod results;
pub mod view;
use models::scenery::Scenery;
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

/// Size of one tile in world units.
const TILE: f32 = 1.0;

/// Draws a map and lets the player switch levels with the arrow keys or PageUp and
/// PageDown. The drawing follows `MapGrid`: replace it and the view redraws the cells
/// that changed. The battle keeps it in step with the simulation.
pub struct MapViewPlugin {
    pub grid: TileGrid,
}

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        let levels = self.grid.dims().2;
        app.insert_resource(MapGrid(self.grid.clone()))
            .insert_resource(MapBlueprint(self.grid.clone()))
            .insert_resource(View(LevelView::new(levels)))
            .init_resource::<DrawnCells>()
            .insert_resource(camera::CameraFocus((13.0, 13.0)))
            .insert_resource(MapBounds {
                width: f32::from(self.grid.dims().0),
                depth: f32::from(self.grid.dims().1),
            })
            .add_systems(Startup, (setup_camera_and_light, map_assets).chain())
            .add_systems(
                Update,
                (
                    handle_level_keys,
                    camera::pan_camera,
                    sync_map,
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

fn setup_camera_and_light(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(13.0, 0.0, 13.0) + Vec3::from(camera::CAMERA_OFFSET))
            .looking_at(Vec3::new(13.0, 0.0, 13.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(-9.0, 27.0, -13.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// The map's size in cells, for clamping the camera's pan.
#[derive(Resource, Clone, Copy, Debug)]
pub struct MapBounds {
    pub width: f32,
    pub depth: f32,
}

/// What one drawn layer of a cell looks like. The map is redrawn from `MapGrid` by
/// comparing these, so a cell is respawned only when its look changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Look {
    Part(Shape, Shade),
    Surface(SurfaceShade),
    Steam,
}

/// Which layer of a cell a look belongs to: each cell draws at most one of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Part,
    Surface,
    Cloud,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SurfaceShade {
    Water,
    Electrified,
    Fire,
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
        };
        out.push((Layer::Surface, Look::Surface(shade)));
    }
    if grid.cloud(pos).is_some() {
        out.push((Layer::Cloud, Look::Steam));
    }
    out
}

/// Shape and shade for a part.
pub fn part_look(part: &MapPart) -> (Shape, Shade) {
    let system = part.embedded.map(|e| match e.system {
        EmbeddedSystem::WaterMain => Shade::WaterMain,
        EmbeddedSystem::PowerConduit => Shade::PowerConduit,
        EmbeddedSystem::GasLine => Shade::GasLine,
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
pub struct DrawnCells(BTreeMap<(GridPos, Layer), (Look, Option<Scenery>, Entity)>);

impl DrawnCells {
    /// The look drawn for one layer of a cell, if any.
    pub fn look(&self, pos: GridPos, layer: Layer) -> Option<Look> {
        self.0.get(&(pos, layer)).map(|(look, _, _)| *look)
    }
}

/// Shared meshes and materials for the map.
#[derive(Resource)]
struct MapAssets {
    meshes: BTreeMap<MeshKey, Handle<Mesh>>,
    materials: BTreeMap<Look, Handle<StandardMaterial>>,
    scenery: BTreeMap<Scenery, Handle<Mesh>>,
    painted: Handle<StandardMaterial>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MeshKey {
    Shape(Shape),
    Sheet,
    Cloud,
}

fn map_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
) {
    let mesh = BTreeMap::from([
        (
            MeshKey::Shape(Shape::Slab),
            meshes.add(Cuboid::new(TILE, TILE * 0.2, TILE)),
        ),
        (
            MeshKey::Shape(Shape::Block),
            meshes.add(Cuboid::new(TILE, TILE, TILE)),
        ),
        (
            MeshKey::Shape(Shape::Low),
            meshes.add(Cuboid::new(TILE * 0.8, TILE * 0.5, TILE * 0.8)),
        ),
        (
            MeshKey::Shape(Shape::Heap),
            meshes.add(Cuboid::new(TILE * 0.9, TILE * 0.35, TILE * 0.9)),
        ),
        (
            MeshKey::Sheet,
            meshes.add(Cuboid::new(TILE * 0.96, TILE * 0.04, TILE * 0.96)),
        ),
        (
            MeshKey::Cloud,
            meshes.add(Cuboid::new(TILE * 0.95, TILE * 0.9, TILE * 0.95)),
        ),
    ]);
    let solid = |c: Color| StandardMaterial::from(c);
    let see_through = |c: Color, alpha: f32| StandardMaterial {
        base_color: c.with_alpha(alpha),
        alpha_mode: AlphaMode::Blend,
        ..default()
    };
    // Surfaces ignore the light, so their colours read the same from every angle.
    let flat = |c: Color, alpha: f32| StandardMaterial {
        unlit: true,
        ..see_through(c, alpha)
    };
    let parts = [
        (Shade::Floor, solid(Color::srgb(0.55, 0.6, 0.55))),
        (Shade::WoodFloor, solid(Color::srgb(0.55, 0.38, 0.2))),
        (Shade::Stairs, solid(Color::srgb(0.85, 0.8, 0.35))),
        (Shade::Wall, solid(Color::srgb(0.7, 0.75, 0.85))),
        (
            Shade::Glass,
            see_through(Color::srgb(0.6, 0.85, 0.95), 0.45),
        ),
        (Shade::Wood, solid(Color::srgb(0.45, 0.28, 0.12))),
        (Shade::Rubble, solid(Color::srgb(0.35, 0.33, 0.3))),
        (Shade::WaterMain, solid(Color::srgb(0.2, 0.4, 0.95))),
        (Shade::PowerConduit, solid(Color::srgb(0.95, 0.85, 0.15))),
        (Shade::GasLine, solid(Color::srgb(0.95, 0.5, 0.1))),
    ];
    let mut material = BTreeMap::new();
    for (shade, m) in parts {
        let handle = materials.add(m);
        for shape in [Shape::Slab, Shape::Block, Shape::Low, Shape::Heap] {
            material.insert(Look::Part(shape, shade), handle.clone());
        }
    }
    let surfaces = [
        (
            Look::Surface(SurfaceShade::Water),
            flat(Color::srgb(0.1, 0.3, 0.85), 0.85),
        ),
        (
            Look::Surface(SurfaceShade::Electrified),
            flat(Color::srgb(0.55, 1.0, 1.0), 0.95),
        ),
        (
            Look::Surface(SurfaceShade::Fire),
            flat(Color::srgb(1.0, 0.3, 0.0), 0.95),
        ),
        (Look::Steam, flat(Color::srgb(0.97, 0.97, 0.97), 0.6)),
    ];
    for (look, m) in surfaces {
        material.insert(look, materials.add(m));
    }
    commands.insert_resource(MapAssets {
        meshes: mesh,
        materials: material,
        scenery: Scenery::ALL
            .into_iter()
            .map(|model| (model, meshes.add(model.mesh())))
            .collect(),
        painted: materials.add(models::finishes::material(images.as_deref_mut())),
    });
}

/// Redraw the map from `MapGrid` whenever it changes: destroyed parts become rubble,
/// and water, live wires, fire and steam appear and clear. Only cells whose look
/// changed are respawned.
fn sync_map(
    mut commands: Commands,
    grid: Res<MapGrid>,
    blueprint: Res<MapBlueprint>,
    sim: Option<Res<battle_view::BattleSim>>,
    assets: Option<Res<MapAssets>>,
    mut drawn: ResMut<DrawnCells>,
    mut drawn_once: Local<bool>,
) {
    let Some(assets) = assets else { return };
    if *drawn_once && !grid.is_changed() {
        return;
    }
    *drawn_once = true;
    let original = sim
        .as_ref()
        .map_or(&blueprint.0, |battle| &battle.start().grid);
    let mut wanted = BTreeMap::new();
    for (pos, _) in grid.0.iter() {
        for (layer, look) in cell_looks(&grid.0, pos) {
            wanted.insert(
                (pos, layer),
                (look, Scenery::for_cell(look, pos, original.get(pos))),
            );
        }
    }
    drawn.0.retain(|key, (look, model, entity)| {
        let keep = wanted.get(key) == Some(&(*look, *model));
        if !keep {
            commands.entity(*entity).despawn();
        }
        keep
    });
    for (key, (look, model)) in wanted {
        if drawn.0.contains_key(&key) {
            continue;
        }
        let (pos, layer) = key;
        let (mesh, material, height) = if let Some(model) = model {
            (
                &assets.scenery[&model],
                &assets.painted,
                f32::from(pos.z) * TILE,
            )
        } else {
            let mesh_key = match look {
                Look::Part(shape, _) => MeshKey::Shape(shape),
                Look::Surface(_) => MeshKey::Sheet,
                Look::Steam => MeshKey::Cloud,
            };
            (
                &assets.meshes[&mesh_key],
                &assets.materials[&look],
                look_height(look, pos.z),
            )
        };
        let entity = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(
                    f32::from(pos.x) * TILE + TILE / 2.0,
                    height,
                    f32::from(pos.y) * TILE + TILE / 2.0,
                ),
                CellLevel(pos.z),
                CellPos(pos),
            ))
            .id();
        drawn.0.insert((pos, layer), (look, model, entity));
    }
}

/// Height of a look's centre on level `level`. Floors are thin slabs at the level's
/// base; walls and props stand on that base; surfaces lie just on top of the floor.
fn look_height(look: Look, level: u8) -> f32 {
    let base = f32::from(level) * TILE;
    match look {
        Look::Part(Shape::Slab, _) => base + TILE * 0.1,
        Look::Part(Shape::Block, _) => base + TILE * 0.5,
        Look::Part(Shape::Low, _) => base + TILE * 0.25,
        Look::Part(Shape::Heap, _) => base + TILE * 0.175,
        Look::Surface(_) => base + TILE * 0.22,
        Look::Steam => base + TILE * 0.7,
    }
}

/// Up and down arrows, or PageUp and PageDown, change the viewed level.
pub fn handle_level_keys(keys: Res<ButtonInput<KeyCode>>, mut view: ResMut<View>) {
    // Levels are on PageUp and PageDown; the arrow keys and WASD pan the camera (camera.rs).
    if keys.just_pressed(KeyCode::PageUp) {
        view.0 = view.0.up();
    }
    if keys.just_pressed(KeyCode::PageDown) {
        view.0 = view.0.down();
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
