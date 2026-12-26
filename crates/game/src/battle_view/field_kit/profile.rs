//! Shared silhouettes for rigid props. A section gives station, width,
//! height and rise. Each profile is built once when the field kit loads.
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};

#[derive(Clone, Copy)]
pub(in crate::battle_view) enum Profile {
    Stream,
    Crest,
    Wing,
    Case,
    Leaf,
}

impl Profile {
    pub(super) const ALL: [Self; 5] = [
        Self::Stream,
        Self::Crest,
        Self::Wing,
        Self::Case,
        Self::Leaf,
    ];

    pub(super) fn mesh(self) -> Mesh {
        let sections: &[[f32; 4]] = match self {
            Self::Stream => &[
                [-0.50, 0.57, 0.50, -0.05],
                [-0.40, 0.92, 0.91, 0.01],
                [-0.19, 1., 1., 0.],
                [0.18, 0.88, 0.75, 0.05],
                [0.46, 0.65, 0.57, 0.01],
                [0.50, 0.54, 0.44, 0.],
            ],
            Self::Crest => &[
                [-0.50, 0.32, 0.22, -0.24],
                [-0.20, 0.87, 0.69, -0.04],
                [0.15, 1., 1., 0.],
                [0.36, 0.95, 0.91, -0.04],
                [0.50, 0.68, 0.48, -0.21],
            ],
            Self::Wing => &[
                [-0.50, 0.49, 0.34, -0.18],
                [-0.36, 0.93, 0.95, 0.],
                [-0.24, 1., 1., 0.],
                [0.13, 0.95, 0.64, -0.09],
                [0.5, 0.23, 0.15, -0.36],
            ],
            Self::Case => &[
                [-0.50, 0.61, 0.61, 0.08],
                [-0.41, 0.89, 0.89, 0.06],
                [-0.09, 0.98, 0.98, 0.],
                [0.38, 1., 1., 0.],
                [0.5, 0.86, 0.86, 0.],
            ],
            Self::Leaf => &[
                [-0.50, 0.65, 0.75, 0.],
                [-0.27, 1., 1., 0.],
                [0.06, 0.92, 0.78, 0.02],
                [0.31, 0.61, 0.49, 0.13],
                [0.50, 0.04, 0.08, 0.32],
            ],
        };
        let vertical = matches!(self, Self::Case | Self::Leaf);
        let mut points = Vec::new();
        let mut indices = Vec::new();
        const N: u32 = 12;
        for &[z, w, h, rise] in sections {
            let base = points.len() as u32;
            for i in 0..N {
                let (s, c) = (std::f32::consts::TAU * i as f32 / N as f32).sin_cos();
                let x = 0.5 * w * c;
                let y = 0.5 * h * s + rise;
                points.push(if vertical { [x, z, -y] } else { [x, y, z] });
                if base > 0 {
                    let a = base + i;
                    let b = base + (i + 1) % N;
                    indices.extend([a - N, b - N, a, a, b - N, b]);
                }
            }
        }
        let end = points.len() as u32 - N;
        for i in 1..N - 1 {
            indices.extend([0, i + 1, i, end, end + i, end + i + 1]);
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_indices(Indices::U32(indices))
        .with_computed_smooth_normals()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn shared_profiles_are_closed_and_have_finite_normals() {
        for profile in Profile::ALL {
            let mesh = profile.mesh();
            let Some(VertexAttributeValues::Float32x3(normals)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("missing normals")
            };
            assert!(normals.iter().all(|v| Vec3::from(*v).is_normalized()));
            let mut edges = std::collections::BTreeMap::new();
            for face in mesh
                .indices()
                .unwrap()
                .iter()
                .collect::<Vec<_>>()
                .as_chunks::<3>()
                .0
            {
                for i in 0..3 {
                    let (a, b) = (face[i], face[(i + 1) % 3]);
                    assert!(edges.insert((a, b), ()).is_none());
                }
            }
            assert!(edges.keys().all(|&(a, b)| edges.contains_key(&(b, a))));
        }
    }
}
