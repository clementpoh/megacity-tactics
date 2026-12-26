//! Pump Street. Only the display copy of the grid loses its scale.
use super::*;
use megacity_tactics::{
    DrawnCells, MapGrid, View, battle_view::BattleSim, playtest, view::LevelView,
};

pub(super) fn setup(app: &mut App, mode: &str) {
    let plan = if matches!(mode, "market-front" | "market-gate") {
        playtest::areas()
            .find(|p| p.location.area() == sim::sites::Area::Market)
            .unwrap()
    } else {
        playtest::sections()
            .find(|(name, _)| *name == "market")
            .unwrap()
            .1
    };
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    app.insert_resource(MapGrid(sim.start().grid().clone()))
        .insert_resource(View(LevelView::new(plan.location.levels())))
        .insert_resource(sim);
    if mode == "market-gate" {
        app.world_mut()
            .resource_mut::<megacity_tactics::camera::CameraTarget>()
            .rig
            .rotate(std::f32::consts::PI);
        app.add_systems(PostUpdate, gate.before(TransformSystems::Propagate));
    } else if mode == "market-scale" {
        app.add_systems(PostUpdate, reel.before(TransformSystems::Propagate));
    } else {
        app.add_systems(PostUpdate, frame.before(TransformSystems::Propagate));
    }
}

fn shot(i: usize, front: bool) -> Transform {
    let v = Vec3::new;
    let (eye, aim) = match (front, i) {
        (true, 0) => (v(-5., 20., -1.), v(12., 0.6, 12.)),
        (true, 1) => (v(9.5, 6., 22.9), v(4., 0.5, 17.8)),
        (true, 2) => (v(4.1, 1.61, 3.74), v(3., 1.51, -1.2)),
        (true, 3) => (v(1.34, 1.15, 3.41), v(-0.79, 0.685, 5.36)),
        (true, _) => (v(2.85, 1.13, 17.84), v(2.5, 0.755, 16.5)),
        (_, 0) => (v(10.6, 1.24, 23.56), v(6.1, 1.41, 27.3)),
        (_, 1) => (v(21.95, 1.25, 7.1), v(27.5, 1.12, 5.9)),
        (_, 2) => (v(3.74, 1.17, 3.49), v(3.5, 0.901, 2.53)),
        (_, 3) => (v(-4., 18.2, -0.1), v(12., 0.55, 12.)),
        (_, 4) => (v(5., 7.3, 3.4), v(9., 0.57, 9.1)),
        (_, 5) => (v(12.37, 1.08, 3.5), v(12., 1., 14.)),
        _ => (v(3.08, 1.18, 4.15), v(3.5, 0.56, 2.5)),
    };
    Transform::from_translation(eye).looking_at(aim, Vec3::Y)
}

#[allow(clippy::too_many_arguments)]
fn frame(
    film: Option<Res<BreakFilm>>,
    mut tick: Local<usize>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
    mut grid: ResMut<MapGrid>,
    mut target: ResMut<megacity_tactics::camera::CameraTarget>,
    sim: Res<BattleSim>,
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
    let site = sim.location().unwrap();
    let front = site.wing() == sim::sites::Wing::Front;
    let count = if front { 6 } else { 8 };
    let i = n / 20;
    if n >= count * 20 + if film.is_some() { 20 } else { 0 } {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    if front && n == 40 {
        target.rig.rotate(std::f32::consts::PI);
    }
    *camera.0 = shot(i, front);
    if n == (count - 1) * 20 {
        let p = site.reception();
        assert_eq!(drawn.model(p), Some("desk"));
        let hp = grid.0.get(p).unwrap().hp;
        grid.0.damage(p, hp);
    }
    if film.is_some() {
        if n >= 120 {
            capture(&mut commands, camera.1, &out, n - 120);
        }
    } else if n % 20 == 19 {
        capture(&mut commands, camera.1, &out, i);
    }
}

// In the film the empty pan registers a weight, followed by three clicks
// of the paper feed. Playback only drives the two local transforms.
#[allow(clippy::too_many_arguments)]
fn reel(
    mut rig: ResMut<megacity_tactics::camera::CameraRig>,
    mut target: ResMut<megacity_tactics::camera::CameraTarget>,
    mut scale: Query<(&playtest::ScalePart, &mut Transform), Without<Camera3d>>,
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
    if n >= 390 {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    if n == 179 {
        target.rig.rotate(std::f32::consts::PI);
        *rig = target.rig;
    }
    let ease = |a: usize, b: usize| {
        let t = (n.saturating_sub(a) as f32 / (b - a) as f32).min(1.);
        t * t * (3. - 2. * t)
    };
    let t = n.saturating_sub(260) as f32;
    let weight = 0.065 + 0.82 * ease(248, 260) + 0.105 * (-t * 0.115).exp() * (t * 0.61).sin();
    let feed = (ease(284, 290) + ease(305, 311) + ease(326, 332)) / 3.;
    for (part, mut pose) in &mut scale {
        *pose = part.pose(weight, feed);
    }
    let v = Vec3::new;
    let (eye, aim) = match n {
        0..=99 => {
            let u = ease(0, 99);
            (
                v(10.58 - 1.68 * u, 1.23, 22.41),
                v(6.5 - 1.51 * u, 1.57, 26.15),
            )
        }
        100..=179 => {
            let u = ease(100, 179);
            (
                v(22.06, 1.09, 7.89 - 1.28 * u),
                v(26., 0.972, 5.87 - 0.76 * u),
            )
        }
        180..=239 => {
            let u = ease(180, 239);
            (
                v(2.92 + 0.32 * u, 1.15, 4.31 - 0.149 * u),
                v(3.5, 0.725, 2.5),
            )
        }
        _ => {
            let u = ease(240, 357);
            (
                v(3.26 + 0.42 * u, 1.11 - 0.03 * u, 3.88 + 0.54 * u),
                v(3.5, 0.884 - 0.104 * u, 2.566),
            )
        }
    };
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    capture(&mut commands, camera.1, &out, n);
}

// Looking back towards the lift, then down the other arm of the arcade.
fn gate(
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
    if n >= 240 {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    let v = Vec3::new;
    let t = (n % 80) as f32 / 79.;
    let u = t * t * (3. - 2. * t);
    let (eye, aim) = match n / 80 {
        0 => (
            v(7.4 - 2.3 * u, 5.4 - 2.4 * u, 7.1 - 0.64 * u),
            v(2.25, 0.62 + 0.49 * u, 1.6 - u),
        ),
        1 => (
            v(4.3 - 2.1 * u, 1.64 + 0.38 * u, 3.34 - 0.42 * u),
            v(3., 1.64 + 0.41 * u, -1.2),
        ),
        _ => (
            v(1.43 - 0.36 * u, 1.28 - 0.48 * u, 3.06 + 0.71 * u),
            v(-0.84 + 0.47 * u, 0.82 - 0.5 * u, 5.44 - 0.47 * u),
        ),
    };
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    capture(&mut commands, camera.1, &out, n);
}
