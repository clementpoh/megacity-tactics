//! Stills of oil, burning oil, leaking gas, sprinkler foam, fire and boiling water in a factory
//! (ADR 0010, 0026). `scripts/crop_catalogue.py` crops all but the second for the Catalogue. Use a
//! square size, for example 1000 1000. `spills-motion` films each one instead, at 15 frames
//! a second.
use super::*;
use megacity_tactics::{MapGrid, battle_view::BattleSim, camera::CameraTarget};
use sim::{
    grid::{BlastProfile, EmbeddedSystem, GridPos, TileGrid},
    sites::Area,
};

const SETTLE: usize = 50;
const SHOTS: usize = 6;
/// The first frames come out blank while the shaders compile.
const WARM: usize = 40;
/// A blast that lights one cell and harms nothing.
const MATCH: BlastProfile = BlastProfile {
    radius: 0,
    source_damage: 0,
    area_damage: 0,
    unit_damage: 0,
    fire: true,
};

/// Whether to film each hazard.
#[derive(Resource)]
struct Film(bool);
/// Frames to film of each hazard, every other one that is drawn.
const FILMED: usize = 36;

pub(super) fn setup(app: &mut App, film: bool) {
    let plan = megacity_tactics::playtest::areas()
        .find(|p| p.location.area() == Area::Factory)
        .expect("a factory");
    let mut sim = BattleSim::new(prototype_state());
    sim.launch(plan);
    app.insert_resource(sim)
        .insert_resource(Film(film))
        .add_systems(PreUpdate, stage);
}

/// Where the ground floor holds `system`.
fn find(grid: &TileGrid, system: EmbeddedSystem) -> GridPos {
    grid.iter()
        .find(|(p, part)| {
            p.z == 0
                && part
                    .and_then(|c| c.embedded)
                    .is_some_and(|e| e.system == system)
        })
        .map(|(p, _)| p)
        .expect("a factory holds every system")
}

#[allow(clippy::too_many_arguments)]
fn stage(
    mut frame: Local<usize>,
    (sim, film): (Res<BattleSim>, Res<Film>),
    mut grid: ResMut<MapGrid>,
    mut target: ResMut<CameraTarget>,
    mut view: ResMut<megacity_tactics::View>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let Some(n) = frame.checked_sub(WARM) else {
        return;
    };
    let length = SETTLE + if film.0 { 2 * FILMED } else { 0 };
    let (shot, step) = (n / length, n % length);
    if step == 0 && shot < SHOTS {
        let g = &mut grid.0;
        // The fire is the slick from the still before it.
        if shot != 1 {
            *g = sim.state().grid().clone();
        }
        let system = [
            EmbeddedSystem::OilBarrel,
            EmbeddedSystem::OilBarrel,
            EmbeddedSystem::GasLine,
            EmbeddedSystem::Sprinkler,
            // Broken outright, a gas line lights a fire, and boils any water beside it.
            EmbeddedSystem::GasLine,
            EmbeddedSystem::GasLine,
        ][shot];
        let at = find(sim.state().grid(), system);
        match shot {
            0 => drop(g.damage_chain(at, 4)),
            1 => drop(g.explode(at, MATCH)),
            2 => {
                // Enough to break the pipe and leave the wall standing.
                g.damage_chain(at, 1);
                g.tick_surfaces();
            }
            5 => {
                g.damage_chain(
                    find(sim.state().grid(), EmbeddedSystem::WaterMain),
                    u16::MAX,
                );
                g.damage_chain(at, u16::MAX);
            }
            _ => drop(g.damage_chain(at, u16::MAX)),
        }
        view.0 = view.0.at(0);
        target.focus = (f32::from(at.x) + 0.5, f32::from(at.y) + 0.5);
        target.rig = default();
        target.rig.zoom(-3.);
    }
    if film.0 && shot < SHOTS && step >= SETTLE && step.is_multiple_of(2) {
        let n = shot * FILMED + (step - SETTLE) / 2;
        capture(&mut commands, &camera, &out, n);
    }
    if !film.0 && step == SETTLE - 20 && shot < SHOTS {
        capture(&mut commands, &camera, &out, shot);
    }
    if shot >= SHOTS && pending.is_empty() {
        exit.write(AppExit::Success);
    }
}
