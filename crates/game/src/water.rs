//! One moving reflection pattern shared by all ordinary flooded tiles.
use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{Look, MapAssets, SurfaceShade};

pub(super) fn material(images: Option<ResMut<Assets<Image>>>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(0.12, 0.52, 0.63, 0.63),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.16,
        reflectance: 0.58,
        normal_map_texture: images.map(|mut images| images.add(ripples())),
        ..default()
    }
}

// Integer wave frequencies make the slopes periodic across tile edges.
fn ripples() -> Image {
    const SIDE: u32 = 64;
    let mut pixels = Vec::new();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let point = Vec2::new(x as f32, y as f32) * (TAU / SIDE as f32);
            let mut slope = Vec2::ZERO;
            for wave in [Vec2::new(2., 5.), Vec2::new(-3., 4.), Vec2::new(6., 1.)] {
                slope += wave * (0.018 * point.dot(wave).cos());
            }
            let normal = slope.extend(1.).normalize();
            pixels.extend(normal.to_array().map(|c| ((c + 1.) * 127.5).round() as u8));
            pixels.push(255);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

pub(super) fn drift(
    time: Res<Time>,
    assets: Res<MapAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let handle = &assets.effects[&Look::Surface(SurfaceShade::Water)];
    if let Some(mut water) = materials.get_mut(handle) {
        water.uv_transform.translation =
            Vec2::new(0.04, 0.07) * (time.elapsed_secs_f64() % 100.) as f32;
    }
}
