//! Salvage the moving portions of the old scene before its cell is replaced.
//! Only handles and local transforms survive. No second scene load is needed.
use std::f32::consts::PI;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Scenery;

#[derive(SystemParam)]
pub(crate) struct Panels<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    nodes: Query<'w, 's, (&'static Name, &'static Transform)>,
    meshes: Query<'w, 's, (&'static Mesh3d, &'static MeshMaterial3d<StandardMaterial>)>,
}

pub(super) struct Panel {
    pub(super) section: Section,
    pub(super) mesh: Mesh3d,
    pub(super) material: MeshMaterial3d<StandardMaterial>,
    pub(super) rest: Transform,
}

impl Panels<'_, '_> {
    pub(super) fn copy(&self, root: Entity, model: Scenery) -> Vec<Panel> {
        let mut out = Vec::new();
        for node in self.children.iter_descendants(root) {
            let Ok((name, &rest)) = self.nodes.get(node) else {
                continue;
            };
            let Some(section) = Section::from_node(model, name.as_str()) else {
                continue;
            };
            // A named glTF node owns one or more mesh primitive children.
            for child in self.children.iter_descendants(node) {
                if let Ok((mesh, material)) = self.meshes.get(child) {
                    out.push(Panel {
                        section,
                        mesh: mesh.clone(),
                        material: material.clone(),
                        rest,
                    });
                }
            }
        }
        out
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Section {
    Canvas(f32),
    Post(f32),
    Counter,
    Frame,
    Slab,
}

impl Section {
    fn from_node(model: Scenery, name: &str) -> Option<Self> {
        use Scenery::*;
        match (model, name) {
            (
                Stall | StallTeal,
                "counter" | "slats" | "worktop" | "trays" | "tags" | "crate" | "crate_top",
            ) => Some(Self::Counter),
            (Stall | StallTeal, "post_a") => Some(Self::Post(-1.)),
            (Stall | StallTeal, "post_b") => Some(Self::Post(1.)),
            (Stall | StallTeal, n) => {
                let stripe = n
                    .strip_prefix("cover_")
                    .or_else(|| n.strip_prefix("skirt_"))?;
                let i = ["a", "b", "c", "d", "e"]
                    .iter()
                    .position(|s| *s == stripe)?;
                Some(Self::Canvas(i as f32 - 2.))
            }
            (
                ShopTea | ShopBakery | ShopFlorist,
                "cap" | "hatch" | "awning" | "stripes" | "rail",
            ) => Some(Self::Slab),
            (
                ShopTea | ShopBakery | ShopFlorist,
                "body" | "fins" | "panel" | "sign_frame" | "sign_panel" | "lettering" | "recess"
                | "worktop" | "shelf" | "grille" | "back_glass" | "back_slats",
            ) => Some(Self::Frame),
            (GlassProp | GlassWall, "mullions" | "crown" | "trim") => Some(Self::Frame),
            (
                Wall | WoodWall | StationWall | StationSign,
                "cap" | "hatch" | "access" | "skylight" | "louvers" | "rail" | "soffit",
            ) => Some(Self::Slab),
            (
                Wall | WoodWall | StationWall | StationSign,
                "body" | "panel" | "fins" | "joint" | "vents" | "recess" | "glaze" | "sign_frame"
                | "sign_panel" | "lettering",
            ) => Some(Self::Frame),
            _ => None,
        }
    }

    pub(super) fn collapse(self, rest: Transform, age: f32) -> Transform {
        let t = (age / 0.47).min(1.);
        let fall = t * t * (3. - 2. * t);
        let sink = (1. - fall).max(0.001);
        let (anchor, offset, tilt, scale) = match self {
            Self::Canvas(i) => return fold(i, rest, age),
            Self::Post(side) => (
                Vec3::new(side * 0.391, 0.40, 0.),
                Vec3::NEG_Y * 0.22,
                side * 1.38,
                Vec3::splat((1. - t.powi(5)).max(0.001)),
            ),
            Self::Counter => (
                Vec3::Y * 0.17,
                Vec3::new(-0.08, -0.09, 0.06),
                -0.16,
                Vec3::new(1., sink, 1.),
            ),
            Self::Frame => (
                Vec3::Y * 0.18,
                Vec3::new(0.05, -0.14, 0.),
                -0.15,
                Vec3::new(1., sink, 1.),
            ),
            Self::Slab => (
                Vec3::Y * 0.9,
                Vec3::new(-0.1, -0.82, 0.03),
                0.32,
                Vec3::splat((1. - t.powi(4)).max(0.001)),
            ),
        };
        let rotation = Quat::from_rotation_z(tilt * fall);
        Transform::from_translation(anchor + offset * fall - rotation * (anchor * scale))
            .with_rotation(rotation)
            .with_scale(scale)
            .mul_transform(rest)
    }
}

// Hinge neighboring stripes on their shared seam. The accordion folds
// compact the fabric as one side drops first, leaving a strip on the rubble.
fn fold(strip: f32, rest: Transform, age: f32) -> Transform {
    let t = (age / 0.63).clamp(0., 1.);
    let f = t * t * (3. - 2. * t);
    let tilt = if strip.abs() == 1. { -1. } else { 1. };
    let angle = f * tilt * 0.82;
    let center = Vec3::new(strip * 0.186, 0.935, 0.);
    let bank = Quat::from_rotation_y(0.35 * f) * Quat::from_rotation_z(0.31 * (f * PI).sin());
    let drop = Vec3::new(-0.08 * f, 0.935 - 0.669 * f, -0.19 * f)
        + bank * (Vec3::X * center.x * angle.cos());
    let rotation = bank * Quat::from_rotation_z(angle);
    let scale = Vec3::new(1., 1. - 0.69 * f, 1. - 0.55 * f);
    Transform::from_translation(drop - rotation * (center * scale))
        .with_rotation(rotation)
        .with_scale(scale)
        .mul_transform(rest)
}
