//! A personal impression belongs on the tile, never on a targetable unit.
//! Reproject every frame, but only ask for paths again after a command.
use super::{callouts::Covered, *};
use crate::knack_icons::KnackIcons;
use sim::soldiers::Knack;

#[derive(Component)]
pub(super) struct Impression(Knack, GridPos);

#[derive(Default)]
pub(super) struct Cache {
    revision: Option<(u64, u64)>,
    marks: Vec<(Knack, GridPos)>,
}

impl Cache {
    fn refresh(&mut self, sim: &BattleSim) {
        let now = (sim.generation(), sim.version());
        if self.revision.replace(now) != Some(now) {
            self.marks = sim
                .battle()
                .and_then(|b| b.active().map(|id| b.uncanny_marks(sim.state().grid(), id)))
                .unwrap_or_default();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    mut commands: Commands,
    sim: Res<BattleSim>,
    icons: Res<KnackIcons>,
    covered: Covered,
    mut cache: Local<Cache>,
    (view, cut): (Option<Res<View>>, Option<Res<crate::cutaway::Cutaway>>),
    cameras: Query<(&Camera, &Transform), With<Camera3d>>,
    mut drawn: Query<(Entity, &Impression, &mut Node)>,
) {
    cache.refresh(&sim);
    let mut wanted = BTreeMap::new();
    if !covered.get()
        && let Ok((camera, eye)) = cameras.single()
    {
        let eye = GlobalTransform::from(*eye);
        for &(k, p) in &cache.marks {
            if view.as_ref().is_some_and(|v| !v.0.shows(p.z))
                || cut.as_ref().is_some_and(|c| c.hides(p))
            {
                continue;
            }
            if let Ok(point) = camera.world_to_viewport(&eye, sim.storey().centre(p)) {
                wanted.insert(p, (k, point));
            }
        }
    }
    let place = |node: &mut Node, at: Vec2| {
        node.left = px(at.x);
        node.top = px(at.y + 3.);
    };
    for (entity, mark, mut node) in &mut drawn {
        if let Some(&(k, at)) = wanted.get(&mark.1)
            && k == mark.0
        {
            wanted.remove(&mark.1);
            place(&mut node, at);
        } else {
            commands.entity(entity).despawn();
        }
    }
    for (p, (knack, at)) in wanted {
        let color = match knack {
            Knack::HeatSense | Knack::ColdReader | Knack::BadFeeling => hud::CORAL,
            Knack::WaterReader | Knack::Undertow => Color::srgb(0.43, 0.86, 1.),
            _ => hud::GOLD,
        };
        let mut node = Node {
            position_type: PositionType::Absolute,
            padding: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(4)),
            ..default()
        };
        place(&mut node, at);
        commands.spawn((
            Impression(knack, p),
            node,
            UiTransform::from_translation(Val2::percent(-50., 0.)),
            GlobalZIndex(-2),
            BackgroundColor(hud::INK.with_alpha(0.88)),
            children![icons.icon(knack, 16., color)],
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::battle::Unit;
    use sim::grid::{MapPart, Material, TileGridBuilder};
    use sim::soldiers::{Knacks, Lineup, Roster};

    #[test]
    fn uncanny_hints_follow_the_active_agent_and_restart() {
        let mut floor = TileGridBuilder::new(5, 1, 1);
        let at = |x| GridPos { x, y: 0, z: 0 };
        for x in 0..5 {
            floor.place(
                at(x),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    hp: 10,
                    owner: None,
                    value: 0,
                    embedded: None,
                },
            );
        }
        let mut agent = Roster::default().members()[0].soldier;
        agent.knacks = Knacks::checked(Knack::ALL.map(|k| {
            if k == Knack::BadFeeling {
                k.threshold()
            } else {
                0
            }
        }))
        .unwrap();
        let b = Battle::new(vec![
            Unit::with_facing(UnitId(1), Side::Squad, at(3), 10, 8, Facing::East),
            Unit::new(UnitId(10), Side::Enemy, at(1), 8, 4).with_kind(UnitKind::Window),
        ])
        .with_lineup(Lineup::checked([Some(agent)]).unwrap());
        let mut sim = BattleSim::new(SimState::mission(floor.build(), 3, b, 0));
        let mut cache = Cache::default();
        cache.refresh(&sim);
        assert_eq!(cache.marks, [(Knack::BadFeeling, at(3))]);
        sim.send(Command::EndTurn);
        cache.refresh(&sim);
        assert!(cache.marks.is_empty());
        sim.restart();
        cache.refresh(&sim);
        assert_eq!(cache.marks, [(Knack::BadFeeling, at(3))]);
    }
}
