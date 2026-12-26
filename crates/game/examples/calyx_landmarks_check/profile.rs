//! Time real frame intervals, independently of the capture tour's fixed game clock.
//! No GPU readback, screenshot encoding or file I/O during a sample window.
use super::*;
use std::time::Instant;

const WARMUP: usize = 45;
const SAMPLES: usize = 120;

#[derive(Default)]
pub(super) struct Run {
    frame: usize,
    start: Option<Instant>,
    ms: Vec<f64>,
}

pub(super) fn setup(app: &mut App, only: Option<&str>, windowed: bool) {
    use sim::sites::Area::*;
    let plans = megacity_tactics::playtest::sections()
        .filter(|(name, _)| only.map_or(matches!(*name, "market" | "caisson"), |o| o == *name))
        .map(|(_, plan)| plan)
        .chain(megacity_tactics::playtest::areas().filter(|p| {
            only.is_none()
                && matches!(
                    p.location.area(),
                    Security | Glasshouse | Aqueduct | Excavation
                )
        }))
        .collect();
    app.insert_resource(Plans { plans, windowed })
        .add_systems(PreUpdate, measure.after(bevy::input::InputSystems))
        .add_systems(
            Update,
            study.after(megacity_tactics::fog::apply_terrain_fog),
        );
}

#[derive(Resource)]
struct Plans {
    plans: Vec<sim::city::MissionPlan>,
    windowed: bool,
}

#[allow(clippy::too_many_arguments)]
fn measure(
    mut run: Local<Run>,
    plans: Res<Plans>,
    mut sim: ResMut<megacity_tactics::battle_view::BattleSim>,
    mut commands: Commands,
    mut target: ResMut<megacity_tactics::camera::CameraTarget>,
    mut view: ResMut<megacity_tactics::View>,
    window: Single<&Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = Instant::now();
    let interval = run.start.replace(now);
    let span = WARMUP + SAMPLES;
    let pass = run.frame / span;
    let frame = run.frame % span;
    let views: &[&str] = if plans.windowed {
        &["opening", "orbit", "revealed"]
    } else {
        &["opening", "revealed"]
    };
    let Some(&plan) = plans.plans.get(pass / views.len()) else {
        exit.write(AppExit::Success);
        return;
    };
    run.frame += 1;
    let scene = views[pass % views.len()];
    let revealed = scene == "revealed";
    if frame == 0 {
        commands.insert_resource(Study(revealed));
        if revealed {
            view.0 = view.0.at(plan.location.levels() - 1);
            target.focus = (12., 11.);
            target.rig = default();
            target.rig.zoom(10.);
        } else if scene == "opening" {
            sim.launch(plan);
        }
    }
    if scene == "orbit" && frame >= WARMUP - 1 {
        target.rig.rotate(std::f32::consts::TAU / SAMPLES as f32);
    }
    if frame >= WARMUP {
        run.ms
            .push(now.duration_since(interval.unwrap()).as_secs_f64() * 1000.);
    }
    if frame + 1 == span {
        if plans.windowed {
            println!(
                "pixels,{},{}",
                window.physical_width(),
                window.physical_height()
            );
            for ms in &run.ms {
                println!("sample,{scene},{ms:.4}");
            }
        }
        run.ms.sort_by(f64::total_cmp);
        let ms = &run.ms;
        let mean = ms.iter().sum::<f64>() / SAMPLES as f64;
        println!(
            "profile,{},{},{},{SAMPLES},{mean:.2},{:.2},{:.2}",
            plan.location.area().name(),
            plan.location.levels(),
            scene,
            (ms[SAMPLES / 2 - 1] + ms[SAMPLES / 2]) * 0.5,
            ms[(95 * SAMPLES).div_ceil(100) - 1]
        );
        run.ms.clear();
    }
}
