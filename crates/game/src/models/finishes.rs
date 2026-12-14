//! Small shared texture atlases for the tactical models. Vertex colour supplies the
//! palette, while each piece selects its own treatment for wear and reflected light.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const TILE: u32 = 64;
const FINISHES: [Finish; 7] = [
    Finish::Matte,
    Finish::Paint,
    Finish::Fabric,
    Finish::Rubber,
    Finish::Metal,
    Finish::Wet,
    Finish::Lens,
];

#[derive(Clone, Copy)]
pub(super) enum Finish {
    Matte,
    Paint,
    Fabric,
    Rubber,
    Metal,
    Wet,
    Lens,
}

#[derive(Clone, Copy)]
pub(super) struct Paint {
    pub rgb: u32,
    pub finish: Finish,
}

impl From<u32> for Paint {
    fn from(rgb: u32) -> Self {
        Finish::Matte.colour(rgb)
    }
}

impl Finish {
    pub(super) const fn colour(self, rgb: u32) -> Paint {
        Paint { rgb, finish: self }
    }

    pub(super) fn atlas_uv(self, [u, v]: [f32; 2]) -> [f32; 2] {
        const GUARD: f32 = 1.5;
        let pixels = TILE as f32 - GUARD * 2.;
        let column = self as u32 * TILE;
        [
            (column as f32 + GUARD + u.clamp(0., 1.) * pixels)
                / (TILE * FINISHES.len() as u32) as f32,
            (GUARD + v.clamp(0., 1.) * pixels) / TILE as f32,
        ]
    }

    fn texel(self, x: u32, y: u32) -> (u8, u8, u8) {
        let edge = x.min(y).min(TILE - 1 - x).min(TILE - 1 - y);
        let grain = noise(x, y) % 13;
        let patch = noise(x / 3, y / 4) % 31;
        match self {
            Self::Matte => (238 + grain, 217 + grain, 0),
            Self::Paint if edge < 8 && patch < 6 => (161 + grain, 165 + grain, 30),
            Self::Paint => (230 + grain, 139 + grain + patch / 2, 17),
            Self::Fabric => {
                let weave = if (x + y) % 4 < 2 { 0 } else { 18 };
                (214 + weave + grain, 227 + grain, 0)
            }
            Self::Rubber => (213 + grain + patch / 3, 217 + grain, 0),
            Self::Metal => {
                let brush = noise(0, y) % 24;
                (224 + brush, 99 + brush, 133)
            }
            Self::Wet => (218 + patch, 54 + patch + grain, 0),
            Self::Lens => (244 + grain / 2, 41 + grain, 7),
        }
    }
}

fn noise(x: u32, y: u32) -> u8 {
    let mut value = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b);
    value = (value ^ (value >> 16)).wrapping_mul(0x7feb_352d);
    (value ^ (value >> 15)) as u8
}

pub(crate) fn material(images: Option<&mut Assets<Image>>) -> StandardMaterial {
    let Some(images) = images else {
        return StandardMaterial {
            perceptual_roughness: 0.8,
            ..default()
        };
    };
    let mut albedo = Vec::new();
    let mut response = Vec::new();
    for y in 0..TILE {
        for finish in FINISHES {
            for x in 0..TILE {
                let (value, roughness, metalness) = finish.texel(x, y);
                albedo.extend([value, value, value, 255]);
                response.extend([255, roughness, metalness, 255]);
            }
        }
    }
    let size = Extent3d {
        width: TILE * FINISHES.len() as u32,
        height: TILE,
        depth_or_array_layers: 1,
    };
    let mut image = |bytes, format| {
        let mut image = Image::new(
            size,
            TextureDimension::D2,
            bytes,
            format,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::linear();
        images.add(image)
    };
    StandardMaterial {
        base_color_texture: Some(image(albedo, TextureFormat::Rgba8UnormSrgb)),
        metallic_roughness_texture: Some(image(response, TextureFormat::Rgba8Unorm)),
        metallic: 1.,
        perceptual_roughness: 1.,
        ..default()
    }
}
