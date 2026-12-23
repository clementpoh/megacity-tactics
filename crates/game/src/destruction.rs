//! Damage follows the displayed map, including delayed changes. The intact
//! scene is still available before sync_map, the new rubble and fog after it.
mod collapse;
mod debris;
mod wear;

use std::collections::BTreeMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use sim::grid::{GridPos, PartKind};

use crate::battle_view::{BattleSim, CivilianMarker, CivilianState};
use crate::fog::FogMemory;
use crate::models::motion::{CivilianMotion, WalkMotion};
use crate::visual::{Model, Visual};
use crate::{DrawnCells, Layer, MapBlueprint, MapGrid, Scenery, View};

pub(super) use debris::{Palette, animate, materials};

#[derive(Resource, Default)]
pub(super) struct Changes {
    generation: Option<u64>,
    // An impact happens when live HP drops. Remembered wear can change later,
    // when the squad gets sight of the part again.
    damaged: BTreeMap<GridPos, (u16, u16)>,
    pending: BTreeMap<GridPos, Change>,
}

struct Change {
    pos: GridPos,
    original: Visual,
    remaining: f32,
    hit: bool,
    panels: Vec<collapse::Panel>,
}

pub(super) fn observe(
    memory: Option<Res<FogMemory>>,
    grid: Res<MapGrid>,
    blueprint: Res<MapBlueprint>,
    sim: Option<Res<BattleSim>>,
    drawn: Res<DrawnCells>,
    mut changes: ResMut<Changes>,
    panels: collapse::Panels,
) {
    if !grid.is_changed() {
        return;
    }
    let generation = sim.as_ref().map_or(0, |s| s.generation());
    let fresh = changes.generation.replace(generation) != Some(generation);
    if fresh {
        changes.pending.clear();
    }
    let original = sim.as_ref().map_or(&blueprint.0, |s| s.start().grid());
    let mut damaged = BTreeMap::new();
    for (pos, part) in grid.0.iter() {
        // A sliding rack trades places with the floor in its other bay.
        // Compare HP with the same part, or a move alone leaves cracks.
        let origin = match (original.device(pos), grid.0.device(pos)) {
            (Some(sim::grid::Device::Shelf(q)), None)
                if grid.0.device(q) == Some(sim::grid::Device::Shelf(pos)) =>
            {
                q
            }
            (None, Some(sim::grid::Device::Shelf(q)))
                if original.device(q) == Some(sim::grid::Device::Shelf(pos)) =>
            {
                q
            }
            _ => pos,
        };
        let (Some(part), Some(start)) = (part, original.get(origin)) else {
            continue;
        };
        if start.kind == PartKind::Rubble {
            continue;
        }
        let hp = memory
            .as_ref()
            .and_then(|f| f.remembered_hp(pos))
            .unwrap_or(part.hp);
        let (old, previous_live) = changes
            .damaged
            .get(&pos)
            .copied()
            .unwrap_or((start.hp, start.hp));
        if part.hp < start.hp || hp < start.hp {
            damaged.insert(pos, (hp, part.hp));
        }
        if old == hp && (!fresh || old == start.hp) {
            continue;
        }
        let Some(&(_, Some(model), root)) = drawn.0.get(&(pos, Layer::Part)) else {
            continue;
        };
        let hit = !fresh && hp < old && part.hp < previous_live;
        let detached = if hit
            && part.kind == PartKind::Rubble
            && let Model::Scene(scene) = model.model
        {
            panels.copy(root, scene)
        } else {
            Vec::new()
        };
        changes.pending.insert(
            pos,
            Change {
                pos,
                original: model,
                remaining: f32::from(hp) / f32::from(start.hp),
                hit,
                panels: detached,
            },
        );
    }
    changes.damaged = damaged;
}

// Both marks on standing scenery and the pieces that settle on rubble
// belong to the cell, so a redraw or repair can remove them together.
#[derive(Component)]
pub(super) struct Scars;

#[derive(Component)]
pub(super) struct Impact {
    pos: GridPos,
    age: f32,
}

#[derive(SystemParam)]
pub(super) struct Sight<'w> {
    view: Res<'w, View>,
    fog: Option<Res<'w, FogMemory>>,
}

impl Sight<'_> {
    fn shows(&self, pos: GridPos) -> bool {
        self.view.0.shows(pos.z) && self.fog.as_ref().is_none_or(|f| f.visible.contains(&pos))
    }
}

pub(super) fn display(
    mut commands: Commands,
    mut changes: ResMut<Changes>,
    (drawn, grid): (Res<DrawnCells>, Res<MapGrid>),
    palette: Res<Palette>,
    sight: Sight,
    scars: Query<(Entity, &ChildOf), With<Scars>>,
    mut crowd: Query<(
        &CivilianMarker,
        &Visibility,
        &WalkMotion,
        &mut CivilianMotion,
    )>,
) {
    if changes.pending.is_empty() {
        return;
    }
    // Keep the previously seen wear until the part comes back into view.
    // Never play a missed impact on rediscovery.
    let ready = changes.pending.extract_if(.., |&pos, change| {
        if !sight.shows(pos) {
            change.hit = false;
            change.panels.clear();
            return change.remaining == 0. || change.remaining >= 1.;
        }
        true
    });
    for (_, change) in ready {
        let pos = change.pos;
        let Some(&(_, Some(model), cell)) = drawn.0.get(&(pos, Layer::Part)) else {
            continue;
        };
        for (entity, parent) in &scars {
            if parent.parent() == cell {
                commands.entity(entity).despawn();
            }
        }
        if change.remaining >= 1. {
            continue;
        }
        let destroyed = change.remaining == 0.;
        if !destroyed {
            wear::mark(&mut commands, cell, model, 1. - change.remaining, &palette);
        }
        if !change.hit {
            continue;
        }
        let rotation = if destroyed {
            change.original.rotation
        } else {
            Quat::IDENTITY
        };
        let root = commands
            .spawn((
                Name::new("Scenery impact"),
                ChildOf(cell),
                Scars,
                Impact { pos, age: 0. },
                Transform::from_rotation(rotation),
                Visibility::Inherited,
            ))
            .id();
        debris::scatter(&mut commands, root, &palette, change);
        for (marker, visibility, walk, mut motion) in &mut crowd {
            let CivilianMarker(id, from, look) = *marker;
            if look.state == CivilianState::Witness
                || look.press
                || walk.segment().is_some()
                || *visibility == Visibility::Hidden
                || from.z != pos.z
            {
                continue;
            }
            let dx = f32::from(from.x.abs_diff(pos.x));
            let dy = f32::from(from.y.abs_diff(pos.y));
            let distance = dx.hypot(dy);
            if distance <= 2.5 && sim::fog::sees(&grid.0, from, pos) {
                motion.startle(id, distance, destroyed);
            }
        }
    }
}
