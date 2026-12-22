//! Fixed views and a 30 fps walkthrough of the lift junction. Only the
//! isolated display grid loses a wall during the last comparison.
use super::*;
use megacity_tactics::playtest::ClockPart;
use megacity_tactics::{DrawnCells, MapGrid, View, battle_view::BattleSim, view::LevelView};
use sim::grid::GridPos;

pub(super) fn setup(app: &mut App, film: bool) {
    let (_, plan) = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "caisson")
        .unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    app.insert_resource(MapGrid(sim.start().grid().clone()))
        .insert_resource(View(LevelView::new(plan.location.levels()).at(1)))
        .insert_resource(sim);
    if film {
        app.add_systems(PostUpdate, reel.before(TransformSystems::Propagate));
    } else {
        app.add_systems(PostUpdate, frame.before(TransformSystems::Propagate));
    }
}

fn shot(index: usize, t: f32) -> Transform {
    let v = Vec3::new;
    let (eye, aim) = match index {
        0 => (v(4.75 + t * 1.45, 3.85, 5.24), v(13.4, 3.27, 9.36)),
        1 => (v(12.57, 2.16, 22.95 + t * 2.4), v(17.9, 4.9 - t * 6., 32.)),
        2 => (
            v(7.27 + t * 0.34, 1.39, 3.46 - t * 0.15),
            v(7.5, 0.745, 2.56),
        ),
        3 => (v(2.8, 10.9, 0.1), v(12.7, 1.43, 9.3)),
        4 => (v(-5., 17., -5.), v(12., 1.2, 12.)),
        _ => (v(9.31, 3.21, 8.3 + t * 1.7), v(11.5, 2.97, 9.5)),
    };
    Transform::from_translation(eye).looking_at(aim, Vec3::Y)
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
    *tick += 1;
    let Some(n) = tick.checked_sub(25) else {
        return;
    };
    let i = n / 20;
    if i >= 7 {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    *camera.0 = shot(i, 0.5);
    if n.is_multiple_of(20) {
        view.0 = if i == 4 {
            view.0.automatic()
        } else {
            view.0.at(1)
        };
        if i == 6 {
            let p = GridPos { x: 11, y: 9, z: 1 };
            assert_eq!(drawn.model(p), Some("Pier"));
            let hp = grid.0.get(p).unwrap().hp;
            grid.0.damage(p, hp);
        }
    }
    if n % 20 == 19 {
        capture(&mut commands, camera.1, &out, i);
    }
}

fn reel(
    mut clock: Query<(&ClockPart, &mut Transform, &mut Visibility), Without<Camera3d>>,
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
    let (index, t) = match n {
        0..=89 => (1, n as f32 / 89.),
        90..=179 => (0, (n - 90) as f32 / 89.),
        180..=239 => (5, (n - 180) as f32 / 59.),
        240..=389 => (2, (n - 240) as f32 / 149.),
        _ => {
            if pending.is_empty() {
                exit.write(AppExit::Success);
            }
            return;
        }
    };
    const FIRST: usize = 287;
    const SECOND: usize = 339;
    let stroke = |hit: usize| {
        let dt = n as f32 - hit as f32;
        if dt < 0. {
            (1. + dt / 5.).max(0.).powi(2)
        } else {
            (1. - dt / 13.).max(0.).powi(2)
        }
    };
    for (part, mut pose, mut visibility) in &mut clock {
        match part {
            ClockPart::Lever => {
                pose.rotation = Quat::from_rotation_z(-0.413 * (stroke(FIRST) + stroke(SECOND)))
            }
            ClockPart::FirstStamp if n < FIRST => *visibility = Visibility::Hidden,
            ClockPart::SecondStamp if n < SECOND => *visibility = Visibility::Hidden,
            _ => *visibility = Visibility::Inherited,
        }
    }
    let u = t * t * (3. - 2. * t);
    *camera.0 = if index == 2 {
        Transform::from_xyz(7.26 + 0.28 * u, 1.47, 3.61 - 0.135 * u)
            .looking_at(Vec3::new(7.5, 0.799, 2.56), Vec3::Y)
    } else {
        shot(index, u)
    };
    capture(&mut commands, camera.1, &out, n);
}
