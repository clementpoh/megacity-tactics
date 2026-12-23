//! Stills for Catalogue cards that have no painting: the carbine and the four hazards.
//! `scripts/crop_catalogue.py` crops them. Use a square size, for example 1000 1000.
use super::*;
use bevy::gltf::GltfAssetLabel;
use megacity_tactics::{MapGrid, battle_view::BattleSim, camera::CameraTarget};
use sim::{
    grid::GridPos,
    prototype_map::{CONDUIT_AT, MARKET_GAS_AT, SPINE_GAS_AT, WATER_MAIN_AT},
};

/// The carbine stands far outside the map, on its own backdrop.
const BENCH: Vec3 = Vec3::new(300., 0., 300.);
const SETTLE: usize = 50;

pub(super) fn setup(app: &mut App) {
    app.insert_resource(BattleSim::new(prototype_state()))
        .add_systems(PostStartup, bench)
        .add_systems(PreUpdate, stage)
        .add_systems(
            PostUpdate,
            face_bench.before(bevy::transform::TransformSystems::Propagate),
        );
}

#[derive(Resource)]
struct AtBench;

fn bench(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(60., 1., 60.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.74, 0.64),
            perceptual_roughness: 1.,
            ..default()
        })),
        Transform::from_translation(BENCH - Vec3::Y * 0.9),
    ));
    commands.spawn((
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("models/carbine.glb"))),
        Transform::from_translation(BENCH)
            .with_rotation(Quat::from_rotation_z(1.35))
            .with_scale(Vec3::splat(10.)),
    ));
}

fn face_bench(at: Option<Res<AtBench>>, mut camera: Single<&mut Transform, With<Camera3d>>) {
    if at.is_some() {
        **camera = Transform::from_translation(BENCH + Vec3::new(1.2, 5.4, 2.4))
            .looking_at(BENCH + Vec3::new(0., 0., 0.7), -Vec3::X);
    }
}

#[allow(clippy::too_many_arguments)]
fn stage(
    mut frame: Local<usize>,
    mut grid: ResMut<MapGrid>,
    mut target: ResMut<CameraTarget>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let shot = *frame / SETTLE;
    let step = *frame % SETTLE;
    *frame += 1;
    let mut burst = |p: GridPos| {
        grid.0.damage_chain(p, u16::MAX);
    };
    if step == 0 {
        let focus = match shot {
            0 => {
                burst(WATER_MAIN_AT);
                WATER_MAIN_AT
            }
            1 => {
                burst(CONDUIT_AT);
                CONDUIT_AT
            }
            2 => {
                burst(MARKET_GAS_AT);
                MARKET_GAS_AT
            }
            3 => {
                burst(SPINE_GAS_AT);
                SPINE_GAS_AT
            }
            _ => {
                commands.insert_resource(AtBench);
                CONDUIT_AT
            }
        };
        target.focus = (f32::from(focus.x) + 0.5, f32::from(focus.y) + 0.5);
        target.rig = default();
        target.rig.zoom(-3.);
    }
    if step == SETTLE - 20 && shot <= 4 {
        capture(&mut commands, &camera, &out, shot);
    }
    if shot > 4 && pending.is_empty() {
        exit.write(AppExit::Success);
    }
}
