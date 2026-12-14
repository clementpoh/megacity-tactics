//! Vertex geometry for filleted housings and fractured pipe shells.

use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

#[derive(Default)]
struct Surface {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    triangles: Vec<u32>,
}

impl Surface {
    fn vertex(&mut self, p: Vec3, normal: Vec3, uv: [f32; 2]) -> u32 {
        let next = self.positions.len() as u32;
        self.positions.push(p.to_array());
        self.normals.push(normal.to_array());
        self.uvs.push(uv);
        next
    }

    fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.triangles.extend([a, b, c, a, c, d]);
    }

    fn flat_quad(&mut self, points: [Vec3; 4]) {
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        let indices = std::array::from_fn(|i| {
            self.vertex(
                points[i],
                normal,
                [[0., 1.], [0., 0.], [1., 0.], [1., 1.]][i],
            )
        });
        self.quad(indices);
    }

    fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.triangles))
    }
}

pub(super) fn panel(corners: [[f32; 3]; 4]) -> Mesh {
    let mut surface = Surface::default();
    let points = corners.map(Vec3::from_array);
    surface.flat_quad(points);
    surface.flat_quad([points[3], points[2], points[1], points[0]]);
    surface.build()
}

/// Six subdivided faces wrap around a smaller box. Adjacent faces meet with the same normals.
pub(super) fn filleted_box(size: [f32; 3], radius: f32) -> Mesh {
    let half = Vec3::from_array(size) * 0.5;
    let inner = half - Vec3::splat(radius.min(half.min_element() * 0.9));
    let radius = half.x - inner.x;
    let samples = |h: f32, i: f32| {
        [
            -h,
            -i - radius * FRAC_1_SQRT_2,
            -i,
            i,
            i + radius * FRAC_1_SQRT_2,
            h,
        ]
    };
    let mut surface = Surface::default();
    for (normal, u, v) in [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::NEG_X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::Y, Vec3::X),
    ] {
        let face = normal * half.dot(normal.abs());
        let (half_u, half_v) = (half.dot(u), half.dot(v));
        let columns = samples(half_u, inner.dot(u));
        let rows = samples(half_v, inner.dot(v));
        let grid = rows.map(|y| {
            columns.map(|x| {
                let p = face + u * x + v * y;
                let nearest = p.clamp(-inner, inner);
                let outward = (p - nearest).normalize();
                let uv = [0.5 + x / (2. * half_u), 0.5 - y / (2. * half_v)];
                surface.vertex(nearest + outward * radius, outward, uv)
            })
        });
        for y in 0..rows.len() - 1 {
            for x in 0..columns.len() - 1 {
                surface.quad([
                    grid[y][x],
                    grid[y][x + 1],
                    grid[y + 1][x + 1],
                    grid[y + 1][x],
                ]);
            }
        }
    }
    surface.build()
}

/// An open tube with a deterministic tear in its +Y end. The cut rim is a separate mesh
/// so it can use a bare-metal colour while the pipe keeps its painted exterior.
pub(super) fn fractured_pipe(radius: f32, length: f32) -> (Mesh, Mesh) {
    const SEGMENTS: usize = 24;
    let mut tube = Surface::default();
    let mut rim = Surface::default();
    let profile = |i: usize| {
        let angle = TAU * (i % SEGMENTS) as f32 / SEGMENTS as f32;
        let (sin, cos) = angle.sin_cos();
        let radial = Vec3::new(cos, 0., sin);
        let jag = [0.1, -0.9, 0.4, -0.1, 1.0, -0.4, 0.2, -0.7][i % 8];
        let reach = 0.43 + 0.26 * jag + 0.04 * sin;
        let bottom = -Vec3::Y * length * 0.5;
        let fold = Vec3::Y * length * 0.11;
        let top = Vec3::Y * length * reach;
        let thickness = radius * 0.20;
        let flare = radius * (1.20 + 0.30 * jag + 0.11 * cos);
        let funnel = radius * (1.02 + 0.10 * jag);
        [
            bottom + radial * radius,
            fold + radial * funnel,
            top + radial * flare,
            bottom + radial * (radius - thickness),
            fold + radial * (funnel - thickness),
            top + radial * (flare - thickness),
        ]
    };
    for i in 0..SEGMENTS {
        let a = profile(i);
        let b = profile(i + 1);
        tube.flat_quad([a[0], a[1], b[1], b[0]]);
        tube.flat_quad([a[1], a[2], b[2], b[1]]);
        tube.flat_quad([a[3], b[3], b[4], a[4]]);
        rim.flat_quad([a[4], b[4], b[5], a[5]]);
        rim.flat_quad([a[2], a[5], b[5], b[2]]);
        rim.flat_quad([a[0], b[0], b[3], a[3]]);
    }
    (tube.build(), rim.build())
}
