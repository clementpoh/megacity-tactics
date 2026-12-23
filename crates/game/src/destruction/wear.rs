//! Persistent branching cracks. Use the resolved surface in local coordinates.
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{Palette, Scars, Scenery};

use crate::city::fittings::{Fitting, Piece, motion::Moving};
use crate::visual::{Debris, Model, Visual};

pub(super) fn mark(
    commands: &mut Commands,
    cell: Entity,
    model: Visual,
    severity: f32,
    p: &Palette,
) {
    use Scenery::*;
    let glass = model.surface().debris == Debris::Glass;
    let cloth = matches!(model.model, Model::Scene(Stall | StallTeal));
    let root = commands
        .spawn((
            Name::new("Surface wear"),
            ChildOf(cell),
            Scars,
            Transform::IDENTITY,
            Visibility::Inherited,
        ))
        .id();
    if cloth {
        // The marks lift and fall with the canvas.
        commands
            .entity(root)
            .insert(crate::atmosphere::Detail::canvas(cell));
    }
    // These wear surfaces are on the moving head, not the fixed housing.
    if let Model::Built(Fitting::Furniture(
        piece @ (Piece::Machine | Piece::Rollers | Piece::ParcelTable),
    )) = model.model
    {
        commands.entity(root).insert(Moving::Fitting(piece));
    }
    let surface = |v: Vec2| {
        let Vec2 { x, y } = v;
        let h = model.surface().height;
        if let Some(depth) = model.pane_depth() {
            return Vec3::new(x, 0.51 * h + y * h * 0.7, depth);
        }
        match model.model {
            Model::Scene(Stall | StallTeal) => Vec3::new(
                x,
                h + 0.008 + 0.016 * (x * std::f32::consts::PI / 0.186).cos() - 0.81 * y * y,
                y,
            ),
            Model::Scene(StationPlanter) => Vec3::new(x, h + 0.002, y * 0.55 + 0.133),
            Model::Built(Fitting::Furniture(Piece::Machine)) => {
                Vec3::new(x * 0.18, h + 0.002, y * 0.18)
            }
            Model::Built(Fitting::Furniture(Piece::ParcelTable)) => {
                Vec3::new(x * 0.46, h + 0.002, y * 0.46)
            }
            Model::Built(Fitting::Furniture(Piece::Rollers)) => {
                Vec3::new(x * 0.46, h - 0.016, y * 0.4)
            }
            Model::Built(Fitting::Foot) => Vec3::new(x * 0.31, h + 0.002, y),
            Model::Built(Fitting::Landing) => Vec3::new(x, h + 0.002, y * 0.5 - 0.19),
            _ => Vec3::new(x, h + 0.002, y),
        }
    };
    let center = Vec2::new(-0.06, 0.02);
    let count = 3 + (severity * 5.) as usize;
    for i in 0..count {
        let a = i as f32 * 2.4 + 0.32;
        let dir = Vec2::from_angle(a);
        let length = (0.12 + 0.16 * severity) * (1. - 0.12 * (i % 3) as f32);
        let mut from = center;
        for j in 1..=5 {
            let to = center
                + dir * length * (j as f32 / 5.)
                + dir.perp() * (0.017 * (j as f32 * 2.6 + a).sin());
            let (start, end) = (surface(from), surface(to));
            let width = (0.022 - 0.003 * j as f32) * (0.65 + severity);
            commands.spawn((
                ChildOf(root),
                NotShadowCaster,
                Mesh3d(p.bar.clone()),
                MeshMaterial3d(if glass {
                    p.chalk.clone()
                } else {
                    p.dark.clone()
                }),
                Transform::from_translation((start + end) * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::X, (end - start).normalize()))
                    .with_scale(Vec3::new(start.distance(end) + width * 0.4, width, width)),
            ));
            from = to;
        }
    }
}
