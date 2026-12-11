//! Megacity Tactics: app entry point.
//!
//! Wires plugins together. Game rules live in their own modules and stay
//! independent of rendering (see AGENTS.md).

use bevy::prelude::*;
use sim::grid::TileGrid;

/// Prototype map size: width, depth, levels.
const PROTOTYPE_MAP: (u16, u16, u8) = (24, 24, 2);

/// Bevy resource wrapping the authoritative map. The newtype lives here, not in
/// `sim`, so `sim` stays free of Bevy (the orphan rule forbids implementing
/// `Resource` for `TileGrid` from this crate).
#[derive(Resource, Clone, Debug)]
pub struct MapGrid(pub TileGrid);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Megacity Tactics".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(MapGrid(TileGrid::new(
            PROTOTYPE_MAP.0,
            PROTOTYPE_MAP.1,
            PROTOTYPE_MAP.2,
        )))
        .add_systems(Startup, setup_scene)
        .run();
}

/// Grey-box placeholder scene: a camera, a light and a ground plane.
fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-18.0, 22.0, -18.0).looking_at(Vec3::new(12.0, 0.0, 12.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(10.0, 30.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(
            meshes.add(
                Plane3d::default()
                    .mesh()
                    .size(PROTOTYPE_MAP.0 as f32, PROTOTYPE_MAP.1 as f32),
            ),
        ),
        MeshMaterial3d(materials.add(Color::srgb(0.55, 0.6, 0.55))),
        Transform::from_xyz(
            PROTOTYPE_MAP.0 as f32 / 2.0,
            0.0,
            PROTOTYPE_MAP.1 as f32 / 2.0,
        ),
    ));
}
