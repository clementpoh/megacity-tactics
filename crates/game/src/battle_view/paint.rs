//! Solid shapes for everything drawn over the battle map: move tiles, sight and Guard areas,
//! routes, brackets, markers and tracers.
//!
//! Like gizmos, the shapes are painted afresh each frame, and a shape that is not painted
//! again is gone. Unlike gizmos they have real width, so they stay readable at every zoom
//! and on pale marble. Paint is presentation only: nothing here feeds back into a rule.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use std::collections::BTreeSet;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The dark edge under every bright shape, so none depends on the floor for contrast.
pub(super) const INK: Color = Color::srgba(0.02, 0.09, 0.12, 0.88);

/// How far paint is pushed past plain white, so the camera's tone curve does not dull it.
const GLOW: f32 = 1.45;

/// One set of triangles. Later shapes cover earlier ones.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Brush {
    points: Vec<[f32; 3]>,
    tints: Vec<[f32; 4]>,
    corners: Vec<u32>,
}

/// What this frame draws over the map. Scenery can hide `tiles` and `marks`; `pins` show
/// through railings and tall furniture, so only the squad's own markers belong there.
#[derive(Default, Resource)]
pub(super) struct Paint {
    /// Fills on the floor. They always lie under the marks.
    pub(super) tiles: Brush,
    pub(super) marks: Brush,
    pub(super) pins: Brush,
}

/// The two directions a marker turned to the camera is drawn along.
#[derive(Clone, Copy)]
pub(super) struct Face {
    right: Vec3,
    up: Vec3,
}

impl Face {
    pub(super) fn of(camera: &Transform) -> Self {
        Self {
            right: camera.right().as_vec3(),
            up: camera.up().as_vec3(),
        }
    }
    pub(super) fn at(self, centre: Vec3, x: f32, y: f32) -> Vec3 {
        centre + self.right * x + self.up * y
    }
}

fn circle(centre: Vec3, radius: f32) -> Vec<Vec3> {
    (0..28)
        .map(|i| {
            let (z, x) = (i as f32 / 28. * TAU).sin_cos();
            centre + Vec3::new(x, 0., z) * radius
        })
        .collect()
}

/// A square on the floor with rounded corners.
fn rounded(centre: Vec3, half: f32, radius: f32) -> Vec<Vec3> {
    let r = radius.clamp(0., half);
    (0..4)
        .flat_map(|corner| {
            let start = corner as f32 * FRAC_PI_2;
            let (z, x) = (start + FRAC_PI_2 / 2.).sin_cos();
            let hub = centre + Vec3::new(x.signum(), 0., z.signum()) * (half - r);
            (0..=4).map(move |i| {
                let (z, x) = (start + i as f32 / 4. * FRAC_PI_2).sin_cos();
                hub + Vec3::new(x, 0., z) * r
            })
        })
        .collect()
}

impl Brush {
    fn point(&mut self, p: Vec3, tint: Color) -> u32 {
        self.points.push(p.to_array());
        let [r, g, b, a] = tint.to_linear().to_f32_array();
        self.tints.push([r * GLOW, g * GLOW, b * GLOW, a]);
        self.points.len() as u32 - 1
    }

    /// A convex shape.
    pub(super) fn fill(&mut self, outline: &[Vec3], tint: Color) {
        let first = self.points.len() as u32;
        for &p in outline {
            self.point(p, tint);
        }
        for i in 2..outline.len() as u32 {
            self.corners.extend([first, first + i - 1, first + i]);
        }
    }

    /// The strip between two closed outlines with the same number of points.
    fn band(&mut self, outer: &[Vec3], inner: &[Vec3], tint: Color) {
        let n = outer.len().min(inner.len());
        for i in 0..n {
            let j = (i + 1) % n;
            self.fill(&[outer[i], outer[j], inner[j], inner[i]], tint);
        }
    }

    fn quad(&mut self, corners: [Vec3; 4], tints: [Color; 4]) {
        let [a, b, c, d] = std::array::from_fn(|i| self.point(corners[i], tints[i]));
        self.corners.extend([a, b, c, a, c, d]);
    }

    /// A filled tile.
    pub(super) fn tile(&mut self, centre: Vec3, half: f32, tint: Color) {
        self.fill(&rounded(centre, half, 0.09), tint);
    }

    /// A solid frame inside a tile, with a dark inner edge.
    pub(super) fn frame(&mut self, centre: Vec3, half: f32, width: f32, tint: Color) {
        let line = |inset: f32| rounded(centre, half - inset, 0.10);
        self.band(&line(0.), &line(width + 0.014), INK);
        self.band(&line(0.), &line(width), tint);
    }

    pub(super) fn disc(&mut self, centre: Vec3, radius: f32, tint: Color) {
        self.fill(&circle(centre, radius), tint);
    }

    /// A flat ring on the floor. `radius` is its outer edge.
    pub(super) fn ring(&mut self, centre: Vec3, radius: f32, width: f32, tint: Color) {
        let outer = circle(centre, radius);
        self.band(
            &circle(centre, radius + 0.012),
            &circle(centre, radius - width - 0.012),
            INK,
        );
        self.band(&outer, &circle(centre, radius - width), tint);
    }

    /// A flat strip along the floor. It may climb between levels.
    pub(super) fn strip(&mut self, from: Vec3, to: Vec3, width: f32, tint: Color) {
        let side = (to - from).cross(Vec3::Y).normalize_or_zero() * (width / 2.);
        if side == Vec3::ZERO {
            return self.bar(from, to, width, tint);
        }
        self.fill(&[from - side, to - side, to + side, from + side], tint);
    }

    /// A flat pointer lying on the floor. `along` is its length and direction.
    pub(super) fn pointer(&mut self, base: Vec3, along: Vec3, width: f32, tint: Color) {
        let ahead = along.normalize_or_zero();
        let side = ahead.cross(Vec3::Y);
        let shape = |grow: f32| {
            [
                base - ahead * grow - side * (width / 2. + grow * 1.6),
                base + along + ahead * grow * 1.8,
                base - ahead * grow + side * (width / 2. + grow * 1.6),
            ]
        };
        self.fill(&shape(0.025), INK);
        self.fill(&shape(0.), tint);
    }

    /// A solid bar in space, with darker sides so it reads as an object.
    pub(super) fn bar(&mut self, from: Vec3, to: Vec3, width: f32, tint: Color) {
        let along = (to - from).normalize_or_zero();
        let across = if along.y.abs() > 0.9 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let u = along.cross(across).normalize_or_zero() * (width / 2.);
        let v = along.cross(u).normalize_or_zero() * (width / 2.);
        let shade = |normal: Vec3| {
            let light = 0.72 + 0.28 * normal.normalize_or_zero().y.max(0.);
            let c = tint.to_srgba();
            Color::srgba(c.red * light, c.green * light, c.blue * light, c.alpha)
        };
        // Only the faces turned up or outward matter: the far ones are covered in turn.
        for (a, b) in [(u, v), (-u, -v), (v, -u), (-v, u)] {
            self.fill(
                &[from + a + b, to + a + b, to + a - b, from + a - b],
                shade(a),
            );
        }
        for end in [from, to] {
            self.fill(&[end + u + v, end + u - v, end - u - v, end - u + v], tint);
        }
    }

    /// A shape turned to the camera, with a dark edge. `outline` is convex, in world units.
    pub(super) fn badge(&mut self, face: Face, centre: Vec3, outline: &[(f32, f32)], tint: Color) {
        let n = outline.len().max(1) as f32;
        let (sx, sy) = outline
            .iter()
            .fold((0., 0.), |(x, y), p| (x + p.0 / n, y + p.1 / n));
        let grow = 0.03;
        let edge: Vec<_> = outline
            .iter()
            .map(|&(x, y)| {
                let away = Vec2::new(x - sx, y - sy);
                let p = Vec2::new(x, y) + away.normalize_or_zero() * grow;
                face.at(centre, p.x, p.y)
            })
            .collect();
        self.fill(&edge, INK.with_alpha(0.9));
        self.sign(face, centre, outline, tint);
    }

    /// The same without the dark edge.
    pub(super) fn sign(&mut self, face: Face, centre: Vec3, outline: &[(f32, f32)], tint: Color) {
        let shape: Vec<_> = outline
            .iter()
            .map(|&(x, y)| face.at(centre, x, y))
            .collect();
        self.fill(&shape, tint);
    }

    /// A ring turned to the camera. `radius` is its outer edge.
    pub(super) fn hoop(&mut self, face: Face, centre: Vec3, radius: f32, width: f32, tint: Color) {
        let edge = |r: f32| -> Vec<_> {
            (0..28)
                .map(|i| {
                    let (y, x) = (i as f32 / 28. * TAU).sin_cos();
                    face.at(centre, x * r, y * r)
                })
                .collect()
        };
        self.band(&edge(radius), &edge(radius - width), tint);
    }

    /// A round dot turned to the camera.
    pub(super) fn dot(&mut self, face: Face, centre: Vec3, radius: f32, tint: Color) {
        let points: Vec<_> = (0..16)
            .map(|i| {
                let (y, x) = (i as f32 / 16. * TAU).sin_cos();
                face.at(centre, x * radius, y * radius)
            })
            .collect();
        self.fill(&points, tint);
    }

    /// The outer edge of a group of cells on one level, as one unbroken band. It is `width`
    /// wide, lies inside the group, and runs from `edge` at the boundary to `inside`.
    pub(super) fn region(
        &mut self,
        cells: &BTreeSet<(i32, i32)>,
        y: f32,
        width: f32,
        edge: Color,
        inside: Color,
    ) {
        let has = |x, z| cells.contains(&(x, z));
        for &(cx, cz) in cells {
            let centre = Vec3::new(cx as f32 + 0.5, y, cz as f32 + 0.5);
            for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let out = Vec3::new(dx as f32, 0., dz as f32);
                // A quarter turn from `out`, along this side of the cell.
                let (tx, tz) = (-dz, dx);
                let turn = Vec3::new(tx as f32, 0., tz as f32);
                if !has(cx + dx, cz + dz) {
                    // Two open sides share a mitred corner, so the band has no overlap.
                    let mitre = |sign: i32| {
                        if has(cx + tx * sign, cz + tz * sign) {
                            0.5
                        } else {
                            0.5 - width
                        }
                    };
                    let near = centre + out * (0.5 - width);
                    let far = centre + out * 0.5;
                    self.quad(
                        [
                            far - turn * 0.5,
                            far + turn * 0.5,
                            near + turn * mitre(1),
                            near - turn * mitre(-1),
                        ],
                        [edge, edge, inside, inside],
                    );
                } else if has(cx + tx, cz + tz) && !has(cx + dx + tx, cz + dz + tz) {
                    // An inner corner: both sides carry on, and only the diagonal is outside.
                    let corner = centre + (out + turn) * 0.5;
                    self.quad(
                        [
                            corner,
                            corner - out * width,
                            corner - (out + turn) * width,
                            corner - turn * width,
                        ],
                        [edge, inside, inside, inside],
                    );
                }
            }
        }
    }

    /// Dashes along the outer edge of a group of cells, `count` to a side.
    pub(super) fn dashes(
        &mut self,
        cells: &BTreeSet<(i32, i32)>,
        y: f32,
        count: u8,
        width: f32,
        tint: Color,
    ) {
        for &(cx, cz) in cells {
            let centre = Vec3::new(cx as f32 + 0.5, y, cz as f32 + 0.5);
            for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                if cells.contains(&(cx + dx, cz + dz)) {
                    continue;
                }
                let out = Vec3::new(dx as f32, 0., dz as f32);
                let turn = Vec3::new(-dz as f32, 0., dx as f32);
                let length = 1. / f32::from(count.max(1));
                for i in 0..count {
                    let middle = (f32::from(i) + 0.5) * length - 0.5;
                    let c = centre + out * (0.5 - width / 2.) + turn * middle;
                    let half = turn * length * 0.3;
                    self.strip(c - half, c + half, width + 0.025, INK);
                    self.strip(c - half, c + half, width, tint);
                }
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.corners.is_empty()
    }

    fn clear(&mut self) {
        self.points.clear();
        self.tints.clear();
        self.corners.clear();
    }

    fn append(&mut self, other: &Self) {
        let first = self.points.len() as u32;
        self.points.extend(&other.points);
        self.tints.extend(&other.tints);
        self.corners.extend(other.corners.iter().map(|i| i + first));
    }

    fn mesh(&self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tints.clone())
        .with_inserted_indices(Indices::U32(self.corners.clone()))
    }
}

/// Draws a material over whatever is in front of it.
#[derive(Asset, AsBindGroup, Clone, Default, TypePath)]
struct OnTop {}

impl MaterialExtension for OnTop {
    fn enable_prepass() -> bool {
        false
    }
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_compare = Some(CompareFunction::Always);
        }
        Ok(())
    }
}

type OverScenery = ExtendedMaterial<StandardMaterial, OnTop>;

#[derive(Clone, Component, Copy, PartialEq)]
enum Canvas {
    Floor,
    Pins,
}

/// The mesh each canvas shows, and what was last painted on it.
#[derive(Component, Default)]
struct Shown(Brush);

pub(super) struct PaintPlugin;

impl Plugin for PaintPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<OverScenery>::default())
            .add_systems(Startup, hang)
            .add_systems(First, wipe)
            .add_systems(
                PostUpdate,
                show.after(super::draw_shot)
                    .before(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
            );
    }
}

fn hang(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut over: ResMut<Assets<OverScenery>>,
) {
    let base = StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        fog_enabled: false,
        // Drawn after water and glass that share the floor.
        depth_bias: 60.,
        ..default()
    };
    let hidden = (
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    );
    commands.spawn((
        Canvas::Floor,
        Shown::default(),
        Mesh3d(meshes.add(Brush::default().mesh())),
        MeshMaterial3d(plain.add(base.clone())),
        hidden.clone(),
    ));
    commands.spawn((
        Canvas::Pins,
        Shown::default(),
        Mesh3d(meshes.add(Brush::default().mesh())),
        MeshMaterial3d(over.add(OverScenery {
            base: StandardMaterial {
                depth_bias: 200.,
                ..base
            },
            extension: OnTop {},
        })),
        hidden,
    ));
}

fn wipe(mut paint: ResMut<Paint>) {
    paint.tiles.clear();
    paint.marks.clear();
    paint.pins.clear();
}

fn show(
    mut paint: ResMut<Paint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut canvases: Query<(&Canvas, &mut Shown, &Mesh3d, &mut Visibility)>,
) {
    let paint = &mut *paint;
    paint.tiles.append(&paint.marks);
    for (canvas, mut shown, mesh, mut visibility) in &mut canvases {
        let brush = match canvas {
            Canvas::Floor => &paint.tiles,
            Canvas::Pins => &paint.pins,
        };
        let wanted = if brush.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        visibility.set_if_neq(wanted);
        // A still scene keeps its mesh. An empty one is hidden, so it needs none.
        if !brush.is_empty() && shown.0 != *brush {
            shown.0.clone_from(brush);
            if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
                *mesh = brush.mesh();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(brush: &Brush) -> f32 {
        brush
            .corners
            .chunks(3)
            .map(|t| {
                let [a, b, c] = std::array::from_fn(|i| Vec3::from(brush.points[t[i] as usize]));
                (b - a).cross(c - a).length() / 2.
            })
            .sum()
    }

    #[test]
    fn an_area_edge_is_one_band_without_gaps_or_overlaps() {
        // An L of three cells: a border `w` wide covers the perimeter less its corners.
        let cells = BTreeSet::from([(0, 0), (1, 0), (0, 1)]);
        let w = 0.1;
        let mut brush = Brush::default();
        brush.region(&cells, 0., w, Color::WHITE, Color::WHITE);
        // Eight sides, five outer corners counted twice, one inner corner added.
        let expected = 8. * w - 5. * w * w + w * w;
        assert!((area(&brush) - expected).abs() < 1e-4, "{}", area(&brush));
        // Nothing leaves the cells.
        for p in &brush.points {
            assert!((0. ..=2.).contains(&p[0]) && (0. ..=2.).contains(&p[2]));
        }
    }

    #[test]
    fn a_tile_stays_inside_its_cell() {
        let mut brush = Brush::default();
        brush.tile(Vec3::ZERO, 0.46, Color::WHITE);
        brush.frame(Vec3::ZERO, 0.46, 0.06, Color::WHITE);
        assert!(!brush.is_empty());
        for p in &brush.points {
            assert!(p[0].abs() <= 0.461 && p[2].abs() <= 0.461);
        }
    }
}
