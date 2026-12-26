//! The whole map from above, on one key. It shows only what the squad already knows, holds
//! enemy turns still while it is open, and puts the camera back where it was afterwards.
use super::*;
use crate::battle_view::paint::{Brush, Face, Paint};
use crate::cutaway::Cutaway;
use crate::view::{LevelView, Storey};
use sim::grid::GridPos;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
pub(in crate::battle_view) struct Overview {
    /// The view to go back to.
    rig: CameraRig,
    focus: (f32, f32),
    view: LevelView,
    level: u8,
    revision: (u64, u64),
}

const EXIT: Color = Color::srgb(1., 0.8, 0.26);
const PEOPLE: Color = Color::srgb(0.93, 0.95, 0.97);
const CHARGE: Color = Color::srgb(1., 0.45, 0.16);

impl Menu {
    pub(in crate::battle_view) fn overview(&self) -> Option<u8> {
        match &self.screen {
            Screen::Overview(o) => Some(o.level),
            _ => None,
        }
    }
}

/// Open, steer and close the overview. It runs after `handle`, which lets the keys through.
#[expect(clippy::too_many_arguments, reason = "One system owns the overview")]
pub(in crate::battle_view) fn survey(
    mut menu: ResMut<Menu>,
    sim: Res<BattleSim>,
    bindings: Res<Bindings>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    target: Option<ResMut<CameraTarget>>,
    view: Option<ResMut<View>>,
    (mut input, mut aim): (ResMut<HudInput>, ResMut<ShotHover>),
) {
    let (Some(mut target), Some(mut view)) = (target, view) else {
        return;
    };
    let pressed = |b| bindings.pressed(&keys, b);
    let revision = (sim.generation(), sim.version());
    let Screen::Overview(open) = &mut menu.screen else {
        if menu.active() || menu.consumed || !pressed(Bind::Overview) {
            return;
        }
        let Some(battle) = sim.battle() else { return };
        let agent = squad_active(&sim)
            .and_then(|id| battle.unit(id))
            .or_else(|| battle.units().find(|u| u.side() == Side::Squad));
        let level = agent.map_or(0, |u| u.pos().z);
        menu.screen = Screen::Overview(Overview {
            rig: target.rig,
            focus: target.focus,
            view: view.0,
            level,
            revision,
        });
        menu.consumed = true;
        let (w, h, _) = sim.state().grid().dims();
        let size = windows
            .single()
            .map_or(Vec2::new(1280., 720.), Window::size);
        target.focus = (f32::from(w) / 2., f32::from(h) / 2.);
        target.rig.frame_level(sim.storey(), level);
        target
            .rig
            .look_down(f32::from(w), f32::from(h), size.x / size.y.max(1.));
        view.0 = view.0.at(level);
        input.help = false;
        *aim = ShotHover {
            mode: aim.mode,
            ..default()
        };
        return;
    };
    let close = keys.just_pressed(BACK)
        || mouse.just_pressed(CONTEXT)
        || pressed(Bind::Overview)
        || open.revision != revision;
    let level = if pressed(Bind::Up) || pressed(Bind::UpAlt) {
        view.0.up().level()
    } else if pressed(Bind::Down) || pressed(Bind::DownAlt) {
        view.0.down().level()
    } else {
        open.level
    };
    if level != open.level {
        open.level = level;
        view.0 = view.0.at(level);
        target.rig.frame_level(sim.storey(), level);
    }
    // A click goes to that spot, on the floor being shown.
    let spot = mouse
        .just_pressed(SELECT)
        .then(|| {
            let at = windows.single().ok()?.cursor_position()?;
            let (camera, eye) = cameras.iter().next()?;
            let ray = camera.viewport_to_world(eye, at).ok()?;
            let floor = Vec3::Y * sim.storey().floor(level);
            let p = ray.plane_intersection_point(floor, InfinitePlane3d::new(Vec3::Y))?;
            let (w, h, _) = sim.state().grid().dims();
            let inside = (0. ..f32::from(w)).contains(&p.x) && (0. ..f32::from(h)).contains(&p.z);
            inside.then_some((p.x, p.z))
        })
        .flatten();
    if !close && spot.is_none() {
        return;
    }
    let open = *open;
    target.rig = open.rig;
    if let Some(spot) = spot {
        target.focus = spot;
        target.rig.frame_level(sim.storey(), level);
    } else {
        target.focus = open.focus;
        view.0 = open.view;
    }
    menu.screen = Screen::Closed;
}

/// Large flat signs, one shape for each kind, so none depends on its colour.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Agent,
    Enemy,
    Person,
    Goal,
    Charge,
}

impl Sign {
    fn paint(self, pins: &mut Brush, face: Face, at: Vec3, active: bool) {
        let dark = crate::battle_view::paint::INK.with_alpha(0.95);
        match self {
            Self::Agent => {
                let size = if active { 0.62 } else { 0.46 };
                pins.dot(face, at, size + 0.08, dark);
                pins.dot(face, at, size, MINT);
                if active {
                    pins.dot(face, at, 0.38, dark);
                    pins.dot(face, at, 0.24, MINT);
                }
            }
            Self::Enemy => {
                let r = 0.62;
                pins.badge(face, at, &[(0., r), (r, 0.), (0., -r), (-r, 0.)], CORAL);
            }
            Self::Person => {
                pins.dot(face, at, 0.28, dark);
                pins.dot(face, at, 0.21, PEOPLE);
            }
            Self::Goal => {
                pins.hoop(face, at, 0.6, 0.26, dark);
                pins.hoop(face, at, 0.54, 0.14, GOLD);
            }
            Self::Charge => {
                let (s, w) = (0.4, 0.12);
                let arm = |d: f32| {
                    let (x, y) = (s * d, s);
                    [
                        (-x - w * d, -y + w),
                        (-x + w * d, -y - w),
                        (x + w * d, y - w),
                        (x - w * d, y + w),
                    ]
                };
                for d in [1., -1.] {
                    pins.badge(face, at, &arm(d), CHARGE);
                }
                pins.sign(face, at, &arm(1.), CHARGE);
            }
        }
    }
}

/// Everything known on one floor. An enemy or a person counts only while the squad sees them.
fn known(sim: &BattleSim, memory: &FogMemory, level: u8) -> Vec<(Sign, Vec3, bool)> {
    let Some(b) = sim.battle() else {
        return Vec::new();
    };
    let storey = sim.storey();
    let seen = |p: &GridPos| p.z == level && memory.visible.contains(p);
    let mut signs = Vec::new();
    for at in b
        .objective()
        .markers(b)
        .into_iter()
        .filter(|p| p.z == level)
    {
        signs.push((Sign::Goal, storey.centre(at), false));
    }
    for charge in b.charges().iter().filter(|c| c.at.z == level) {
        signs.push((Sign::Charge, storey.centre(charge.at), false));
    }
    for c in b.crowd().present() {
        if seen(&c.pos()) {
            signs.push((Sign::Person, storey.centre(c.pos()), false));
        }
    }
    for u in b.units() {
        let sign = match u.side() {
            Side::Squad if u.pos().z == level => Sign::Agent,
            Side::Enemy if u.cells().any(|p| seen(&p)) => Sign::Enemy,
            Side::Faction(_) if b.is_lent(u.id()) && seen(&u.pos()) => Sign::Agent,
            Side::Faction(_) if seen(&u.pos()) => Sign::Person,
            _ => continue,
        };
        let cells: Vec<_> = u.cells().map(|p| storey.centre(p)).collect();
        let middle = cells.iter().sum::<Vec3>() / cells.len().max(1) as f32;
        signs.push((sign, middle, b.active() == Some(u.id())));
    }
    signs
}

/// Paint the signs in place of the move tiles and pointers of the close view.
pub(in crate::battle_view) fn chart(
    menu: Res<Menu>,
    sim: Res<BattleSim>,
    memory: Res<FogMemory>,
    cut: Res<Cutaway>,
    cameras: Query<&Transform, With<Camera3d>>,
    mut paint: ResMut<Paint>,
) {
    let (Some(level), Some(camera)) = (menu.overview(), cameras.iter().next()) else {
        return;
    };
    let grid = sim.state().grid();
    let (w, h, _) = grid.dims();
    let exits: BTreeSet<(i32, i32)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| GridPos { x, y, z: level }))
        .filter(|&p| grid.is_exit(p) && cut.selectable(&memory, p))
        .map(|p| (i32::from(p.x), i32::from(p.y)))
        .collect();
    let floor = Storey::floor(sim.storey(), level) + 0.08;
    let wash = EXIT.with_alpha(0.35);
    paint.pins.region(&exits, floor, 0.5, wash, wash);
    paint.pins.region(&exits, floor, 0.1, EXIT, EXIT);
    let face = Face::of(camera);
    for (sign, at, active) in known(&sim, &memory, level) {
        sign.paint(&mut paint.pins, face, at, active);
    }
}

/// The key to the signs, with the floor shown and how to leave.
pub(super) fn legend(
    p: &mut ChildSpawnerCommands,
    f: &HudAssets,
    keys: &Bindings,
    floor: &str,
    levels: u8,
) {
    p.spawn(row(10.)).with_children(|p| {
        f.icon(p, Icon::Overview, 20., MINT);
        p.spawn(f.label("MAP OVERVIEW", 16., MINT, true));
        p.spawn(f.label(floor, 15., WHITE, true));
    });
    let round = BorderRadius::all(percent(50));
    let square = BorderRadius::all(px(2));
    p.spawn(hint_row()).with_children(|p| {
        for (name, tint, size, corners, turned) in [
            ("Agent", MINT, 14., round, false),
            ("Enemy in sight", CORAL, 11., square, true),
            ("Civilian in sight", PEOPLE, 8., round, false),
            ("Exit", EXIT, 12., square, false),
        ] {
            p.spawn(row(6.)).with_children(|p| {
                p.spawn((
                    Node {
                        width: px(size),
                        height: px(size),
                        border_radius: corners,
                        ..default()
                    },
                    UiTransform::from_rotation(Rot2::degrees(if turned { 45. } else { 0. })),
                    BackgroundColor(tint),
                ));
                p.spawn(f.label(name, 13., WHITE, false));
            });
        }
        p.spawn(row(6.)).with_children(|p| {
            p.spawn((
                Node {
                    width: px(14),
                    height: px(14),
                    border: UiRect::all(px(3)),
                    border_radius: round,
                    ..default()
                },
                BorderColor::all(GOLD),
            ));
            p.spawn(f.label("Objective", 13., WHITE, false));
        });
        p.spawn(row(6.)).with_children(|p| {
            p.spawn(f.label("×", 18., CHARGE, true));
            p.spawn(f.label("Charge", 13., WHITE, false));
        });
    });
    p.spawn(hint_row()).with_children(|p| {
        f.hint(p, &[Keycap::LeftClick], "Go there");
        if levels > 1 {
            let floors = [keys.key(Bind::Up).into(), keys.key(Bind::Down).into()];
            f.hint(p, &floors, "Floor");
        }
        f.hint(p, &[keys.key(Bind::Overview).into(), ESC], "Back");
    });
}
