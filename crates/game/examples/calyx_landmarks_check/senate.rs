//! The interrupted roll call. Only the study's display copy takes damage.
use super::*;
use megacity_tactics::{DrawnCells, MapGrid, View, battle_view::BattleSim, view::LevelView};
use sim::grid::GridPos;

const SEAT: GridPos = GridPos { x: 13, y: 14, z: 0 };

pub(super) fn setup(app: &mut App, movie: bool) {
    let (_, plan) = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "senate")
        .unwrap();
    let mut sim = BattleSim::new(prototype_state());
    sim.launch(plan);
    app.insert_resource(MapGrid(sim.start().grid().clone()))
        .insert_resource(View(LevelView::new(plan.location.levels()).at(0)))
        .insert_resource(sim);
    if movie {
        app.add_systems(PostUpdate, reel.before(TransformSystems::Propagate))
            .add_observer(cast_vote);
    } else {
        app.add_systems(PostUpdate, frame.before(TransformSystems::Propagate));
    }
}

#[allow(clippy::too_many_arguments)]
fn frame(
    mut tick: Local<usize>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
    mut grid: ResMut<MapGrid>,
    mut view: ResMut<View>,
    drawn: Res<DrawnCells>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let v = Vec3::new;
    let n = *tick;
    *tick += 1;
    let (eye, aim) = match n {
        0..=44 => (v(12.5, 1.16, 11.4), v(12.5, 4.56, 24.)),
        45..=64 => (v(2.1, 15.4, 2.7), v(13.4, 3.9, 15.3)),
        65..=84 => (v(-5., 17., -5.), v(12., 1., 12.)),
        85..=104 => (v(1.31, 1.83, 3.19), v(1.5, 0.76, 2.5)),
        155.. => (v(12.5, 1.5, 8.5), v(12.5, 14.8, 14.5)),
        _ => (v(12.94, 1.23, 13.4), v(13.5, 0.64, 14.5)),
    };
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    match n {
        44 | 64 | 84 | 104 | 124 | 154 => capture(&mut commands, camera.1, &out, (n - 44) / 20),
        45 => view.0 = view.0.automatic(),
        65 => view.0 = view.0.at(0),
        125 => {
            assert_eq!(drawn.model(SEAT), Some("Seat"));
            let hp = grid.0.get(SEAT).unwrap().hp;
            grid.0.damage(SEAT, hp);
        }
        174 => capture(&mut commands, camera.1, &out, 6),
        175.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

#[derive(Event)]
struct Vote;

// Only this isolated capture can change a lens. Swap the one child's
// handle so the other chairs keep their shared, unlit glass.
fn cast_vote(
    _: On<Vote>,
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cells: Query<&megacity_tactics::CellPos>,
    lamps: Query<(Entity, &ChildOf), With<megacity_tactics::playtest::VotingLight>>,
) {
    let (lamp, _) = lamps
        .iter()
        .find(|(_, parent)| cells.get(parent.parent()).is_ok_and(|p| p.0 == SEAT))
        .expect("the empty chair must have a voting light");
    let lit = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 1., 0.71),
        emissive: LinearRgba::rgb(0.24, 7., 1.83),
        perceptual_roughness: 0.13,
        ..default()
    });
    commands
        .entity(lamp)
        .insert(MeshMaterial3d(lit))
        .with_child((
            PointLight {
                color: Color::srgb(0.28, 1., 0.58),
                intensity: 5100.,
                range: 0.78,
                radius: 0.052,
                ..default()
            },
            Transform::from_xyz(0., 0.095, 0.),
        ));
}

fn reel(
    mut tick: Local<usize>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    *tick += 1;
    let Some(n) = tick.checked_sub(45) else {
        return;
    };
    let v = Vec3::new;
    let ease = |start: usize, len: usize| {
        let t = ((n - start) as f32 / len as f32).min(1.);
        t * t * (3. - 2. * t)
    };
    let (eye, aim) = match n {
        0..=89 => {
            let t = ease(0, 94);
            (
                v(12.5, 1.37, 10.89 + t * 1.98),
                v(12.5, 8.94 - t * 5.66, 24.),
            )
        }
        90..=161 => {
            let t = ease(90, 76);
            (v(11.83 - 0.63 * t, 1.35, 11.39), v(11.48, 0.79, 10.52))
        }
        162..=236 => {
            let t = ease(162, 80);
            (
                v(1.34 + t * 0.27, 1.46 - 0.24 * t, 3.08 - 0.09 * t),
                v(1.55, 0.68, 2.61),
            )
        }
        237..=389 => {
            let t = ease(237, 147);
            (
                v(13.05 + 0.48 * t, 1.17 - 0.16 * t, 12.34 + 1.19 * t),
                v(13.5 + 0.25 * t, 0.69 + 0.078 * t, 14.44 - 0.13 * t),
            )
        }
        _ => {
            if pending.is_empty() {
                exit.write(AppExit::Success);
            }
            return;
        }
    };
    if n == 305 {
        commands.trigger(Vote);
    }
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    capture(&mut commands, camera.1, &out, n);
}
