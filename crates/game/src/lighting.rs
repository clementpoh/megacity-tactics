//! Canopy daylight for the tactical view. Lighting never reads the game grid.
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::RenderAssetUsages,
    camera::Hdr,
    light::CascadeShadowConfigBuilder,
    pbr::{ContactShadows, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

use crate::camera::{CameraFocus, CameraRig};

/// Set the light for standalone sections and resumed games. During a city
/// flight the same settings are applied as the camera enters the section.
pub(super) fn section_light(
    sim: Option<Res<crate::battle_view::BattleSim>>,
    mut lights: Query<&mut DirectionalLight>,
    mut last: Local<Option<sim::sites::Location>>,
) {
    let site = sim.and_then(|s| s.location());
    if *last == site {
        return;
    }
    *last = site;
    let Some(site) = site else { return };
    for mut sun in &mut lights {
        let (tint, lux) = section_sun(site);
        sun.color = tint;
        sun.illuminance = lux;
    }
}
pub(crate) fn section_sun(site: sim::sites::Location) -> (Color, f32) {
    use sim::sites::Architecture::*;
    if site.floor() < 0 {
        return (Color::srgb(0.71, 0.79, 0.97), 2500.);
    }
    match site.area().architecture() {
        Residential => (Color::srgb(1., 0.81, 0.64), 7810.),
        Garden => (Color::srgb(0.92, 1., 0.85), 9480.),
        _ => (Color::srgb(1., 0.93, 0.81), 10500.),
    }
}
pub(super) fn setup_camera_and_light(
    mut commands: Commands,
    focus: Res<CameraFocus>,
    rig: Res<CameraRig>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let mut camera = commands.spawn((
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.095, 0.17, 0.21)),
            ..default()
        },
        rig.transform(focus.0),
        Hdr,
        Msaa::Off,
        Fxaa::default(),
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            radius: 0.51,
            ..default()
        },
        ContactShadows {
            length: 0.26,
            thickness: 0.055,
            linear_steps: 12,
        },
        DistanceFog {
            color: Color::srgba(0.60, 0.79, 0.85, 0.18),
            falloff: FogFalloff::Linear {
                start: 12.,
                end: 65.,
            },
            ..default()
        },
    ));
    // Headless map tests have no image assets.
    if let Some(mut images) = images {
        camera.insert(GeneratedEnvironmentMapLight {
            environment_map: images.add(canopy()),
            intensity: 960.,
            ..default()
        });
    }
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.72, 0.87, 1.0),
        brightness: 300.,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.81),
            illuminance: 10500.,
            shadow_maps_enabled: true,
            contact_shadows_enabled: true,
            shadow_depth_bias: 0.008,
            shadow_normal_bias: 1.3,
            ..default()
        },
        // Keep one cascade close to the squad at minimum zoom distance.
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 11.,
            maximum_distance: CameraRig::MAX_DISTANCE + 34.,
            ..default()
        }
        .build(),
        Transform::from_xyz(8., 13., -11.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// A small reflection source, filtered once by Bevy. The bright roof panels,
/// cool horizon and warm paving are independent of what fog of war hides.
fn canopy() -> Image {
    const SIDE: u32 = 64;
    let mut pixels = Vec::new();
    for face in 0..6 {
        for y in 0..SIDE {
            for x in 0..SIDE {
                let v = (y as f32 + 0.5) / SIDE as f32;
                let rgba = match face {
                    2 if x % 16 < 2 || y % 16 < 2 => [65, 110, 125, 255],
                    2 => [244, 251, 255, 255],
                    3 => [54, 43, 31, 255],
                    _ if v < 0.30 => [151, 207, 242, 255],
                    _ if v < 0.46 => [72, 130, 157, 255],
                    _ if v < 0.62 => [23, 54, 50, 255],
                    _ => [54, 43, 31, 255],
                };
                pixels.extend(rgba);
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::all(),
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}
