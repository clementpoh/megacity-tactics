//! Rendering and input for the tactical map.
//!
//! Game rules live in `sim`; this crate only draws them and reads input. Everything
//! is a plugin so it can be tested headless (AGENTS.md, "Architecture principles").

use bevy::prelude::*;
use sim::grid::{MapPart, PartKind, TileGrid};

pub mod battle_input;
pub mod battle_view;
pub mod results;
pub mod view;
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

/// Size of one tile in world units.
const TILE: f32 = 1.0;

/// Draws a map and lets the player switch levels with the arrow keys or PageUp and
/// PageDown.
pub struct MapViewPlugin {
    pub grid: TileGrid,
}

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        let levels = self.grid.dims().2;
        app.insert_resource(MapGrid(self.grid.clone()))
            .insert_resource(View(LevelView::new(levels)))
            .add_systems(Startup, (setup_camera_and_light, spawn_map).chain())
            .add_systems(Update, (handle_level_keys, apply_level_visibility).chain());
    }
}

fn setup_camera_and_light(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-18.0, 22.0, -18.0).looking_at(Vec3::new(12.0, 0.0, 12.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(10.0, 30.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Draw every part on the map as a grey-box cuboid.
fn spawn_map(
    mut commands: Commands,
    grid: Res<MapGrid>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let slab = meshes.add(Cuboid::new(TILE, TILE * 0.2, TILE));
    let block = meshes.add(Cuboid::new(TILE, TILE, TILE));
    let floor_mat = materials.add(Color::srgb(0.55, 0.6, 0.55));
    let wall_mat = materials.add(Color::srgb(0.7, 0.75, 0.85));

    for (pos, part) in grid.0.iter() {
        let Some(part) = part else { continue };
        let (mesh, material, y) = appearance(part, pos.z);
        commands.spawn((
            Mesh3d(match mesh {
                Shape::Slab => slab.clone(),
                Shape::Block => block.clone(),
            }),
            MeshMaterial3d(match material {
                Shade::Floor => floor_mat.clone(),
                Shade::Wall => wall_mat.clone(),
            }),
            Transform::from_xyz(
                f32::from(pos.x) * TILE + TILE / 2.0,
                y,
                f32::from(pos.y) * TILE + TILE / 2.0,
            ),
            CellLevel(pos.z),
        ));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Slab,
    Block,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shade {
    Floor,
    Wall,
}

/// Shape, shade and height for a part. Floors are thin slabs at the level's base;
/// walls and props are full blocks standing on that base.
fn appearance(part: &MapPart, level: u8) -> (Shape, Shade, f32) {
    let base = f32::from(level) * TILE;
    match part.kind {
        PartKind::Floor | PartKind::Rubble | PartKind::Stairs => {
            (Shape::Slab, Shade::Floor, base + TILE * 0.1)
        }
        PartKind::Wall | PartKind::Prop => (Shape::Block, Shade::Wall, base + TILE * 0.5),
    }
}

/// Up and down arrows, or PageUp and PageDown, change the viewed level.
pub fn handle_level_keys(keys: Res<ButtonInput<KeyCode>>, mut view: ResMut<View>) {
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::PageUp) {
        view.0 = view.0.up();
    }
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::PageDown) {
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
