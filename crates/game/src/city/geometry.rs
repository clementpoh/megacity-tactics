//! Batch the miniature's masonry, foliage and glass by finish, not by building.
//! Coordinates are metres in the model, with Y up and Z toward the viewer.
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use std::f32::consts::TAU;

use super::texture::Finish;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) struct Paint(pub Finish, pub u32);

pub(super) const STONE: Paint = Paint(Finish::Limestone, 0xf5e5be);
pub(super) const IVORY: Paint = Paint(Finish::Limestone, 0xfff6dc);
pub(super) const SHADE: Paint = Paint(Finish::Limestone, 0xb39772);
pub(super) const GLASS: Paint = Paint(Finish::Windows, 0x45808a);
pub(super) const BRASS: Paint = Paint(Finish::Brass, 0xffba52);
pub(super) const COPPER: Paint = Paint(Finish::Copper, 0x51a897);
pub(super) const JADE: Paint = Paint(Finish::Leaves, 0x357342);
pub(super) const LIME: Paint = Paint(Finish::Leaves, 0xb4c958);
pub(super) const GRASS: Paint = Paint(Finish::Leaves, 0x84a647);
pub(super) const WATER: Paint = Paint(Finish::Pool, 0x3ad1cc);
pub(super) const CLAY: Paint = Paint(Finish::Copper, 0xe27549);
pub(super) const LIGHT: Paint = Paint(Finish::Daylight, 0xffbf46);
pub(super) const SUN: Paint = Paint(Finish::Enamel, 0xffcf62);

impl Paint {
    pub const fn tint(self, rgb: u32) -> Self {
        Self(self.0, rgb)
    }

    /// Scale the tint, to separate leaves and planes of the same plant.
    fn shade(self, by: f32) -> Self {
        let channel = |shift: u32| {
            let value = (self.1 >> shift & 0xff) as f32 * by;
            (value.clamp(0., 255.) as u32) << shift
        };
        self.tint(channel(16) | channel(8) | channel(0))
    }
}

pub(super) fn color(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub(super) fn radial(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0., a.cos())
}
pub(super) fn tangent(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., -a.sin())
}
pub(super) fn up(h: f32) -> Vec3 {
    Vec3::Y * h
}

#[derive(Default)]
pub(super) struct Batch {
    groups: BTreeMap<Finish, Surface>,
    uniform: Option<Finish>,
}

#[derive(Default)]
struct Surface {
    points: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    tangents: Vec<[f32; 4]>,
    uv: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Surface {
    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    fn face(&mut self, mut points: [Vec3; 4], paint: Paint, arc: Option<[f32; 2]>) {
        // Collapse a duplicate corner at the pole of a curved surface.
        if points[0] == points[1] {
            points.rotate_left(1);
        }
        let [a, b, c, d] = points;
        let Some(n) = (b - a).cross(c - a).try_normalize() else {
            return;
        };
        let triangle = c == d || a == d;
        let count = if triangle { 3 } else { 4 };
        let i = self.points.len() as u32;
        // Horizontal caps share one projection across the entire triangle fan.
        // Vertical faces keep courses level, even around a curved wall.
        let horizontal = n.y.abs() > 0.72 && arc.is_none();
        let u = if horizontal {
            Vec3::Z.cross(n).normalize() * -n.y.signum()
        } else {
            Vec3::Y.cross(n).normalize()
        };
        let tint = color(paint.1).to_linear().to_f32_array();
        for (corner, &p) in points[..count].iter().enumerate() {
            let uv = if paint.0 == Finish::Canopy {
                Vec2::new(p.x, p.y)
            } else if let Some([left, right]) = arc {
                Vec2::new(
                    if corner == 1 || corner == 2 {
                        right
                    } else {
                        left
                    },
                    p.y,
                )
            } else if horizontal {
                Vec2::new(p.x, -p.z * n.y.signum())
            } else {
                Vec2::new(p.dot(u), p.y)
            };
            self.uv.push((uv / paint.0.span()).to_array());
            self.points.push(p.to_array());
            self.normals.push(n.to_array());
            self.tangents.push(u.extend(1.).to_array());
            let mut rgba = tint;
            if paint.0 == Finish::Canopy {
                let glow =
                    1.7 + 4.6 * (-((p.x + 27.) / 20.).powi(2) - ((p.y - 11.) / 12.).powi(2)).exp();
                for channel in &mut rgba[..3] {
                    *channel *= glow;
                }
            }
            self.colors.push(rgba);
        }
        self.indices.extend([i, i + 1, i + 2]);
        if !triangle {
            self.indices.extend([i, i + 2, i + 3]);
        }
    }
}

impl Batch {
    // Keep the moving props as one draw per mesh.
    pub fn enamel() -> Self {
        Self {
            uniform: Some(Finish::Enamel),
            ..default()
        }
    }

    pub fn mesh(mut self) -> Mesh {
        debug_assert_eq!(self.groups.len(), 1);
        self.groups
            .remove(&Finish::Enamel)
            .expect("enamel prop")
            .mesh()
    }

    /// Bake a soft falloff into the linear vertex colours before uploading the meshes.
    pub fn shade_vertices(&mut self, shade: impl Fn(Vec3) -> f32) {
        for (finish, surface) in &mut self.groups {
            if *finish == Finish::Daylight {
                continue;
            }
            for (position, rgba) in surface.points.iter().zip(&mut surface.colors) {
                let scale = shade(Vec3::from(*position));
                for channel in &mut rgba[..3] {
                    *channel *= scale;
                }
            }
        }
    }

    pub fn surfaces(self) -> impl Iterator<Item = (Finish, Mesh)> {
        self.groups
            .into_iter()
            .map(|(finish, group)| (finish, group.mesh()))
    }

    fn face(&mut self, points: [Vec3; 4], mut paint: Paint, arc: Option<[f32; 2]>) {
        if let Some(finish) = self.uniform {
            paint.0 = finish;
        }
        self.groups
            .entry(paint.0)
            .or_default()
            .face(points, paint, arc);
    }
    pub fn quad(&mut self, points: [Vec3; 4], paint: Paint) {
        self.face(points, paint, None);
    }

    // Square-section structural members. Choose the cross axis so upright
    // members keep the same facing along a curved arch.
    pub fn beam(&mut self, a: Vec3, b: Vec3, width: f32, c: Paint) {
        let axis = (b - a).normalize();
        let reference = if axis.x.abs() < 0.95 {
            Vec3::X
        } else {
            Vec3::Z
        };
        let x = axis.cross(reference).normalize() * (width * 0.5);
        let y = axis.cross(x);
        let corners = [-x - y, x - y, x + y, y - x];
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            self.quad([a + p, a + q, b + q, b + p], c);
        }
        self.quad(corners.map(|v| b + v), c);
        self.quad([a - x - y, a - x + y, a + x + y, a + x - y], c);
    }

    // A rotated rectangular solid centred on p.
    pub fn block(&mut self, p: Vec3, size: Vec3, yaw: f32, c: Paint) {
        let x = tangent(yaw) * size.x * 0.5;
        let z = radial(yaw) * size.z * 0.5;
        let y = up(size.y * 0.5);
        for (a, b) in [(x, z), (-z, x), (-x, -z), (z, -x)] {
            self.quad(
                [p + b - a - y, p + b + a - y, p + b + a + y, p + b - a + y],
                c,
            );
        }
        self.quad(
            [p - x + y + z, p + x + y + z, p + x + y - z, p - x + y - z],
            c,
        );
        self.quad(
            [p - x - y - z, p + x - y - z, p + x - y + z, p - x - y + z],
            c,
        );
    }

    // Solids of revolution, specified from the base up.
    pub fn drum(&mut self, base: Vec3, r: f32, top: f32, h: f32, n: usize, c: Paint) {
        self.band(base, r, top, h, n, c);
        let q = base + up(h);
        for i in 0..n {
            let a = radial(TAU * i as f32 / n as f32);
            let b = radial(TAU * (i + 1) as f32 / n as f32);
            self.quad([q + a * top, q + b * top, q, q], c);
        }
    }

    // Wrap an integer number of tile repeats around the circumference.
    // Domes use the same meridians for every band, all the way to the crown.
    pub fn band(&mut self, base: Vec3, r: f32, top: f32, h: f32, n: usize, c: Paint) {
        let repeats = if c.0 == Finish::Copper {
            4.
        } else {
            (TAU * r / c.0.span()).round().max(1.)
        };
        let step = c.0.span() * repeats / n as f32;
        for i in 0..n {
            let a = radial(TAU * i as f32 / n as f32);
            let b = radial(TAU * (i + 1) as f32 / n as f32);
            let q = base + up(h);
            let arc = (r > 0.25 || c.0 == Finish::Copper)
                .then_some([step * i as f32, step * (i + 1) as f32]);
            self.face(
                [base + a * r, base + b * r, q + b * top, q + a * top],
                c,
                arc,
            );
        }
    }
    pub fn disk(&mut self, p: Vec3, r: f32, h: f32, c: Paint) {
        self.drum(
            p,
            r,
            r,
            h,
            if r > 2. {
                80
            } else if r > 0.45 {
                32
            } else {
                12
            },
            c,
        );
    }
    pub fn ring(&mut self, p: Vec3, r: f32, width: f32, h: f32, c: Paint) {
        let count = (r * 10.).clamp(32., 192.) as usize;
        for i in 0..count {
            let a = radial(TAU * i as f32 / count as f32);
            let b = radial(TAU * (i + 1) as f32 / count as f32);
            let (lo, hi) = (r - width * 0.5, r + width * 0.5);
            let (a, b, d, e) = (p + a * hi, p + b * hi, p + b * lo, p + a * lo);
            let y = up(h);
            self.quad([a, b, b + y, a + y], c);
            self.quad([d, e, e + y, d + y], c);
            self.quad([a + y, b + y, d + y, e + y], c);
        }
    }
    /// A forked tree under five uneven clumps of foliage, `0.971 * h` tall.
    /// Every fourth seed is a cypress. Tactical props and surrounds are seen
    /// from a few tiles away, so their clumps also carry separate leaves.
    pub fn tree(&mut self, p: Vec3, h: f32, seed: usize) {
        self.tree_with_blossom(p, h, seed, None);
    }

    pub fn tree_with_blossom(&mut self, p: Vec3, h: f32, seed: usize, bloom: Option<Paint>) {
        let bark = SHADE.tint(0x695236);
        let c = [
            GRASS,
            GRASS.tint(0x508540),
            GRASS.tint(0x769e37),
            LIME,
            GRASS.tint(0x357251),
        ][seed % 5];
        if bloom.is_none() && seed.is_multiple_of(4) {
            // Slender cypresses along the boulevards.
            self.drum(p, h * 0.05, h * 0.04, h * 0.3, 5, bark);
            for (j, (y, r)) in [(0.36, 0.165), (0.62, 0.14), (0.88, 0.095)]
                .into_iter()
                .enumerate()
            {
                let paint = if j == 1 { c } else { c.shade(0.88) };
                self.clump(p + up(h * y), h * Vec2::new(r, 0.3), seed + j, paint);
            }
            return;
        }
        self.drum(p, h * 0.06, h * 0.036, h * 0.46, 6, bark);
        for (j, (offset, r)) in Self::crown(h, seed).into_iter().enumerate() {
            if self.leafy() && j > 0 {
                self.beam(
                    p + up(h * (0.27 + 0.03 * j as f32)),
                    p + offset,
                    h * 0.035,
                    bark,
                );
            }
            let paint = if let Some(color) = bloom {
                color.shade(1. - 0.058 * j as f32)
            } else {
                match j {
                    0 => c,
                    1 => GRASS,
                    _ => c.shade(0.72 + 0.09 * j as f32),
                }
            };
            // Without leaves to fill the gaps, the miniature's lower clumps overlap more.
            let r = if self.leafy() || j == 0 { r } else { r * 1.18 };
            self.clump(p + offset, Vec2::new(r, r * 0.84), seed * 5 + j, paint);
        }
    }

    /// The centre and radius of each clump in a broad crown, top first.
    pub fn crown(h: f32, seed: usize) -> [(Vec3, f32); 5] {
        std::array::from_fn(|j| {
            if j == 0 {
                return (up(h * 0.76604), h * 0.244);
            }
            let a = seed as f32 * 2.4 + j as f32 * TAU / 4. + 0.3 * (j as f32 * 1.9).sin();
            let y = 0.53 + 0.075 * (a * 1.7 + j as f32 * 2.1).sin();
            let r = 0.186 + 0.014 * (seed as f32 + j as f32 * 2.6).sin();
            ((radial(a) * 0.155 + up(y)) * h, r * h)
        })
    }

    fn leafy(&self) -> bool {
        self.uniform.is_some()
    }

    // An uneven, rounded mass. `size` is its radius and half its height.
    fn clump(&mut self, mid: Vec3, size: Vec2, seed: usize, c: Paint) {
        const SIDES: usize = 7;
        let ring = |k: usize, i: usize| {
            let i = i % SIDES;
            let (r, y) = [(0.42, -0.86), (1., -0.2), (0.74, 0.6), (0., 1.)][k];
            let wobble = 1. + 0.1 * (seed as f32 * 1.3 + i as f32 * 2.6 + k as f32 * 1.9).sin();
            let a = (i as f32 + 0.37 * seed as f32) * TAU / SIDES as f32;
            mid + radial(a) * size.x * r * wobble.min(1.) + up(size.y * y)
        };
        for k in 0..3 {
            let paint = [c.shade(0.55), c, c.shade(1.1)][k];
            for i in 0..SIDES {
                self.quad(
                    [
                        ring(k, i),
                        ring(k, i + 1),
                        ring(k + 1, i + 1),
                        ring(k + 1, i),
                    ],
                    paint,
                );
            }
        }
        if !self.leafy() {
            return;
        }
        for (k, (lat, count)) in [(-0.36_f32, 7), (0.24, 7), (0.86, 5)]
            .into_iter()
            .enumerate()
        {
            for i in 0..count {
                let a = (i as f32 + 0.5 * k as f32 + 0.21 * seed as f32) * TAU / count as f32;
                let out = radial(a) * lat.cos() + up(lat.sin());
                let down = radial(a) * lat.sin() - up(lat.cos());
                let surface = Vec3::new(size.x, size.y, size.x);
                let along = (down * 0.82 + out * 0.57) * surface * 0.74;
                let root = mid + out * surface * 0.88 - along * 0.25;
                let side = tangent(a) * size.x * 0.33;
                let paint = c.shade([0.8, 0.97, 1.14][(i + k + seed) % 3]);
                self.leaf(root, along, side, out * size.x * 0.06, paint);
            }
        }
    }

    // Two facets folded along the midrib, with a darker underside.
    pub fn leaf(&mut self, root: Vec3, along: Vec3, side: Vec3, fold: Vec3, c: Paint) {
        let tip = root + along;
        let wide = root + along * 0.48 - fold;
        for (a, b, d) in [(root, wide - side, tip), (root, tip, wide + side)] {
            let (b, d) = if (b - a).cross(d - a).dot(fold) < 0. {
                (d, b)
            } else {
                (b, d)
            };
            self.quad([a, b, d, d], c);
            self.quad([a, d, b, b], c.shade(0.6));
        }
    }

    /// Arching blades from one root, reaching `size.x` out and `size.y` up.
    pub fn fronds(&mut self, p: Vec3, size: Vec2, count: usize, c: Paint) {
        for i in 0..count {
            let a = i as f32 * 2.4;
            // Alternate long, low blades with a short upright heart.
            let (reach, rise) = [(1., 0.62), (0.45, 1.), (0.8, 0.8)][i % 3];
            let mid = p + radial(a) * size.x * reach * 0.42 + up(size.y * rise * 0.8);
            let tip = p + radial(a) * size.x * reach + up(size.y * rise);
            let side = tangent(a) * size.x * 0.17;
            let paint = c.shade([0.78, 1.12, 0.95][i % 3]);
            for (s, t) in [(side, -side), (-side, side)] {
                let paint = if s == side { paint.shade(0.6) } else { paint };
                self.quad([p, mid + s, tip, mid + t], paint);
            }
        }
    }

    /// Open blooms standing over a low green mound.
    pub fn flower_bed(&mut self, p: Vec3, r: f32, seed: usize, bloom: Paint) {
        self.clump(p + up(r * 0.5), Vec2::new(r, r * 0.55), seed, JADE);
        for i in 0..6 {
            let a = i as f32 * TAU / 5. + seed as f32;
            let head = if i == 5 {
                p + up(r * 1.12)
            } else {
                p + radial(a) * r * 0.62 + up(r * (0.92 + 0.1 * (a * 3.).sin()))
            };
            self.drum(head, r * 0.1, r * 0.33, r * 0.2, 5, bloom);
            self.drum(head + up(r * 0.2), r * 0.13, r * 0.08, r * 0.07, 5, SUN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::skyline;

    #[test]
    fn normal_maps_have_a_valid_tangent_frame_across_the_city() {
        let wards = crate::city::wards::WARDS
            .into_iter()
            .flat_map(|w| [skyline::homes(w), skyline::towers(w)]);
        let shared = [skyline::district(), skyline::rim(), skyline::canopy()];
        for batch in shared.into_iter().chain(wards) {
            for (finish, surface) in batch.groups {
                let count = surface.points.len();
                assert!(count > 0);
                assert_eq!(surface.uv.len(), count);
                assert_eq!(surface.tangents.len(), count);
                assert_eq!(surface.normals.len(), count);
                for i in 0..count {
                    let n = Vec3::from(surface.normals[i]);
                    let u = Vec4::from(surface.tangents[i]).truncate();
                    assert!(
                        u.is_normalized() && n.is_normalized() && u.dot(n).abs() < 0.001,
                        "{finish:?}"
                    );
                    assert!(Vec2::from(surface.uv[i]).is_finite());
                }
            }
        }
    }

    #[test]
    fn copper_courses_join_along_the_same_meridians() {
        let mut batch = Batch::default();
        batch.band(Vec3::ZERO, 1., 0.7, 0.4, 32, COPPER);
        batch.band(up(0.4), 0.7, 0.22, 0.3, 32, COPPER);
        let uv = &batch.groups[&Finish::Copper].uv;
        for i in 0..32 {
            assert_eq!(uv[4 * i + 3], uv[4 * (i + 32)]);
            assert_eq!(uv[4 * i + 2], uv[4 * (i + 32) + 1]);
        }
        assert_eq!(uv[4 * 31 + 1][0].fract(), 0.);
    }
}
