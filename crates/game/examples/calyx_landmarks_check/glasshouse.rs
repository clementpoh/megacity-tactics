//! Fixed lenses on the same Seedling Walk as the playable Amarant case.
//! Only the display copy takes damage. For deployment with fog and actors use amarant.
use super::*;
use megacity_tactics::{
    DrawnCells, MapGrid, View, battle_view::BattleSim, playtest::Visitors, view::LevelView,
};

pub(super) fn setup(app: &mut App, visitors: bool) {
    let (_, plan) = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "amarant")
        .unwrap();
    let mut sim = BattleSim::new(prototype_state());
    sim.launch(plan);
    app.insert_resource(MapGrid(sim.start().grid().clone()))
        .insert_resource(View(LevelView::new(plan.location.levels()).at(0)))
        .insert_resource(sim);
    if visitors {
        Visitors::stage(app);
        app.add_systems(PostUpdate, reel.before(TransformSystems::Propagate));
    } else {
        app.add_systems(PostUpdate, frame.before(TransformSystems::Propagate));
    }
}

#[derive(Default)]
struct ReelClock {
    tick: usize,
    start: Option<usize>,
}

fn reel(
    mut clock: Local<ReelClock>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
    mut visitors: ResMut<Visitors>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    clock.tick += 1;
    // Start on the same irrigation phase even if the models load slowly.
    if clock.start.is_none() && visitors.ready && clock.tick % 120 == 50 {
        clock.start = Some(clock.tick);
    }
    let Some(first) = clock.start else {
        assert!(clock.tick < 450, "Glasshouse cast failed to load");
        return;
    };
    let n = clock.tick - first;
    let v = Vec3::new;
    let (eye, aim) = match n {
        0..=53 => {
            let t = n as f32 / 54.;
            (v(10.74 - 0.44 * t, 1.08, 11.52), v(10.5, 0.72, 10.72))
        }
        54..=107 => {
            let t = (n - 54) as f32 / 54.;
            (v(2.03 - 0.49 * t, 1.36, 23.70), v(1.84, 0.62, 24.68))
        }
        108..=269 => {
            let t = ((n - 108) as f32 / 155.).min(1.);
            let push = t * t * (3. - 2. * t);
            (
                v(12.31 + push * 0.19, 0.88, 9.85 + push * 1.76),
                v(12.5, 0.72 + push * 0.13, 12.5),
            )
        }
        _ => {
            if pending.is_empty() {
                exit.write(AppExit::Success);
            }
            return;
        }
    };
    visitors.reveal = n >= 196;
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    capture(&mut commands, camera.1, &out, n);
}

#[allow(clippy::too_many_arguments)]
fn frame(
    film: Option<Res<BreakFilm>>,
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
        0..=44 => (v(12.5, 1., 11.5), v(12.5, 2.3, 20.)),
        45..=64 => (v(6., 6.6, 6.), v(13., 2., 14.)),
        65..=84 => (v(-5., 16., -5.), v(12., 1., 12.)),
        _ => (v(15.7, 2.6, 7.9), v(18.5, 0.65, 10.5)),
    };
    *camera.0 = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    if film.is_some() && (85..145).contains(&n) {
        capture(&mut commands, camera.1, &out, n - 85);
    }
    match n {
        44 | 64 | 84 | 104 | 134 if film.is_none() => {
            capture(&mut commands, camera.1, &out, (n - 44) / 20)
        }
        45 => view.0 = view.0.automatic(),
        65 => view.0 = view.0.at(0),
        105 => {
            let cell = grid
                .0
                .iter()
                .map(|(p, _)| p)
                .filter(|&p| p.z == 0 && drawn.model(p) == Some("Window"))
                .min_by_key(|p| p.x.abs_diff(18) + p.y.abs_diff(10))
                .unwrap();
            let hp = grid.0.get(cell).unwrap().hp;
            grid.0.damage(cell, hp);
        }
        145.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
