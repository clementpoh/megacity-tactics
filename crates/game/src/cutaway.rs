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
    fn keep_footing(&mut self, battle: &sim::battle::Battle, memory: &FogMemory) {
        // Keep footing beneath known occupants. Hidden actors cannot affect
        // the shape of a cut, even on previously explored terrain.
        for p in battle
            .units()
            .flat_map(|u| u.cells())
            .chain(battle.crowd().present().iter().map(|c| c.pos()))
        {
            if memory.visible.contains(&p) {
                self.0.remove(&p);
            }
        }
    }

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
    // Explicit focus restores the entire selected deck. Level visibility
    // already took care of hiding higher extensions this frame.
    if view.is_some_and(|v| v.0.focused_level().is_some()) {
        return;
    }
    let squad = agents
        .iter()
        .filter(|(marker, _, vis)| {
            **vis != Visibility::Hidden
                && battle
                    .unit(marker.0)
                    .is_some_and(|u| u.side() == Side::Squad)
        })
        .map(|(marker, transform, _)| (marker.1.z, transform.translation))
        .collect::<Vec<_>>();
    let storey = sim.storey();
    let obstructs = |p: GridPos, bottom, top| {
        squad
            .iter()
            .any(|&(z, actor)| z < p.z && blocks(camera.translation, actor, p, bottom, top))
    };
    if !squad.is_empty() {
        let grid = sim.state().grid();
        for (p, part) in grid.iter() {
            if p.z == 0 || !memory.knows(p) {
                continue;
            }
            let Some(part) = part else { continue };
            let tall = memory.layers(p).map_or(
                matches!(part.kind, PartKind::Wall | PartKind::Prop),
                |layers| {
                    layers.iter().any(|(_, look)| {
                        matches!(
                            look,
                            crate::Look::Part(crate::Shape::Block | crate::Shape::Low, _)
                        )
                    })
                },
            );
            let base = storey.base(p.z);
            let top = base + if tall { 1.46 } else { 0.46 };
            if obstructs(p, base - 0.114, top) {
                cut.0.insert(p);
            }
        }
        cut.keep_footing(battle, &memory);
    }
    for (span, mut visibility) in &mut spans {
        let above = GridPos {
            z: span.0.z + 1,
            ..span.0
        };
        visibility.set_if_neq(
            if obstructs(
                above,
                storey.base(span.0.z) + 0.61,
                storey.base(above.z) + 0.43,
            ) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_keeps_only_the_visible_part_of_a_large_footprint() {
        let state = sim::battle::bulwark_study();
        let b = state.battle().unwrap();
        let body = b.unit(sim::turn::UnitId(10)).unwrap();
        let mut cut = Cutaway(body.cells().collect());
        let mut memory = FogMemory::default();
        memory.visible.extend(body.cells().skip(1));
        cut.keep_footing(b, &memory);
        assert_eq!(cut.0, BTreeSet::from([body.pos()]));
    }
}
