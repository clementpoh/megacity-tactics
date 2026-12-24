//! Seamless miniature materials. Bake once at startup, including the mip
//! levels used when a whole building occupies only a few pixels.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Finish {
    Limestone,
    Paving,
    Windows,
    Copper,
    Brass,
    Leaves,
    Canvas,
    Canopy,
    Pool,
    TankGlass,
    Enamel,
    Daylight,
    Marble,
    Terrazzo,
    Oak,
    Steel,
    Porcelain,
    Concrete,
}

const SIDE: usize = 128;

// Periodic value noise. Sampling the same field at different frequencies
// gives broad stains and fine grain without seams at the tile boundaries.
fn hash(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6b343) ^ y.wrapping_mul(0xd8163841);
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

fn noise(p: Vec2, n: u32) -> f32 {
    let v = p * n as f32;
    let cell = v.floor().as_uvec2();
    let f = v.fract();
    let t = f * f * (Vec2::splat(3.) - 2. * f);
    let row = |y| hash(cell.x % n, y % n).lerp(hash((cell.x + 1) % n, y % n), t.x);
    row(cell.y).lerp(row(cell.y + 1), t.y)
}

// Return the distance to the nearest joint in cell units and a per-panel tint.
fn panels(p: Vec2, cols: u32, rows: u32, stagger: bool) -> (Vec2, f32) {
    let v = p.y * rows as f32;
    let row = v.floor() as u32;
    let u = p.x * cols as f32 + if stagger && row % 2 == 1 { 0.5 } else { 0. };
    let edge = Vec2::splat(0.5) - (Vec2::new(u.fract(), v.fract()) - 0.5).abs();
    (edge, hash(u.floor() as u32 % cols, row % rows))
}

impl Finish {
    /// Width of one repeat in miniature coordinates.
    pub fn span(self) -> f32 {
        match self {
            Self::Limestone => 2.4,
            Self::Paving => 2.45,
            Self::Windows => 1.56,
            Self::Copper => 1.6,
            Self::Brass | Self::Terrazzo => 1.,
            Self::Leaves => 1.15,
            Self::Canvas => 0.64,
            Self::Canopy => 15.,
            Self::Pool => 2.8,
            Self::TankGlass => 4.2,
            Self::Enamel | Self::Daylight => 1.25,
            Self::Marble | Self::Oak | Self::Steel | Self::Porcelain | Self::Concrete => 2.,
        }
    }

    // Linear albedo multiplier and relief. The larger-scale colour comes
    // from the architecture, so the same stone can serve trim and masonry.
    fn sample(self, p: Vec2) -> (Vec3, f32) {
        let broad = noise(p, 4) - 0.5;
        let grain = noise(p, 32) - 0.5;
        let fine = noise(p, 86) - 0.5;
        let grey = Vec3::splat;
        let warm = Vec3::new(1., 0.95, 0.84);
        match self {
            Self::Terrazzo => {
                // Polished chips of dark green stone and pale shell in warm cement.
                let chips = grain + 0.43 * fine;
                let base = warm * (0.84 + 0.11 * broad + 0.09 * fine);
                let green = (chips - 0.19).max(0.) * 5.;
                let shell = (-chips - 0.19).max(0.) * 5.;
                (
                    base.lerp(Vec3::new(0.13, 0.28, 0.24), green.min(1.))
                        .lerp(Vec3::ONE, shell.min(1.)),
                    0.012 * fine,
                )
            }
            Self::Marble => {
                // Calcite seams bend across several stones. Only the joints
                // have appreciable depth in a polished slab.
                let (edge, tint) = panels(p, 2, 2, false);
                let bevel = (edge.min_element() * 36.).min(1.);
                let flow = (TAU * (p.x + p.y) + 5. * broad + 0.45 * grain).sin();
                let vein = (1. - flow.abs()).powi(6);
                let stone = 0.91 + tint * 0.07 + broad * 0.16 + grain * 0.06;
                (
                    grey(stone) * (0.63 + 0.37 * bevel) - Vec3::new(0.16, 0.18, 0.18) * vein,
                    bevel * 0.18 + 0.012 * fine,
                )
            }
            Self::Oak => {
                let (e, tint) = panels(Vec2::new(p.y, p.x), 1, 8, true);
                let seam = (e.y.min(e.x * 8.) * 10.).min(1.);
                let fibre = (TAU * (p.x * 26. + broad * 1.9) + 2. * grain).sin();
                let light = 0.81 + 0.16 * tint + 0.07 * fibre + 0.19 * broad;
                (
                    warm * (light * (0.67 + 0.33 * seam)),
                    0.19 * seam + 0.038 * fibre,
                )
            }
            Self::Steel => {
                let (e, tint) = panels(p, 2, 2, false);
                let joint = e.min_element();
                let brushed = noise(Vec2::new(p.x, p.y * 8.), 13) - 0.5;
                let bevel = (joint * 32.).min(1.);
                let rivet = (1. - (e - 0.075).length() * 31.).max(0.);
                let lip = (1. - (joint - 0.048).abs() * 40.).max(0.);
                let steel = 0.74 + 0.16 * tint + 0.18 * brushed + 0.20 * broad;
                (
                    grey(steel * (0.45 + 0.55 * bevel) + 0.24 * lip - 0.25 * rivet),
                    0.39 * bevel + 0.28 * rivet + 0.10 * brushed,
                )
            }
            Self::Porcelain => {
                let (e, tint) = panels(p, 4, 4, false);
                let grout = (e.min_element() * 16.).min(1.);
                let glaze = 0.87 + 0.12 * tint + 0.09 * broad + 0.038 * fine;
                (
                    grey(glaze * (0.54 + 0.46 * grout)),
                    0.37 * grout + 0.01 * grain,
                )
            }
            Self::Concrete => {
                let (e, tint) = panels(p, 2, 2, false);
                let seam = (e.min_element() * 25.).min(1.);
                let pit = (fine - 0.29).max(0.);
                // Accumulated dirt follows the recessed joints.
                let dirt = (1. - e.min_element() * 6.).max(0.) * (0.15 + 0.3 * broad);
                let stone = 0.82 + 0.13 * tint + 0.28 * broad + 0.20 * grain + 0.14 * fine - dirt;
                (
                    grey(stone * (0.65 + 0.35 * seam) - pit),
                    0.25 * seam + 0.1 * grain - pit,
                )
            }
            Self::Limestone | Self::Paving => {
                let street = self == Self::Paving;
                let (e, t) = if street {
                    panels(p, 6, 6, false)
                } else {
                    panels(p, 3, 6, true)
                };
                let joint = if street {
                    e.min_element()
                } else {
                    (e.x * 2.).min(e.y)
                };
                let bevel = (joint * 15.).min(1.);
                let stone = 0.76 + 0.21 * t + 0.14 * broad + 0.1 * grain + 0.07 * fine;
                let shade: f32 = if street { 0.65 } else { 0.68 };
                let tint = warm.lerp(Vec3::ONE, t);
                (
                    tint * stone * shade.lerp(1., bevel),
                    bevel * 0.47 + 0.036 * grain + 0.028 * fine,
                )
            }
            Self::Windows => {
                let (e, t) = panels(p, 6, 4, false);
                let frame = (e.min_element() * 11.).min(1.);
                let sky = (TAU * (p.x + 2. * p.y)).sin() * 0.12;
                let pane = Vec3::new(0.78, 0.96, 1.) * (0.39 + t * 0.57 + sky);
                let tint = if t > 0.85 {
                    Vec3::new(1., 0.71, 0.33)
                } else {
                    pane
                };
                (
                    grey(0.18).lerp(tint, frame),
                    0.24 * (1. - frame) + 0.012 * broad,
                )
            }
            Self::Copper => {
                let (e, t) = panels(p, 4, 6, true);
                let seam = (e.min_element() * 14.).min(1.);
                let age = (0.44 - broad - 0.55 * grain).clamp(0., 1.);
                let metal = Vec3::new(0.68, 0.62, 0.45).lerp(Vec3::new(0.82, 1., 0.92), age);
                (
                    metal * (0.71 + 0.25 * t + fine * 0.11) * (0.5 + 0.5 * seam),
                    0.38 * seam + 0.06 * grain,
                )
            }
            Self::Brass | Self::Enamel | Self::Daylight => {
                let brushed = noise(Vec2::new(p.x, p.y * 8.), 12) - 0.5;
                (grey(0.9 + brushed * 0.16 + broad * 0.12), brushed * 0.045)
            }
            Self::Leaves => {
                let leaf = 0.5 + 0.34 * broad + 0.78 * grain + 0.45 * fine;
                let green =
                    Vec3::new(0.13, 0.25, 0.15).lerp(Vec3::new(1., 1., 0.66), leaf.clamp(0., 1.));
                (green, leaf * 0.72)
            }
            Self::Canvas => {
                let weave = ((p.x * TAU * 32.).cos() + (p.y * TAU * 32.).cos()) * 0.04;
                (warm * (0.89 + weave + 0.16 * broad), weave + 0.04 * grain)
            }
            Self::Canopy => {
                let cloud = broad * 0.42 + grain * 0.17 + fine * 0.05;
                (warm * (0.82 + cloud), 0.)
            }
            Self::TankGlass => {
                // A single wrap of curved glass. Two long window reflections
                // and the light from the base show through the tinted liquid.
                let a = p.x * TAU;
                let stripe =
                    (a + 0.53).cos().max(0.).powi(128) + 0.6 * (a - 0.84).cos().max(0.).powi(272);
                let glow = (p.y * TAU - 0.985).cos().max(0.).powi(3);
                let tint = Vec3::new(0.145, 0.684, 0.674);
                // Faint suspended flecks behind the moving streams of bubbles.
                let bubbles = ((fine + 0.21 * grain - 0.352) * 9.).clamp(0., 1.);
                let liquid = tint * (0.36 + glow * 0.59 + 0.36 * broad + 0.19 * grain);
                (liquid + grey(0.518 * stripe + 0.33 * bubbles), fine * 0.022)
            }
            Self::Pool => {
                let a = (p.dot(Vec2::new(3., 5.)) * TAU + 2. * broad).sin();
                let b = (p.dot(Vec2::new(-4., 7.)) * TAU + 3. * broad).sin();
                let ripple = 0.5 * (a + b) + 0.18 * grain;
                let glint = ripple.max(0.).powi(4);
                (
                    Vec3::new(0.6, 0.72, 0.76) + grey(0.18 * broad + glint * 0.32),
                    ripple * 0.52,
                )
            }
        }
    }

    pub fn material(self, images: &mut Assets<Image>) -> StandardMaterial {
        let (roughness, metallic) = match self {
            Self::Marble | Self::Terrazzo => (0.32, 0.),
            Self::Oak => (0.58, 0.),
            Self::Steel => (0.44, 0.44),
            Self::Porcelain => (0.25, 0.),
            Self::Concrete => (0.91, 0.),
            Self::Windows => (0.22, 0.29),
            Self::Brass => (0.31, 0.68),
            Self::Copper => (0.47, 0.37),
            Self::Pool | Self::TankGlass => (0.16, 0.12),
            Self::Enamel => (0.39, 0.19),
            Self::Leaves | Self::Canvas => (0.89, 0.),
            _ => (0.72, 0.),
        };
        let samples: Vec<_> = (0..SIDE * SIDE)
            .map(|i| self.sample(Vec2::new((i % SIDE) as f32, (i / SIDE) as f32) / SIDE as f32))
            .collect();
        let base = images.add(tile(samples.iter().map(|s| s.0).collect()));
        let mut material = StandardMaterial {
            base_color_texture: Some(base.clone()),
            emissive_texture: (self == Self::TankGlass).then_some(base),
            emissive: if self == Self::TankGlass {
                LinearRgba::rgb(0.88, 1.55, 1.31)
            } else if self == Self::Daylight {
                LinearRgba::rgb(5.5, 2.05, 0.16)
            } else {
                LinearRgba::BLACK
            },
            perceptual_roughness: roughness,
            metallic,
            ..default()
        };
        if self == Self::Canopy {
            material.unlit = true;
            material.fog_enabled = false;
            material.cull_mode = None;
        } else {
            let height = |x: usize, y: usize| samples[(y % SIDE) * SIDE + (x % SIDE)].1;
            let normals = (0..SIDE * SIDE).map(|i| {
                let (x, y) = (i % SIDE, i / SIDE);
                let dx = height(x + SIDE - 1, y) - height(x + 1, y);
                let dy = height(x, y + SIDE - 1) - height(x, y + 1);
                Vec3::new(dx, dy, 1.).normalize() * 0.5 + 0.5
            });
            material.normal_map_texture = Some(images.add(tile(normals.collect())));
        }
        material
    }

    /// Roughness in green and metal in blue, for floors under heavy use. Broad
    /// damp patches and trodden metal catch the lamps. Joints and pits stay dull.
    pub fn wear(self, images: &mut Assets<Image>) -> Handle<Image> {
        let pixels = (0..SIDE * SIDE).map(|i| {
            let p = Vec2::new((i % SIDE) as f32, (i / SIDE) as f32) / SIDE as f32;
            let (_, height) = self.sample(p);
            let patch = noise(p, 3) * 0.65 + noise(p, 9) * 0.35;
            let damp = ((patch - 0.46) * 5.).clamp(0., 1.);
            let grain = 0.07 * (noise(p, 32) - 0.5);
            let (dull, slick, metal) = match self {
                Self::Steel => (0.58, 0.29, 0.44),
                Self::Marble => (0.52, 0.24, 0.),
                Self::Oak => (0.70, 0.36, 0.),
                Self::Porcelain => (0.46, 0.20, 0.),
                _ => (0.92, 0.30, 0.),
            };
            let recess = (1. - height * 5.).clamp(0., 1.) * 0.3;
            let rough = dull + (slick - dull) * damp + grain + recess;
            Vec3::new(1., rough.clamp(0.2, 1.), metal * (1. - recess))
        });
        images.add(tile(pixels.collect()))
    }
}

// Warped wave crests catch light in a few thin ribbons over darker water.
// Sample the same periodic field for colour and normals across the whole pool.
pub(super) fn basin_maps() -> (Image, Image) {
    let mut colours = Vec::with_capacity(SIDE * SIDE);
    let mut normals = Vec::with_capacity(SIDE * SIDE);
    for i in 0..SIDE * SIDE {
        let p = Vec2::new((i % SIDE) as f32, (i / SIDE) as f32) / SIDE as f32;
        let swell = noise(p, 4) - 0.5;
        let warp = noise(p, 11) - 0.5;
        let a = (TAU * p.dot(Vec2::new(3., 9.)) + 4. * swell + 2. * warp).sin();
        let b = (TAU * p.dot(Vec2::new(-5., 7.)) - 5. * swell + 1.6 * warp).sin();
        let crest = (TAU * p.dot(Vec2::new(1., 10.)) + 3.4 * swell + 1.5 * warp).sin();
        let glint = (1. - (crest + 0.32 * b).abs() * 3.).max(0.).powi(2)
            * (0.32 + 0.28 * a + 0.4 * warp).clamp(0., 0.75);
        let deep = Vec3::new(0.004, 0.105, 0.19);
        let sky = Vec3::new(0.015, 0.58, 0.56);
        let colour = deep.lerp(sky, (0.32 + swell * 0.8 + 0.084 * (a + b)).clamp(0., 1.));
        colours.push(colour.lerp(Vec3::new(0.64, 1., 1.), glint));
        normals.push(Vec3::new(0.1 * (a - b), 0.14 * (a + b), 1.).normalize() * 0.5 + 0.5);
    }
    (tile(colours), tile(normals))
}

// Average in linear space for both colours and encoded normal vectors.
fn tile(mut level: Vec<Vec3>) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: SIDE as u32,
            height: SIDE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 6);
    let mut width = SIDE;
    loop {
        for pixel in &level {
            pixels.extend(pixel.to_array().map(|v| (v * 255.).round() as u8));
            pixels.push(255);
        }
        if width == 1 {
            break;
        }
        let mut next = Vec::with_capacity(width * width / 4);
        for y in (0..width).step_by(2) {
            for x in (0..width).step_by(2) {
                let i = x + y * width;
                next.push(
                    (level[i] + level[i + 1] + level[i + width] + level[i + width + 1]) * 0.25,
                );
            }
        }
        level = next;
        width /= 2;
        image.texture_descriptor.mip_level_count += 1;
    }
    image.data = Some(pixels);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_finishes_repeat_and_filter_down_to_one_pixel() {
        let mut images = Assets::default();
        for finish in [
            Finish::Limestone,
            Finish::Paving,
            Finish::Windows,
            Finish::Copper,
            Finish::Brass,
            Finish::Leaves,
            Finish::Canvas,
            Finish::Canopy,
            Finish::Pool,
            Finish::TankGlass,
            Finish::Enamel,
            Finish::Daylight,
            Finish::Marble,
            Finish::Terrazzo,
            Finish::Oak,
            Finish::Steel,
            Finish::Porcelain,
            Finish::Concrete,
        ] {
            for direction in [Vec2::X, Vec2::Y] {
                for k in 0..SIDE {
                    let p = Vec2::splat(k as f32 / SIDE as f32);
                    let (c, h) = finish.sample(p);
                    let (repeat, rh) = finish.sample(p + direction);
                    assert!(
                        c.distance(repeat) < 0.0001 && (h - rh).abs() < 0.0001,
                        "{finish:?}"
                    );
                }
            }
            let material = finish.material(&mut images);
            assert_eq!(
                material.normal_map_texture.is_some(),
                finish != Finish::Canopy
            );
            assert!(material.base_color_texture.is_some());
            for handle in material
                .base_color_texture
                .into_iter()
                .chain(material.normal_map_texture)
            {
                let image = images.get(&handle).unwrap();
                let levels = image.texture_descriptor.mip_level_count;
                assert_eq!(SIDE >> (levels - 1), 1);
                let bytes: usize = (0..levels).map(|mip| 4 * (SIDE >> mip).pow(2)).sum();
                assert_eq!(image.data.as_ref().unwrap().len(), bytes);
            }
        }
    }
}
