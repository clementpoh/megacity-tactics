//! Tactical panels. Hit-test the same physical rectangles Bevy rendered, so
//! clicking a control never also selects a tile behind it.
use super::icons::Icon;
use super::{
    BattlePaused, BattleSim, CombatLogExpanded, Prompt, ShotHover, civic_status, explain,
    fled_line, free_to_shoot, squad_active, unit_status, unit_symbols,
};
use crate::View;
use crate::keycap::{self, ENTER, ESC, KeyButton, Keycap, cap, compact};
use crate::models::actors::has_creature_rig;
pub(crate) mod menu;
pub(crate) mod morning;
use crate::camera::{CameraFocus, CameraRig, CameraTarget, squad_centre};
use crate::controls::{Bind, Bindings, Keyboard, SELECT};
use crate::results::MissionResults;
use crate::symbols::Symbols;
use bevy::prelude::*;
use sim::ap::UNITS_PER_AP;
use sim::battle::{Battle, Outcome, Side};
use sim::city::Goal;
use sim::equipment::{Backpack, Helmet};
use sim::ranged::ShotMode;
use sim::scrutiny::Band;

fn chip(parent: &mut ChildSpawnerCommands, f: &HudAssets, action: Action, title: &str) {
    parent
        .spawn((
            action,
            Node {
                padding: UiRect::axes(px(6), px(3)),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(SLATE),
        ))
        .with_children(|p| {
            p.spawn(f.label(title, 12., WHITE, false));
        });
}

pub(super) const INK: Color = Color::srgb(0.045, 0.115, 0.15);
const PANEL: Color = Color::srgba(0.04, 0.105, 0.14, 0.96);
const RIM: Color = Color::srgba(0.58, 0.83, 0.84, 0.32);
pub(super) const SLATE: Color = Color::srgb(0.12, 0.23, 0.27);
pub(super) const WHITE: Color = Color::srgb(0.98, 0.99, 0.95);
const MUTED: Color = Color::srgb(0.69, 0.80, 0.82);
pub(super) const MINT: Color = Color::srgb(0.43, 0.94, 0.78);
pub(super) const GOLD: Color = Color::srgb(1., 0.79, 0.39);
pub(super) const CORAL: Color = Color::srgb(1., 0.57, 0.49);

#[derive(Resource, Default)]
pub(super) struct HudAssets {
    icons: Handle<Image>,
    regular: Handle<Font>,
    bold: Handle<Font>,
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
            assets.icons = server.load("ui/tactical.png");
        }
    }
    commands.insert_resource(assets);
}

// Rebuild top-level nodes together. Only the painted panels intercept input.
#[derive(Component)]
pub(super) struct HudRoot;

#[derive(Component)]
pub(super) struct Panel;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Mode(ShotMode),
    Target,
    Watch,
    Kneel,
    Delay,
    End,
    Focus,
    Objective,
    Help,
    Log,
    Older,
    Newer,
    FloorUp,
    FloorDown,
    Close,
    Belt(u8),
    Main,
    Side,
    Scrutiny,
    Press,
}

impl Action {
    fn binding(self) -> Option<Bind> {
        Some(match self {
            Self::Mode(ShotMode::Quick) => Bind::Quick,
            Self::Mode(ShotMode::Standard) => Bind::Standard,
            Self::Mode(ShotMode::Aimed) => Bind::Aimed,
            Self::Mode(ShotMode::Sidearm) => Bind::Sidearm,
            Self::Focus => Bind::Focus,
            Self::Help => Bind::Help,
            Self::Log => Bind::Log,
            Self::Target => Bind::Target,
            Self::Watch => Bind::Watch,
            Self::Kneel => Bind::Kneel,
            Self::Delay => Bind::Delay,
            Self::End => Bind::End,
            Self::Objective => Bind::Objective,
            Self::Older => Bind::Older,
            Self::Newer => Bind::Newer,
            Self::FloorUp => Bind::Up,
            Self::FloorDown => Bind::Down,
            Self::Close
            | Self::Belt(_)
            | Self::Main
            | Self::Side
            | Self::Scrutiny
            | Self::Press => {
                return None;
            }
        })
    }
}

#[derive(Clone, Copy)]
enum ButtonLayout {
    Full,
    Tight,
    Stacked,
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

impl HudInput {
    pub(crate) fn floor_up(&self) -> bool {
        self.pressed == Some(Action::FloorUp)
    }

    pub(crate) fn floor_down(&self) -> bool {
        self.pressed == Some(Action::FloorDown)
    }
}

const PAGE_SIZE: usize = 8;

pub(super) fn shortcut(keys: &Keyboard) -> Option<Action> {
    if keys.back() {
        return Some(Action::Close);
    }
    [
        Action::Mode(ShotMode::Quick),
        Action::Mode(ShotMode::Standard),
        Action::Mode(ShotMode::Aimed),
        Action::Mode(ShotMode::Sidearm),
        Action::Watch,
        Action::Kneel,
        Action::Help,
        Action::Log,
        Action::Target,
        Action::Focus,
        Action::Objective,
        Action::Older,
        Action::Newer,
    ]
    .into_iter()
    .find(|action| action.binding().is_some_and(|b| keys.pressed(b)))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn input(
    keys: Keyboard,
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
    mut armed: ResMut<super::orders::Armed>,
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
        if hovered && mouse.just_pressed(SELECT) {
            state.pressed = Some(*action);
        }
    }
    state.pressed = state.pressed.or_else(|| shortcut(&keys));
    match state.pressed {
        Some(Action::Mode(mode)) => {
            let armed = |(_, id)| sim.battle()?.unit(id)?.gun(mode);
            if activation.and_then(armed).is_some() {
                state.mode = mode;
            }
        }
        Some(Action::Close | Action::Log | Action::Help) => {
            state.help = state.pressed == Some(Action::Help) && !state.help;
            state.page = 0;
        }
        Some(Action::Older) => {
            let last = sim.combat_log().all().len().saturating_sub(1) / PAGE_SIZE;
            state.page = (state.page + 1).min(last);
        }
        Some(Action::Newer) => state.page = state.page.saturating_sub(1),
        Some(Action::Main) => state.mode = ShotMode::Standard,
        Some(Action::Side) => {
            if activation
                .and_then(|(_, id)| sim.battle()?.unit(id)?.gun(ShotMode::Sidearm))
                .is_some()
            {
                state.mode = ShotMode::Sidearm;
            }
        }
        Some(Action::Belt(slot)) => {
            let item = activation.and_then(|(_, id)| {
                sim.battle()?.unit(id).map(|u| {
                    u.belt_slot(if slot == 0 {
                        sim::equipment::Pouch::First
                    } else {
                        sim::equipment::Pouch::Second
                    })
                })
            });
            armed.0 = item.filter(|item| *item != sim::equipment::Belt::None);
        }
        _ => (),
    }
}

/// Below this width the civic panel sits below the initiative strip.
const STACKED_WIDTH: f32 = 800.;

/// Restore the opening shot on launch/restart. During a turn the player
/// owns the camera, including zoom and yaw when recentering on the agent.
#[allow(clippy::too_many_arguments)]
pub(super) fn frame_squad(
    mut sim: ResMut<BattleSim>,
    windows: Query<&Window>,
    input: Res<HudInput>,
    mut seen: Local<u64>,
    mut marker: Local<usize>,
    mut passage: Local<Option<sim::battle::taps::Passage>>,
    mut searching: Local<bool>,
    menu: Res<menu::Menu>,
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
        *searching = start.objective().searching();
        *passage = start.two_taps().map(|t| t.passage);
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
            // Include the public aisle and the squad together on the
            // glasshouse evacuation. Never frame from hidden actor positions.
            if site.area() == sim::sites::Area::Glasshouse
                && site.wing() == sim::sites::Wing::Front
                && start.objective().task() == sim::objectives::Task::Evacuation
                && start.team().is_some_and(|t| t.faction == sim::sites::PAX)
            {
                let (x, z) = rig.screen_right();
                // Keep the officers to the left of the stacked civic panel.
                let (shift, zoom) = if windows.single().is_ok_and(|w| w.width() < STACKED_WIDTH) {
                    (6.7, 3.55)
                } else {
                    (2.65, 1.25)
                };
                focus.0 = (focus.0.0 + x * shift, focus.0.1 + z * shift);
                rig.zoom(zoom);
            }
        }
        if start.early_ward().is_some() {
            // Keep the blue entrance clear of the order board and the nurse above the controls.
            let narrow = windows.single().is_ok_and(|w| w.width() / w.height() < 1.7);
            rig.rotate(-1.91);
            rig.zoom(if narrow { 4.5 } else { 3.7 });
            focus.0 = (if narrow { 9.4 } else { 8.8 }, 8.1);
        } else if start.third_shift().is_some() {
            rig.rotate(-1.91);
            rig.zoom(2.3);
            focus.0 = (5.6, 4.8);
        } else if start.two_taps().is_some() {
            // Look through the glass from the public floor, with the lift and
            // the squad together and the changed worker moving toward screen right.
            rig.rotate(-1.91);
            rig.zoom(1.2);
            focus.0 = (5.85, 2.85);
        } else if sim.is_orchard() {
            rig.frame_level(sim.storey(), 1);
            rig.rotate(-2.65);
            rig.zoom(2.3);
            focus.0 = (5.6, 4.7);
        } else if sim.study == Some(crate::playtest::Study::Borer) {
            // The wall hides most of the board. Frame the observers on their
            // side, rather than aiming into the unseen half of the building.
            rig.zoom(1.);
        } else if sim.location().is_none() && start.units().any(|u| has_creature_rig(u.kind())) {
            // Keep both observers and the creature clear of the turn strip.
            let (w, h, _) = sim.state().grid().dims();
            focus.0 = (f32::from(w) * 0.5, f32::from(h) * 0.5);
            if start
                .units()
                .any(|u| u.kind() == sim::battle::UnitKind::Vatborn)
            {
                // Leave room above the controls for a retreat and a full Haymaker.
                focus.0 = (4.02, 5.43);
                rig.rotate(0.09);
                rig.zoom(-0.28);
            }
        }
        // The upper offices hide the first defender under a solid roof.
        let restored = (!sim.log().is_empty() || start.raid().is_some())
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
        // A moving lift signal becomes the first focus again each round.
        // Leave the player's camera alone until they request a marker.
        if let Some(t) = b.two_taps()
            && *passage != Some(t.passage)
        {
            *passage = Some(t.passage);
            *marker = 0;
        }
        // A first sighting through the grille can be a whole floor offscreen.
        // Frame it once, without tracking anything that has slipped out of view.
        let mut contact = None;
        if *searching && !b.objective().searching() {
            *searching = false;
            *marker = 0;
            contact = b
                .units()
                .find(|u| {
                    u.kind() == sim::battle::UnitKind::Silt
                        && b.units().any(|a| {
                            a.side() == Side::Squad
                                && a.down().is_none()
                                && a.sees_unit(sim.state().grid(), u)
                        })
                })
                .map(|u| u.pos());
        }
        let pos = menu.focus().or(contact).or_else(|| match input.pressed {
            None => crossing.and_then(|id| b.unit(id)).map(|u| u.pos()),
            Some(Action::Focus) => squad_active(&sim)
                .and_then(|id| b.unit(id))
                .map(|u| u.pos()),
            Some(Action::Objective) => {
                let mut points = b.objective().markers(b);
                if let Some(patient) = b.unit(sim::battle::withdrawal::SURVIVOR)
                    && b.survivor().is_some()
                    && patient.carrier().is_none()
                {
                    points.push(patient.pos());
                }
                let point = points.get(*marker % points.len().max(1)).copied();
                *marker = marker.wrapping_add(1);
                point
            }
            _ => None,
        });
        if let Some(pos) = pos {
            target.focus = centre(pos);
            target.rig.frame_level(sim.storey(), pos.z);
            if let Some(mut view) = view {
                view.0 = view.0.at(pos.z);
            }
        }
    }
}

/// Spells out a unit's state symbols while the pointer is over its place in the turn order.
#[derive(Component)]
pub(super) struct StateNames;

pub(super) fn name_states(
    windows: Query<&Window>,
    chips: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut names: Query<(&ChildOf, &mut Visibility), With<StateNames>>,
) {
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    for (chip, mut visibility) in &mut names {
        let over = chips.get(chip.parent()).is_ok_and(|(node, transform)| {
            cursor.is_some_and(|p| node.contains_point(*transform, p))
        });
        visibility.set_if_neq(if over {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// What the agent's helmet does now, where that differs from a standard one. The action bar
/// leaves no room for its name.
fn helmet_state(battle: &Battle, unit: &sim::battle::Unit) -> Option<(String, Color)> {
    let helmet = unit.helmet();
    if battle.has_ringing_ears(unit.id()) {
        Some(("Ears ringing".into(), GOLD))
    } else if battle.is_drowned_out(unit.id()) {
        Some(("Drowned out".into(), GOLD))
    } else if helmet == Helmet::ListeningHeadset {
        Some(("Listening".into(), WHITE))
    } else {
        (helmet != Helmet::Standard).then(|| (format!("Sees {}", helmet.sight()), WHITE))
    }
}

fn name_first(status: &str) -> String {
    let mut letters = status.chars();
    letters
        .next()
        .map(|c| c.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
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

fn hint_row() -> Node {
    Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(3),
        ..row(11.)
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
        HudRoot,
        panel(Node {
            position_type: PositionType::Absolute,
            ..node
        }),
    )
}

fn panel(node: Node) -> impl Bundle {
    (
        Panel,
        Node {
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
    fn icon(&self, p: &mut ChildSpawnerCommands, icon: Icon, size: f32, color: Color) {
        p.spawn((
            ImageNode {
                image: self.icons.clone(),
                rect: Some(icon.rect()),
                color,
                ..default()
            },
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.,
                ..default()
            },
        ));
    }

    fn hint(&self, p: &mut ChildSpawnerCommands, keys: &[Keycap], title: &str) {
        p.spawn(row(4.)).with_children(|p| {
            for &key in keys {
                compact(p, &self.bold, key);
            }
            p.spawn(self.label(title, 13., MUTED, false));
        });
    }

    fn navigation(&self, p: &mut ChildSpawnerCommands, keys: &Bindings, title: &str) {
        let arrows = [Bind::WestAlt, Bind::NorthAlt, Bind::SouthAlt, Bind::EastAlt]
            .map(|b| keys.key(b).into());
        self.hint(p, &arrows, title);
    }

    fn chord(&self, p: &mut ChildSpawnerCommands, keys: &Bindings, b: Bind) {
        compact(p, &self.bold, keys.key(b));
        let mouse = match b {
            Bind::Fire | Bind::Shove => Keycap::LeftClick,
            Bind::Floors => Keycap::Wheel,
            _ => return,
        };
        p.spawn(self.label("+", 12., MUTED, true));
        compact(p, &self.bold, mouse);
    }

    pub(super) fn label(
        &self,
        text: impl Into<String>,
        size: f32,
        color: Color,
        bold: bool,
    ) -> impl Bundle {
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
        keys: &Bindings,
        title: &str,
        layout: ButtonLayout,
    ) {
        let Some(binding) = action.binding() else {
            return;
        };
        let primary = action == Action::End;
        let color = if primary { INK } else { WHITE };
        let (height, padding, font, size, gap) = match layout {
            ButtonLayout::Full => (42, 8, 15., 20., 6.),
            ButtonLayout::Tight => (34, 5, 14., 16., 4.),
            ButtonLayout::Stacked => (46, 7, 13., 16., 4.),
        };
        let stacked = matches!(layout, ButtonLayout::Stacked);
        parent
            .spawn((
                KeyButton,
                action,
                Node {
                    height: px(height),
                    padding: UiRect::horizontal(px(padding)),
                    border_radius: BorderRadius::all(px(7)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..if stacked { column(2.) } else { row(gap) }
                },
                BackgroundColor(button_color(action, false)),
            ))
            .with_children(|p| {
                let contents = |p: &mut ChildSpawnerCommands| {
                    // The Kneel key also stands an agent up, and shows which it will do.
                    let icon = if title == "Stand" {
                        Some(Icon::Stand)
                    } else {
                        Icon::binding(binding)
                    };
                    if let Some(icon) = icon {
                        self.icon(p, icon, size, color);
                    }
                    if !stacked {
                        p.spawn(self.label(title, font, color, true));
                    }
                    if matches!(layout, ButtonLayout::Full) {
                        cap(p, &self.bold, keys.key(binding));
                    } else {
                        compact(p, &self.bold, keys.key(binding));
                    }
                };
                if stacked {
                    p.spawn(row(gap)).with_children(contents);
                    if !title.is_empty() {
                        p.spawn(self.label(title, font, color, true));
                    }
                } else {
                    contents(p);
                }
            });
    }
}

/// Render only on a presentation change, including live window resizes.
#[derive(PartialEq)]
pub(super) struct Snapshot {
    keys: Bindings,
    mode: ShotMode,
    version: u64,
    size: Vec2,
    level: Option<u8>,
    hint: Option<String>,
    prompts: Vec<(Prompt, String)>,
    cursor: bool,
    knacks: Vec<sim::soldiers::Knack>,
    crew: Option<sim::crews::Crew>,
    hint_left: bool,
    tile_left: Option<f32>,
    help: bool,
    log: bool,
    page: usize,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    mut commands: Commands,
    panels: Query<Entity, With<HudRoot>>,
    windows: Query<&Window>,
    sim: Res<BattleSim>,
    assets: Res<HudAssets>,
    (portraits, city): (
        Res<crate::portraits::Portraits>,
        Option<Res<crate::city::CityLayer>>,
    ),
    (icons, symbols): (Res<crate::knack_icons::KnackIcons>, Res<Symbols>),
    bindings: Res<Bindings>,
    input: Res<HudInput>,
    expanded: Res<CombatLogExpanded>,
    aim: Res<ShotHover>,
    menu: Res<menu::Menu>,
    view: Option<Res<View>>,
    paused: Option<Res<BattlePaused>>,
    results: Option<Res<MissionResults>>,
    mut previous: Local<Option<Snapshot>>,
) {
    let visible =
        paused.is_none() && menu.overview().is_none() && results.is_none_or(|r| r.0.is_none());
    let battle = sim.battle().filter(|_| visible);
    let size = windows
        .single()
        .map_or(Vec2::new(1280., 720.), Window::size);
    let snapshot = battle.map(|_| Snapshot {
        keys: bindings.clone(),
        mode: input.mode,
        version: sim.version(),
        size,
        tile_left: menu.tile_bounds(size.x).map(|(left, _)| left),
        level: view.and_then(|v| v.0.focused_level()),
        hint_left: menu.inspecting()
            || windows.single().is_ok_and(|w| {
                w.cursor_position()
                    .is_some_and(|p| p.x > w.width() * 0.5 && p.y > w.height() * 0.45)
            }) && !expanded.0,
        knacks: aim.knacks.clone(),
        crew: aim.crew,
        hint: aim.text.clone().or_else(|| {
            aim.prompts
                .is_empty()
                .then(|| sim.refusal().map(|e| explain(e).to_owned()))
                .flatten()
        }),
        prompts: if aim.text.is_none()
            && aim.prompts.is_empty()
            && sim.refusal().is_none()
            && super::cross_level(&sim).is_some()
        {
            vec![(Prompt::Action(Bind::Cross), "Change floor here".into())]
        } else {
            aim.prompts.clone()
        },
        cursor: menu.cursor(),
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
        orchard: sim.is_orchard(),
        portraits: city
            .as_ref()
            .map_or_else(|| portraits.clone(), |c| portraits.assigned(&c.campaign)),
        icons: &icons,
        symbols: &symbols,
        assets: &assets,
        state,
        tight,
        margin,
    };
    if !state.help || state.size.y >= 685. {
        // A wrapped initiative strip determines the next panel's position.
        let stacked = state.size.x < STACKED_WIDTH;
        commands
            .spawn((
                HudRoot,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(margin),
                    left: px(margin),
                    right: px(margin),
                    align_items: AlignItems::FlexStart,
                    justify_content: JustifyContent::SpaceBetween,
                    ..if stacked { column(8.) } else { row(8.) }
                },
            ))
            .with_children(|top| {
                ui.header(top, battle, &sim);
                if !state.help {
                    ui.civic(top, &sim);
                }
            });
    }
    ui.footer(&mut commands, battle);
    ui.feedback(&mut commands, &sim);
}

struct Layout<'a> {
    orchard: bool,
    portraits: crate::portraits::Portraits,
    icons: &'a crate::knack_icons::KnackIcons,
    symbols: &'a Symbols,
    assets: &'a HudAssets,
    state: &'a Snapshot,
    tight: bool,
    margin: f32,
}

pub(super) fn floor_label(sim: &BattleSim, level: Option<u8>) -> String {
    if sim.battle().is_some_and(|b| b.raid().is_some())
        && let Some(z) = level
    {
        return super::raid::floor(z);
    }
    match (sim.location(), level) {
        (Some(site), Some(z)) => site.floor_label(z),
        (Some(site), None) => site.floor_range(),
        (None, Some(0)) => "Ground".into(),
        (None, Some(z)) => format!("Level {z}"),
        (None, None) => "All floors".into(),
    }
}
impl Layout<'_> {
    fn portrait(
        &self,
        p: &mut ChildSpawnerCommands,
        battle: &Battle,
        unit: &sim::battle::Unit,
        size: f32,
    ) {
        if unit.side() != Side::Squad {
            return;
        }
        if let Some(id) = super::field_identity(battle, unit.id()) {
            p.spawn(self.portraits.agent(id, size));
        } else {
            p.spawn(self.portraits.standalone(unit.id().0, self.orchard, size));
        }
    }

    fn founder(&self, battle: &Battle, unit: &sim::battle::Unit) -> Option<&'static str> {
        if !self.orchard || unit.side() != Side::Squad {
            return None;
        }
        super::field_identity(battle, unit.id())
            .or_else(|| super::founder(unit.id()))
            .map(sim::soldiers::SoldierId::given_name)
    }

    fn header(&self, commands: &mut ChildSpawnerCommands, battle: &Battle, sim: &BattleSim) {
        let f = self.assets;
        let grid = sim.state().grid();
        let level = match (self.orchard, self.state.level) {
            (true, Some(0)) => "Gallery".to_string(),
            (true, Some(1)) => "Concourse".to_string(),
            _ => floor_label(sim, self.state.level),
        };
        commands
            .spawn(panel(Node {
                min_width: px(0.),
                max_width: percent(100.),
                padding: UiRect::all(px(7)),
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(4),
                ..row(4.)
            }))
            .with_children(|p| {
                self.floors(p, grid.dims().2);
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
                    if battle.objective().searching() && unit.kind() == sim::battle::UnitKind::Silt
                    {
                        continue;
                    }
                    // Automatic team turns are represented by assignment in the
                    // mission panel. Never expose a hidden member's health here.
                    let lent = battle.is_lent(unit.id());
                    if matches!(unit.side(), Side::Faction(_)) && !lent {
                        continue;
                    }
                    let squad = unit.side() == Side::Squad;
                    let active = battle.active() == Some(unit.id());
                    let tint = if squad || lent { MINT } else { CORAL };
                    let tag = crate::combat_log::prefix(unit.side());
                    let hp = if unit.is_shell() {
                        "Shell".to_owned()
                    } else {
                        format!("{} HP", unit.hp())
                    };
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
                        if !self.tight && squad {
                            self.portrait(p, battle, unit, if self.orchard { 30. } else { 38. });
                        }
                        if !self.tight
                            && let Some(crew) = super::known_crew(battle, grid, unit)
                        {
                            p.spawn(self.symbols.patch(crew, 30.));
                        }
                        p.spawn(Node {
                            align_items: AlignItems::Center,
                            ..column(0.)
                        })
                        .with_children(|p| {
                            p.spawn(f.label(
                                match self.founder(battle, unit) {
                                    Some(name) if !self.tight => format!("S{} {name}", unit.id().0),
                                    _ => format!("{tag}{}", unit.id().0),
                                },
                                if self.tight { 14. } else { 17. },
                                if active { INK } else { tint },
                                true,
                            ));
                            p.spawn(f.label(hp, 12., if active { INK } else { WHITE }, false));
                            if !status.is_empty() {
                                let ink = if active { INK } else { GOLD };
                                p.spawn(row(4.)).with_children(|p| {
                                    for (symbol, count) in unit_symbols(battle, unit) {
                                        p.spawn(self.symbols.symbol(symbol, 16., ink));
                                        if let Some(n) = count {
                                            p.spawn(f.label(n.to_string(), 12., ink, true));
                                        }
                                    }
                                });
                            }
                        });
                        if !status.is_empty() {
                            p.spawn((
                                StateNames,
                                Visibility::Hidden,
                                GlobalZIndex(30),
                                Node {
                                    position_type: PositionType::Absolute,
                                    top: percent(100.),
                                    left: px(0),
                                    margin: UiRect::top(px(4)),
                                    padding: UiRect::axes(px(8), px(5)),
                                    border: UiRect::all(px(1)),
                                    border_radius: BorderRadius::all(px(6)),
                                    ..default()
                                },
                                BackgroundColor(INK),
                                BorderColor::all(RIM),
                            ))
                            .with_children(|p| {
                                p.spawn((
                                    f.label(name_first(&status), 13., WHITE, false),
                                    TextLayout::no_wrap(),
                                ));
                            });
                        }
                    });
                }
            });
    }

    /// Buttons for the floor keys. They come before the floor's name, whose width
    /// changes, so repeated clicks land on the same button.
    fn floors(&self, p: &mut ChildSpawnerCommands, levels: u8) {
        if levels < 2 {
            return;
        }
        let f = self.assets;
        let level = self.state.level;
        p.spawn(column(3.)).with_children(|p| {
            for (action, bind, end) in [
                (Action::FloorUp, Bind::Up, levels - 1),
                (Action::FloorDown, Bind::Down, 0),
            ] {
                let usable = level != Some(end);
                let mut button = p.spawn((
                    Node {
                        height: px(if self.tight { 23 } else { 27 }),
                        padding: UiRect::horizontal(px(5)),
                        border_radius: BorderRadius::all(px(6)),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(5.)
                    },
                    BackgroundColor(if usable {
                        button_color(action, false)
                    } else {
                        SLATE.with_alpha(0.4)
                    }),
                ));
                if usable {
                    button.insert((KeyButton, action));
                }
                button.with_children(|p| {
                    let (ink, style) = if usable {
                        (WHITE, keycap::Style::Regular)
                    } else {
                        (MUTED.with_alpha(0.5), keycap::Style::Disabled)
                    };
                    if let Some(icon) = Icon::binding(bind) {
                        f.icon(p, icon, 18., ink);
                    }
                    keycap::draw(p, &f.bold, self.state.keys.key(bind).into(), style);
                });
            }
        });
    }

    fn departures(&self, p: &mut ChildSpawnerCommands, sim: &BattleSim, b: &Battle) {
        use sim::{battle::withdrawal::SURVIVOR, soldiers::Down};
        let f = self.assets;
        let failed = b.objective().unattainable(b);
        let (goal, colour) = if b.primary_complete() {
            ("Goal met", MINT)
        } else if failed {
            ("Goal failed", CORAL)
        } else {
            ("Squad", MINT)
        };
        p.spawn(f.label(
            format!("{goal} · {} out", b.safe_count()),
            14.,
            colour,
            true,
        ));
        let at_exit = squad_active(sim)
            .and_then(|id| b.unit(id))
            .is_some_and(|u| sim.state().grid().is_exit(u.pos()));
        let hint = if b.holds_field() {
            "Agent menu · Recover field"
        } else if b.primary_complete() || failed {
            "Stay to help or leave via an exit"
        } else {
            "Use the agent menu at an exit to leave"
        };
        if at_exit && !b.holds_field() {
            f.hint(p, &[Keycap::RightClick], "At exit · Your agent can leave");
        } else {
            p.spawn(f.label(hint, 13., WHITE, false));
        }
        for patient in b
            .units()
            .filter(|u| u.side() == Side::Squad && u.down().is_some())
        {
            let (label, turns, color) = match b.care_deadline(sim.state().grid(), patient.id()) {
                Some(Down::Bleeding(n)) => ("Bleeding", n, CORAL),
                Some(Down::Unconscious(_)) if patient.id() == SURVIVOR => ("Recover", 0, GOLD),
                Some(Down::Unconscious(_)) if patient.carrier().is_some() => ("Stable", 0, MINT),
                Some(Down::Unconscious(n)) => ("Waking", n, MINT),
                Some(Down::Restrained) | None => continue,
            };
            let who = super::field_name(b, patient.id());
            let at = patient.pos();
            let detail = if let Some(carrier) = patient.carrier() {
                format!("with {}", super::field_name(b, carrier))
            } else if patient.id() == SURVIVOR {
                format!("{} · {}, {}", floor_label(sim, Some(at.z)), at.x, at.y)
            } else {
                String::new()
            };
            p.spawn(f.label(
                format!(
                    "{who} · {label} {} {detail}",
                    "●".repeat(usize::from(turns))
                ),
                13.,
                color,
                true,
            ));
        }
    }

    fn passage(
        &self,
        p: &mut ChildSpawnerCommands,
        sim: &BattleSim,
        b: &Battle,
        t: sim::battle::taps::Encounter,
    ) {
        use super::passage::{identification, outcome};
        use sim::battle::taps::{ARCHIVE, LAST, Ledger, Order, Passage};
        let f = self.assets;
        p.spawn(hint_row()).with_children(|p| {
            p.spawn(f.label("TWO TAPS", 14., GOLD, true));
            f.hint(p, &[self.state.keys.key(Bind::Objective).into()], "Markers");
        });
        p.spawn(f.label(
            format!(
                "Evacuate 3 · {} safe",
                sim::objectives::Objective::evacuated(b)
            ),
            15.,
            MINT,
            true,
        ));
        match t.passage {
            Passage::Waiting => {
                p.spawn(f.label(
                    if t.who == sim::city::Changed::Tomas {
                        "Step onto the gold lift bay to check Tomas’s badge."
                    } else {
                        "Step onto the gold lift bay to read the badge."
                    },
                    14.,
                    WHITE,
                    true,
                ));
                p.spawn(f.label("Passengers east · Green exits", 13., MUTED, false));
            }
            Passage::Walking(x) => {
                p.spawn(f.label(identification(t), 14., WHITE, true));
                p.spawn(f.label(
                    format!("{} opened the east gate.", t.who.name()),
                    13.,
                    MINT,
                    false,
                ));
                if x == LAST {
                    p.spawn(f.label("Last chance · Hold the lift now", 14., CORAL, true));
                } else {
                    p.spawn(f.label(
                        format!(
                            "Red lift · Arrives in {} {}",
                            LAST - x,
                            if LAST - x == 1 { "round" } else { "rounds" }
                        ),
                        14.,
                        CORAL,
                        true,
                    ));
                }
                if t.ledger == Ledger::Archive {
                    p.spawn(f.label(
                        format!(
                            "Blue archive · {} to copy",
                            if ARCHIVE - x == 1 {
                                "Last round".to_owned()
                            } else {
                                format!("{} rounds", ARCHIVE - x)
                            }
                        ),
                        13.,
                        WHITE,
                        false,
                    ));
                } else {
                    p.spawn(f.label(
                        if t.ledger == Ledger::Secured {
                            "Ledger secured".to_owned()
                        } else {
                            format!("{} has the ledger", t.who.name())
                        },
                        13.,
                        WHITE,
                        false,
                    ));
                }
                if !t.traced {
                    p.spawn(f.label("Gold bay · Trace the signal", 13., GOLD, false));
                } else {
                    p.spawn(f.label("Signal traced to B42", 13., MINT, true));
                }
                if let Some(u) = squad_active(sim).and_then(|id| b.unit(id))
                    && let Some(order) = t.actions(u.pos()).next()
                {
                    let hint = match order {
                        Order::Follow => "Agent menu · Follow signal",
                        Order::Hold => "Agent menu · Hold lift",
                        Order::Copy => "Agent menu · Secure ledger",
                    };
                    p.spawn(f.label(hint, 13., WHITE, true));
                } else {
                    f.hint(p, &[Keycap::RightClick], "Your agent on a bay · Actions");
                }
            }
            _ => {
                p.spawn(f.label(outcome(t), 14., GOLD, true));
                p.spawn(f.label(super::passage::evidence(t), 13., WHITE, false));
            }
        }
    }

    fn civic(&self, commands: &mut ChildSpawnerCommands, sim: &BattleSim) {
        let f = self.assets;
        let compact_trial = self.tight && sim.battle().is_some_and(|b| b.trial().is_some());
        let (report, band, witnesses, press) = civic_status(sim.state(), sim.context());
        let color = match report.scrutiny_band {
            Band::Low => MINT,
            Band::Medium => GOLD,
            Band::High => CORAL,
        };
        commands
            .spawn(panel(Node {
                flex_shrink:0.,
                align_self: if self.state.size.x < STACKED_WIDTH { AlignSelf::FlexEnd } else { AlignSelf::FlexStart },
                width: px(if compact_trial {
                    246
                } else if self.tight {
                    203
                } else {
                    248
                }),
                padding: UiRect::axes(
                    px(if self.tight { 10 } else { 15 }),
                    px(if self.tight { 7 } else { 12 }),
                ),
                ..column(if compact_trial { 2. } else { 4. })
            }))
            .with_children(|p| {
                if let Some(b) = sim.battle() {
                    use sim::soldiers::Down;
                    let grid = sim.state().grid();
                    let mut patients: Vec<_> = b
                        .crowd()
                        .present()
                        .iter()
                        .filter_map(|c| {
                            let timer = c.care_deadline(grid)?;
                            crate::battle_input::squad_sees(grid, b, c.pos()).then_some((c, timer))
                        })
                        .collect();
                    patients.sort_by_key(|(_, timer)| match timer {
                        Down::Bleeding(n) => (0, *n),
                        Down::Unconscious(n) => (1, *n),
                        Down::Restrained => (2, 0),
                    });
                    for (c, timer) in patients.iter().take(3) {
                        let (action, color) = match timer {
                            Down::Bleeding(1) => ("Stabilise now".to_owned(), CORAL),
                            Down::Bleeding(n) => (format!("Stabilise · {n} rounds"), CORAL),
                            Down::Unconscious(_) if c.threatened_by_fire(grid) => {
                                ("Move out of fire".to_owned(), CORAL)
                            }
                            Down::Unconscious(_) if c.carrier().is_some() => {
                                ("Stable · carried".to_owned(), MINT)
                            }
                            Down::Unconscious(n) => (format!("Stable · wakes in {n}"), MINT),
                            Down::Restrained => ("Restrained".to_owned(), MINT),
                        };
                        let who = c.carrier().map_or_else(
                            || format!("C{}", c.id().0),
                            |u| format!("S{} / C{}", u.0, c.id().0),
                        );
                        p.spawn(f.label(format!("{who} · {action}"), 14., color, true));
                    }
                    if patients.len() > 3 {
                        p.spawn(f.label(
                            format!("+{} more down", patients.len() - 3),
                            13.,
                            CORAL,
                            true,
                        ));
                    }
                }
                if let Some((b, raid)) = sim.battle().and_then(|b| Some((b, b.raid()?))) {
                    let [order, hint, left] = super::raid::orders(b, raid);
                    p.spawn(f.label("RAID ON THE OFFICE", 14., GOLD, true));
                    p.spawn(f.label(order, 15., WHITE, true));
                    p.spawn(f.label(hint, 13., MUTED, false));
                    p.spawn(f.label(left, 14., MINT, true));
                    p.spawn(hint_row()).with_children(|p| {
                        f.hint(p, &[self.state.keys.key(Bind::Objective).into()], "Show me");
                    });
                }
                if let Some(b) = sim.battle().filter(|b| b.extraction_enabled()) {
                    self.departures(p, sim, b);
                    if let Some(w)=b.early_ward(){
                        p.spawn(hint_row()).with_children(|p| {
                            p.spawn(f.label("THE EARLY WARD  /  06:42", 14., GOLD, true));
                            f.hint(p, &[self.state.keys.key(Bind::Objective).into()], "Markers");
                        });
                        for line in super::early_ward::orders(w) {
                            p.spawn(f.label(line,14.,WHITE,false));
                        }
                    }
                    if let Some(s)=b.third_shift(){
                        p.spawn(hint_row()).with_children(|p| {
                            p.spawn(f.label("THIRD SHIFT  /  B42", 14., GOLD, true));
                            f.hint(p, &[self.state.keys.key(Bind::Objective).into()], "Markers");
                        });
                        for (line,color) in super::shift::orders(sim,b,s) {
                            p.spawn(f.label(line,14.,color,false));
                        }
                    }
                    if let Some(t)=b.two_taps(){self.passage(p,sim,b,t);}
                }
                if sim.is_orchard()
                    && let Some(b) = sim.battle()
                {
                    p.spawn(f.label("ORCHARD ROW  /  001", 14., GOLD, true));
                    p.spawn(f.label("The Morning Shift", 16., WHITE, true));
                    let obj = b.objective();
                    if let Some(search) = obj.search() {
                        p.spawn(f.label(if sim.lost_tomas() {"Tomas missing  ·  Lift offline"} else {"Lift came up empty  ·  Offline"}, 14., CORAL, true));
                        let (order, hint) = if b.primary_complete() {
                            ("Arcade evacuation complete.", "Bring the remaining team home.")
                        } else if obj.unattainable(b) {
                            ("Too few bystanders remain.", "Help survivors or bring the team home.")
                        } else if search.contact {
                            ("Evacuate three bystanders from the arcade.", if sim.state().amphibious_silt() {"Silt crawl on land. Two dry turns kill them."} else {"Silt stay in water."})
                        } else {
                            ("Search the flooded gallery. Use either stair.", "You can clear the queue now.")
                        };
                        p.spawn(f.label(order, 15., WHITE, true));
                        p.spawn(f.label(hint, 13., MUTED, false));
                        let target = if search.contact || obj.unattainable(b) { "Exits" } else { "Search area" };
                        p.spawn(hint_row()).with_children(|p| {
                            f.hint(p, &[self.state.keys.key(Bind::Objective).into()], target);
                            f.hint(p, &[self.state.keys.key(Bind::Focus).into()], "Agent");
                        });
                        if search.radio && self.tight {
                            p.spawn(f.label("Duty radio · The speaker retired twelve years ago.", 13., GOLD, true));
                        } else if search.radio {
                            p.spawn(f.label("DUTY RADIO  /  Logged", 13., GOLD, true));
                            p.spawn(f.label("“Stand by.” A cough. “Stand by.” The same cough.", 13., MUTED, false));
                            p.spawn(f.label("“We’re almost finished. We’ll be up shortly.”", 14., WHITE, false));
                            p.spawn(f.label("Supervisor  ·  I trained under that man. He retired twelve years ago.", 13., MINT, false));
                        }
                    } else {
                        p.spawn(f.label("Five workers missing. Escort three bystanders to safety.", 14., WHITE, false));
                    }
                    p.spawn(f.label(obj.status(b), 14., MINT, true));
                    if !self.tight && obj.search().is_none() {
                        p.spawn(f.label(
                            "Tram and market above · Pump gallery below",
                            13.,
                            MUTED,
                            false,
                        ));
                    }
                }
                if let Some(battle) = sim.battle() {
                    use sim::battle::{HeatOrgan, UnitKind};
                    // How to fight a creature stops mattering once it is down.
                    for u in battle.units().filter(|u| u.down().is_none()) {
                        if matches!(u.kind(), UnitKind::Bulwark | UnitKind::Vatborn | UnitKind::Borer | UnitKind::Husk(_) | UnitKind::Murmuration)
                            && battle.units().any(|a| {
                                a.side() == Side::Squad
                                    && a.down().is_none()
                                    && a.sees_unit(sim.state().grid(), u)
                            })
                        {
                            if u.kind() == UnitKind::Borer {
                                let title = if sim.location().is_none() { "BORER   /   Field study" } else { "BORER   /   Contact" };
                                p.spawn(f.label(title, 16., GOLD, true));
                                p.spawn(f.label("Digs through walls and floors", 14., CORAL, true));
                                let (state, colour) = if u.hide_holds() {
                                    (format!("Hide · {} less from every hit", sim::battle::HIDE), WHITE)
                                } else {
                                    ("Off its feet · hits land in full".into(), MINT)
                                };
                                p.spawn(f.label(state, 14., colour, true));
                                p.spawn(f.label("Live water or a fall puts it down. Fire does nothing.", 14., WHITE, false));
                                continue;
                            }
                            if u.flies() {
                                let title = if sim.location().is_none() { "MURMURATION   /   Field study" } else { "MURMURATION   /   Contact" };
                                p.spawn(f.label(title, 16., GOLD, true));
                                p.spawn(f.label("Flies over walls and between floors", 14., CORAL, true));
                                let birds = u.hp();
                                let damage = u.melee_damage();
                                p.spawn(f.label(format!("{birds} birds · {damage} damage"), 14., WHITE, true));
                                p.spawn(f.label("Each hit takes one bird, and fewer birds do less. They keep away from fire, and it scatters them.", 14., WHITE, false));
                                continue;
                            }
                            if matches!(u.kind(), UnitKind::Husk(_)) {
                                let title = if sim.location().is_none() { "HUSK   /   Field study" } else { "HUSK   /   Contact" };
                                p.spawn(f.label(title, 16., GOLD, true));
                                let (state, advice) = if u.is_shell() {
                                    ("Shell · no hit hurts it", "Lead it into fire or live water, or keep away. It is slow, and it does not count as an enemy left.")
                                } else {
                                    ("Killed, it gets up as a shell", "Kill it last, or while it burns. Only fire or live water stops the shell.")
                                };
                                p.spawn(f.label(state, 14., CORAL, true));
                                p.spawn(f.label(advice, 14., WHITE, false));
                                continue;
                            }
                            if battle.is_lent(u.id()) {
                                p.spawn(f.label("VATBORN   /   On loan", 16., GOLD, true));
                                p.spawn(f.label("House Amarant · fights by itself, on our side", 14., MINT, true));
                                let cost = sim::city::LOST_VATBORN_STANDING.unsigned_abs();
                                let advice = format!("Whoever sees it is a horror witness. If it is killed, we lose {cost} standing.");
                                p.spawn(f.label(advice, 14., WHITE, false));
                                continue;
                            }
                            if u.kind() == UnitKind::Vatborn {
                                let title = if sim.vatborn_escape() { "VATBORN   /   Escape" } else { "VATBORN   /   Field study" };
                                p.spawn(f.label(title, 16., GOLD, true));
                                p.spawn(f.label("Heavy forearm · House Amarant", 14., WHITE, true));
                                p.spawn(f.label("Single tile · No front plate", 14., MINT, true));
                                use sim::battle::{ImpactRules,PUNCH_TILES,HAYMAKER_TILES};
                                if battle.impact_rules()==ImpactRules::Current {
                                    p.spawn(f.label("Heavy · resists shoves", 14., MINT, true));
                                    if u.haymaker_target().is_some() {
                                        p.spawn(f.label(format!("HAYMAKER · {HAYMAKER_TILES} tiles"), 16., CORAL, true));
                                        p.spawn(f.label("Leave the red tile before it swings.", 14., WHITE, true));
                                    } else {
                                        p.spawn(f.label(format!("Punch · {PUNCH_TILES} tile   /   Haymaker · {HAYMAKER_TILES}"), 14., CORAL, true));
                                    }
                                } else if battle.impact_rules()==ImpactRules::TwoTileFling {
                                    p.spawn(f.label("Punch · throws 2 tiles", 15., CORAL, true));
                                }
                                if battle.impact_rules()!=ImpactRules::Original {
                                    p.spawn(f.label("Open ground · prone. Wall slam · lose a turn.", 14., WHITE, false));
                                }
                                p.spawn(f.label(
                                    format!("Graft loss · {} collateral", sim::battle::VATBORN_VALUE),
                                    13.,
                                    GOLD,
                                    false,
                                ));
                                continue;
                            }
                            let title = if sim.bulwark_breach() { "BULWARK   /   Breach" } else { "BULWARK   /   Field study" };
                            p.spawn(f.label(title, 16., GOLD, true));
                            p.spawn(f.label("2×2 · House Amarant", 14., WHITE, true));
                            if let Some(agent) = squad_active(sim).and_then(|id| battle.unit(id)) {
                                let (label, colour) = if u.plated_from(agent.pos()) {
                                    ("Front plate · 0 damage", CORAL)
                                } else {
                                    ("Flank exposed", MINT)
                                };
                                p.spawn(f.label(label, 15., colour, true));
                            }
                            p.spawn(f.label(
                                if sim.bulwark_breach() {
                                    "The rear is exposed. Electrified water under any one tile is lethal."
                                } else {
                                    "Get behind the plates or break the blue tank, then the orange conduit."
                                },
                                14.,
                                WHITE,
                                false,
                            ));
                            p.spawn(f.label(
                                format!(
                                    "Graft loss · {} collateral",
                                    sim::battle::BULWARK_VALUE
                                ),
                                13.,
                                GOLD,
                                false,
                            ));
                        }
                        if let UnitKind::Stoker(organ) = u.kind() {
                            let study = sim.location().is_none();
                            if !study
                                && !battle.units().any(|agent| {
                                    agent.side() == Side::Squad
                                        && agent.down().is_none()
                                        && agent.sees_unit(sim.state().grid(), u)
                                })
                            {
                                continue;
                            }
                            let title = if study {
                                "STOKER   /   Field study"
                            } else if sim.plan.and_then(|p| p.stoker)
                                == Some(sim::city::StokerIntel::Catalogued)
                            {
                                "STOKER   /   Lab file"
                            } else {
                                "STOKER   /   Contact"
                            };
                            p.spawn(f.label(title, 16., GOLD, true));
                            if u.footprint() == sim::battle::Footprint::Square {
                                p.spawn(f.label("2×2 body · Breaks walls", 14., CORAL, true));
                            }
                            let (state, hint) = match organ {
                                HeatOrgan::Unknown => {
                                    ("Anatomy unknown", "Two agents must see the Stoker at once.")
                                }
                                HeatOrgan::Exposed => (
                                    "Heat organ exposed",
                                    if battle.active().and_then(|id| battle.unit(id)).is_some_and(
                                        |actor| actor.has_knack(sim::soldiers::Knack::Anatomist),
                                    ) {
                                        "Anatomist · Standard or Aimed stops healing and steam."
                                    } else {
                                        "An Aimed hit disables healing and steam."
                                    },
                                ),
                                HeatOrgan::Disabled => (
                                    "Heat organ disabled",
                                    if study {
                                        "Healing and steam stopped. Defeat the Stoker."
                                    } else {
                                        "Healing and steam stopped."
                                    },
                                ),
                            };
                            p.spawn(f.label(state, 14., MINT, true));
                            p.spawn(f.label(hint, 14., WHITE, false));
                            if organ != HeatOrgan::Disabled {
                                p.spawn(f.label(
                                    format!(
                                        "+{} HP each dry round. Steam on odd rounds.",
                                        sim::battle::STOKER_REGEN
                                    ),
                                    13.,
                                    MUTED,
                                    false,
                                ));
                            }
                            if study && u.mark().is_some() {
                                p.spawn(f.label("S1 marked the Stoker for S2.", 13., GOLD, false));
                            }
                        }
                    }
                    if battle.units().any(|u| u.mark().is_some()) {
                        p.spawn(f.label(
                            format!("Marked · allies +{}%", sim::battle::SPOTTER_BONUS),
                            14.,
                            GOLD,
                            true,
                        ));
                        p.spawn(f.label(
                            "Orange corners · in view\nBlue corners · last seen",
                            13.,
                            WHITE,
                            false,
                        ));
                    }
                }
                if let Some(location) = sim.location() {
                    if !compact_trial {
                        p.spawn(f.label(location.title(), 14., GOLD, true));
                        let section = sim.battle().and_then(Battle::protection).map_or_else(
                            || location.section().to_owned(),
                            |cover| format!("{} · Pax {}", location.section(), cover.tier.name()),
                        );
                        p.spawn(f.label(section, 14., MUTED, false));
                    }
                    if !self.tight && sim.battle().is_none_or(|b| b.trial().is_none()) {
                        p.spawn(f.label(
                            if sim.raid().is_some() {
                                "Nobody asked us to come."
                            } else {
                                crate::city::fittings::traces::call(location)
                            },
                            13.,
                            MUTED,
                            false,
                        ));
                    }
                    if let Some(b) = sim.battle() {
                        for patient in b.units().filter(|u| {
                            !b.extraction_enabled() && u.side() == Side::Squad && u.down().is_some()
                        }) {
                            use sim::soldiers::Down;
                            let (label, turns, color) = match b.care_deadline(sim.state().grid(), patient.id()) {
                                Some(Down::Bleeding(n)) => ("Bleeding", n, CORAL),
                                Some(Down::Unconscious(n)) => ("Waking", n, MINT),
                                Some(Down::Restrained) | None => continue,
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
                        if let Some(w) = b.trial() {
                            for (key, text, colour) in
                                crate::trial::briefing(sim, b, w, &self.state.keys)
                            {
                                let text = f.label(
                                    text,
                                    if compact_trial { 12. } else { 13. },
                                    colour,
                                    true,
                                );
                                if let Some(key) = key {
                                    p.spawn(row(5.)).with_children(|p| {
                                        compact(p, &f.bold, key);
                                        p.spawn(text);
                                    });
                                } else {
                                    p.spawn(text);
                                }
                            }
                        } else {
                            if let Some(contact) = sim.contact() {
                                p.spawn(f.label(format!("C20 · {}", contact.name()), 15., WHITE, true));
                                if sim.remembered_lift().is_some() {
                                    p.spawn(f.label(
                                        format!(
                                            "{} · Lift marked in mint on {}",
                                            contact.agent.name(),
                                            location.floor_label(0)
                                        ),
                                        13.,
                                        MINT,
                                        true,
                                    ));
                                }
                            } else if !b.primary_complete() && !obj.unattainable(b) {
                                let brief = sim.raid().map_or(obj.task().brief(), |r| r.goal.brief());
                                p.spawn(f.label(brief, 14., WHITE, true));
                            }
                            if let Some(note)=b.trace_hint(sim.state().grid()) {
                                p.spawn(f.label(note,13.,GOLD,true));
                            }
                            if let Some(person)=b.survivor() && b.unit(sim::battle::withdrawal::SURVIVOR).is_some_and(|u|u.side()==Side::Enemy){
                                p.spawn(f.label(format!("{} · subdue and recover",person.given_name()),13.,GOLD,true));
                            }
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
                                let status = match sim.raid() {
                                    // Every other line reads the same for both.
                                    Some(r) if r.goal == Goal::Gear && obj.courier().is_none() => {
                                        "Find the strongroom".into()
                                    }
                                    _ => obj.status(b),
                                };
                                format!("{status} · {floors}")
                            } else {
                                obj.status(b)
                            };
                            p.spawn(f.label(status, 14., GOLD, true));
                        }
                        for team in b.responders().iter().filter(|t| t.assignment == sim::battle::Assignment::StaffSafety) {
                            let label = if team.faction == sim::prototype_map::BIOTECH_HOUSE {
                                "Amarant".to_string()
                            } else {
                                crate::results::prototype_faction_names().name(team.faction)
                            };
                            p.spawn(f.label(format!("{label} · {}", team.intent()), 13., GOLD, false));
                        }
                        if let Some(team) = b.team() {
                            let name = crate::results::prototype_faction_names().name(team.faction);
                            p.spawn(f.label(
                                if team.faction == sim::sites::PAX
                                    && team.progress == sim::factions::Progress::Supporting
                                    && let Some(cover) = b.protection()
                                    && let Some(id) = team.pax_target(sim.state().grid(), b)
                                    && cover.covers(id)
                                {
                                    format!("Pax · {} takes priority", cover.tier.name())
                                } else {
                                    format!("{name} · {}", team.status())
                                },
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
                    p.spawn((Action::Scrutiny, f.label("SCRUTINY", 13., MUTED, true)));
                    p.spawn(f.label(
                        format!("{}   {}", report.scrutiny, band.to_uppercase()),
                        16.,
                        color,
                        true,
                    ));
                });
                if let Some((next, more)) = Band::next(report.scrutiny) {
                    let next = if next == Band::High { "high" } else { "medium" };
                    p.spawn(f.label(format!("{more} more to {next}"), 13., MUTED, false));
                }
                p.spawn((Action::Press, f.label(press, 14., WHITE, false)));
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
                if let Some(line) =
                    (sim.battle()).and_then(|b| super::goods::line(b, |z| floor_label(sim, Some(z))))
                {
                    p.spawn(f.label(line, 13., GOLD, true));
                }
                if let Some(line) = super::sabotage_line(sim.state()) {
                    p.spawn(f.label(line, 13., GOLD, false));
                }
                if let Some(line) = super::harm_line(sim.state(), &report) {
                    p.spawn(f.label(line, 13., CORAL, true));
                }
                if let Some(b) = sim.battle() {
                    for charge in b.charges() {
                        let tint = if charge.theirs { CORAL } else { GOLD };
                        p.spawn(f.label(super::charge_line(b, charge), 13., tint, true));
                    }
                    for (owner, _) in b.drones() {
                        let who = super::field_name(b, owner);
                        p.spawn(f.label(format!("Drone · up until {who}'s next turn"), 13., MINT, true));
                    }
                }
                if let Some(line) = fled_line(sim.state()) {
                    p.spawn(f.label(line, 13., GOLD, false));
                }
            });
    }

    fn agent_bottom(&self) -> f32 {
        // A stacked keycap row is 46 px plus 14 px padding and two border pixels.
        self.margin
            + if self.state.size.x < STACKED_WIDTH {
                62. + 8.
            } else {
                0.
            }
    }

    fn footer(&self, commands: &mut Commands, battle: &Battle) {
        let f = self.assets;
        let m = self.margin;
        // Leave room for the agent panel and all seven action buttons.
        // Long rebound shortcuts need more space than single-letter defaults.
        let defaults = Bindings::default();
        let extra: usize = [
            Bind::Help,
            Bind::Log,
            Bind::Target,
            Bind::Watch,
            Bind::Kneel,
            Bind::Delay,
            Bind::End,
            Bind::Focus,
        ]
        .into_iter()
        .map(|b| {
            keycap::length(self.state.keys.key(b)).saturating_sub(keycap::length(defaults.key(b)))
        })
        .sum();
        let available = self.state.size.x - extra as f32 * 8.;
        let t = self.tight || available < 1430.;
        let narrow = available < 1200.;
        let layout = if narrow {
            ButtonLayout::Stacked
        } else if t {
            ButtonLayout::Tight
        } else {
            ButtonLayout::Full
        };
        let active = battle.active().and_then(|id| battle.unit(id));
        let squad = active.is_some_and(|unit| unit.side() == Side::Squad);
        let tint = if squad { MINT } else { CORAL };
        commands
            .spawn(plate(Node {
                bottom: px(self.agent_bottom()),
                left: px(m),
                padding: UiRect::axes(px(if t { 10 } else { 15 }), px(10)),
                ..row(if t { 8. } else { 13. })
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
                    self.portrait(p, battle, unit, if t { 40. } else { 58. });
                }
                let who = if squad { "AGENT" } else { "ENEMY" };
                let name = super::field_identity(battle, unit.id())
                    .map(|id| id.name())
                    .or_else(|| self.founder(battle, unit).map(str::to_owned));
                let ap = battle.ap_units(unit.id());
                p.spawn(column(0.)).with_children(|p| {
                    p.spawn(f.label(
                        name.map_or_else(
                            || format!("{who}  {:02}", unit.id().0),
                            |name| format!("S{}  {name}", unit.id().0),
                        ),
                        if t { 16. } else { 20. },
                        tint,
                        true,
                    ));
                    p.spawn(row(7.)).with_children(|p| {
                        p.spawn(f.label(format!("{} HP", unit.hp()), 14., WHITE, true));
                        if unit.loadout().is_some_and(|l| l.armour.points() > 0) {
                            let left = unit.armour();
                            let tint = if left > 0 { WHITE } else { MUTED };
                            p.spawn(f.label(format!("Armour {left}"), 13., tint, true));
                        }
                        if let Some(turns) = unit.last_stand() {
                            p.spawn(f.label(format!("Last stand {turns}"), 13., CORAL, true));
                        }
                        if let Some(shots) = unit.charge() {
                            let tint = if shots > 0 { WHITE } else { GOLD };
                            let cell = unit.weapon().is_some_and(|w| w.electric);
                            let name = if cell { "Cell" } else { "Shots" };
                            p.spawn(f.label(format!("{name} {shots}"), 13., tint, true));
                        }
                        if let Some(n) = unit.sidearm_shots() {
                            p.spawn(f.label(
                                format!("Side {n}"),
                                13.,
                                if n == 0 { GOLD } else { WHITE },
                                true,
                            ));
                        }
                        if let Some((state, tint)) = helmet_state(battle, unit) {
                            p.spawn(f.label(state, 13., tint, true));
                        }
                        match unit.backpack() {
                            Backpack::MedicalPack => {
                                let uses = unit.pack_uses();
                                let tint = if uses > 0 { WHITE } else { MUTED };
                                p.spawn(f.label(format!("Medical pack {uses}"), 13., tint, true));
                            }
                            Backpack::Jammer => {
                                p.spawn(f.label("Jammer", 13., WHITE, true));
                            }
                            Backpack::SpotterDrone => {
                                let (state, tint) = if unit.pack_uses() > 0 {
                                    ("Spotter drone", WHITE)
                                } else {
                                    ("Drone broken", MUTED)
                                };
                                p.spawn(f.label(state, 13., tint, true));
                            }
                            Backpack::FlightHarness => {
                                let uses = unit.pack_uses();
                                let tint = if uses > 0 { WHITE } else { MUTED };
                                p.spawn(f.label(format!("Harness {uses}"), 13., tint, true));
                            }
                            Backpack::CuttingRig => {
                                p.spawn(f.label("Cutting rig", 13., WHITE, true));
                            }
                            Backpack::None => {}
                        }
                        let load = if unit.grafted() { "" } else { " · 2× move" };
                        if let Some(patient) = battle.agent_passenger(unit.id()) {
                            p.spawn(f.label(
                                format!("{}{load}", super::field_name(battle, patient.id())),
                                13.,
                                GOLD,
                                true,
                            ));
                        } else if let Some(c) = battle.crowd().passenger(unit.id()) {
                            p.spawn(f.label(format!("C{}{load}", c.id().0), 13., GOLD, true));
                        }
                    });
                });
                p.spawn(column(5.)).with_children(|p| {
                    p.spawn(Node {
                        align_items: AlignItems::Baseline,
                        ..row(6.)
                    })
                    .with_children(|p| {
                        p.spawn(f.label(
                            format!(
                                "{} / {} AP",
                                f32::from(ap) / f32::from(UNITS_PER_AP),
                                unit.endurance().cap()
                            ),
                            if t { 15. } else { 18. },
                            WHITE,
                            true,
                        ));
                        let shoots = squad && unit.weapon().is_some();
                        if shoots && !narrow && free_to_shoot(battle, unit) {
                            p.spawn(f.label(
                                super::targeting::mode_name(self.state.mode),
                                13.,
                                MUTED,
                                false,
                            ));
                        }
                    });
                    p.spawn(row(3.)).with_children(|p| {
                        let cap = unit.endurance().cap();
                        for i in 0..cap {
                            let unspent = ap
                                .saturating_sub(u16::from(i) * UNITS_PER_AP)
                                .min(UNITS_PER_AP);
                            p.spawn((
                                Node {
                                    width: px((if t { 96. } else { 132. }) / f32::from(cap) - 3.),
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
                    f.button(p, Action::Focus, &self.state.keys, "Focus", layout);
                }
                if squad && let Some(load) = unit.loadout() {
                    p.spawn(row(4.)).with_children(|p| {
                        chip(
                            p,
                            f,
                            Action::Main,
                            crate::symbols::item_name(sim::equipment::Item::Main(load.main)),
                        );
                        if load.secondary.sidearm().is_some() {
                            chip(
                                p,
                                f,
                                Action::Side,
                                crate::symbols::item_name(sim::equipment::Item::Secondary(
                                    load.secondary,
                                )),
                            );
                        }
                        p.spawn(f.label(format!("Armour {}", unit.armour()), 12., WHITE, false));
                        for (slot, pouch) in [
                            (0, sim::equipment::Pouch::First),
                            (1, sim::equipment::Pouch::Second),
                        ] {
                            let item = unit.belt_slot(pouch);
                            let uses = if item == sim::equipment::Belt::None {
                                0
                            } else {
                                1
                            };
                            chip(
                                p,
                                f,
                                Action::Belt(slot),
                                &format!("{} {uses}", crate::symbols::belt_name(item)),
                            );
                        }
                        if load.backpack != sim::equipment::Backpack::None {
                            p.spawn(f.label(
                                format!(
                                    "{} {}",
                                    crate::symbols::item_name(sim::equipment::Item::Backpack(
                                        load.backpack
                                    )),
                                    unit.pack_uses()
                                ),
                                12.,
                                WHITE,
                                false,
                            ));
                        }
                    });
                }
            });
        commands
            .spawn(plate(Node {
                bottom: px(m),
                right: px(m),
                // Seven buttons just fit a phone-width window.
                padding: UiRect::all(px(if available < 480. { 4 } else { 7 })),
                ..row(if available < 480. { 2. } else { 6. })
            }))
            .with_children(|p| {
                f.button(
                    p,
                    Action::Help,
                    &self.state.keys,
                    if available < 480. {
                        ""
                    } else if narrow {
                        "Help"
                    } else {
                        "Controls"
                    },
                    layout,
                );
                f.button(
                    p,
                    Action::Log,
                    &self.state.keys,
                    if available < 480. { "" } else { "Log" },
                    layout,
                );
                if squad && battle.outcome().is_none() {
                    if active.is_some_and(|u| u.weapon().is_some() && free_to_shoot(battle, u)) {
                        f.button(p, Action::Target, &self.state.keys, "Target", layout);
                        let mode = sim::ranged::ShotMode::Standard;
                        if active.is_some_and(|u| u.gun(mode).is_some() && !battle.carrying(u.id()))
                        {
                            f.button(p, Action::Watch, &self.state.keys, "Guard", layout);
                        }
                    }
                    if let Some(u) = active.filter(|u| !battle.carrying(u.id())) {
                        let title = if u.kneeling() { "Stand" } else { "Kneel" };
                        f.button(p, Action::Kneel, &self.state.keys, title, layout);
                    }
                    f.button(p, Action::Delay, &self.state.keys, "Delay", layout);
                    f.button(p, Action::End, &self.state.keys, "End turn", layout);
                } else if active.is_some_and(|u| battle.plays_itself(u.id())) && !narrow {
                    f.hint(p, &[self.state.keys.key(Bind::End).into()], "Hold to skip");
                }
            });
    }

    fn controls(&self, commands: &mut Commands, bottom: f32) {
        let f = self.assets;
        let keys = &self.state.keys;
        let actions: Vec<_> = Bind::ALL
            .iter()
            .filter(|b| b.scope() == crate::controls::Scope::Battle)
            .collect();
        let short = self.state.size.y < 640.;
        let columns = if short { 3 } else { 2 };
        let font = if short { 12. } else { 14. };
        let width: f32 = if short { 700. } else { 628. };
        let card = Node {
            position_type: PositionType::Absolute,
            right: px(self.margin),
            bottom: px(bottom),
            width: px(width.min(self.state.size.x - 2. * self.margin)),
            padding: UiRect::all(px(if short { 8. } else { 12. })),
            border_radius: BorderRadius::all(px(10)),
            ..column(if short { 3. } else { 6. })
        };
        let background = BackgroundColor(Color::srgb(0.04, 0.105, 0.14));
        let legend =
            "MAP KEY    ·    Green tile 3+ AP left    ·    Faint yellow 1–2    ·    Hollow red 0";
        let map = "Blue water    ·    Orange power    ·    Yellow gas    ·    Green leaving    ·    Orange afraid    ·    Purple witness";
        commands
            .spawn((HudRoot, Panel, card, background))
            .with_children(|p| {
                p.spawn(hint_row()).with_children(|p| {
                    p.spawn(f.label("CONTROLS", 14., MINT, true));
                    f.hint(p, &[keys.key(Bind::Help).into()], "Close");
                    f.hint(p, &[ESC], "Back");
                    p.spawn(f.label("Hold the key for combined actions", 12., MUTED, false));
                });
                p.spawn(hint_row()).with_children(|p| {
                    f.hint(p, &[Keycap::LeftClick], "Left · Move or target");
                    f.hint(p, &[Keycap::RightClick], "Right · Actions");
                    f.hint(p, &[Keycap::Wheel], "Wheel · Zoom");
                    f.hint(p, &[ENTER], "Cursor / confirm");
                    f.navigation(p, keys, "Navigate");
                });
                p.spawn(row(8.)).with_children(|p| {
                    for group in actions.chunks(actions.len().div_ceil(columns)) {
                        p.spawn(Node {
                            flex_basis: px(0),
                            flex_grow: 1.,
                            ..column(if short { 1. } else { 3. })
                        })
                        .with_children(|p| {
                            for &&b in group {
                                p.spawn(row(4.)).with_children(|p| {
                                    p.spawn(Node {
                                        min_width: px(if short { 71. } else { 88. }),
                                        ..row(4.)
                                    })
                                    .with_children(|p| f.chord(p, keys, b));
                                    if let Some(icon) = Icon::binding(b) {
                                        f.icon(p, icon, font, WHITE);
                                    }
                                    let title = match b {
                                        Bind::Fire => "Force shot",
                                        Bind::Shove => "Shove",
                                        Bind::Floors => "Change floor",
                                        _ => b.title(),
                                    };
                                    p.spawn(f.label(title, font, WHITE, false));
                                });
                            }
                        });
                    }
                });
                p.spawn(f.label(legend, font, MINT, true));
                p.spawn(f.label(map, font, WHITE, false));
            });
    }

    fn feedback(&self, commands: &mut Commands, sim: &BattleSim) {
        let f = self.assets;
        let m = self.margin;
        let bottom = self.agent_bottom() + if self.tight { 70. } else { 80. };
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
                    p.spawn(row(6.)).with_children(|p| {
                        p.spawn(f.label(
                            format!("COMBAT LOG     {} / {pages}", pages - page),
                            14.,
                            MINT,
                            true,
                        ));
                        compact(p, &f.bold, self.state.keys.key(Bind::Log));
                        p.spawn(f.label("Close", 13., MUTED, false));
                    });
                    let text = if lines.is_empty() {
                        "No events yet".into()
                    } else {
                        lines[start..end].join("\n")
                    };
                    p.spawn(f.label(text, 15., WHITE, false));
                    p.spawn(row(6.)).with_children(|p| {
                        if page + 1 < pages {
                            f.button(
                                p,
                                Action::Older,
                                &self.state.keys,
                                "Older",
                                ButtonLayout::Tight,
                            );
                        }
                        if page > 0 {
                            f.button(
                                p,
                                Action::Newer,
                                &self.state.keys,
                                "Newer",
                                ButtonLayout::Tight,
                            );
                        }
                    });
                });
        } else if !lines.is_empty()
            && !(self.state.hint_left
                && (self.state.hint.is_some() || !self.state.prompts.is_empty()))
        {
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
            let text = self.state.hint.as_deref().unwrap_or_default();
            if (!text.is_empty() || !self.state.prompts.is_empty())
                && (!self.state.log || self.state.size.x >= 760.)
            {
                // Give Bevy a definite text width when the tile card narrows
                // the preview, so wrapped lines contribute their full height.
                let limit = self.state.size.x * 0.48;
                let width = self
                    .state
                    .tile_left
                    .map(|left| (left - m - 6.).max(160.))
                    .filter(|&width| width < limit)
                    // Left to size itself, the panel is only as tall as the text would be on
                    // one line. Text that has to wrap needs a definite width.
                    .or_else(|| {
                        let longest = text.lines().map(|line| line.chars().count()).max();
                        (longest.unwrap_or(0) as f32 * 16. * 0.6 > limit - 26.).then_some(limit)
                    })
                    .map_or(Val::Auto, px);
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
                        width,
                        max_width: px(limit),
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
                            let size = if self.tight {
                                13.
                            } else if i == 0 {
                                16.
                            } else {
                                14.
                            };
                            if i == 0
                                && (self.state.crew.is_some() || !self.state.knacks.is_empty())
                            {
                                p.spawn(row(6.)).with_children(|p| {
                                    if let Some(crew) = self.state.crew {
                                        p.spawn(self.symbols.patch(crew, size + 10.));
                                    }
                                    for &k in &self.state.knacks {
                                        p.spawn(self.icons.icon(k, size + 4., GOLD));
                                    }
                                    p.spawn(f.label(line, size, colour, true));
                                });
                            } else {
                                p.spawn(f.label(line, size, colour, i == 0));
                            }
                        }
                        for (prompt, label) in &self.state.prompts {
                            p.spawn(row(5.)).with_children(|p| {
                                match *prompt {
                                    Prompt::Action(b) => f.chord(p, &self.state.keys, b),
                                    Prompt::Click => compact(p, &f.bold, Keycap::LeftClick),
                                }
                                if *prompt == Prompt::Action(Bind::Quick)
                                    && self.state.knacks.contains(&sim::soldiers::Knack::Quickdraw)
                                {
                                    p.spawn(self.icons.icon(
                                        sim::soldiers::Knack::Quickdraw,
                                        18.,
                                        GOLD,
                                    ));
                                }
                                p.spawn(f.label(label, 14., WHITE, true));
                            });
                        }
                        if self.state.cursor {
                            p.spawn(hint_row()).with_children(|p| {
                                f.navigation(p, &self.state.keys, "Move");
                                f.hint(p, &[ENTER], "Actions");
                                f.hint(p, &[ESC], "Back");
                            });
                        }
                    });
            }
        }
    }
}
