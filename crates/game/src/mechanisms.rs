//! Animate only changes witnessed in consecutive map publications.
//! The authoritative grid and picking already use the destination.
use super::*;
use sim::grid::{Device, Fixture};
use std::collections::BTreeSet;

#[derive(Component, Copy, Clone)]
pub(crate) enum Moving {
    Leaf(f32),
    Fabric,
    Shelf,
}

impl Moving {
    pub(crate) fn pose(self, rotation: Quat, open: f32, offset: Vec3) -> Transform {
        let mut t = Transform::from_rotation(rotation);
        match self {
            Self::Leaf(side) => {
                t.scale.x = 1. - 0.92 * open;
                t.translation = rotation * Vec3::X * (side * 0.425 * open);
            }
            Self::Fabric => {
                t.scale.x = 1. - 0.84 * open;
                t.translation = rotation * Vec3::NEG_X * (0.46 * (1. - t.scale.x));
            }
            Self::Shelf => t.translation = offset,
        }
        t
    }
}

#[derive(Default)]
pub(super) struct History {
    visible: Option<BTreeSet<GridPos>>,
    initialized: bool,
}

#[derive(Clone, Copy)]
enum Motion {
    Panels { opening: bool },
    Shelf(Vec3),
    Span { toward: Vec3, retract: bool },
    Recede,
}
#[derive(Component)]
pub(super) struct Travel {
    generation: u64,
    elapsed: f32,
    motion: Motion,
}
impl Travel {
    pub(super) fn departing(&self) -> bool {
        matches!(
            self.motion,
            Motion::Span { retract: true, .. } | Motion::Recede
        )
    }
}

impl History {
    pub(super) fn changes(
        &mut self,
        grid: &TileGrid,
        drawn: &DrawnCells,
        fog: Option<&fog::FogMemory>,
        generation: u64,
    ) -> BTreeMap<(GridPos, Layer), Travel> {
        let previous = std::mem::replace(&mut self.visible, fog.map(|f| f.visible.clone()));
        let mut changes = BTreeMap::new();
        if !std::mem::replace(&mut self.initialized, true) || drawn.0.is_empty() || !grid.fitted() {
            return changes;
        }
        let seen = |p: &GridPos| {
            previous.as_ref().is_none_or(|s| s.contains(p))
                && fog.is_none_or(|f| f.visible.contains(p))
        };
        let delta = |a: GridPos, b: GridPos| {
            Vec3::new(
                f32::from(a.x) - f32::from(b.x),
                0.,
                f32::from(a.y) - f32::from(b.y),
            )
        };
        let before = |p| drawn.0.get(&(p, Layer::Part))?.1.map(|v| v.detail);
        let mut add = |p, l, motion| {
            changes.insert(
                (p, l),
                Travel {
                    generation,
                    motion,
                    elapsed: 0.,
                },
            );
        };
        for &(p, f) in grid.fixtures() {
            if !seen(&p) || grid.fixture(p) != Some(f) {
                continue;
            }
            match f {
                Fixture::Device(Device::Door | Device::Locked | Device::Curtain) => {
                    let Some(old) = before(p).and_then(|d| d.open()) else {
                        continue;
                    };
                    if let Some(opening) = city::fittings::Detail::observe(grid, p).open()
                        && opening != old
                    {
                        add(p, Layer::Part, Motion::Panels { opening });
                    }
                }
                Fixture::Device(Device::Shelf(q))
                    if seen(&q) && before(q).is_some_and(|d| d.rack()) =>
                {
                    add(p, Layer::Part, Motion::Shelf(delta(q, p)));
                }
                Fixture::Device(Device::Bridge(q) | Device::Hatch(q)) if seen(&q) => {
                    let retract = grid.folded(q);
                    if retract == drawn.look(q, Layer::Part).is_some()
                        && (retract || grid.get(q).is_some_and(|part| part.kind == PartKind::Floor))
                    {
                        add(
                            q,
                            Layer::Part,
                            Motion::Span {
                                toward: delta(p, q),
                                retract,
                            },
                        );
                    }
                }
                _ => {}
            }
        }
        for (&(p, l), &(look, _, _)) in &drawn.0 {
            if l == Layer::Surface
                && matches!(
                    look,
                    Look::Surface(SurfaceShade::Water | SurfaceShade::Electrified)
                )
                && seen(&p)
                && !grid.permanent_pool(p)
                && grid.surface(p).is_none()
                && grid.get(p).is_some()
            {
                add(p, l, Motion::Recede);
            }
        }
        changes
    }
}

type MovingCell = (
    Entity,
    &'static CellPos,
    &'static mut Travel,
    &'static mut Transform,
    Option<&'static Children>,
);

pub(super) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    sim: Option<Res<battle_view::BattleSim>>,
    memory: Option<Res<fog::FogMemory>>,
    mut cells: Query<MovingCell, Without<Moving>>,
    mut parts: Query<(&Moving, &mut Transform)>,
) {
    for (id, pos, mut travel, mut pose, children) in &mut cells {
        travel.elapsed += time.delta_secs();
        let hidden = sim
            .as_ref()
            .is_some_and(|s| s.generation() != travel.generation)
            || memory.as_ref().is_some_and(|m| !m.visible.contains(&pos.0));
        let t = if hidden {
            1.
        } else {
            (travel.elapsed / 0.36).min(1.)
        };
        let eased = t * t * (3. - 2. * t);
        match travel.motion {
            Motion::Panels { .. } | Motion::Shelf(_) => {
                let opening = matches!(travel.motion, Motion::Panels { opening: true });
                let offset = if let Motion::Shelf(v) = travel.motion {
                    v * (1. - eased)
                } else {
                    Vec3::ZERO
                };
                for child in children.into_iter().flatten() {
                    if let Ok((piece, mut part)) = parts.get_mut(*child) {
                        *part = piece.pose(
                            part.rotation,
                            if opening { eased } else { 1. - eased },
                            offset,
                        );
                    }
                }
            }
            Motion::Span { toward, retract } => {
                let a = if retract { eased } else { 1. - eased };
                let base = sim
                    .as_ref()
                    .map(|s| s.storey())
                    .unwrap_or_default()
                    .base(pos.0.z);
                let rest = Vec3::new(f32::from(pos.0.x) + 0.5, base, f32::from(pos.0.y) + 0.5);
                pose.translation = rest + toward * (0.5 * a) - Vec3::Y * (0.20 * a);
                pose.scale = Vec3::ONE - toward.abs() * (0.999 * a);
            }
            Motion::Recede => {
                let size = 1. - 0.999 * eased;
                pose.scale = Vec3::new(size, 1., size);
                pose.translation.y -= time.delta_secs() * 0.1;
            }
        }
        if t >= 1. {
            if travel.departing() {
                commands.entity(id).despawn();
            } else {
                commands.entity(id).remove::<Travel>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_parts_settle_and_disappearing_cells_leave_no_duplicate() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(180));
        app.insert_resource(time).add_systems(Update, animate);
        let p = CellPos(GridPos { x: 1, y: 1, z: 1 });
        let travel = |motion| Travel {
            motion,
            generation: 0,
            elapsed: 0.,
        };
        let shelf = app
            .world_mut()
            .spawn((p, Transform::IDENTITY, travel(Motion::Shelf(Vec3::NEG_X))))
            .id();
        let rack = app
            .world_mut()
            .spawn((ChildOf(shelf), Moving::Shelf, Transform::IDENTITY))
            .id();
        let span = app
            .world_mut()
            .spawn((
                p,
                Transform::IDENTITY,
                travel(Motion::Span {
                    toward: Vec3::X,
                    retract: true,
                }),
            ))
            .id();
        let spill = app
            .world_mut()
            .spawn((p, Transform::IDENTITY, travel(Motion::Recede)))
            .id();
        app.update();
        assert!((app.world().get::<Transform>(rack).unwrap().translation.x + 0.5).abs() < 0.001);
        assert!(app.world().get::<Transform>(span).unwrap().scale.x < 0.51);
        assert!(app.world().get::<Transform>(spill).unwrap().scale.z < 0.51);
        app.update();
        assert!(app.world().get_entity(spill).is_err() && app.world().get_entity(span).is_err());
        assert!(app.world().get::<Travel>(shelf).is_none());
        assert_eq!(
            *app.world().get::<Transform>(rack).unwrap(),
            Transform::IDENTITY
        );
    }

    #[test]
    fn rediscovery_does_not_replay_a_drain_in_fog() {
        let mut b = sim::grid::TileGridBuilder::new(3, 3, 1);
        let p = GridPos { x: 1, y: 1, z: 0 };
        b.place(
            p,
            sim::grid::MapPart {
                kind: PartKind::Floor,
                material: Material::Metal,
                hp: 5,
                value: 1,
                owner: None,
                embedded: None,
            },
        )
        .device(p, Device::Drain);
        let grid = b.build();
        let mut drawn = DrawnCells::default();
        drawn.0.insert(
            (p, Layer::Surface),
            (
                Look::Surface(SurfaceShade::Water),
                None,
                Entity::PLACEHOLDER,
            ),
        );
        let mut history = History::default();
        let mut memory = fog::FogMemory::default();
        history.changes(&grid, &drawn, Some(&memory), 1);
        memory.visible.insert(p);
        assert!(history.changes(&grid, &drawn, Some(&memory), 1).is_empty());
        assert_eq!(history.changes(&grid, &drawn, Some(&memory), 1).len(), 1);
    }
}
