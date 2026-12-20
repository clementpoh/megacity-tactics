//! Isolated presentation test. Damage the view copy only. No campaign or
//! BattlePlugin runs, so there are no orders, fog updates or recordings.
use super::*;
use megacity_tactics::{DrawnCells, MapGrid, View, battle_view::BattleSim, camera::CameraTarget};
use sim::{grid::GridPos, sites::Area};

pub(super) fn setup(app: &mut App) {
    app.insert_resource(BattleSim::new(prototype_state()))
        .add_systems(PreUpdate, roll);
}

#[derive(Default)]
struct Reel {
    frame: usize,
    focus: Option<GridPos>,
}

#[allow(clippy::too_many_arguments)]
fn roll(
    mut reel: Local<Reel>,
    mut sim: ResMut<BattleSim>,
    mut view: ResMut<View>,
    mut grid: ResMut<MapGrid>,
    drawn: Res<DrawnCells>,
    mut target: ResMut<CameraTarget>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    const LEAD: usize = 40;
    const LENGTH: usize = 90;
    use Area::*;
    let shots = [
        (Glasshouse, "Fern", false),
        (Aqueduct, "basin", false),
        (Factory, "Press", false),
        (Treatment, "Machine", true),
        (Residence, "Sofa", true),
        (Glasshouse, "Window", true),
    ];
    let shot = reel.frame / (LEAD + LENGTH);
    let frame = reel.frame % (LEAD + LENGTH);
    let Some(&(area, name, damage)) = shots.get(shot) else {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    reel.frame += 1;
    match frame {
        0 => {
            let plan = megacity_tactics::playtest::areas()
                .find(|p| p.location.area() == area)
                .unwrap();
            sim.launch(plan);
            grid.0 = sim.start().grid().clone();
            view.0 = megacity_tactics::view::LevelView::new(plan.location.levels()).at(0);
        }
        2 => {
            let cell = grid
                .0
                .iter()
                .filter_map(|(p, _)| (p.z == 0 && drawn.model(p) == Some(name)).then_some(p))
                .min_by_key(|p| p.x.abs_diff(12) + p.y.abs_diff(9))
                .unwrap_or_else(|| panic!("Missing {name} in {area:?}"));
            println!("{shot} {area:?} {name} at {cell:?}");
            target.focus = (f32::from(cell.x) + 0.5, f32::from(cell.y) + 0.5);
            target.rig = default();
            target.rig.rotate(0.42);
            target.rig.zoom(-2.);
            reel.focus = Some(cell);
        }
        _ if frame >= LEAD => {
            let n = frame - LEAD;
            if damage && (n == 13 || n == 32) {
                let p = reel.focus.unwrap();
                let hp = grid.0.get(p).unwrap().hp;
                if n == 32 || hp > 1 {
                    grid.0.damage(p, if n == 13 { hp / 2 } else { hp });
                }
            }
            capture(&mut commands, &camera, &out, shot * LENGTH + n);
        }
        _ => {}
    }
}

// Feed a real command into a disposable scene. The regular section supplies
// architecture and finishes. No campaign, save or player inputs are involved.
pub(super) fn fixtures(app: &mut App) {
    app.insert_resource(BattleSim::new(prototype_state()))
        .add_systems(PreUpdate, fixture_frames);
}
#[allow(clippy::too_many_arguments)]
fn fixture_frames(
    mut reel: Local<Reel>,
    mut sim: ResMut<BattleSim>,
    mut grid: ResMut<MapGrid>,
    mut view: ResMut<View>,
    mut target: ResMut<CameraTarget>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    use sim::{
        battle::{Battle, Command, Side, Unit},
        grid::{Device, Fixture},
        replay,
        turn::UnitId,
    };
    let shot = reel.frame / 56;
    let frame = reel.frame % 56;
    let Some(&area) = [
        Area::Offices,
        Area::Residence,
        Area::Archives,
        Area::Aqueduct,
        Area::Treatment,
    ]
    .get(shot) else {
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    reel.frame += 1;
    if frame == 0 {
        let plan = megacity_tactics::playtest::areas()
            .find(|p| p.location.area() == area)
            .unwrap();
        sim.launch(plan);
        grid.0 = sim.start().grid().clone();
        let (p, d) = grid
            .0
            .fixtures()
            .iter()
            .find_map(|&(p, f)| {
                let Fixture::Device(d) = f else { return None };
                matches!(
                    (shot, d),
                    (0, Device::Door)
                        | (1, Device::Curtain)
                        | (2, Device::Shelf(_))
                        | (3, Device::Bridge(_))
                        | (4, Device::Drain)
                )
                .then_some((p, d))
            })
            .expect("fixture for study");
        reel.focus = Some(p);
        let focus = d.link().unwrap_or(p);
        view.0 = megacity_tactics::view::LevelView::new(plan.location.levels()).at(p.z);
        target.focus = (f32::from(focus.x) + 0.5, f32::from(focus.y) + 0.5);
        target.rig = default();
        target.rig.frame_level(sim.storey(), p.z);
        target.rig.rotate(if shot == 0 { 1.24 } else { 0.42 });
        target.rig.zoom(-2.);
        if shot == 4 {
            // Use a small test puddle to supply a visible spill in a dry maintenance bay.
            let mut b = sim::grid::TileGridBuilder::new(24, 24, 1);
            for (q, part) in grid.0.iter().filter(|(q, _)| q.z == 0) {
                if let Some(part) = part {
                    b.place(q, part.clone());
                }
            }
            b.device(p, Device::Drain);
            for q in sim::grid::neighbours_on_level(p).chain([p]) {
                b.water(q);
            }
            grid.0 = b.build();
        }
        println!("{shot} {area:?} {d:?} {p:?}");
    }
    if frame == 39 {
        let p = reel.focus.unwrap();
        let at = sim::grid::neighbours_on_level(p)
            .find(|&q| {
                sim::path::is_standable(&grid.0, q) && grid.0.device(p).unwrap().link() != Some(q)
            })
            .unwrap_or(p);
        let units = vec![
            Unit::new(UnitId(1), Side::Squad, at, 10, 10),
            Unit::new(UnitId(2), Side::Enemy, GridPos { x: 0, y: 0, z: 0 }, 10, 1),
        ];
        let mut state = replay::SimState::mission(grid.0.clone(), 17, Battle::new(units), 0);
        replay::apply(
            &mut state,
            &replay::Command::Battle(Command::Interact {
                unit: UnitId(1),
                at: p,
            }),
        )
        .unwrap();
        grid.0 = state.grid().clone();
    }
    if let Some(i) = [36, 43, 52].iter().position(|&f| f == frame) {
        capture(&mut commands, &camera, &out, shot * 3 + i);
    }
}
