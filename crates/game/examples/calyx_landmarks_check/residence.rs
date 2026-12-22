//! East apartments. The damage study uses a display copy of the grid.
use super::*;
use megacity_tactics::{
    DrawnCells, MapGrid, View,
    battle_view::BattleSim,
    camera::{CameraRig, CameraTarget},
    playtest::FlatKey,
    view::LevelView,
};
use sim::grid::GridPos;

pub(super) fn setup(app: &mut App, film: bool) {
    let (_, plan) = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "residence")
        .unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    app.insert_resource(MapGrid(sim.start().grid().clone()))
        .insert_resource(View(LevelView::new(plan.location.levels()).at(0)))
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
        0 => (v(8.96 - 1.2 * t, 1.13, 23.84), v(5.58, 1.02, 26.15)),
        1 => (v(15.7 + 1.6 * t, 2.28, 24.19), v(19.2, 2.36, 32.6)),
        2 => (
            v(14.23 + 0.42 * t, 1.37, 3.42 - 0.18 * t),
            v(14.5, 0.793, 2.5),
        ),
        3 => (v(14.7, 7.6, 11.9), v(7.65, 0.58, 7.1)),
        4 => (v(-4., 18.3, 0.), v(12., 1.3, 12.)),
        5 => (v(11.95, 1.03, 5.48), v(12.48, 0.95, 13.)),
        _ => (v(15.13, 1.12, 3.99), v(14.5, 0.53, 2.5)),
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
    if i >= 8 {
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
            view.0.at(0)
        };
        if i == 7 {
            let p = GridPos { x: 14, y: 2, z: 0 };
            assert_eq!(drawn.model(p), Some("desk"));
            let hp = grid.0.get(p).unwrap().hp;
            grid.0.damage(p, hp);
        }
    }
    if n % 20 == 19 {
        capture(&mut commands, camera.1, &out, i);
    }
}

// A single unexplained movement in the last shot. Only the camera study
// moves the key. In play the steam is the only movement on the shelf.
#[allow(clippy::too_many_arguments)]
fn reel(
    mut rig: ResMut<CameraRig>,
    mut target: ResMut<CameraTarget>,
    mut key: Single<&mut Transform, (With<FlatKey>, Without<Camera3d>)>,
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
    // The reverse angle looks back towards the lift. Switch the cutaway
    // for the next frame at the same time as the camera cuts.
    if n == 179 {
        target.rig.rotate(std::f32::consts::PI);
        *rig = target.rig;
    }
    let ease = |start: usize, end: usize| {
        let t = (n.saturating_sub(start) as f32 / (end - start) as f32).min(1.);
        t * t * (3. - 2. * t)
    };
    let v = Vec3::new;
    *camera.0 = match n {
        0..=89 => Transform::from_xyz(16.61 + 1.55 * ease(0, 89), 1.03, 27.83)
            .looking_at(v(17.9, 1.83, 34.), Vec3::Y),
        90..=179 => shot(0, 0.18 + 0.82 * ease(90, 179)),
        180..=239 => Transform::from_xyz(15.36 - 0.21 * ease(180, 239), 1.12, 3.99)
            .looking_at(v(14.5, 0.53, 2.5), Vec3::Y),
        240..=389 => {
            let t = ease(240, 365);
            let slide = ease(311, 329);
            **key = FlatKey::rest();
            key.translation += v(0.066, 0., 0.012) * slide;
            key.rotate_y(-0.61 * slide);
            Transform::from_xyz(14.71 - 0.164 * t, 1.51 - 0.204 * t, 3.235 - 0.075 * t)
                .looking_at(v(14.5, 0.774, 2.53), Vec3::Y)
        }
        _ => {
            if pending.is_empty() {
                exit.write(AppExit::Success);
            }
            return;
        }
    };
    capture(&mut commands, camera.1, &out, n);
}
