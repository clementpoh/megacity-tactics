//! Guided investigation on the live Orchard Row map. The empty lift bridges two
//! replayable studies, while the player has no tactical control. Nobody rides it, so all
//! four agents are there for the search (ADR 0054).
use super::*;
use crate::battle_view::TacticalControls;
use crate::controls::{BACK, CONFIRM};
use crate::keycap::{ENTER, ESC, KeyButton, Keycap, compact as keycap};
use crate::playtest::Study;
use crate::view::Storey;
use sim::orchard::LIFT;
use sim::{battle::Command, grid::GridPos};

pub struct MorningShiftPlugin;

impl Plugin for MorningShiftPlugin {
    fn build(&self, app: &mut App) {
        register(app);
        start(app.world_mut());
    }
}

pub(crate) fn start(world: &mut World) {
    world
        .resource_mut::<BattleSim>()
        .launch_study(Study::Orchard);
    world.init_resource::<Inquiry>();
}

pub(crate) fn register(app: &mut App) {
    app.configure_sets(
        Update,
        TacticalControls.run_if(not(resource_exists::<Inquiry>)),
    )
    .add_systems(
        Update,
        (choose, passage, display, place_pins)
            .chain()
            .after(TacticalControls)
            .after(super::frame_squad)
            .run_if(resource_exists::<Inquiry>),
    );
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Scene {
    #[default]
    Platform,
    Interview,
    Key,
    Register,
    Seconds,
    Lift,
    /// The car is coming up.
    Calling,
    File,
}

#[derive(Resource, Default)]
pub(crate) struct Inquiry {
    scene: Scene,
    key: bool,
    time: bool,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Interview,
    AskTomas,
    Read,
    Compare,
    Walk,
    Listen,
    Call,
    Restart,
    Search,
}

impl Action {
    fn label(self) -> &'static str {
        match self {
            Self::Interview => "Talk to the supervisor",
            Self::AskTomas => "Show Tomas the key",
            Self::Read => "Read the departure log",
            Self::Compare => "Compare badge times",
            Self::Walk => "Send Tomas to the lift",
            Self::Listen => "Replay the two taps",
            Self::Call => "Call the inspection lift",
            Self::Restart => "Replay investigation",
            Self::Search => "Take command",
        }
    }
}

impl Inquiry {
    fn options(&self) -> (Action, Option<Action>) {
        use self::Action::*;
        match self.scene {
            Scene::Platform => (Interview, Some(Read)),
            Scene::Interview => (AskTomas, None),
            Scene::Register => (Compare, None),
            Scene::Key if !self.time => (Read, None),
            Scene::Seconds if !self.key => (Interview, None),
            Scene::Key | Scene::Seconds => (Walk, None),
            Scene::Lift => (Call, Some(Listen)),
            Scene::Calling => (Restart, None),
            Scene::File => (Search, Some(Restart)),
        }
    }

    fn exchange(&self) -> &'static [(&'static str, &'static str)] {
        match self.scene {
            Scene::Platform => &[
                (
                    "Vale",
                    "Mind the orange trees. Half the market’s out here for Founding Day.",
                ),
                (
                    "Sera",
                    "Five inspectors overdue. Vale, keep the tram stop clear. Let’s find out who saw them last.",
                ),
            ],
            Scene::Interview => &[
                (
                    "Imani",
                    "Has anyone heard from the crew since they went below?",
                ),
                (
                    "Shift supervisor",
                    "I’ve rung all five homes. Nothing. They took the lift key with them. This morning it was back on the hook. Still warm.",
                ),
            ],
            Scene::Key => &[
                (
                    "Tomas",
                    "You kept the green cord. I tied that on my first day so you could fish the key out with your gloves on.",
                ),
                (
                    "Shift supervisor",
                    "You tied it after I dropped it down the shaft. You spent your whole lunch break down there looking for it.",
                ),
            ],
            Scene::Register => &[
                (
                    "Imani",
                    "Five departures in one minute. Can you get the individual badge times?",
                ),
                (
                    "Vale",
                    "Give me a second. The public screen rounds them off.",
                ),
            ],
            Scene::Seconds => &[
                (
                    "Vale",
                    "Six forty-two and seventeen seconds. All five. How many readers do you see?",
                ),
                (
                    "Sera",
                    "One. And you have to take the first badge off before the next one will read.",
                ),
            ],
            Scene::Lift => &[
                (
                    "Tomas",
                    "Listen to the last call on the service recording. Two taps. Hear them?",
                ),
                (
                    "Vale",
                    "Then the doors stay open for ages. Is somebody holding them?",
                ),
                (
                    "Tomas",
                    "That whole crew taps twice. The first press used to stick. We fixed it years ago.",
                ),
            ],
            Scene::Calling => &[("Tomas", "Two for luck. It’s on its way up.")],
            Scene::File => &[
                ("Vale", "There’s nobody in it."),
                (
                    "Tomas",
                    "Somebody sent it up, and now it won’t answer me. I’m not getting in that.",
                ),
                (
                    "Sera",
                    "Then we take the stairs. Check the flooded room and keep the queue clear.",
                ),
            ],
        }
    }

    fn follow(&mut self, action: Action, sim: &mut BattleSim) {
        self.scene = match action {
            Action::Interview => Scene::Interview,
            Action::AskTomas => {
                self.key = true;
                Scene::Key
            }
            Action::Read => {
                // The register and the lift share a landing.
                walk(sim, GridPos { x: 7, y: 5, z: 1 });
                Scene::Register
            }
            Action::Compare => {
                self.time = true;
                Scene::Seconds
            }
            Action::Walk => {
                sim.send(Command::EndTurn);
                walk(sim, GridPos { x: 6, y: 4, z: 1 });
                Scene::Lift
            }
            Action::Call => Scene::Calling,
            Action::Restart => {
                sim.restart();
                *self = Self::default();
                return;
            }
            Action::Listen | Action::Search => return,
        }
    }
}

fn walk(sim: &mut BattleSim, to: GridPos) {
    let Some(battle) = sim.battle() else { return };
    let Some(unit) = battle.active() else { return };
    if let Some(route) = battle.route(sim.state().grid(), to) {
        for to in route {
            sim.send(Command::Move { unit, to });
        }
    }
}

#[derive(Component)]
struct Sheet;
#[derive(Component)]
enum Pin {
    Lead(GridPos),
    Tomas,
}

const PAPER: Color = Color::srgb(0.98, 0.945, 0.825);
const TEAL: Color = Color::srgb(0.025, 0.31, 0.29);
const RUST: Color = Color::srgb(0.64, 0.20, 0.08);

#[allow(clippy::too_many_arguments)]
fn choose(
    mut commands: Commands,
    mut inquiry: ResMut<Inquiry>,
    (keys, bindings): (Res<ButtonInput<KeyCode>>, Res<Bindings>),
    (mut sim, city): (ResMut<BattleSim>, Option<Res<crate::city::CityLayer>>),
    (mouse, windows): (Res<ButtonInput<MouseButton>>, Query<&Window>),
    mut buttons: Query<(
        &Action,
        &ComputedNode,
        &UiGlobalTransform,
        &mut BackgroundColor,
    )>,
    sheets: Query<Entity, With<Sheet>>,
    trial: Option<Res<crate::city::PlayingTrial>>,
) {
    if trial.is_some() && inquiry.scene == Scene::Platform && keys.just_pressed(BACK) {
        for entity in &sheets {
            commands.entity(entity).despawn();
        }
        commands.remove_resource::<Inquiry>();
        commands.remove_resource::<crate::city::PlayingTrial>();
        commands.insert_resource(BattlePaused);
        return;
    }
    if inquiry.scene == Scene::Calling {
        if keys.just_pressed(BACK) {
            inquiry.follow(Action::Restart, &mut sim);
        }
        return;
    }
    let (first, second) = inquiry.options();
    let mut pick = None;
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    for (&action, node, transform, mut bg) in &mut buttons {
        let hovered = cursor.is_some_and(|point| node.contains_point(*transform, point));
        bg.0 = if hovered {
            WHITE
        } else if action == first {
            MINT
        } else {
            PAPER
        };
        if hovered && mouse.just_pressed(SELECT) {
            pick = Some(action);
        }
    }
    if keys.just_pressed(BACK) {
        pick = Some(Action::Restart);
    } else if keys.just_pressed(CONFIRM) || bindings.pressed(&keys, Bind::One) {
        pick = Some(first);
    } else if bindings.pressed(&keys, Bind::Two) {
        pick = second;
    }
    let Some(action) = pick else { return };
    if matches!(action, Action::Walk | Action::Listen) {
        commands.insert_resource(crate::ambience::LiftCall);
        if action == Action::Listen {
            return;
        }
    }
    if action == Action::Search {
        if let Some(city) = city
            && let Some(plan) = city.campaign.mission().filter(|p| p.is_opening())
        {
            sim.launch_campaign(plan, &city.campaign);
        } else {
            sim.launch_study(Study::OrchardSearch);
        }
        for entity in &sheets {
            commands.entity(entity).despawn();
        }
        commands.remove_resource::<Inquiry>();
    } else {
        inquiry.follow(action, &mut sim);
    }
}

#[derive(Component)]
struct Door(f32);

/// Seconds until the car arrives, for the doors to open, and to look inside.
const ARRIVES: f32 = 1.4;
const OPENS: f32 = 0.6;
const EMPTY: f32 = 2.65;

// The doors are scenery on the upper landing. Nothing here moves an agent or changes sight.
fn passage(
    mut commands: Commands,
    inquiry: Option<ResMut<Inquiry>>,
    time: Res<Time>,
    mut elapsed: Local<f32>,
    mut doors: Query<(Entity, &Door, &mut Transform, &mut Visibility)>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let Some(mut case) = inquiry else { return };
    if case.scene != Scene::Calling {
        for (entity, ..) in &doors {
            commands.entity(entity).despawn();
        }
        return;
    }
    if case.is_changed() {
        *elapsed = 0.;
        commands.insert_resource(crate::ambience::LiftCall);
        let mesh = meshes.add(Cuboid::new(0.335, 1.04, 0.045));
        let paint = materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.44, 0.35),
            metallic: 0.48,
            ..default()
        });
        for side in [-1., 1.] {
            commands.spawn((
                Door(side),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                Visibility::Hidden,
            ));
        }
    }
    *elapsed += time.delta_secs();
    if *elapsed >= EMPTY {
        case.scene = Scene::File;
    }
    let closed = (1. - (*elapsed - ARRIVES) / OPENS).clamp(0., 1.);
    for (_, side, mut transform, mut visibility) in &mut doors {
        transform.scale.x = closed.max(0.001);
        transform.translation =
            Storey::Hall.centre(LIFT) + Vec3::new(side.0 * (0.34 - 0.17 * closed), 0.12, 0.32);
        *visibility = if closed > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn place_pins(
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    actors: Query<(&crate::battle_view::UnitMarker, &Transform)>,
    mut pins: Query<(&Pin, &mut Node)>,
) {
    let Ok((camera, transform)) = camera.single() else {
        return;
    };
    for (pin, mut node) in &mut pins {
        let (point, half_width) = match pin {
            Pin::Lead(cell) => {
                let height = if *cell == sim::orchard::LIFT {
                    1.3
                } else {
                    0.36
                };
                (
                    crate::view::Storey::Hall.centre(*cell) + Vec3::Y * height,
                    17.,
                )
            }
            Pin::Tomas => {
                let Some((_, actor)) = actors
                    .iter()
                    .find(|(marker, _)| marker.0 == sim::turn::UnitId(2))
                else {
                    node.display = Display::None;
                    continue;
                };
                (actor.translation + Vec3::Y * 0.40, 37.)
            }
        };
        if let Ok(pos) = camera.world_to_viewport(transform, point) {
            node.display = Display::Flex;
            node.left = px(pos.x - half_width);
            node.top = px(pos.y - 34.);
        } else {
            node.display = Display::None;
        }
    }
}

fn display(
    mut commands: Commands,
    inquiry: Option<Res<Inquiry>>,
    windows: Query<&Window>,
    (fonts, bindings): (Res<HudAssets>, Res<Bindings>),
    mut camera: ResMut<CameraTarget>,
    old: Query<Entity, With<Sheet>>,
    mut previous: Local<Vec2>,
) {
    let Some(case) = inquiry else { return };
    let size = windows
        .single()
        .map_or(Vec2::new(1280., 720.), Window::size);
    let compact = size.x < 760. || size.y < 610.;
    let page = case.scene;
    camera.focus = match page {
        Scene::Platform => (5.6, 4.7),
        Scene::Interview | Scene::Key => (4.8, 3.75),
        Scene::Register | Scene::Seconds => (7.2, 4.4),
        Scene::Lift => (7.9, 5.5),
        Scene::Calling | Scene::File => (8.5, 5.3),
    };
    camera.rig = CameraRig::default();
    let shot = matches!(page, Scene::Calling | Scene::File);
    camera.rig.frame_level(Storey::Hall, 1);
    camera.rig.rotate(if shot {
        -std::f32::consts::FRAC_PI_4 * 3.
    } else {
        -2.65
    });
    camera.rig.zoom(if shot {
        -1.75
    } else if compact {
        1.7
    } else if page == Scene::Platform {
        0.45
    } else {
        -1.0
    });

    if !case.is_changed() && !bindings.is_changed() && *previous == size {
        return;
    }
    *previous = size;
    for id in &old {
        commands.entity(id).despawn();
    }
    let m = if compact { 10. } else { 24. };
    let width = size.x - 2. * m;
    let body = if compact { 15. } else { 19. };
    let small = if compact { 13. } else { 15. };
    let layout = SheetLayout {
        compact,
        m,
        width,
        body,
        small,
        fonts: &fonts,
        choices: [Bind::One, Bind::Two].map(|b| bindings.key(b).into()),
    };
    layout.notes(&mut commands, &case);
    layout.markers(&mut commands, &case);
    layout.dialogue(&mut commands, &case);
}

#[derive(Clone, Copy)]
struct SheetLayout<'a> {
    compact: bool,
    m: f32,
    width: f32,
    body: f32,
    small: f32,
    fonts: &'a HudAssets,
    choices: [Keycap; 2],
}

impl SheetLayout<'_> {
    fn notes(self, commands: &mut Commands, case: &Inquiry) {
        let Self {
            compact,
            m,
            width,
            body,
            small,
            fonts,
            ..
        } = self;
        let page = case.scene;
        commands
            .spawn((
                Sheet,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(m),
                    top: px(m),
                    max_width: px(width),
                    padding: UiRect::axes(px(16), px(12)),
                    border: UiRect::left(px(5)),
                    ..column(4.)
                },
                BackgroundColor(PANEL),
                BorderColor::all(GOLD),
            ))
            .with_children(|p| {
                p.spawn(fonts.label("ORCHARD ROW    /    INCIDENT 001", small, GOLD, true));
                p.spawn(fonts.label(
                    "The Morning Shift",
                    if compact { 20. } else { 27. },
                    WHITE,
                    true,
                ));
                if !compact {
                    p.spawn(fonts.label(
                        match page {
                            Scene::Calling | Scene::File => {
                                "Inspection lift    ·    01    Concourse"
                            }
                            _ => "Garden District    ·    West tram stop",
                        },
                        15.,
                        MUTED,
                        false,
                    ));
                }
            });

        let log = matches!(page, Scene::Register | Scene::Seconds);
        if !compact || log || page == Scene::File {
            commands
                .spawn((
                    Sheet,
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(m),
                        top: px(if compact { m + 85. } else { m }),
                        width: px(width.min(if compact { 225. } else { 278. })),
                        padding: UiRect::all(px(if compact { 10 } else { 16 })),
                        border: UiRect::top(px(5)),
                        ..column(if compact { 3. } else { 7. })
                    },
                    BackgroundColor(PAPER),
                    BorderColor::all(TEAL),
                ))
                .with_children(|p| {
                    if page == Scene::File {
                        p.spawn(fonts.label("MISSING    /    CAISSON", small, RUST, true));
                        p.spawn(fonts.label("Five inspectors", body, INK, true));
                        p.spawn(fonts.label("The lift came up empty", small, INK, false));
                        p.spawn(fonts.label("Lift offline    ·    Stairs open", small, TEAL, true));
                    } else if log {
                        p.spawn(fonts.label("CAISSON    /    DEPARTURES", small, TEAL, true));
                        for name in sim::city::INSPECTORS.map(sim::city::Inspector::name) {
                            p.spawn(Node {
                                justify_content: JustifyContent::SpaceBetween,
                                ..row(4.)
                            })
                            .with_children(|p| {
                                p.spawn(fonts.label(name, body, INK, false));
                                let (time, color) = if case.time {
                                    ("06:42:17", RUST)
                                } else {
                                    ("06:42", INK)
                                };
                                p.spawn(fonts.label(time, body, color, true));
                            });
                        }
                    } else {
                        p.spawn(fonts.label("CASE NOTES    /    CAISSON", small, TEAL, true));
                        p.spawn(fonts.label("Five inspectors overdue", body, INK, true));
                        if case.key {
                            p.spawn(fonts.label("Lift key returned warm", small, RUST, true));
                        }
                        if case.time {
                            p.spawn(fonts.label("Five badges read at 06:42:17", small, RUST, true));
                        }
                        if !case.time && !case.key {
                            p.spawn(fonts.label(
                                "Last post    ·    Irrigation gallery",
                                small,
                                INK,
                                false,
                            ));
                        }
                    }
                });
        }
    }
    fn markers(self, commands: &mut Commands, case: &Inquiry) {
        let Self { compact, fonts, .. } = self;
        let page = case.scene;
        let log = matches!(page, Scene::Register | Scene::Seconds);
        if matches!(
            page,
            Scene::Interview | Scene::Key | Scene::Lift | Scene::Calling
        ) {
            commands
                .spawn((
                    Sheet,
                    Pin::Tomas,
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(74),
                        height: px(26),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(4)),
                        border: UiRect::bottom(px(2)),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                    BorderColor::all(GOLD),
                ))
                .with_child(fonts.label("Tomas", 15., GOLD, true));
        }

        let (first, second) = case.options();
        for (i, action) in [Some(first), second].into_iter().flatten().enumerate() {
            let pos = match action {
                Action::Interview => sim::orchard::SUPERVISOR,
                Action::Read => sim::orchard::REGISTER,
                Action::Walk if !compact || !log => sim::orchard::LIFT,
                _ => continue,
            };
            commands
                .spawn((
                    Sheet,
                    Pin::Lead(pos),
                    action,
                    KeyButton,
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(34),
                        height: px(34),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(17)),
                        border: UiRect::all(px(2)),
                        ..default()
                    },
                    BorderColor::all(INK),
                    BackgroundColor(if i == 0 { MINT } else { PAPER }),
                ))
                .with_children(|p| keycap(p, &fonts.bold, self.choices[i]));
        }
    }
    fn dialogue(self, commands: &mut Commands, case: &Inquiry) {
        let Self {
            compact,
            m,
            width,
            body,
            small,
            fonts,
            ..
        } = self;
        let (first, second) = case.options();
        let w = width.min(800.);
        commands
            .spawn((
                Sheet,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(m + (width - w) * 0.5),
                    bottom: px(m),
                    width: px(w),
                    padding: UiRect::all(px(if compact { 12 } else { 20 })),
                    border: UiRect::top(px(3)),
                    ..column(if compact { 6. } else { 10. })
                },
                BorderColor::all(MINT),
                BackgroundColor(PANEL),
            ))
            .with_children(|p| {
                for &(who, line) in case.exchange() {
                    p.spawn(Node {
                        align_items: AlignItems::FlexStart,
                        ..if compact { column(1.) } else { row(12.) }
                    })
                    .with_children(|p| {
                        p.spawn((
                            Node {
                                width: px(if compact { w - 30. } else { 155. }),
                                flex_shrink: 0.,
                                ..default()
                            },
                            fonts.label(who, small, MINT, true),
                        ));
                        p.spawn((
                            Node {
                                flex_shrink: 1.,
                                ..default()
                            },
                            fonts.label(line, body, WHITE, false),
                        ));
                    });
                }
                if case.scene == Scene::Calling {
                    return;
                }
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(5),
                    ..row(10.)
                })
                .with_children(|p| {
                    for (i, action) in [Some(first), second].into_iter().flatten().enumerate() {
                        let primary = i == 0;
                        let key = if second.is_some() {
                            self.choices[i]
                        } else {
                            ENTER
                        };
                        p.spawn((
                            action,
                            KeyButton,
                            Node {
                                padding: UiRect::axes(px(12), px(8)),
                                border_radius: BorderRadius::all(px(5)),
                                ..row(8.)
                            },
                            BackgroundColor(if primary { MINT } else { PAPER }),
                        ))
                        .with_children(|p| {
                            keycap(p, &fonts.bold, key);
                            p.spawn(fonts.label(action.label(), small, INK, true));
                        });
                    }
                    if !compact {
                        fonts.hint(p, &[ESC], "Restart");
                    }
                });
            });
    }
}
