//! The Ferrymen's crate (ADR 0053): on the floor where anyone can find it, or in the arms of
//! whoever has it.
use super::*;
use sim::battle::goods::Place;

/// Teal boards under an orange strap, like the clothes of the people who came for it.
const BOARDS: Color = Color::srgb_u8(0x2f, 0x7f, 0x7c);
const STRAP: Color = Color::srgb_u8(0xe0, 0x82, 0x2f);
const SIZE: Vec3 = Vec3::new(0.44, 0.3, 0.3);
/// Where a carrier holds it, from the middle of the figure: against the chest, below the hat
/// and the health pips.
const HELD: Vec3 = Vec3::new(0., 0.06, 0.24);

#[derive(Component)]
pub(super) struct Crate;

/// Where the crate is drawn. The squad was told which one to look for, so it always shows
/// on the floor. In a Ferryman's arms it is only as visible as they are.
fn shown_at(b: &Battle, memory: &FogMemory) -> Option<(GridPos, bool)> {
    let goods = b.goods()?;
    let at = goods.at()?;
    match goods.place() {
        Place::Carried(id) => {
            let ours = b.unit(id).is_some_and(|u| u.side() == Side::Squad);
            (ours || memory.visible.contains(&at)).then_some((at, true))
        }
        _ => Some((at, false)),
    }
}

/// What the mission panel says about it.
pub(super) fn line(b: &Battle, floor: impl Fn(u8) -> String) -> Option<String> {
    let goods = b.goods()?;
    Some(match goods.place() {
        Place::Floor(at) => format!("Ferrymen's crate · {}", floor(at.z)),
        Place::Carried(id) if b.unit(id).is_some_and(|u| u.side() == Side::Squad) => {
            format!("S{} has the crate", id.0)
        }
        Place::Carried(_) => "The Ferrymen have the crate".into(),
        Place::Shipped => "The crate is gone".into(),
        Place::Secured => "The crate is yours".into(),
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    sim: Res<BattleSim>,
    memory: Res<FogMemory>,
    playback: Res<CombatPlayback>,
    view: Option<Res<View>>,
    cut: Option<Res<crate::cutaway::Cutaway>>,
    figures: Query<(&UnitMarker, &Transform), Without<Crate>>,
    mut current: Query<(Entity, &mut Transform), With<Crate>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let battle = sim.battle();
    let place = battle
        .and_then(|b| shown_at(b, &memory))
        .filter(|&(at, held)| {
            view.as_ref().is_none_or(|v| v.0.shows(at.z))
                && (held || cut.as_ref().is_none_or(|c| !c.hides(at)))
        });
    let Some((at, held)) = place else {
        for (entity, _) in &current {
            commands.entity(entity).despawn();
        }
        return;
    };
    let storey = sim.storey();
    let holder = battle
        .and_then(Battle::goods)
        .and_then(|g| match g.place() {
            Place::Carried(id) => figures.iter().find(|(marker, _)| marker.0 == id),
            _ => None,
        });
    let resting = |p: GridPos| {
        storey
            .centre(p)
            .with_y(storey.floor(p.z) + SIZE.y / 2. + 0.03)
    };
    let carried = |figure: &Transform| figure.translation + figure.rotation * HELD;
    let mut wanted = match holder {
        Some((marker, figure)) => {
            let mut pos = carried(figure);
            if let Some((g, t)) = playback
                .gesture(marker.0)
                .filter(|(g, _)| g.task == hands::Task::Lift)
            {
                pos = resting(g.at).lerp(pos, hands::lift(t));
            }
            Transform::from_translation(pos).with_rotation(figure.rotation)
        }
        None if held => Transform::from_translation(storey.centre(at) + HELD),
        None => Transform::from_translation(resting(at)).with_rotation(Quat::from_rotation_y(0.35)),
    };
    if !held
        && let Some((id, blend)) = playback.lowering(hands::Load::Goods)
        && let Some((_, figure)) = figures.iter().find(|(m, _)| m.0 == id)
    {
        wanted.translation = carried(figure).lerp(wanted.translation, blend);
        wanted.rotation = figure.rotation.slerp(wanted.rotation, blend);
    }
    if let Some((_, mut transform)) = current.iter_mut().next() {
        transform.set_if_neq(wanted);
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };
    let mut paint = |base_color| {
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color,
            perceptual_roughness: 0.85,
            ..default()
        }))
    };
    let (boards, strap) = (paint(BOARDS), paint(STRAP));
    commands
        .spawn((
            Name::new("Ferrymen's crate"),
            Crate,
            Mesh3d(meshes.add(Cuboid::from_size(SIZE))),
            boards,
            wanted,
        ))
        .with_children(|p| {
            for x in [-0.12, 0.12] {
                p.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.05, SIZE.y + 0.02, SIZE.z + 0.02))),
                    strap.clone(),
                    Transform::from_xyz(x, 0., 0.),
                ));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{city::Campaign, path::find_path};

    #[test]
    fn the_panel_and_the_log_follow_the_crate() {
        let (campaign, _) = Campaign::prototype();
        let plan = (campaign.districts().iter())
            .find_map(|d| campaign.clone().launch(d.id).ok().filter(|p| p.goods))
            .unwrap();
        let mut sim = BattleSim::new(plan.start());
        let line = |sim: &BattleSim| line(sim.battle().unwrap(), |z| format!("L{}", z + 1));
        let at = sim.battle().unwrap().goods().unwrap().at().unwrap();
        let on_the_floor = format!("Ferrymen's crate · L{}", at.z + 1);
        assert_eq!(line(&sim), Some(on_the_floor.clone()));
        // The Ferrymen wait while the first agent walks to it.
        let me = UnitId(1);
        for _ in 0..300 {
            let b = sim.battle().unwrap();
            let unit = b.unit(me).unwrap();
            let ready = b.active() == Some(me);
            let command = if ready && b.beside_goods(sim.state().grid(), me) {
                let lift = Command::LiftGoods { unit: me };
                if b.check(sim.state().grid(), lift).is_ok() {
                    sim.send(lift);
                    break;
                }
                Command::EndTurn
            } else {
                let path = find_path(sim.state().grid(), unit.pos(), at, |p| {
                    p != at && !b.grid_free(p)
                });
                let step = path.and_then(|p| p.steps.first().copied());
                match step.map(|to| Command::Move { unit: me, to }) {
                    Some(step) if ready && b.check(sim.state().grid(), step).is_ok() => step,
                    _ => Command::EndTurn,
                }
            };
            sim.send(command);
        }
        assert_eq!(sim.refusal(), None);
        assert_eq!(line(&sim), Some("S1 has the crate".into()));
        sim.send(Command::LowerGoods { unit: me });
        assert!(line(&sim).unwrap().starts_with("Ferrymen's crate"));
        let log = sim.combat_log.all().join("\n");
        for said in ["S1 picked up the crate", "The crate is on the floor"] {
            assert!(log.contains(said), "{log}");
        }
    }
}
