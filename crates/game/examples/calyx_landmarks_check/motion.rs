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
