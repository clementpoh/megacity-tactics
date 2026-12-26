//! Same clock and camera path for matched pictures and separate window timings.
use super::*;
use megacity_tactics::{
    MapGrid, View, battle_view::BattleSim, camera::CameraTarget, view::LevelView,
};
use sim::city::MissionPlan;
use std::time::Instant;

#[derive(Resource)]
struct Atlas {
    plans: Vec<MissionPlan>,
    timed: bool,
}

fn wings(only: Option<&str>) -> Vec<MissionPlan> {
    megacity_tactics::playtest::areas()
        .flat_map(|plan| {
            plan.location
                .building()
                .locations()
                .filter(move |site| site.area() == plan.location.area())
                .map(move |location| MissionPlan { location, ..plan })
        })
        .filter(|plan| only.is_none_or(|key| plan.location.key().eq_ignore_ascii_case(key)))
        .collect()
}

pub(super) fn setup(app: &mut App, mode: &str, only: Option<&str>) {
    let plans = wings(only);
    assert!(!plans.is_empty(), "unknown atlas key");
    let first = plans[0];
    app.insert_resource(Atlas {
        plans,
        timed: mode.ends_with("-time"),
    });
    match mode {
        "atlas-detail" => {
            let mut sim = BattleSim::new(first.start());
            sim.launch(first);
            app.init_resource::<SetTick>()
                .insert_resource(MapGrid(sim.start().grid().clone()))
                .insert_resource(View(LevelView::new(first.location.levels()).at(0)))
                .insert_resource(sim)
                .add_systems(PreUpdate, change_set)
                .add_systems(PostUpdate, detail.before(TransformSystems::Propagate));
        }
        "atlas-city" | "atlas-city-time" => {
            app.add_plugins(CityPlugin).add_systems(
                PreUpdate,
                city.after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        }
        "atlas-preview" | "atlas-stories" => {
            app.insert_resource(Scenarios(mode == "atlas-stories"))
                .add_systems(PreUpdate, inspect.after(bevy::input::InputSystems));
        }
        "atlas-orbit" => {
            assert!(only.is_some());
            app.world_mut().resource_mut::<BattleSim>().launch(first);
            app.add_systems(PreUpdate, orbit.after(bevy::input::InputSystems));
        }
        _ => {
            app.add_systems(PreUpdate, play.after(bevy::input::InputSystems))
                .add_systems(
                    Update,
                    study.after(megacity_tactics::fog::apply_terrain_fog),
                );
        }
    }
}

#[derive(Default)]
pub(super) struct Clock {
    tick: usize,
    last: Option<Instant>,
    samples: Vec<f64>,
}

impl Clock {
    // Exclude screenshot readback and CSV I/O from each sample window.
    fn sample(&mut self, window: &Window, index: usize, phase: &str, offset: usize) {
        let now = Instant::now();
        if offset > 0 {
            self.samples
                .push(now.duration_since(self.last.unwrap()).as_secs_f64() * 1000.);
        }
        self.last = Some(now);
        if offset == 40 {
            let values = self
                .samples
                .drain(..)
                .map(|ms| format!("{ms:.4}"))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "intervals,{index},{phase},{},{},{values}",
                window.physical_width(),
                window.physical_height()
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    atlas: Res<Atlas>,
    mut clock: Local<Clock>,
    mut sim: ResMut<BattleSim>,
    mut target: ResMut<CameraTarget>,
    mut view: ResMut<View>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let span = if atlas.timed { 192 } else { 108 };
    let (i, n) = (clock.tick / span, clock.tick % span);
    let Some(&plan) = atlas.plans.get(i) else {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    clock.tick += 1;
    keys.reset_all();
    let site = plan.location;
    if n == 0 {
        println!(
            "wing|{i}|{}|{}|{:?}|{}|{}",
            site.key(),
            site.area().name(),
            site.wing(),
            site.address(),
            site.levels()
        );
        commands.insert_resource(Study(false));
        sim.launch(plan);
    }
    let reveal = if atlas.timed { 128 } else { 82 };
    if n == reveal {
        commands.insert_resource(Study(true));
        target.focus = (12., 12.);
        target.rig = default();
        target.rig.zoom(10.);
        view.0 = view.0.at(site.levels() - 1);
    }
    if atlas.timed {
        if (64..128).contains(&n) {
            target.rig.rotate(std::f32::consts::TAU / 64.);
        }
        if n % 64 >= 23 {
            clock.sample(
                &window,
                i,
                ["entry", "orbit", "overview"][n / 64],
                n % 64 - 23,
            );
        }
    } else {
        match n {
            32 => target.rig.rotate(std::f32::consts::PI),
            57 => keys.press(KeyCode::PageUp),
            31 | 56 | 81 | 107 => capture(&mut commands, &camera, &out, i * 4 + (n - 31) / 25),
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn city(
    atlas: Res<Atlas>,
    mut clock: Local<Clock>,
    mut city: ResMut<CityLayer>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let n = clock.tick;
    clock.tick += 1;
    keys.reset_all();
    match n {
        90 => keys.press(KeyCode::KeyL),
        100..=170 if n.is_multiple_of(10) => keys.press(KeyCode::ArrowRight),
        180 | 200 => keys.press(KeyCode::Escape),
        185 => keys.press(KeyCode::KeyI),
        205 => {
            wards::trouble(&mut city.campaign);
            city.news.clear();
        }
        276 => keys.press(KeyCode::Space),
        410.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
    if atlas.timed {
        for (start, phase) in [(45, "city"), (230, "trouble"), (280, "dusk")] {
            if (start..=start + 40).contains(&n) {
                clock.sample(&window, 0, phase, n - start);
            }
        }
    } else {
        for (i, at) in [
            85, 99, 109, 119, 129, 139, 149, 159, 169, 179, 198, 270, 323, 406,
        ]
        .into_iter()
        .enumerate()
        {
            if n == at {
                capture(&mut commands, &camera, &out, i);
            }
        }
    }
}

const DETAIL: usize = 48;
#[derive(Resource, Default)]
struct SetTick(usize);

fn change_set(
    atlas: Res<Atlas>,
    mut frame: ResMut<SetTick>,
    mut sim: ResMut<BattleSim>,
    mut grid: ResMut<MapGrid>,
    mut view: ResMut<View>,
) {
    let t = frame.0;
    frame.0 += 1;
    let Some(&plan) = atlas.plans.get(t / DETAIL) else {
        return;
    };
    let p = plan.location.reception();
    match t % DETAIL {
        0 if t > 0 => {
            sim.launch(plan);
            grid.0 = sim.start().grid().clone();
            view.0 = LevelView::new(plan.location.levels()).at(0);
        }
        24 => {
            let hp = grid.0.get(p).expect("reception").hp;
            assert!(hp > 0);
            grid.0.damage(p, hp);
        }
        _ => {}
    }
}

fn detail(
    atlas: Res<Atlas>,
    frame: Res<SetTick>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let t = frame.0 - 1;
    let i = t / DETAIL;
    let Some(plan) = atlas.plans.get(i) else {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    let p = plan.location.reception();
    let aim = Vec3::new(f32::from(p.x) + 0.5, 0.68, f32::from(p.y) + 0.5);
    // Stay above the desk footprint on the public side. A column or
    // cabinet occupies the very next cell in several civic buildings.
    let offset = if plan.location.wing() == sim::sites::Wing::Front {
        Vec3::new(0.22, 1.54, 0.71)
    } else {
        Vec3::new(0.52, 1.04, 1.17)
    };
    *camera.0 = Transform::from_translation(aim + offset).looking_at(aim, Vec3::Y);
    if t % 24 == 23 {
        capture(&mut commands, camera.1, &out, t / 24);
    }
}

#[test]
fn atlas_pairs_every_area_and_uses_real_reception_cells() {
    use sim::sites::{Building, Wing};
    let plans = wings(None);
    let all: std::collections::BTreeSet<_> = Building::all()
        .flat_map(|b| b.areas().iter().copied())
        .collect();
    assert_eq!(plans.len(), all.len() * 2);
    for area in all {
        for wing in [Wing::Front, Wing::Service] {
            let mut matches = plans
                .iter()
                .filter(|p| p.location.area() == area && p.location.wing() == wing);
            let plan = matches.next().unwrap();
            assert!(matches.next().is_none());
            assert!(
                plan.start()
                    .grid()
                    .get(plan.location.reception())
                    .unwrap()
                    .hp
                    > 0
            );
        }
    }
}

#[derive(Resource)]
struct Scenarios(bool);

#[allow(clippy::too_many_arguments)]
fn inspect(
    atlas: Res<Atlas>,
    stories: Res<Scenarios>,
    mut frame: Local<usize>,
    mut sim: ResMut<BattleSim>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    use megacity_tactics::playtest::{Study as Mission, early_ward, third_shift, two_taps};
    use sim::battle::trial::TrialKind::{DryLedger, EastWard, LastTram};
    let (i, n) = (*frame / 48, *frame % 48);
    *frame += 1;
    keys.reset_all();
    let tasks = [two_taps, third_shift, early_ward];
    let trials = [EastWard, LastTram, DryLedger];
    let scenarios = 1 + Mission::ALL.len() + tasks.len() + trials.len();
    if i >= if stories.0 {
        scenarios
    } else {
        atlas.plans.len()
    } {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    }
    if n == 0 {
        let label = if !stories.0 {
            let plan = atlas.plans[i];
            sim.launch(plan);
            plan.location.key()
        } else if i == 0 {
            "Pump Street".to_owned()
        } else if let Some(&mission) = Mission::ALL.get(i - 1) {
            sim.launch_study(mission);
            format!("{mission:?}")
        } else if let Some(start) = tasks.get(i - 1 - Mission::ALL.len()) {
            let plan = start();
            sim.launch(plan);
            plan.location.key()
        } else {
            let trial = trials[i - 1 - Mission::ALL.len() - tasks.len()];
            sim.launch_trial(trial, None).expect("fresh trial");
            format!("{trial:?}")
        };
        println!("scenario|{i}|{label}");
    }
    match n {
        25 if stories.0 => capture(&mut commands, &camera, &out, i * 2),
        27 => keys.press(KeyCode::Enter),
        30 => keys.press(KeyCode::ArrowUp),
        43 => capture(
            &mut commands,
            &camera,
            &out,
            if stories.0 { i * 2 + 1 } else { i },
        ),
        45 => keys.press(KeyCode::Escape),
        _ => {}
    }
}
