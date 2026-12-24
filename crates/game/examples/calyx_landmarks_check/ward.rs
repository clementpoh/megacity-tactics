//! East Ward. Use the rescue scenario for both the live and staged cameras.
use super::*;
use megacity_tactics::{DrawnCells, MapGrid, View, battle_view::BattleSim, view::LevelView};
use sim::battle::trial::TrialKind;

pub(super) fn live(app: &mut App) {
    let fog = app
        .world_mut()
        .resource_mut::<BattleSim>()
        .launch_trial(TrialKind::EastWard, None)
        .unwrap();
    app.insert_resource(fog)
        .add_systems(PreUpdate, deploy.after(bevy::input::InputSystems));
}

#[allow(clippy::too_many_arguments)]
fn deploy(
    mut tick: Local<usize>,
    mut camera: ResMut<megacity_tactics::camera::CameraTarget>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut view: ResMut<View>,
    mut commands: Commands,
    target: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    *tick += 1;
    match *tick {
        45 | 85 | 125 => capture(&mut commands, &target, &out, (*tick - 45) / 40),
        46 => camera.rig.rotate(std::f32::consts::PI),
        86 => {
            view.0 = view.0.at(u8::MAX);
            keys.press(KeyCode::PageUp);
        }
        87 => keys.release(KeyCode::PageUp),
        126.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

pub(super) fn setup(app: &mut App, film: bool) {
    let mut sim = BattleSim::new(prototype_state());
    sim.launch_trial(TrialKind::EastWard, None).unwrap();
    app.insert_resource(MapGrid(sim.start().grid().clone()))
        .insert_resource(View(LevelView::new(sim.location().unwrap().levels())))
        .insert_resource(sim);
    if film {
        app.add_systems(PostUpdate, rounds.before(TransformSystems::Propagate));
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
    sim: Res<BattleSim>,
    drawn: Res<DrawnCells>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let v = Vec3::new;
    let shots = [
        (2, v(-5., 19., -0.1), v(12., 0.5, 12.)),
        (0, v(22., 17., -3.), v(12., 0.2, 12.)),
        (0, v(12.7, 1.28, 23.1), v(8.3, 1.2, 26.2)),
        (0, v(8.55, 1.22, 23.81), v(8.35, 1.03, 26.3)),
        (0, v(7.3, 4.95, -1.1), v(5.5, 0.43, 3.1)),
        (0, v(4.84, 1.16, 3.60), v(4.5, 0.79, 2.49)),
        (0, v(4.84, 1.16, 3.60), v(4.5, 0.79, 2.49)),
    ];
    *tick += 1;
    let Some(n) = tick.checked_sub(25) else {
        return;
    };
    let i = n / 20;
    let Some(&(level, eye, aim)) = shots.get(i) else {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    if n == (shots.len() - 1) * 20 {
        let p = sim.location().unwrap().reception();
        assert!(drawn.model(p).is_some());
        let hp = grid.0.get(p).unwrap().hp;
        grid.0.damage(p, hp);
    }
    view.0 = view.0.at(level);
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    if n % 20 == 19 {
        capture(&mut commands, camera.1, &out, i);
    }
}

// A short camera study at the example's fixed 30 Hz, with all props in place.
fn rounds(
    mut tick: Local<usize>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
    mut view: ResMut<View>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    *tick += 1;
    let Some(n) = tick.checked_sub(30) else {
        return;
    };
    if n >= 330 {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    let ease = |start: usize, duration: usize| {
        let t = (n - start) as f32 / (duration - 1) as f32;
        t * t * (3. - 2. * t)
    };
    let v = Vec3::new;
    view.0 = view.0.at(0);
    let (eye, aim) = match n {
        0..=104 => {
            let t = ease(0, 105);
            (
                v(13.04 - 1.9 * t, 1.29, 23.13),
                v(8.12 - 0.91 * t, 1.23, 26.48),
            )
        }
        105..=194 => {
            let t = ease(105, 90);
            (
                v(8.94 - 0.53 * t, 1.37, 23.35 + 0.63 * t),
                v(8.52, 1.23, 26.6),
            )
        }
        195..=259 => {
            let t = ease(195, 65);
            (
                v(6.34 - 0.41 * t, 3.24 - 0.72 * t, 4.82 - 0.47 * t),
                v(4.5, 0.71, 2.49),
            )
        }
        _ => {
            let t = ease(260, 70);
            (
                v(4.88 - 0.32 * t, 1.19 + 0.12 * t, 3.73 - 0.27 * t),
                v(4.5, 0.753 - 0.032 * t, 2.52 + 0.08 * t),
            )
        }
    };
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    capture(&mut commands, camera.1, &out, n);
}
