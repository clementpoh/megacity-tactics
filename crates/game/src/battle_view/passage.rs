//! The lift camera tracks the staff gallery beyond the public floor. Its
//! occupant never blocks movement or participates in tactical targeting.
use super::*;
use sim::battle::taps::{ARCHIVE, Encounter, Identification, LAST, LIFT, Ledger, Passage, bay};
use sim::city::Changed;

pub(crate) fn outcome(t: Encounter) -> String {
    let name = t.who.name();
    match t.passage {
        // Nobody knows yet whose badge it was.
        Passage::Waiting if t.who != Changed::Tomas => {
            "Badge not read · Await next manifest".into()
        }
        Passage::Waiting => "Tomas missing · Await next manifest".into(),
        Passage::Walking(_) => format!("{name} seen · Contact lost"),
        Passage::Custody => format!("{name} in custody"),
        Passage::Departed => format!("{name} took the lift"),
    }
}

pub(crate) fn identification(t: Encounter) -> String {
    match t.identified {
        Some(Identification::Ren) => "Ren · “Two taps. That’s Tomas.”".into(),
        Some(Identification::LiftLog) => {
            format!("Two taps · Lift log matches {}", t.who.name())
        }
        None => "No sighting".into(),
    }
}

pub(crate) fn evidence(t: Encounter) -> String {
    let ledger = match t.ledger {
        Ledger::Archive => "Ledger left behind".to_owned(),
        Ledger::Taken => format!("{} took the ledger", t.who.name()),
        Ledger::Secured => "P. Das signed in below".to_owned(),
    };
    let signal = if t.traced {
        "Signal traced to B42"
    } else {
        "No trace"
    };
    format!("{ledger} · {signal}")
}

#[derive(Component)]
pub(super) struct Gallery(u64);
#[derive(Component)]
pub(super) struct Figure;

pub(super) fn gallery(
    mut commands: Commands,
    sim: Res<BattleSim>,
    paused: Option<Res<BattlePaused>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    gallery: Query<(Entity, &Gallery)>,
) {
    let battle = sim.battle().filter(|_| paused.is_none());
    let present = battle.is_some_and(|b| b.two_taps().is_some() || b.third_shift().is_some());
    let mut placed = false;
    for (id, root) in &gallery {
        if !present || root.0 != sim.generation() {
            commands.entity(id).despawn();
        } else {
            placed = true;
        }
    }
    if present
        && !placed
        && let (Some(mut meshes), Some(mut materials)) = (meshes, materials)
    {
        build(
            &mut commands,
            sim.generation(),
            &mut meshes,
            &mut materials,
            battle.and_then(Battle::third_shift).is_some(),
        );
    }
}

pub(super) fn sync(
    mut commands: Commands,
    sim: Res<BattleSim>,
    time: Res<Time>,
    assets: Option<Res<UnitAssets>>,
    mut actor: Query<(Entity, &mut WalkMotion, &mut Transform), With<Figure>>,
    paused: Option<Res<BattlePaused>>,
    mut heard: Local<Option<u64>>,
) {
    let battle = sim.battle().filter(|_| paused.is_none());
    let passage = battle.and_then(|b| {
        b.two_taps().map(|t| t.passage).or_else(|| {
            b.third_shift()?
                .gallery(b.round_number())
                .map(Passage::Walking)
        })
    });
    let destination = match passage {
        Some(Passage::Walking(x)) => {
            if *heard != Some(sim.generation()) {
                commands.insert_resource(crate::ambience::LiftCall);
                *heard = Some(sim.generation());
            }
            Some(bay(x))
        }
        Some(Passage::Custody) => Some(bay(LAST)),
        _ => None,
    };
    for (id, mut walk, mut pose) in &mut actor {
        if let Some(cell) = destination
            && walk.generation == sim.generation()
        {
            walk.push(cell, sim.state().grid());
            walk.advance(time.delta_secs());
            pose.translation = walk.translation() - Vec3::Z;
            return;
        }
        commands.entity(id).despawn();
    }
    if let Some(cell) = destination
        && let Some(assets) = assets
        && assets.models.contains_key(&Actor::Squad)
    {
        let walk = WalkMotion::at(cell, sim.generation(), sim.storey());
        let pose = Transform::from_translation(walk.translation() - Vec3::Z)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let mut entity = commands.spawn((Figure, pose, walk, Visibility::Inherited));
        assets.dress(&mut entity, None, ActorLook(Actor::Squad, Accent::Normal));
    }
}

fn build(
    commands: &mut Commands,
    generation: u64,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    below: bool,
) {
    let cube = meshes.add(Cuboid::default());
    let frame = materials.add(Color::srgb(0.09, 0.23, 0.26));
    let trim = materials.add(Color::srgb(0.88, 0.59, 0.29));
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.3, 0.79, 0.83, 0.24),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let light = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.91, 0.56),
        unlit: true,
        ..default()
    });
    let width = f32::from(LAST - LIFT + 1);
    let centre = f32::from(LIFT) + width / 2.;
    commands
        .spawn((
            Gallery(generation),
            Transform::default(),
            Visibility::Inherited,
        ))
        .with_children(|p| {
            let mut piece = |mat: &Handle<StandardMaterial>, at: [f32; 3], size: [f32; 3]| {
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_translation(at.into()).with_scale(size.into()),
                ));
            };
            piece(&frame, [centre, 0.1, -0.5], [width, 0.2, 1.]);
            piece(&glass, [centre, 0.72, -0.02], [width, 1.04, 0.025]);
            piece(&trim, [centre, 0.26, -0.04], [width, 0.07, 0.06]);
            piece(&frame, [centre, 0.29, -0.97], [width, 0.18, 0.06]);
            piece(&glass, [centre, 0.61, -0.97], [width, 0.46, 0.04]);
            if below {
                // Five brass slots on the clock housing, aligned to the roll bay.
                let x = f32::from(LAST) + 0.5;
                piece(&frame, [x, 1.13, -1.08], [1.02, 1.9, 0.14]);
                piece(&trim, [x, 2.06, -1.04], [1.12, 0.10, 0.22]);
                for slot in -2..=2 {
                    piece(
                        &light,
                        [x + slot as f32 * 0.17, 1.85, -0.99],
                        [0.1, 0.20, 0.04],
                    );
                }
            }
            for i in LIFT..=LAST {
                let x = f32::from(i) + 0.5;
                piece(&trim, [x - 0.5, 0.75, -0.02], [0.035, 1.1, 0.04]);
                piece(&light, [x, 0.91, -0.96], [0.82, 0.05, 0.05]);
                if matches!(i, LIFT | ARCHIVE | LAST) {
                    piece(&glass, [x, 0.93, -1.05], [0.98, 1.45, 0.08]);
                    for edge in [x - 0.46, x + 0.46] {
                        piece(&frame, [edge, 0.93, -1.05], [0.065, 1.45, 0.15]);
                    }
                    piece(&frame, [x, 1.42, -1.05], [0.98, 0.28, 0.15]);
                    piece(&trim, [x, 1.62, -1.05], [1., 0.09, 0.24]);
                    piece(&light, [x, 1.42, -0.94], [0.45, 0.08, 0.03]);
                }
            }
            piece(
                &trim,
                [centre + width / 2., 0.75, -0.02],
                [0.035, 1.1, 0.04],
            );
        });
}
