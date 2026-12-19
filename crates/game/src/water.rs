//! Floods lie on the paving. Built-in basins have a continuous moving surface.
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
    if let Some(mut pool) = materials.get_mut(&assets.pools.material) {
        pool.uv_transform.translation =
            Vec2::new(0.01, 0.03) * (time.elapsed_secs_f64() % 100.) as f32;
    }
    let handle = &assets.effects[&Look::Surface(SurfaceShade::Water)];
    if let Some(mut water) = materials.get_mut(handle) {
        water.uv_transform.translation =
            Vec2::new(0.04, 0.07) * (time.elapsed_secs_f64() % 100.) as f32;
    }
}

// Each tile can disappear independently. Its UVs pick up precisely where
// its neighbour left off, including at the four-tile repeat boundary.
pub(super) struct Pools {
    sheets: [Handle<Mesh>; 16],
    pub(super) material: Handle<StandardMaterial>,
}

impl Pools {
    pub(super) fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: Option<&mut Assets<Image>>,
    ) -> Self {
        let sheets = std::array::from_fn(|i| {
            let origin = Vec2::new((i % 4) as f32, (i / 4) as f32);
            let uv =
                [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE].map(|v| ((origin + v) * 0.25).to_array());
            let plane = Plane3d::default()
                .mesh()
                .size(1., 1.)
                .build()
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv.to_vec())
                .with_generated_tangents()
                .expect("horizontal water plane has a UV frame");
            meshes.add(plane)
        });
        Self {
            sheets,
            material: materials.add(crate::city::fittings::basins::material(images)),
        }
    }

    pub(super) fn sheet(&self, p: sim::grid::GridPos) -> &Handle<Mesh> {
        &self.sheets[usize::from(p.x % 4 + 4 * (p.y % 4))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use sim::grid::GridPos;

    #[test]
    fn adjacent_sheets_share_positions_and_ripple_coordinates_even_across_repeats() {
        let mut meshes = Assets::default();
        let pools = Pools::new(&mut meshes, &mut Assets::default(), None);
        let mut corners = std::collections::BTreeMap::new();
        for y in 0..=4 {
            for x in 0..=4 {
                let sheet = meshes.get(pools.sheet(GridPos { x, y, z: 0 })).unwrap();
                let vertices = sheet
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                let Some(VertexAttributeValues::Float32x2(uv)) =
                    sheet.attribute(Mesh::ATTRIBUTE_UV_0)
                else {
                    panic!("water sheet needs UVs")
                };
                for (v, tex) in vertices.iter().zip(uv) {
                    let a = x as f32 + v[0] + 0.5;
                    let b = y as f32 + v[2] + 0.5;
                    assert_eq!((a.fract(), b.fract(), v[1]), (0., 0., 0.));
                    let key = (a as u16, b as u16);
                    let phase = tex.map(f32::fract);
                    if let Some(other) = corners.insert(key, phase) {
                        assert_eq!(other, phase);
                    }
                    assert_eq!(phase, [(a / 4.).fract(), (b / 4.).fract()]);
                }
            }
        }
        assert_eq!(corners.len(), 36);
    }
}
