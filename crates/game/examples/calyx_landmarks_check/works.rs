//! Compare Amarant, Panorama, Caisson, the Reserve, utilities and factory interiors from matching cameras.
//! Only the display copy of the reception desk is damaged.
use super::*;
use megacity_tactics::{
    DrawnCells, MapGrid, View, battle_view::BattleSim, camera::CameraTarget, playtest,
    view::LevelView,
};

use sim::sites::Area;

pub(super) fn study(mode: &str) -> Option<(Area, bool)> {
    let area = match mode.strip_suffix("-line").unwrap_or(mode) {
        "banking" => Area::Banking,
        "offices" => Area::Offices,
        "vault" => Area::Vault,
        "factory" => Area::Factory,
        "control" => Area::Control,
        "laboratory" => Area::Laboratory,
        "terraces" => Area::Beds,
        "studio" => Area::Studio,
        "transmission" => Area::Transmission,
        "halls" => Area::Halls,
        "excavation" => Area::Excavation,
        "substation" => Area::Substation,
        "reservoir" => Area::Reservoir,
        "treatment" => Area::Treatment,
        _ => return None,
    };
    Some((area, mode.ends_with("-line")))
}

pub(super) fn setup(app: &mut App, area: Area, film: bool) {
    let plan = playtest::areas()
        .find(|p| p.location.area() == area)
        .unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    app.insert_resource(MapGrid(sim.start().grid().clone()))
        .insert_resource(View(LevelView::new(plan.location.levels())))
        .insert_resource(sim);
    if film {
        // The first tracking shot looks back along the far wall.
        app.world_mut()
            .resource_mut::<CameraTarget>()
            .rig
            .rotate(std::f32::consts::FRAC_PI_2);
        app.add_systems(PostUpdate, line.before(TransformSystems::Propagate));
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
    mut target: ResMut<CameraTarget>,
    sim: Res<BattleSim>,
    drawn: Res<DrawnCells>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let v = Vec3::new;
    let site = sim.location().unwrap();
    let (gallery, near) = match site.area() {
        Area::Laboratory | Area::Beds => (
            (v(11.34, 1.64, 21.68), v(6.3, 1.93, 26.)),
            (v(10.61, 1.28, 24.33), v(7.62, 1.08, 26.1)),
        ),
        Area::Studio | Area::Transmission => (
            (v(11.45, 1.48, 21.4), v(6.5, 2.13, 26.)),
            (v(9.9, 1.3, 24.12), v(7.2, 1.74, 26.)),
        ),
        _ => (
            (v(12.7, 1.35, 22.91), v(7.5, 1.86, 26.4)),
            (v(11.42, 1.34, 25.24), v(7.62, 1.08, 26.1)),
        ),
    };
    let shots = [
        (site.levels() - 1, v(-6., 20., -0.1), v(12., 0.5, 12.)),
        (0, v(23., 18., -4.), v(12., 0.2, 12.)),
        (0, gallery.0, gallery.1),
        (0, near.0, near.1),
        (0, v(10.2, 4.56, -1.32), v(8.42, 0.43, 3.1)),
        (0, v(8.09, 1.34, 3.42), v(7.5, 0.68, 2.5)),
        (0, v(8.09, 1.34, 3.42), v(7.5, 0.68, 2.5)),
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
        let p = site.reception();
        assert!(drawn.model(p).is_some());
        let hp = grid.0.get(p).unwrap().hp;
        grid.0.damage(p, hp);
    }
    view.0 = view.0.at(level);
    *camera.0 = if i >= 4 {
        desk_view(&mut target, site, eye, aim, i >= 5)
    } else {
        face(&mut target, eye, aim)
    };
    if n % 20 == 19 {
        capture(&mut commands, camera.1, &out, i);
    }
}

// The original camera track centres on the works desk at x = 7.5.
// Look over the neighbouring column or filing cabinet in the two civic rooms.
fn desk_view(
    target: &mut CameraTarget,
    site: sim::sites::Location,
    mut eye: Vec3,
    aim: Vec3,
    close: bool,
) -> Transform {
    let dx = Vec3::X * (f32::from(site.reception().x) - 7.);
    if close && matches!(site.area(), Area::Banking | Area::Offices) {
        eye.y += 0.37;
        eye.z -= 0.19;
    }
    if close && matches!(site.area(), Area::Laboratory | Area::Beds) {
        // Clear the marker just beside the tray.
        eye += Vec3::new(-0.37, 0.22, 0.09);
    } else if close && site.area() == Area::Studio {
        // Shoot above the filing cabinet immediately behind the camera.
        eye += Vec3::new(-0.41, 0.17, -0.22);
    } else if close && site.area() == Area::Transmission {
        eye += Vec3::new(-0.29, 0.05, 0.22);
    }
    face(target, eye + dx, aim + dx)
}

// Keep the cutaway facing the staged camera as it passes the corner.
fn face(target: &mut CameraTarget, eye: Vec3, aim: Vec3) -> Transform {
    let (x, z) = target.rig.screen_forward();
    let d = aim - eye;
    target.rig.rotate(d.z.atan2(d.x) - z.atan2(x));
    Transform::from_translation(eye).looking_at(aim, Vec3::Y)
}

#[allow(clippy::too_many_arguments)]
fn line(
    mut tick: Local<usize>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
    mut view: ResMut<View>,
    mut target: ResMut<CameraTarget>,
    sim: Res<BattleSim>,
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
    let site = sim.location().unwrap();
    view.0 = view.0.at(0);
    let (eye, aim) = match n {
        0..=104 if matches!(site.area(), Area::Laboratory | Area::Beds) => {
            let t = ease(0, 105);
            (
                v(11.34 - 2.6 * t, 1.64, 21.68 + 1.18 * t),
                v(6.3 - 1.72 * t, 1.93 - 0.32 * t, 26.),
            )
        }
        0..=104 if site.building() == sim::sites::Building::Panorama => {
            let t = ease(0, 105);
            (
                v(11.45 - 2.56 * t, 1.48, 21.4 + 1.36 * t),
                v(6.5 - 1.95 * t, 2.13 - 0.41 * t, 26.),
            )
        }
        0..=104 => {
            let t = ease(0, 105);
            (
                v(12.7 - 2.6 * t, 1.38, 22.91 + 0.8 * t),
                v(7.1 - 1.8 * t, 1.87 - 0.41 * t, 26.4),
            )
        }
        105..=194 => {
            let t = ease(105, 90);
            (
                v(10.2 - t, 4.56 - 1.3 * t, -1.32 + 1.8 * t),
                v(8.42 - 0.9 * t, 0.43, 3.1 - 0.6 * t),
            )
        }
        _ => {
            let t = ease(195, 135);
            // Stay on the aisle side of the column beside the bond press.
            let eye = if matches!(site.area(), Area::Halls | Area::Excavation) {
                // Hold the front of the tag in frame throughout the pan.
                v(8.21 - 0.96 * t, 1.42 + 0.08 * t, 3.61 + 0.12 * t)
            } else if site.area() == Area::Banking {
                v(8.09 + 0.22 * t, 1.34 - 0.18 * t, 3.42 - 0.36 * t)
            } else {
                v(8.09 - 0.86 * t, 1.34 + 0.13 * t, 3.42 + 0.07 * t)
            };
            (eye, v(7.5, 0.68, 2.5))
        }
    };
    *camera.0 = if n >= 105 {
        desk_view(&mut target, site, eye, aim, n >= 195)
    } else {
        face(&mut target, eye, aim)
    };
    capture(&mut commands, camera.1, &out, n);
}
