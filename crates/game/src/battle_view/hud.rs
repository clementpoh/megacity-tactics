//! Tactical panels. Hit-test the same physical rectangles Bevy rendered, so
//! clicking a control never also selects a tile behind it.
use super::{
    BattlePaused, BattleSim, CombatLogExpanded, ShotHover, civic_status, explain, squad_active,
    unit_status,
};
use crate::View;
use crate::camera::{CameraFocus, CameraRig, CameraTarget, squad_centre};
use crate::results::MissionResults;
use bevy::prelude::*;
use sim::ap::{AP_CAP, UNITS_PER_AP};
use sim::battle::{Battle, Outcome, Side};
use sim::ranged::ShotMode;
use sim::scrutiny::Band;

const INK: Color = Color::srgb(0.045, 0.115, 0.15);
const PANEL: Color = Color::srgba(0.04, 0.105, 0.14, 0.96);
const RIM: Color = Color::srgba(0.58, 0.83, 0.84, 0.32);
const SLATE: Color = Color::srgb(0.12, 0.23, 0.27);
const WHITE: Color = Color::srgb(0.98, 0.99, 0.95);
const MUTED: Color = Color::srgb(0.69, 0.80, 0.82);
pub(super) const MINT: Color = Color::srgb(0.43, 0.94, 0.78);
const GOLD: Color = Color::srgb(1., 0.79, 0.39);
const CORAL: Color = Color::srgb(1., 0.57, 0.49);

#[derive(Resource, Default)]
pub(super) struct HudAssets {
    regular: Handle<Font>,
    bold: Handle<Font>,
    portraits: Option<[Handle<Image>; super::SERVICE_NUMBERS.len()]>,
}

pub(super) fn load_assets(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    fonts: Option<Res<Assets<Font>>>,
    images: Option<Res<Assets<Image>>>,
) {
    let mut assets = HudAssets::default();
    if let Some(server) = server {
        if fonts.is_some() {
            assets.regular = server.load("fonts/FiraSans-Regular.ttf");
            assets.bold = server.load("fonts/FiraSans-Bold.ttf");
        }
        if images.is_some() {
            assets.portraits = Some(std::array::from_fn(|i| {
                server.load(format!("portraits/{:02}.png", i + 1))
            }));
        }
    }
    commands.insert_resource(assets);
}

#[derive(Component)]
pub(super) struct Panel;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Mode(ShotMode),
    Watch,
    Delay,
    End,
    Focus,
    Objective,
    Help,
    Log,
    Older,
    Newer,
    Close,
}

#[derive(Resource, Default)]
pub struct HudInput {
    pub(super) pressed: Option<Action>,
    pub(super) blocked: bool,
    pub(super) hovered: Option<Action>,
    pub(super) mode: ShotMode,
    activation: Option<(u32, sim::turn::UnitId)>,
    help: bool,
    page: usize,
    generation: u64,
}

const PAGE_SIZE: usize = 8;

pub(super) fn shortcut(keys: &ButtonInput<KeyCode>) -> Option<Action> {
    [
        (KeyCode::Digit1, Action::Mode(ShotMode::Quick)),
        (KeyCode::Digit2, Action::Mode(ShotMode::Standard)),
        (KeyCode::Digit3, Action::Mode(ShotMode::Aimed)),
        (KeyCode::KeyG, Action::Watch),
        (KeyCode::Escape, Action::Close),
        (KeyCode::KeyH, Action::Help),
        (KeyCode::KeyL, Action::Log),
        (KeyCode::Tab, Action::Focus),
        (KeyCode::KeyO, Action::Objective),
        (KeyCode::BracketLeft, Action::Older),
        (KeyCode::BracketRight, Action::Newer),
    ]
    .into_iter()
    .find_map(|(key, action)| keys.just_pressed(key).then_some(action))
}

pub(super) fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    panels: Query<(&ComputedNode, &UiGlobalTransform), With<Panel>>,
    mut buttons: Query<(
        &ComputedNode,
        &UiGlobalTransform,
        &Action,
        &mut BackgroundColor,
    )>,
    sim: Res<BattleSim>,
    mut state: ResMut<HudInput>,
) {
    if state.generation != sim.generation {
        *state = HudInput {
            generation: sim.generation,
            ..default()
        };
    }
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    let over = |node: &ComputedNode, transform: &UiGlobalTransform| {
        cursor.is_some_and(|p| node.contains_point(*transform, p))
    };
    state.blocked = panels.iter().any(|(node, transform)| over(node, transform));
    let activation = squad_active(&sim).and_then(|id| Some((sim.battle()?.round_number(), id)));
    if state.activation != activation {
        state.activation = activation;
        state.mode = ShotMode::Standard;
    }
    state.hovered = None;
    state.pressed = None;
    for (node, transform, action, mut bg) in &mut buttons {
        let hovered = over(node, transform);
        if hovered {
            state.hovered = Some(*action);
        }
        bg.set_if_neq(BackgroundColor(button_color(*action, hovered)));
        if hovered && mouse.just_pressed(MouseButton::Left) {
            state.pressed = Some(*action);
        }
    }
    state.pressed = state.pressed.or_else(|| shortcut(&keys));
    match state.pressed {
        Some(Action::Mode(mode)) if activation.is_some() => state.mode = mode,
        Some(Action::Close | Action::Log | Action::Help) => {
            state.help = state.pressed == Some(Action::Help) && !state.help;
            state.page = 0;
        }
        Some(Action::Older) => {
            let last = sim.combat_log().all().len().saturating_sub(1) / PAGE_SIZE;
            state.page = (state.page + 1).min(last);
        }
        Some(Action::Newer) => state.page = state.page.saturating_sub(1),
        _ => (),
    }
}

/// Restore the opening shot on launch/restart. During a turn the player
/// owns the camera, including zoom and yaw when recentering with Tab.
#[allow(clippy::too_many_arguments)]
pub(super) fn frame_squad(
    mut sim: ResMut<BattleSim>,
    input: Res<HudInput>,
    mut seen: Local<u64>,
    mut marker: Local<usize>,
    paused: Option<Res<BattlePaused>>,
    target: Option<ResMut<CameraTarget>>,
    rig: Option<ResMut<CameraRig>>,
    focus: Option<ResMut<CameraFocus>>,
    view: Option<ResMut<View>>,
) {
    let (Some(mut target), Some(mut rig), Some(mut focus)) = (target, rig, focus) else {
        return;
    };
    let crossing = sim.pending.crossing.take();
    if *seen != sim.generation {
        *seen = sim.generation;
        *marker = 0;
        let Some(start) = sim.battle() else {
            return;
        };
        focus.0 = squad_centre(start.unit_ids().into_iter().filter_map(|id| start.unit(id)));
        *rig = CameraRig::default();
        if let Some(site) = sim.location() {
            // Face into the section from the entrance, keeping the agents
            // just below centre. The east side looks back across the hall.
            if site.entrance() >= 14 {
                rig.rotate(std::f32::consts::FRAC_PI_2);
            } else if site.entrance() > 6 {
                rig.rotate(std::f32::consts::FRAC_PI_4);
            }
            let (dx, dy) = rig.screen_forward();
            focus.0 = (focus.0.0 + dx * 1.35, focus.0.1 + dy * 1.35);
            rig.zoom(0.8);
        }
        let restored = (!sim.log().is_empty())
            .then(|| squad_active(&sim).and_then(|id| start.unit(id)))
            .flatten();
        if let Some(u) = restored {
            focus.0 = centre(u.pos());
            rig.frame_level(sim.storey(), u.pos().z);
        }
        *target = CameraTarget {
            rig: *rig,
            focus: focus.0,
        };
        if let Some(mut view) = view {
            view.0 = crate::view::LevelView::new(sim.state().grid().dims().2);
            if let Some(u) = restored {
                view.0 = view.0.at(u.pos().z);
            }
        }
    } else if paused.is_none()
        && let Some(b) = sim.battle()
    {
        let pos = match input.pressed {
            None => crossing.and_then(|id| b.unit(id)).map(|u| u.pos()),
            Some(Action::Focus) => squad_active(&sim)
                .and_then(|id| b.unit(id))
                .map(|u| u.pos()),
            Some(Action::Objective) => {
                let points = b.objective().markers(b);
                let point = points.get(*marker % points.len().max(1)).copied();
                *marker = marker.wrapping_add(1);
                point
            }
            _ => None,
        };
        if let Some(pos) = pos {
            target.focus = centre(pos);
            target.rig.frame_level(sim.storey(), pos.z);
            if let Some(mut view) = view {
                view.0 = view.0.at(pos.z);
            }
        }
    }
}

fn centre(pos: sim::grid::GridPos) -> (f32, f32) {
    (f32::from(pos.x) + 0.5, f32::from(pos.y) + 0.5)
}

fn row(gap: f32) -> Node {
    Node {
        column_gap: px(gap),
        align_items: AlignItems::Center,
        ..default()
    }
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

fn plate(node: Node) -> impl Bundle {
    (
        Panel,
        Node {
            position_type: PositionType::Absolute,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            ..node
        },
        BackgroundColor(PANEL),
        BorderColor::all(RIM),
    )
}

fn button_color(action: Action, hovered: bool) -> Color {
    match (action, hovered) {
        (Action::End, false) => MINT,
        (Action::End, true) => WHITE,
        (_, false) => SLATE,
        (_, true) => Color::srgb(0.18, 0.38, 0.41),
    }
}

impl HudAssets {
    fn portrait(&self, parent: &mut ChildSpawnerCommands, unit: &sim::battle::Unit, size: f32) {
        if unit.side() == Side::Squad
            && let Some(set) = self.portraits.as_ref()
            && let Some(index) = unit
                .soldier()
                .map_or(u64::from(unit.id().0), |s| s.id.0)
                .checked_sub(1)
            && let Some(image) = set.get((index % set.len() as u64) as usize)
        {
            parent.spawn((
                ImageNode::new(image.clone()),
                Node {
                    width: px(size),
                    height: px(size),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
            ));
        }
    }

    fn label(&self, text: impl Into<String>, size: f32, color: Color, bold: bool) -> impl Bundle {
        let font = if bold { &self.bold } else { &self.regular };
        (
            Text::new(text),
            TextFont::from_font_size(size).with_font(font.clone()),
            TextColor(color),
        )
    }

    fn button(
        &self,
        parent: &mut ChildSpawnerCommands,
        action: Action,
        key: &str,
        title: &str,
        tight: bool,
    ) {
        let primary = action == Action::End;
        let color = if primary { INK } else { WHITE };
        parent
            .spawn((
                action,
                Node {
                    height: px(if tight { 34 } else { 42 }),
                    padding: UiRect::horizontal(px(if tight { 8 } else { 13 })),
                    border_radius: BorderRadius::all(px(7)),
                    ..row(7.)
                },
                BackgroundColor(button_color(action, false)),
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        padding: UiRect::axes(px(5), px(2)),
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                    BackgroundColor(if primary {
                        Color::srgba(0., 0., 0., 0.12)
                    } else {
                        INK
                    }),
                    children![self.label(key, 12., if primary { INK } else { MINT }, true)],
                ));
                if !title.is_empty() {
                    p.spawn(self.label(title, if tight { 14. } else { 16. }, color, true));
                }
            });
    }
}

/// Render only on a presentation change, including live window resizes.
#[derive(PartialEq)]
pub(super) struct Snapshot {
    mode: ShotMode,
    version: u64,
    size: Vec2,
    level: Option<u8>,
    hint: Option<String>,
    hint_left: bool,
    help: bool,
    log: bool,
    page: usize,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    mut commands: Commands,
    panels: Query<Entity, With<Panel>>,
    windows: Query<&Window>,
    sim: Res<BattleSim>,
    assets: Res<HudAssets>,
    input: Res<HudInput>,
    expanded: Res<CombatLogExpanded>,
    aim: Res<ShotHover>,
    view: Option<Res<View>>,
    paused: Option<Res<BattlePaused>>,
    results: Option<Res<MissionResults>>,
    mut previous: Local<Option<Snapshot>>,
) {
    let visible = paused.is_none() && results.is_none_or(|r| r.0.is_none());
    let battle = sim.battle().filter(|_| visible);
    let snapshot = battle.map(|_| Snapshot {
        mode: input.mode,
        version: sim.version(),
        size: windows
            .single()
            .map_or(Vec2::new(1280., 720.), Window::size),
        level: view.and_then(|v| v.0.focused_level()),
        hint_left: windows.single().is_ok_and(|w| {
            w.cursor_position()
                .is_some_and(|p| p.x > w.width() * 0.5 && p.y > w.height() * 0.45)
        }) && !expanded.0,
        hint: aim
            .text
            .clone()
            .or_else(|| sim.refusal().map(|e| explain(e).to_owned()))
            .or_else(|| super::cross_level(&sim).map(|_| "X · Change floor here".to_owned())),
        help: input.help && input.generation == sim.generation,
        log: expanded.0,
        page: input.page,
    });
    if *previous == snapshot {
        return;
    }
    *previous = snapshot;
    for entity in &panels {
        commands.entity(entity).despawn();
    }
    let (Some(battle), Some(state)) = (battle, previous.as_ref()) else {
        return;
    };
    let tight = state.size.x < 1020. || state.size.y < 570.;
    let margin = if tight { 8. } else { 18. };
    let ui = Layout {
        assets: &assets,
        state,
        tight,
        margin,
    };
    ui.header(&mut commands, battle, sim.location());
    if !state.help || (state.size.y >= 480. && state.size.x >= 740.) {
        ui.civic(&mut commands, &sim);
    }
    ui.footer(&mut commands, battle);
    ui.feedback(&mut commands, &sim);
}

struct Layout<'a> {
    assets: &'a HudAssets,
    state: &'a Snapshot,
    tight: bool,
    margin: f32,
}

impl Layout<'_> {
    fn header(
        &self,
        commands: &mut Commands,
        battle: &Battle,
        location: Option<sim::sites::Location>,
    ) {
        let f = self.assets;
        let m = self.margin;
        let level = match (location, self.state.level) {
            (Some(site), Some(z)) => site.floor_label(z),
            (Some(site), None) => site.floor_range(),
            (None, Some(0)) => "Ground".into(),
            (None, Some(z)) => format!("Level {z}"),
            (None, None) => "All floors".into(),
        };
        let narrow = self.state.size.x < 740.;
        let available = self.state.size.x
            - 2. * m
            - if narrow {
                0.
            } else if self.tight {
                212.
            } else {
                264.
            };
        commands
            .spawn(plate(Node {
                top: px(m),
                left: px(m),
                max_width: px(available),
                padding: UiRect::all(px(7)),
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(4),
                ..row(4.)
            }))
            .with_children(|p| {
                p.spawn(Node {
                    padding: UiRect::horizontal(px(8)),
                    ..column(1.)
                })
                .with_children(|p| {
                    p.spawn(f.label(
                        format!("ROUND {:02}", battle.round_number()),
                        if self.tight { 14. } else { 17. },
                        WHITE,
                        true,
                    ));
                    p.spawn(f.label(level, 13., MUTED, false));
                });
                for unit in battle.queue_ids().filter_map(|id| battle.unit(id)) {
                    let squad = unit.side() == Side::Squad;
                    let active = battle.active() == Some(unit.id());
                    let tint = if squad { MINT } else { CORAL };
                    let tag = if squad { "S" } else { "E" };
                    let hp = format!("{} HP", unit.hp());
                    let status = unit_status(battle, unit);
                    p.spawn((
                        Node {
                            min_width: px(if self.tight { 43 } else { 57 }),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(px(4), px(4)),
                            border_radius: BorderRadius::all(px(6)),
                            ..row(5.)
                        },
                        BackgroundColor(if active { tint } else { SLATE }),
                    ))
                    .with_children(|p| {
                        if !self.tight {
                            f.portrait(p, unit, 38.);
                        }
                        p.spawn(Node {
                            align_items: AlignItems::Center,
                            ..column(0.)
                        })
                        .with_children(|p| {
                            p.spawn(f.label(
                                format!("{tag}{}", unit.id().0),
                                if self.tight { 14. } else { 17. },
                                if active { INK } else { tint },
                                true,
                            ));
                            p.spawn(f.label(hp, 12., if active { INK } else { WHITE }, false));
                            if !status.is_empty() {
                                p.spawn(f.label(
                                    status,
                                    12.,
                                    if active { INK } else { GOLD },
                                    true,
                                ));
                            }
                        });
                    });
                }
            });
    }

    fn civic(&self, commands: &mut Commands, sim: &BattleSim) {
        let f = self.assets;
        let (report, band, witnesses, press) = civic_status(sim.state(), sim.context());
        let color = match report.scrutiny_band {
            Band::Low => MINT,
            Band::Medium => GOLD,
            Band::High => CORAL,
        };
        let m = self.margin;
        commands
            .spawn(plate(Node {
                right: px(m),
                top: px(if self.state.size.x < 740. { 78. } else { m }),
                width: px(if self.tight { 203 } else { 248 }),
                padding: UiRect::axes(
                    px(if self.tight { 10 } else { 15 }),
                    px(if self.tight { 7 } else { 12 }),
                ),
                ..column(4.)
            }))
            .with_children(|p| {
                if let Some(location) = sim.location() {
                    p.spawn(f.label(location.title(), 14., GOLD, true));
                    p.spawn(f.label(location.section(), 14., MUTED, false));
                    if !self.tight {
                        p.spawn(f.label(
                            crate::city::fittings::traces::call(location),
                            13.,
                            MUTED,
                            false,
                        ));
                    }
                    if let Some(b) = sim.battle() {
                        for patient in b.units().filter(|u| u.down().is_some()) {
                            use sim::soldiers::Down;
                            let (label, turns, color) = match patient.down() {
                                Some(Down::Bleeding(n)) => ("Bleeding", n, CORAL),
                                Some(Down::Unconscious(n)) => ("Waking", n, MINT),
                                None => continue,
                            };
                            let name = patient.soldier().map(|s| s.id.name()).unwrap_or_default();
                            p.spawn(f.label(
                                format!(
                                    "S{}  {name}  ·  {label}  {}",
                                    patient.id().0,
                                    "●".repeat(usize::from(turns))
                                ),
                                14.,
                                color,
                                true,
                            ));
                        }
                        let obj = b.objective();
                        p.spawn(f.label(obj.task().brief(), 14., WHITE, true));
                        let status = if obj.task() == sim::objectives::Task::Rescue
                            && let Some(person) = b.crowd().get(sim::objectives::STAFF)
                        {
                            format!("Escort C20 · {}", location.floor_label(person.pos().z))
                        } else if matches!(
                            obj.task(),
                            sim::objectives::Task::Investigation
                                | sim::objectives::Task::Infiltration
                        ) {
                            let floors: std::collections::BTreeSet<_> =
                                obj.markers(b).iter().map(|p| p.z).collect();
                            let floors = floors
                                .into_iter()
                                .map(|z| location.floor_label(z))
                                .collect::<Vec<_>>()
                                .join(" / ");
                            format!("{} · {floors}", obj.status(b))
                        } else {
                            obj.status(b)
                        };
                        p.spawn(f.label(status, 14., GOLD, true));
                        if let Some(team) = b.team() {
                            let name = crate::results::prototype_faction_names().name(team.faction);
                            p.spawn(f.label(
                                format!("{name} · {}", team.status()),
                                13.,
                                MINT,
                                false,
                            ));
                        }
                    }
                }
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(4.)
                })
                .with_children(|p| {
                    p.spawn(f.label("SCRUTINY", 13., MUTED, true));
                    p.spawn(f.label(
                        format!("{}   {}", report.scrutiny, band.to_uppercase()),
                        16.,
                        color,
                        true,
                    ));
                });
                p.spawn(f.label(press, 14., WHITE, false));
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(4.)
                })
                .with_children(|p| {
                    p.spawn(f.label(format!("Witnesses  {witnesses}"), 13., MUTED, false));
                    p.spawn(f.label(
                        format!("Evacuated  {}", report.evacuated),
                        13.,
                        MUTED,
                        false,
                    ));
                });
            });
    }

    fn footer(&self, commands: &mut Commands, battle: &Battle) {
        let f = self.assets;
        let m = self.margin;
        // Leave room for the agent panel and all six action buttons.
        let t = self.tight || self.state.size.x < 1240.;
        let narrow = self.state.size.x < 1040.;
        let active = battle.active().and_then(|id| battle.unit(id));
        let squad = active.is_some_and(|unit| unit.side() == Side::Squad);
        let tint = if squad { MINT } else { CORAL };
        commands
            .spawn(plate(Node {
                bottom: px(m),
                left: px(m),
                padding: UiRect::axes(px(if t { 10 } else { 15 }), px(10)),
                ..row(if t { 10. } else { 18. })
            }))
            .with_children(|p| {
                if let Some(outcome) = battle.outcome() {
                    let message = match outcome {
                        Outcome::SquadWon => "Squad wins",
                        Outcome::EnemyWon => "Squad defeated",
                    };
                    p.spawn(f.label(message, 20., WHITE, true));
                    return;
                }
                let Some(unit) = active else { return };
                if self.state.size.x >= 760. {
                    f.portrait(p, unit, if t { 40. } else { 58. });
                }
                let who = if squad { "AGENT" } else { "ENEMY" };
                let ap = battle.ap_units(unit.id());
                p.spawn(column(0.)).with_children(|p| {
                    p.spawn(f.label(
                        unit.soldier().map_or_else(
                            || format!("{who}  {:02}", unit.id().0),
                            |s| format!("S{}  {}", unit.id().0, s.id.name()),
                        ),
                        if t { 16. } else { 20. },
                        tint,
                        true,
                    ));
                    p.spawn(f.label(format!("{} HP", unit.hp()), 14., WHITE, true));
                });
                p.spawn(column(5.)).with_children(|p| {
                    p.spawn(f.label(
                        format!("{} / {AP_CAP} AP", f32::from(ap) / f32::from(UNITS_PER_AP)),
                        if t { 15. } else { 18. },
                        WHITE,
                        true,
                    ));
                    p.spawn(row(3.)).with_children(|p| {
                        for i in 0..AP_CAP {
                            let unspent = ap
                                .saturating_sub(u16::from(i) * UNITS_PER_AP)
                                .min(UNITS_PER_AP);
                            p.spawn((
                                Node {
                                    width: px(if t { 13 } else { 19 }),
                                    height: px(8),
                                    border_radius: BorderRadius::all(px(2)),
                                    ..default()
                                },
                                BackgroundColor(SLATE),
                            ))
                            .with_child((
                                Node {
                                    width: percent(
                                        100. * f32::from(unspent) / f32::from(UNITS_PER_AP),
                                    ),
                                    height: percent(100),
                                    border_radius: BorderRadius::all(px(2)),
                                    ..default()
                                },
                                BackgroundColor(tint),
                            ));
                        }
                    });
                });
                if squad && !narrow {
                    f.button(p, Action::Focus, "Tab", "Focus", t);
                }
            });
        commands
            .spawn(plate(Node {
                bottom: px(m),
                right: px(m),
                padding: UiRect::all(px(7)),
                ..row(6.)
            }))
            .with_children(|p| {
                f.button(
                    p,
                    Action::Help,
                    "H",
                    if narrow { "Help" } else { "Controls" },
                    t,
                );
                f.button(p, Action::Log, "L", "Log", t);
                if squad && battle.outcome().is_none() {
                    if active.is_some_and(|u| u.weapon().is_some()) {
                        let (number, next) = match self.state.mode {
                            ShotMode::Quick => ("1", ShotMode::Standard),
                            ShotMode::Standard => ("2", ShotMode::Aimed),
                            ShotMode::Aimed => ("3", ShotMode::Quick),
                        };
                        f.button(
                            p,
                            Action::Mode(next),
                            if narrow { number } else { "1–3" },
                            if narrow {
                                ""
                            } else {
                                super::targeting::mode_name(self.state.mode)
                            },
                            t,
                        );
                        f.button(p, Action::Watch, "G", if narrow { "" } else { "Guard" }, t);
                    }
                    f.button(p, Action::Delay, "F", if narrow { "" } else { "Delay" }, t);
                    f.button(p, Action::End, "Space", "End turn", t);
                }
            });
    }

    fn controls(&self, commands: &mut Commands, bottom: f32) {
        const KEYS: &[(&str, &str)] = &[
            ("Click", "Move, attack, break or evacuate"),
            ("X", "Take stairs or lift underfoot"),
            ("U on cyan +", "Use adjacent fixture · 1 AP"),
            ("Shift + click", "Shoot enemy, wall or prop"),
            ("1 / 2 / 3", "Quick / Standard / Aimed"),
            ("G", "Guard · reserve shot, end turn"),
            ("Hold Alt", "Preview sight and shots"),
            ("Q / E", "Turn   ·   0.5 AP"),
            ("Space / F", "End turn / delay"),
            ("Tab / O", "Focus agent / cycle objectives"),
            ("WASD / arrows", "Pan camera"),
            ("Z / C", "Rotate camera"),
            ("Wheel / − / =", "Zoom"),
            ("PgUp / PgDn or , / .", "Change level"),
            ("Home", "Automatic cutaway"),
            ("L / R", "Combat log / restart mission"),
            ("V / N", "Mute / steady lighting"),
        ];
        const LEGEND: &str = "Green  3+ AP left     Yellow  1–2     Red  0\n\
            Blue  water     Orange  power     Yellow  gas\n\
            White  calm     Green  leaving     Purple  witness";
        let f = self.assets;
        commands
            .spawn(plate(Node {
                right: px(self.margin),
                bottom: px(bottom),
                width: px(350.),
                padding: UiRect::all(px(if self.tight { 10 } else { 16 })),
                ..column(if self.tight { 1. } else { 6. })
            }))
            .with_children(|p| {
                p.spawn(f.label("CONTROLS    /    H to close", 14., MINT, true));
                for &(key, label) in KEYS {
                    p.spawn(row(8.)).with_children(|p| {
                        p.spawn((
                            Node {
                                width: px(100),
                                ..default()
                            },
                            f.label(key, 14., GOLD, true),
                        ));
                        p.spawn(f.label(label, 14., WHITE, false));
                    });
                }
                p.spawn(f.label("MAP KEY", 13., MINT, true));
                p.spawn(f.label(LEGEND, 14., WHITE, false));
            });
    }

    fn feedback(&self, commands: &mut Commands, sim: &BattleSim) {
        let f = self.assets;
        let m = self.margin;
        let bottom = m + if self.tight { 70. } else { 80. };
        let lines = sim.combat_log().all();
        if self.state.help {
            self.controls(commands, bottom);
        } else if self.state.log {
            let pages = lines.len().div_ceil(PAGE_SIZE).max(1);
            let page = self.state.page.min(pages - 1);
            let end = lines.len() - page * PAGE_SIZE;
            let start = end.saturating_sub(PAGE_SIZE);
            commands
                .spawn(plate(Node {
                    left: px(m),
                    bottom: px(bottom),
                    width: px(366.),
                    padding: UiRect::all(px(14)),
                    ..column(8.)
                }))
                .with_children(|p| {
                    p.spawn(f.label(
                        format!("COMBAT LOG     {} / {pages}     L to close", pages - page),
                        14.,
                        MINT,
                        true,
                    ));
                    let text = if lines.is_empty() {
                        "No events yet".into()
                    } else {
                        lines[start..end].join("\n")
                    };
                    p.spawn(f.label(text, 15., WHITE, false));
                    p.spawn(row(6.)).with_children(|p| {
                        if page + 1 < pages {
                            f.button(p, Action::Older, "[", "Older", true);
                        }
                        if page > 0 {
                            f.button(p, Action::Newer, "]", "Newer", true);
                        }
                    });
                });
        } else if !lines.is_empty() && !(self.state.hint_left && self.state.hint.is_some()) {
            commands
                .spawn(plate(Node {
                    bottom: px(bottom),
                    left: px(m),
                    max_width: px(if self.tight { 225 } else { 385 }),
                    padding: UiRect::axes(px(12), px(8)),
                    ..column(4.)
                }))
                .with_children(|p| {
                    p.spawn(f.label("COMBAT LOG", 12., MUTED, true));
                    p.spawn(f.label(sim.combat_log().recent().join("\n"), 14., WHITE, false));
                });
        }
        if !self.state.help {
            let message = self.state.hint.as_deref();
            if let Some(text) = message
                && (!self.state.log || self.state.size.x >= 760.)
            {
                commands
                    .spawn(plate(Node {
                        bottom: px(bottom),
                        right: if self.state.hint_left {
                            Val::Auto
                        } else {
                            px(m)
                        },
                        left: if self.state.hint_left {
                            px(m)
                        } else {
                            Val::Auto
                        },
                        max_width: percent(48),
                        padding: UiRect::axes(px(13), px(9)),
                        ..column(3.)
                    }))
                    .with_children(|p| {
                        for (i, line) in text.lines().enumerate() {
                            let colour = if i == 0 {
                                MINT
                            } else if line.starts_with("Miss") || line.starts_with("At risk") {
                                GOLD
                            } else {
                                WHITE
                            };
                            p.spawn(f.label(
                                line,
                                if self.tight {
                                    13.
                                } else if i == 0 {
                                    16.
                                } else {
                                    14.
                                },
                                colour,
                                i == 0,
                            ));
                        }
                    });
            }
        }
    }
}
