//! Art preview for the squad carbine. Space plays the shot.
//! Run with `cargo run -p megacity-tactics --example ranged_preview`.

use bevy::animation::graph::{AnimationGraphHandle, AnimationNodeIndex};
use bevy::app::AnimationSystems;
use bevy::camera::ScalingMode;
use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::transform::helper::TransformHelper;
use bevy::world_serialization::WorldInstanceReady;

// The trigger key is authored at 44% of the exported ranged clip.
const FIRE_PHASE: f32 = 0.44;
const FLIGHT: f32 = 0.09;
const TARGET: Vec3 = Vec3::new(0., 0.75, 1.16);
const MUZZLE: Vec3 = Vec3::new(0., 0.047, 0.245);

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: megacity_tactics::asset_root()
                        .to_string_lossy()
                        .into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Daymark: The Slumbering City · Ranged preview".into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(ClearColor(Color::srgb(0.14, 0.18, 0.21)))
        .insert_resource(GlobalAmbientLight {
            brightness: 350.,
            ..default()
        })
        .init_resource::<Playback>()
        .add_observer(bind_figure)
        .add_systems(Startup, setup)
        .add_systems(Update, (spawn_figures, play_shot).chain())
        .add_systems(
            PostUpdate,
            show_shot
                .after(AnimationSystems)
                .before(TransformSystems::Propagate),
        )
        .run();
}

#[derive(Resource)]
struct Models {
    squad: Handle<Gltf>,
    enemy: Handle<Gltf>,
    helmet: Handle<WorldAsset>,
    carbine: Handle<WorldAsset>,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Figure {
    Shooter,
    Target,
}

#[derive(Clone, Component)]
struct Clip {
    figure: Figure,
    graph: Handle<AnimationGraph>,
    node: AnimationNodeIndex,
    seconds: f32,
}

#[derive(Component)]
struct CarbineSocket;

#[derive(Resource, Default)]
struct Playback {
    elapsed: f32,
    active: bool,
    fire_at: f32,
}

#[derive(Component)]
enum Effect {
    Flash,
    Trace,
    Impact,
}

type EffectQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Effect,
        &'static mut Transform,
        &'static mut Visibility,
    ),
>;

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    use bevy::gltf::GltfAssetLabel::Scene;
    commands.insert_resource(Models {
        squad: assets.load("models/squad.glb"),
        enemy: assets.load("models/enemy.glb"),
        helmet: assets.load(Scene(0).from_asset("models/helmet-patrol.glb")),
        carbine: assets.load(Scene(0).from_asset("models/carbine.glb")),
    });
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 2.55,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(3.8, 3.1, 2.15).looking_at(Vec3::new(0., 0.40, 0.), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1., 0.94, 0.85),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3., 7., -2.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let tile = meshes.add(Cuboid::new(0.985, 0.16, 0.985));
    let stone = materials.add(Color::srgb(0.53, 0.55, 0.51));
    for x in -1..=1 {
        for z in -2..=2 {
            commands.spawn((
                Mesh3d(tile.clone()),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(x as f32, 0.12, z as f32),
            ));
        }
    }
    let glow = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.77, 0.36),
        unlit: true,
        ..default()
    });
    let spark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.67, 0.31),
        unlit: true,
        ..default()
    });
    let sphere = meshes.add(Sphere::new(1.));
    for (effect, mesh, material) in [
        (Effect::Flash, sphere.clone(), glow.clone()),
        (
            Effect::Trace,
            meshes.add(Cuboid::from_size(Vec3::ONE)),
            glow,
        ),
        (Effect::Impact, sphere, spark),
    ] {
        commands.spawn((
            effect,
            NotShadowCaster,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    commands.spawn((
        Text::new("Space  Fire"),
        TextFont {
            font_size: FontSize::Px(20.),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(22.),
            bottom: Val::Px(18.),
            ..default()
        },
    ));
}

fn spawn_figures(
    mut commands: Commands,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut spawned: Local<bool>,
) {
    if *spawned {
        return;
    }
    let (Some(squad), Some(enemy)) = (gltfs.get(&models.squad), gltfs.get(&models.enemy)) else {
        return;
    };
    let ranged = &squad.named_animations["ranged"];
    let hit = &enemy.named_animations["hit"];
    let (Some(ranged_clip), Some(hit_clip)) = (clips.get(ranged), clips.get(hit)) else {
        return;
    };
    for (figure, gltf, animation, seconds, transform) in [
        (
            Figure::Shooter,
            squad,
            ranged,
            ranged_clip.duration(),
            Transform::from_xyz(0., 0.60, -1.25),
        ),
        (
            Figure::Target,
            enemy,
            hit,
            hit_clip.duration(),
            Transform::from_xyz(0., 0.60, 1.25)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ),
    ] {
        let (graph, node) = AnimationGraph::from_clip(animation.clone());
        commands.spawn((
            figure,
            Clip {
                figure,
                graph: graphs.add(graph),
                node,
                seconds,
            },
            transform,
            WorldAssetRoot(gltf.scenes[0].clone()),
        ));
    }
    *spawned = true;
}

fn bind_figure(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    figures: Query<&Clip, With<Figure>>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut players: Query<&mut AnimationPlayer>,
    models: Res<Models>,
) {
    let Ok(clip) = figures.get(ready.entity) else {
        return;
    };
    for entity in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(entity) {
            player.start(clip.node).set_speed(0.);
            commands
                .entity(entity)
                .insert((AnimationGraphHandle(clip.graph.clone()), clip.clone()));
        }
        if clip.figure == Figure::Shooter
            && let Ok(name) = names.get(entity)
        {
            match name.as_str() {
                "helmet_socket" => {
                    commands.spawn((ChildOf(entity), WorldAssetRoot(models.helmet.clone())));
                }
                "carbine_socket" => {
                    commands.entity(entity).insert(CarbineSocket);
                    commands.spawn((ChildOf(entity), WorldAssetRoot(models.carbine.clone())));
                }
                _ => {}
            }
        }
    }
}

fn play_shot(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut playback: ResMut<Playback>,
    mut players: Query<(&Clip, &mut AnimationPlayer)>,
) {
    let Some(seconds) = players
        .iter()
        .find(|(clip, _)| clip.figure == Figure::Shooter)
        .map(|(clip, _)| clip.seconds)
    else {
        return;
    };
    playback.fire_at = seconds * FIRE_PHASE;
    if keys.just_pressed(KeyCode::Space) {
        playback.elapsed = 0.;
        playback.active = true;
    } else if playback.active {
        playback.elapsed = (playback.elapsed + time.delta_secs()).min(seconds);
        playback.active = playback.elapsed < seconds;
    }
    let arrival = playback.fire_at + FLIGHT;
    for (clip, mut player) in &mut players {
        let elapsed = match clip.figure {
            Figure::Shooter => playback.elapsed,
            Figure::Target => playback.elapsed - arrival,
        };
        player
            .play(clip.node)
            .set_seek_time(elapsed.clamp(0., clip.seconds));
    }
}

fn show_shot(
    socket: Query<Entity, With<CarbineSocket>>,
    playback: Res<Playback>,
    mut fired_from: Local<Option<Vec3>>,
    mut transforms: ParamSet<(TransformHelper, EffectQuery)>,
) {
    let Ok(socket) = socket.single() else { return };
    let Ok(global) = transforms.p0().compute_global_transform(socket) else {
        return;
    };
    let muzzle = global.transform_point(MUZZLE);
    let t = playback.elapsed - playback.fire_at;
    if t < 0. {
        *fired_from = None;
    }
    let origin = if t >= 0. {
        *fired_from.get_or_insert(muzzle)
    } else {
        muzzle
    };
    let direction = (TARGET - origin).normalize();
    for (effect, mut transform, mut visibility) in &mut transforms.p1() {
        let pose = match effect {
            Effect::Flash if (0. ..0.045).contains(&t) => Some(
                Transform::from_translation(muzzle + direction * 0.035)
                    .looking_to(direction, Vec3::Y)
                    .with_scale(Vec3::new(0.033, 0.040, 0.078) * (1. - t / 0.05)),
            ),
            Effect::Trace if (0. ..FLIGHT).contains(&t) => {
                let travel = origin.distance(TARGET) * t / FLIGHT;
                let length = travel.min(0.30);
                let centre = origin + direction * (travel - length * 0.5);
                Some(
                    Transform::from_translation(centre)
                        .looking_to(direction, Vec3::Y)
                        .with_scale(Vec3::new(0.018, 0.018, length.max(0.001))),
                )
            }
            Effect::Impact if (FLIGHT..FLIGHT + 0.10).contains(&t) => Some(
                Transform::from_translation(TARGET)
                    .with_scale(Vec3::splat(0.035 * (1. - (t - FLIGHT) / 0.10))),
            ),
            _ => None,
        };
        if let Some(pose) = pose {
            *transform = pose;
            *visibility = Visibility::Inherited;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}
