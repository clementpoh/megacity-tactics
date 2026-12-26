//! Reads finished models back, so tests can measure them.
use bevy::prelude::*;

pub fn vertices(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
    let positions = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|a| a.as_float3())
        .expect("models have positions");
    assert!(!positions.is_empty());
    positions.iter().copied().map(Vec3::from_array)
}

/// Every triangle of `mesh` where `pose` puts it.
pub fn triangles(mesh: &Mesh, pose: &Transform) -> Vec<[Vec3; 3]> {
    let points: Vec<Vec3> = vertices(mesh).map(|p| pose.transform_point(p)).collect();
    let index: Vec<usize> = mesh
        .indices()
        .map_or_else(|| (0..points.len()).collect(), |i| i.iter().collect());
    let (triangles, _) = index.as_chunks::<3>();
    triangles.iter().map(|t| t.map(|i| points[i])).collect()
}

/// Every vertex has to pass `within`.
pub fn check(mesh: &Mesh, within: impl Fn(Vec3) -> bool) {
    for p in vertices(mesh) {
        assert!(p.is_finite() && within(p), "{p:?}");
    }
}
