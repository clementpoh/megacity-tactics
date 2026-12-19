//! Cut only the scenery between the tactical camera and a squad silhouette.
//! Mouse picking uses the last drawn cut. Neither sight nor memory changes.
use crate::{
    View,
    battle_view::{BattleSim, UnitMarker},
    fog::FogMemory,
};
use bevy::prelude::*;
use sim::{
    battle::Side,
    grid::{GridPos, PartKind},
};
use std::collections::BTreeSet;

#[derive(Resource, Default)]
pub struct Cutaway(BTreeSet<GridPos>);

impl Cutaway {
    pub(crate) fn selectable(&self, memory: &FogMemory, p: GridPos) -> bool {
        memory.knows(p) && !self.hides(p)
    }

    pub(crate) fn hides(&self, p: GridPos) -> bool {
        self.0.contains(&p)
    }
}

#[derive(Component)]
pub(crate) struct Extension(pub GridPos);

/// Intersect the camera-to-actor segment with the slab and rail. Pad the
/// horizontal footprint by a shoulder radius to catch partial obstruction.
fn blocks(eye: Vec3, centre: Vec3, cell: GridPos, bottom: f32, top: f32) -> bool {
    let x = f32::from(cell.x);
    let z = f32::from(cell.y);
    let delta = eye - centre;
    let mut enter = 0.0_f32;
    let mut leave = 1.0_f32;
    for (start, d, lo, hi) in [
        (centre.x, delta.x, x - 0.18, x + 1.18),
        (centre.z, delta.z, z - 0.18, z + 1.18),
        (centre.y, delta.y, bottom - 0.45, top + 0.39),
    ] {
        if d.abs() < 1e-5 {
            if !(lo..=hi).contains(&start) {
                return false;
            }
        } else {
            let a = (lo - start) / d;
            let b = (hi - start) / d;
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
        }
    }
    enter <= leave
}

pub(crate) fn update(
    sim: Res<BattleSim>,
    memory: Res<FogMemory>,
    view: Option<Res<View>>,
    cameras: Query<&Transform, With<Camera3d>>,
    agents: Query<(&UnitMarker, &Transform, &Visibility), Without<Extension>>,
    mut spans: Query<(&Extension, &mut Visibility)>,
    mut cut: ResMut<Cutaway>,
) {
    cut.0.clear();
    let Some(battle) = sim.battle() else { return };
    let Ok(camera) = cameras.single() else { return };
    if view.as_ref().is_some_and(|v| !v.0.shows(1)) {
        return;
    }
    // Page Up and deliberate upper-floor focus restore the entire deck.
    let upstairs = view.is_some_and(|v| v.0.focused_level().is_some());
    let squad = agents
        .iter()
        .filter(|(marker, _, vis)| {
            !upstairs
                && marker.1.z == 0
                && **vis != Visibility::Hidden
                && battle
                    .unit(marker.0)
                    .is_some_and(|u| u.side() == Side::Squad)
        })
        .map(|(_, transform, _)| transform.translation)
        .collect::<Vec<_>>();
    let rise = sim.storey().rise();
    let obstructs = |p, bottom, top| {
        squad
            .iter()
            .any(|&actor| blocks(camera.translation, actor, p, bottom, top))
    };
    if !squad.is_empty() {
        let grid = sim.state().grid();
        for (p, part) in grid.iter() {
            if p.z != 1 {
                continue;
            }
            let Some(part) = part else { continue };
            let wall = memory
                .layers(p)
                .map_or(part.kind == PartKind::Wall, |layers| {
                    layers
                        .iter()
                        .any(|(_, look)| matches!(look, crate::Look::Part(crate::Shape::Block, _)))
                });
            let top = if wall { rise + 1.42 } else { rise + 0.46 };
            if obstructs(p, rise - 0.114, top) && memory.knows(p) {
                cut.0.insert(p);
            }
        }
        // Keep footing beneath known occupants. Hidden actors cannot affect
        // the shape of a cut, even on previously explored terrain.
        for p in battle
            .units()
            .map(|u| u.pos())
            .chain(battle.crowd().present().iter().map(|c| c.pos()))
        {
            if memory.visible.contains(&p) {
                cut.0.remove(&p);
            }
        }
    }
    for (span, mut visibility) in &mut spans {
        visibility.set_if_neq(if obstructs(span.0, 0.61, rise + 0.35) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
