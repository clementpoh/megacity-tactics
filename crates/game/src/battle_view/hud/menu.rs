//! A modal owns input through the frame it closes, including on the debrief.
use super::*;
mod navigation;
pub(in crate::battle_view) mod overview;
use crate::battle_view::{CombatPlayback, targeting, terrain};
use crate::controls::{BACK, Bind, Bindings, CONFIRM, CONTEXT, SELECT};
use crate::fog::FogMemory;
use crate::settings::Settings;
use navigation::Cursor;
use sim::battle::Command as Order;

#[derive(Default, Clone, PartialEq)]
pub(in crate::battle_view) enum Screen {
    #[default]
    Closed,
    Pause,
    Confirm,
    Leave {
        revision: (u64, u64),
        order: Order,
        title: &'static str,
        summary: String,
    },
    Keys {
        page: usize,
        row: usize,
        capture: Option<Bind>,
        message: String,
    },
    Cursor(Cursor),
    Tile(terrain::Choices),
    Overview(overview::Overview),
}

#[derive(Resource, Default)]
pub(crate) struct Menu {
    screen: Screen,
    consumed: bool,
    origin: Option<Cursor>,
    pointer: Option<Vec2>,
    keyboard: bool,
}
const TILE_MARGIN: f32 = 18.;

/// Room for four shot cards side by side.
const FOUR_SHOTS: f32 = 520.;

fn tile_width(choices: &terrain::Choices) -> f32 {
    match choices.items.iter().filter(|i| i.mode().is_some()).count() {
        0 => 345.,
        1..=3 => 400.,
        _ => FOUR_SHOTS,
    }
}

impl Menu {
    // Keep a column for the forecast even when the cursor is on the far left.
    pub(super) fn tile_bounds(&self, window: f32) -> Option<(f32, f32)> {
        let Screen::Tile(c) = &self.screen else {
            return None;
        };
        let shots = c.has_shots();
        let mut width = tile_width(c);
        if width > window - 220. - TILE_MARGIN {
            // Too narrow for four shots beside the forecast. They wrap instead.
            width = width.min(400.).min(window - 12.);
        }
        let cursor = c.cursor.filter(|_| !shots);
        let left = cursor.map_or(window - width - TILE_MARGIN, |p| p.x + 10.);
        Some((left.max(220.).min(window - width - 6.), width))
    }

    pub(super) fn cursor(&self) -> bool {
        matches!(self.screen, Screen::Cursor(_))
    }
    pub(crate) fn active(&self) -> bool {
        self.screen != Screen::Closed
    }
    pub(in crate::battle_view) fn show(
        &mut self,
        choices: terrain::Choices,
        sim: &BattleSim,
        memory: &FogMemory,
        names: &crate::results::FactionNames,
        aim: &mut ShotHover,
    ) {
        // The regular tile handler runs on the next frame. Seed the same
        // preview now so keyboard cycling and pointer selection never flash
        // the previous cursor hint or an empty panel.
        *aim = ShotHover {
            mode: aim.mode,
            landing: Some(choices.at),
            ..default()
        };
        if let Some(item) = choices.items.get(choices.selected) {
            item.preview(sim, memory, names, aim);
        }
        self.origin = None;
        self.keyboard = choices.cursor.is_none();
        self.screen = Screen::Tile(choices);
    }
}
pub(crate) fn free(menu: Option<Res<Menu>>) -> bool {
    menu.is_none_or(|m| !m.active() && !m.consumed)
}

#[derive(Component)]
pub(in crate::battle_view) struct Root;
#[derive(Component, Copy, Clone, PartialEq)]
pub(in crate::battle_view) enum Pick {
    Back,
    Restart,
    LeaveTrial,
    Confirm,
    Keys,
    Speed,
    Follow,
    Edge,
    Pan,
    Ease,
    Capture(Bind),
    Page(usize),
    Reset,
    Order(usize),
}
const ROWS: usize = 8;

#[allow(clippy::too_many_arguments)]
pub(in crate::battle_view) fn handle(
    mut menu: ResMut<Menu>,
    mut commands: Commands,
    trial: Option<Res<crate::city::PlayingTrial>>,
    mut sim: ResMut<BattleSim>,
    (mut bindings, mut settings): (ResMut<Bindings>, ResMut<Settings>),
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    (windows, camera): (Query<&Window>, Option<Res<CameraTarget>>),
    mut buttons: Query<(
        &ComputedNode,
        &UiGlobalTransform,
        &Pick,
        &mut BackgroundColor,
    )>,
    mut input: ResMut<HudInput>,
    mut log: ResMut<CombatLogExpanded>,
    mut aim: ResMut<ShotHover>,
    memory: Res<FogMemory>,
    playback: Res<CombatPlayback>,
    names: Res<crate::results::FactionNames>,
    mut armed: ResMut<crate::battle_view::orders::Armed>,
) {
    menu.consumed = menu.active();
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    let moved = cursor != menu.pointer;
    menu.pointer = cursor;
    let pressed = |b| bindings.pressed(&keys, b);
    let ready = !sim.shot_in_progress(Some(&playback)) && !sim.waiting_for_impact(Some(&playback));
    if !menu.active() {
        if keys.just_pressed(BACK) && armed.0.is_some() {
            armed.0 = None;
            *aim = default();
        } else if keys.just_pressed(BACK) && !input.help && !log.0 {
            menu.screen = Screen::Pause;
            *aim = default();
            input.pressed = None;
            input.hovered = None;
        } else if keys.just_pressed(CONFIRM) && ready {
            menu.begin(&sim);
            if menu.active() {
                *aim = default();
                input.pressed = None;
                input.hovered = None;
                input.help = false;
                log.0 = false;
            }
        }
        return;
    }
    if menu.overview().is_some() {
        // `overview::survey` runs next and answers its keys.
        return;
    }
    // Leave a stationary keyboard forecast intact. A route search and a
    // preview on a copy of the battle only need to run on input changes.
    if let Screen::Cursor(c) = &menu.screen
        && c.valid(&sim)
        && aim.landing.is_some()
        && keys.get_just_pressed().next().is_none()
        && keys.get_just_released().next().is_none()
        && mouse.get_just_pressed().next().is_none()
    {
        return;
    }
    input.pressed = None;
    input.hovered = None;
    if menu.inspecting() {
        input.help = false;
        log.0 = false;
    }
    *aim = ShotHover {
        mode: input.mode,
        ..default()
    };
    let click = mouse.just_pressed(SELECT);
    let back = keys.just_pressed(BACK) || mouse.just_pressed(CONTEXT);
    if menu.inspecting() {
        if moved || click {
            menu.keyboard = false;
        }
        if keys.get_just_pressed().next().is_some() {
            menu.keyboard = true;
        }

        let stale = match &menu.screen {
            Screen::Tile(c) => c.revision != (sim.generation(), sim.version()),
            Screen::Cursor(c) => !c.valid(&sim),
            _ => false,
        };
        if stale || back {
            menu.screen = if !stale && keys.just_pressed(BACK) {
                menu.origin.take().map_or(Screen::Closed, Screen::Cursor)
            } else {
                Screen::Closed
            };
            menu.origin = None;
            return;
        }
        if pressed(Bind::Target) && menu.cycle(&sim, &memory, &names, &mut aim) {
            return;
        }
    }
    let selected = match &menu.screen {
        Screen::Tile(c) => Some(Pick::Order(c.selected)),
        _ => None,
    };
    let mut hover = None;
    for (node, transform, &pick, mut bg) in &mut buttons {
        let over = (!menu.inspecting() || !menu.keyboard)
            && cursor.is_some_and(|p| node.contains_point(*transform, p));
        bg.set_if_neq(BackgroundColor(if over {
            Color::srgb(0.18, 0.38, 0.41)
        } else if selected == Some(pick) {
            Color::srgb(0.075, 0.31, 0.33)
        } else {
            SLATE
        }));
        if over {
            hover = Some(pick);
        }
    }
    let pick = if back {
        Some(Pick::Back)
    } else if click {
        hover
    } else {
        None
    };
    match &mut menu.screen {
        Screen::Closed | Screen::Overview(_) => (),
        Screen::Pause => {
            if pick == Some(Pick::Back) {
                menu.screen = Screen::Closed;
            } else if trial.is_some()
                && (pick == Some(Pick::LeaveTrial) || keys.just_pressed(CONFIRM))
            {
                menu.screen = Screen::Closed;
                commands.remove_resource::<crate::city::PlayingTrial>();
                commands.insert_resource(BattlePaused);
                commands.insert_resource(MissionResults::default());
            } else if pick == Some(Pick::Keys) || bindings.pressed(&keys, Bind::Settings) {
                menu.screen = Screen::Keys {
                    page: 0,
                    row: 0,
                    capture: None,
                    message: String::new(),
                };
            } else if pick == Some(Pick::Speed) || bindings.pressed(&keys, Bind::Speed) {
                settings.next_speed();
            } else if pick == Some(Pick::Follow) || bindings.pressed(&keys, Bind::Follow) {
                settings.toggle_follow();
            } else if pick == Some(Pick::Edge) {
                settings.toggle_edge();
            } else if pick == Some(Pick::Pan) {
                settings.next_pan();
            } else if pick == Some(Pick::Ease) {
                settings.next_ease();
            } else if pick == Some(Pick::Restart) || bindings.pressed(&keys, Bind::Restart) {
                menu.screen = Screen::Confirm;
            }
        }
        Screen::Leave {
            revision, order, ..
        } => {
            if *revision != (sim.generation(), sim.version()) || pick == Some(Pick::Back) {
                menu.screen = Screen::Closed;
            } else if ready && (pick == Some(Pick::Confirm) || keys.just_pressed(CONFIRM)) {
                sim.send(*order);
                menu.screen = Screen::Closed;
            }
        }
        Screen::Confirm => {
            if pick == Some(Pick::Back) {
                menu.screen = Screen::Pause;
            } else if pick == Some(Pick::Confirm) || keys.just_pressed(CONFIRM) {
                sim.restart();
                menu.screen = Screen::Closed;
            }
        }
        Screen::Keys {
            page,
            row,
            capture,
            message,
        } => {
            if let Some(b) = *capture {
                if pick == Some(Pick::Back) {
                    *capture = None;
                    message.clear();
                } else if let Some(&k) = keys.get_just_pressed().next() {
                    match bindings.rebind(b, k) {
                        Ok(()) => {
                            *capture = None;
                            *message = format!("{} updated", b.title());
                        }
                        Err(e) => *message = e,
                    }
                }
                return;
            }
            let max_page = (Bind::ALL.len() - 1) / ROWS;
            let last = (Bind::ALL.len() - 1 - *page * ROWS).min(ROWS - 1);
            let pick = if pressed(Bind::EastAlt) {
                Some(Pick::Page((*page + 1).min(max_page)))
            } else if pressed(Bind::WestAlt) {
                Some(Pick::Page(page.saturating_sub(1)))
            } else if keys.just_pressed(CONFIRM) {
                Some(Pick::Capture(Bind::ALL[*page * ROWS + *row]))
            } else {
                if pressed(Bind::NorthAlt) {
                    *row = row.saturating_sub(1);
                }
                if pressed(Bind::SouthAlt) {
                    *row = (*row + 1).min(last);
                }
                pick
            };
            match pick {
                Some(Pick::Back) => menu.screen = Screen::Pause,
                Some(Pick::Capture(b)) => {
                    *row = Bind::ALL.iter().position(|&key| key == b).unwrap_or(0) % ROWS;
                    *capture = Some(b);
                    message.clear();
                }
                Some(Pick::Page(n)) => {
                    *page = n;
                    *row = 0;
                    message.clear();
                }
                Some(Pick::Reset) => {
                    *message = bindings
                        .reset()
                        .map(|_| "Defaults restored".to_string())
                        .unwrap_or_else(|e| e)
                }
                _ => (),
            }
        }
        Screen::Cursor(c) => {
            if click {
                menu.screen = Screen::Closed;
                return;
            }
            let rig = camera.map_or_else(CameraRig::default, |camera| camera.rig);
            c.step(&sim, &rig, pressed);
            let choices = c.inspect(
                &sim,
                &memory,
                &names,
                &mut aim,
                bindings.held(&keys, Bind::Sight),
            );
            if keys.just_pressed(CONFIRM)
                && let Some(choices) = choices
            {
                let origin = *c;
                menu.show(choices, &sim, &memory, &names, &mut aim);
                menu.origin = Some(origin);
            }
        }
        Screen::Tile(choices) => {
            if click && hover.is_none() {
                menu.screen = Screen::Closed;
                menu.origin = None;
                return;
            }
            let before = choices.selected;
            let confirm = navigation::choose(choices, pressed, pick) || keys.just_pressed(CONFIRM);
            if choices.selected != before {
                choices.asked = None;
            }
            if let Some(mode) = choices
                .items
                .get(choices.selected)
                .and_then(terrain::Item::mode)
            {
                input.mode = mode;
            }
            aim.landing = Some(choices.at);
            let preview = match hover {
                Some(Pick::Order(i)) if !confirm => i,
                _ => choices.selected,
            };
            if let Some(item) = choices.items.get(preview) {
                item.preview(&sim, &memory, &names, &mut aim);
                let asked = choices.asked == Some(preview);
                let mut people = 0;
                if asked || (confirm && item.enabled && ready) {
                    people = item.blast_crowd(&sim, &memory);
                }
                if people > 0 && (asked || confirm) {
                    let text = aim.text.get_or_insert_default();
                    text.push_str(&targeting::ask(people));
                }
                if confirm && people > 0 && !asked {
                    choices.asked = Some(preview);
                } else if confirm && item.enabled && ready {
                    menu.screen = if let Some(order) = item.departure(&sim) {
                        departure(&sim, order, item.name).unwrap_or_default()
                    } else {
                        item.issue(&mut sim);
                        Screen::Closed
                    };
                    menu.origin = None;
                }
            }
        }
    }
}

/// Forecast the exact command, including any passenger handover, without
/// advancing the live turn, recording an order or consuming a random roll.
fn departure(sim: &BattleSim, order: Order, title: &'static str) -> Option<Screen> {
    use sim::battle::{
        trial::{Case, Request},
        withdrawal::SURVIVOR,
    };
    let before = sim.battle()?;
    let actor = before.unit(before.active()?)?;
    let mut preview = sim.state().clone();
    sim::replay::apply(&mut preview, &sim::replay::Command::Battle(order)).ok()?;
    let after = preview.battle()?;
    let mut lines = Vec::new();
    let name = |id| crate::battle_view::field_name(before, id);
    if matches!(order, Order::Extract { .. } | Order::Trial { .. }) {
        let mut party = vec![name(actor.id())];
        if let Some(passenger) = before.agent_passenger(actor.id()) {
            party.push(name(passenger.id()));
        }
        if let Some(c) = before.crowd().passenger(actor.id()) {
            party.push(format!("C{}", c.id().0));
        }
        lines.push(format!("Leaving this mission · {}", party.join(" + ")));
        if before
            .objective()
            .courier()
            .is_some_and(|id| after.safe_agent(id).is_some() && before.safe_agent(id).is_none())
            && !after.primary_complete()
        {
            lines.push("Wrong exit for the courier. Infiltration will fail.".into());
        }
    }
    if let Some(field) = after.field_report() {
        lines.push(if after.outcome() == Some(Outcome::SquadWon) {
            "Contract won".into()
        } else if after.primary_complete() {
            "Contract failed · No agent made it out".into()
        } else if after.objective().searching() {
            "Contract failed · Gallery search incomplete".into()
        } else {
            format!("Contract failed · {}", after.objective().status(after))
        });
        if let Some(r) = field.early_ward {
            lines.push(crate::battle_view::early_ward::outcome(r));
            lines.push(crate::battle_view::early_ward::record(r));
        }
        if let Some(r) = field.shift {
            lines.push(crate::battle_view::shift::outcome(r));
            lines.push(crate::battle_view::shift::record(r.shift).into());
        }
        if let Some(t) = field.taps {
            lines.push(crate::battle_view::passage::outcome(t));
            lines.push(crate::battle_view::passage::evidence(t));
        }
        for (id, fate) in field
            .agents
            .into_iter()
            .chain(field.survivor.map(|(_, f)| (SURVIVOR, f)))
        {
            lines.push(format!("{} · {fate:?}", name(id)));
        }
        lines.extend(
            after
                .gear_report()
                .iter()
                .flat_map(crate::results::gear_lines),
        );
        let inside = after.crowd().present().len();
        if inside > 0 {
            lines.push(format!("{inside} civilians still inside"));
        }
        if let Some(Case::LastTram(t)) = after.trial().map(|t| t.case()) {
            if t.worker() == Request::Open {
                lines.push("Caisson · Mira Vey still inside".into());
            }
            if t.senate() == Request::Open {
                lines.push("Senate request unfinished".into());
            }
        }
    } else {
        lines.push(format!(
            "Agents still standing inside · {}",
            after.living(Side::Squad)
        ));
    }
    Some(Screen::Leave {
        revision: (sim.generation(), sim.version()),
        order,
        title,
        summary: lines.join("\n"),
    })
}

fn button(
    f: &HudAssets,
    p: &mut ChildSpawnerCommands,
    pick: Pick,
    key: Option<Keycap>,
    title: impl Into<String>,
    colour: Color,
) {
    p.spawn((
        pick,
        KeyButton,
        Node {
            padding: UiRect::axes(px(10), px(5)),
            border_radius: BorderRadius::all(px(5)),
            ..row(8.)
        },
        BackgroundColor(SLATE),
    ))
    .with_children(|p| {
        if let Some(key) = key {
            cap(p, &f.bold, key);
        }
        if let Pick::Capture(b) = pick
            && let Some(icon) = Icon::binding(b)
        {
            f.icon(p, icon, 18., colour);
        }
        p.spawn(f.label(title, 15., colour, true));
    });
}

// The whole row remains the hit target, including the icon and cost.
fn order_row(
    f: &HudAssets,
    p: &mut ChildSpawnerCommands,
    pick: Pick,
    icon: Icon,
    name: &str,
    detail: &str,
    color: Color,
) {
    p.spawn((
        pick,
        KeyButton,
        Node {
            padding: UiRect::axes(px(10), px(6.5)),
            border_radius: BorderRadius::all(px(5)),
            ..row(8.)
        },
        BackgroundColor(SLATE),
    ))
    .with_children(|p| {
        f.icon(p, icon, 20., color);
        p.spawn((
            Node {
                flex_grow: 1.,
                min_width: px(0),
                ..default()
            },
            f.label(name, 15., color, true),
        ));
        if pick == Pick::Confirm {
            cap(p, &f.bold, ENTER);
        } else {
            p.spawn((
                Node {
                    flex_shrink: 0.,
                    ..default()
                },
                f.label(detail, 15., color, true),
            ));
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub(in crate::battle_view) fn draw(
    mut commands: Commands,
    (menu, keys, settings): (Res<Menu>, Res<Bindings>, Res<Settings>),
    sim: Res<BattleSim>,
    f: Res<HudAssets>,
    windows: Query<&Window>,
    roots: Query<Entity, With<Root>>,
    mut last: Local<Option<(Screen, Vec2)>>,
    (paused, trial): (
        Option<Res<BattlePaused>>,
        Option<Res<crate::city::PlayingTrial>>,
    ),
) {
    let size = windows
        .single()
        .map_or(Vec2::new(1280., 720.), Window::size);
    let screen = if paused.is_some() {
        &Screen::Closed
    } else {
        &menu.screen
    };
    if last
        .as_ref()
        .is_some_and(|(s, v)| s == screen && *v == size)
        && !keys.is_changed()
        && !settings.is_changed()
    {
        return;
    }
    *last = Some((screen.clone(), size));
    for e in &roots {
        commands.entity(e).despawn();
    }
    if matches!(screen, Screen::Closed | Screen::Cursor(_)) {
        return;
    }
    let mut root = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let tile = matches!(screen, Screen::Tile(_));
    if tile {
        root.align_items = AlignItems::Start;
        root.justify_content = JustifyContent::Start;
    }
    let bounds = menu.tile_bounds(size.x);
    let width = match bounds {
        Some((_, width)) => width,
        None if matches!(screen, Screen::Overview(_)) => 300_f32.min(size.x - 24.),
        None if matches!(screen, Screen::Keys { .. } | Screen::Leave { .. }) => {
            440_f32.min(size.x - 12.)
        }
        None => 345_f32.min(size.x - 12.),
    };
    if let Screen::Overview(_) = screen {
        // Beside the map in a wide window, over its unused edge in a narrow one.
        root.align_items = AlignItems::End;
        root.justify_content = JustifyContent::Start;
        root.padding = UiRect::all(px(12));
    }
    let tint = if tile || matches!(screen, Screen::Overview(_)) {
        Color::NONE
    } else {
        Color::srgba(0., 0.03, 0.05, 0.6)
    };
    let mut card = Node {
        width: px(width),
        padding: UiRect::all(px(14)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(10)),
        ..column(if size.y < 500. { 3. } else { 6. })
    };
    if let (Screen::Tile(c), Some((left, _))) = (screen, bounds) {
        let h = if c.has_shots() {
            234. + (c.items.len() - 3) as f32 * 40.
        } else {
            97. + c.items.len() as f32 * 40.
        };
        let cursor_y = c
            .cursor
            .filter(|_| !c.has_shots())
            .map_or(size.y * 0.43, |p| p.y);
        card.left = px(left);
        // Leave the action strip visible when there is room above it.
        let footer = if size.y < h + 86. {
            6.
        } else if size.x < 1020. {
            76.
        } else {
            102.
        };
        card.top = px(cursor_y.min(size.y - h - footer).max(6.));
    }
    commands
        .spawn((Root, GlobalZIndex(200), root, BackgroundColor(tint)))
        .with_children(|p| {
            p.spawn((
                card,
                BackgroundColor(Color::srgb(0.04, 0.105, 0.14)),
                BorderColor::all(RIM),
            ))
            .with_children(|p| {
                if let Some(level) = menu.overview().filter(|_| paused.is_none()) {
                    let floor = floor_label(&sim, Some(level));
                    let levels = sim.state().grid().dims().2;
                    overview::legend(p, &f, &keys, &floor, levels);
                } else {
                    content(p, &f, screen, &keys, &settings, width, trial.is_some());
                }
            });
        });
}

fn content(
    p: &mut ChildSpawnerCommands,
    f: &HudAssets,
    screen: &Screen,
    keys: &Bindings,
    settings: &Settings,
    width: f32,
    trial: bool,
) {
    match screen {
        Screen::Closed | Screen::Cursor(_) | Screen::Overview(_) => (),
        Screen::Pause => {
            p.spawn(f.label("MISSION MENU", 16., MINT, true));
            button(f, p, Pick::Back, Some(ESC), "Return", WHITE);
            if trial {
                button(
                    f,
                    p,
                    Pick::LeaveTrial,
                    Some(ENTER),
                    "End attempt · Playtests",
                    GOLD,
                );
            }
            let follow = if settings.camera_follow { "On" } else { "Off" };
            for (b, pick, value) in [
                (Bind::Speed, Pick::Speed, settings.enemy_speed.title()),
                (Bind::Follow, Pick::Follow, follow),
                (Bind::Settings, Pick::Keys, ""),
                (Bind::Restart, Pick::Restart, ""),
            ] {
                let title = match value {
                    "" => b.title().to_owned(),
                    _ => format!("{} · {value}", b.title()),
                };
                button(f, p, pick, Some(keys.key(b).into()), title, WHITE);
            }
            let edge = if settings.edge_scroll { "On" } else { "Off" };
            button(
                f,
                p,
                Pick::Edge,
                None,
                format!("Edge scrolling · {edge}"),
                WHITE,
            );
            button(
                f,
                p,
                Pick::Pan,
                None,
                format!(
                    "Pan speed · {}",
                    crate::settings::Settings::speed_title(settings.pan_speed)
                ),
                WHITE,
            );
            button(
                f,
                p,
                Pick::Ease,
                None,
                format!(
                    "Camera ease · {}",
                    crate::settings::Settings::speed_title(settings.ease_speed)
                ),
                WHITE,
            );
        }
        Screen::Leave { title, summary, .. } => {
            p.spawn(f.label(format!("{title}?"), 19., GOLD, true));
            p.spawn(f.label(summary.clone(), 15., WHITE, false));
            button(f, p, Pick::Back, Some(ESC), "Keep playing", MINT);
            button(f, p, Pick::Confirm, Some(ENTER), *title, CORAL);
        }
        Screen::Confirm => {
            p.spawn(f.label("Restart this mission?", 19., GOLD, true));
            p.spawn(f.label(
                "The squad returns to deployment. All progress in this attempt will be lost.",
                15.,
                WHITE,
                false,
            ));
            button(f, p, Pick::Back, Some(ESC), "Cancel", MINT);
            button(f, p, Pick::Confirm, Some(ENTER), "Restart mission", CORAL);
        }
        Screen::Keys {
            page,
            row,
            capture,
            message,
        } => key_page(p, f, keys, *page, *row, *capture, message),
        Screen::Tile(c) => {
            p.spawn(f.label(c.heading.clone(), 16., MINT, true));
            p.spawn(f.label(c.owner.clone(), 14., MUTED, false));
            let shots = c.has_shots();
            if shots {
                // A sidearm makes four. On a narrow window they take two rows.
                let four = c.items.iter().filter(|i| i.mode().is_some()).count() > 3;
                let pairs = four && width < FOUR_SHOTS;
                let basis = if pairs { percent(40) } else { px(0) };
                p.spawn(Node {
                    flex_wrap: if pairs { FlexWrap::Wrap } else { default() },
                    row_gap: px(6),
                    ..row(6.)
                })
                .with_children(|p| {
                    for (i, item) in c.items.iter().enumerate() {
                        let Some(mode) = item.mode() else { continue };
                        let key = crate::battle_view::targeting::MODES
                            .iter()
                            .find(|(_, m)| *m == mode)
                            .unwrap()
                            .0;
                        let selected = i == c.selected;
                        let rim = if selected { MINT } else { RIM };
                        let color = if item.enabled { WHITE } else { MUTED };
                        p.spawn((
                            Pick::Order(i),
                            KeyButton,
                            Node {
                                flex_grow: 1.,
                                flex_basis: basis,
                                min_width: px(0),
                                border: UiRect::all(px(2)),
                                border_radius: BorderRadius::all(px(6)),
                                padding: UiRect::axes(px(3), px(9)),
                                align_items: AlignItems::Center,
                                ..column(6.)
                            },
                            BorderColor::all(rim),
                            BackgroundColor(SLATE),
                        ))
                        .with_children(|p| {
                            let tint = if selected && item.enabled {
                                MINT
                            } else {
                                color
                            };
                            let key = keys.key(key);
                            let small = width < 380. || keycap::length(key) > 2;
                            p.spawn(row(4.)).with_children(|p| {
                                f.icon(p, item.icon, if small { 16. } else { 20. }, tint);
                                p.spawn(f.label(
                                    item.name,
                                    if small { 12. } else { 14. },
                                    tint,
                                    true,
                                ));
                                keycap::draw(
                                    p,
                                    &f.bold,
                                    key.into(),
                                    if item.enabled {
                                        keycap::Style::Compact
                                    } else {
                                        keycap::Style::Disabled
                                    },
                                );
                            });
                            p.spawn(f.label(&item.detail, 14., color, true));
                        });
                    }
                });
            }
            for (i, item) in c
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| item.mode().is_none())
            {
                let asked = c.asked == Some(i);
                let color = if !item.enabled {
                    MUTED
                } else if asked {
                    CORAL
                } else if c.selected == i {
                    MINT
                } else {
                    WHITE
                };
                order_row(
                    f,
                    p,
                    Pick::Order(i),
                    item.icon,
                    item.name,
                    if asked { "Confirm?" } else { &item.detail },
                    color,
                );
            }
            if shots {
                let item = &c.items[c.selected];
                if item.enabled {
                    order_row(
                        f,
                        p,
                        Pick::Confirm,
                        Icon::Confirm,
                        &format!("Confirm {}", item.name),
                        "",
                        MINT,
                    );
                } else {
                    button(
                        f,
                        p,
                        Pick::Confirm,
                        None,
                        format!("{} unavailable  ·  See preview", item.name),
                        GOLD,
                    );
                }
            }
            p.spawn(hint_row()).with_children(|p| {
                if c.items.is_empty() {
                    p.spawn(f.label("No actions here", 13., MUTED, false));
                } else if shots {
                    f.hint(p, &[keys.key(Bind::Target).into()], "Next enemy");
                    f.hint(
                        p,
                        &[
                            keys.key(Bind::WestAlt).into(),
                            keys.key(Bind::EastAlt).into(),
                        ],
                        "Choose",
                    );
                } else {
                    f.hint(
                        p,
                        &[
                            keys.key(Bind::NorthAlt).into(),
                            keys.key(Bind::SouthAlt).into(),
                        ],
                        "Choose",
                    );
                    f.hint(p, &[ENTER], "Confirm");
                }
                f.hint(p, &[ESC], if shots { "Cancel" } else { "Back" });
            });
        }
    }
}

fn key_page(
    p: &mut ChildSpawnerCommands,
    f: &HudAssets,
    keys: &Bindings,
    page: usize,
    selected: usize,
    capture: Option<Bind>,
    message: &str,
) {
    let pages = Bind::ALL.len().div_ceil(ROWS);
    p.spawn(f.label(
        format!("KEY BINDINGS      {} / {pages}", page + 1),
        16.,
        MINT,
        true,
    ));
    p.spawn(hint_row()).with_children(|p| {
        if capture.is_some() {
            p.spawn(f.label("Press a new key", 14., MUTED, false));
            f.hint(p, &[ESC], "Cancel");
        } else {
            f.hint(
                p,
                &[
                    keys.key(Bind::NorthAlt).into(),
                    keys.key(Bind::SouthAlt).into(),
                ],
                "Action",
            );
            f.hint(
                p,
                &[
                    keys.key(Bind::WestAlt).into(),
                    keys.key(Bind::EastAlt).into(),
                ],
                "Page",
            );
            f.hint(p, &[ENTER], "Change key");
        }
    });
    for (i, &b) in Bind::ALL.iter().skip(page * ROWS).take(ROWS).enumerate() {
        let waiting = capture == Some(b);
        button(
            f,
            p,
            Pick::Capture(b),
            (!waiting).then(|| keys.key(b).into()),
            format!(
                "{}{:?}   /   {}",
                if waiting { "…   " } else { "" },
                b.scope(),
                b.title()
            ),
            if waiting {
                GOLD
            } else if selected == i {
                MINT
            } else {
                WHITE
            },
        );
    }
    if !message.is_empty() {
        p.spawn(f.label(message.to_owned(), 14., GOLD, false));
    }
    p.spawn(row(5.)).with_children(|p| {
        button(f, p, Pick::Back, Some(ESC), "Back", WHITE);
        if capture.is_none() {
            if page > 0 {
                button(f, p, Pick::Page(page - 1), None, "Previous", WHITE);
            }
            if page + 1 < pages {
                button(f, p, Pick::Page(page + 1), None, "Next", WHITE);
            }
            button(f, p, Pick::Reset, None, "Defaults", GOLD);
        }
    });
}
