//! One menu layout for keyboard and pointer. The moving miniature stays behind it.
use super::*;
use crate::{
    keycap::{ENTER, ESC, Keycap, compact},
    portraits::Portraits,
    symbols::Symbols,
};
use bevy::text::LetterSpacing;

pub(super) const GOLD: Color = Color::srgb(1., 0.824, 0.53);
pub(super) const CREAM: Color = Color::srgb(1., 0.96, 0.86);
pub(super) const DIM: Color = Color::srgb(0.64, 0.75, 0.74);
pub(super) const INK: Color = Color::srgb(0.025, 0.102, 0.131);

#[derive(Component)]
pub(super) struct Root;

#[derive(Component)]
pub(super) struct Caption(Action);

pub(super) fn label(
    text: impl Into<String>,
    font: &Handle<Font>,
    size: f32,
    spacing: f32,
    color: Color,
) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size).with_font(font.clone()),
        LetterSpacing::Px(spacing),
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

fn caption(menu: &Menu, action: Action, preferences: &Preferences, fullscreen: bool) -> String {
    let on = |yes| if yes { "On" } else { "Off" };
    match action {
        Action::Continue => "Continue".into(),
        Action::New => "New Campaign".into(),
        Action::Turn => "Next".into(),
        Action::Skip => "Skip briefing".into(),
        Action::Begin => "Begin The Morning Shift".into(),
        Action::Load => "Load Campaign".into(),
        Action::Settings => "Settings".into(),
        Action::Exit => "Exit".into(),
        Action::Trials => "Developer Playtests".into(),
        Action::Scenario(i) => {
            let name = menu.scenarios[i].0;
            let mut chars = name.chars();
            format!(
                "{}{}",
                chars.next().unwrap_or_default().to_uppercase(),
                chars.as_str()
            )
        }
        Action::Back => "Back".into(),
        Action::More => {
            if matches!(menu.page, Page::Load(i) | Page::Trials(i) if i + PER_PAGE >= menu.count())
            {
                "First page".into()
            } else {
                "Next page".into()
            }
        }
        Action::Slot(i) => {
            let file = &menu.saves[i];
            let name = file.path.file_stem().unwrap_or_default().to_string_lossy();
            let name = if name.chars().count() > 16 {
                format!("{}…", name.chars().take(15).collect::<String>())
            } else {
                name.into_owned()
            };
            format!("{name}    /    {}", file.description)
        }
        Action::Sound => format!("Sound     ·     {}", on(!preferences.muted)),
        Action::Motion => format!(
            "Title and map animation     ·     {}",
            on(!preferences.still)
        ),
        Action::Display => format!("Fullscreen     ·     {}", on(fullscreen)),
    }
}

type LayoutState = (Vec2, Page, bool, Option<String>);

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut commands: Commands,
    roots: Query<Entity, With<Root>>,
    windows: Query<&Window>,
    assets: Option<Res<AssetServer>>,
    menu: Res<Menu>,
    preferences: Res<Preferences>,
    symbols: Res<Symbols>,
    portraits: Res<Portraits>,
    mut last: Local<Option<LayoutState>>,
) {
    let window = windows.single().ok();
    let size = window.map_or(Vec2::new(1280., 720.), Window::size);
    let fullscreen = window.is_some_and(|w| w.mode != WindowMode::Windowed);
    let state = (size, menu.page, fullscreen, menu.error.clone());
    if !roots.is_empty() && !preferences.is_changed() && last.as_ref() == Some(&state) {
        return;
    }
    *last = Some(state);
    for root in &roots {
        commands.entity(root).despawn();
    }
    let scale = (size.y / 720.).min(size.x / 880.).max(0.35);
    let reading = match menu.page {
        Page::Briefing(page) => Some(page),
        _ => None,
    };
    let (left, width) = if reading.is_some() {
        (briefing::LEFT * scale, briefing::WIDTH * scale)
    } else {
        let width = 408. * scale;
        (((size.x * 0.245) - width / 2.).max(22. * scale), width)
    };
    let top = (size.y - 556. * scale) / 2.;
    let regular = assets
        .as_ref()
        .map(|a| a.load("fonts/FiraSans-Regular.ttf"))
        .unwrap_or_default();
    let bold = assets
        .as_ref()
        .map(|a| a.load("fonts/FiraSans-Bold.ttf"))
        .unwrap_or_default();
    let mark = assets
        .as_ref()
        .map(|a| a.load("daymark.png"))
        .unwrap_or_default();
    let block = |x: f32, y: f32, w: f32, h: f32| Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let shade = |a| Color::srgba(0.018, 0.072, 0.106, a);
    let edge = left + width;
    commands
        .spawn((
            Root,
            GlobalZIndex(120),
            block(0., 0., size.x, size.y),
            BackgroundGradient(vec![
                LinearGradient::to_right(vec![
                    ColorStop::new(shade(0.99), px(0)),
                    ColorStop::new(shade(0.90), px(edge - width * 0.35)),
                    ColorStop::new(shade(0.60), px(edge)),
                    ColorStop::new(shade(0.), px(edge + 0.24 * size.x)),
                ])
                .into(),
                LinearGradient::to_top(vec![
                    ColorStop::auto(shade(0.8)),
                    ColorStop::new(shade(0.), percent(23)),
                ])
                .into(),
            ]),
        ))
        .with_children(|p| {
            if let Some(page) = reading {
                briefing::Sheet {
                    scale,
                    regular: &regular,
                    bold: &bold,
                    symbols: &symbols,
                    portraits: &portraits,
                }
                .draw(p, page);
            } else {
                p.spawn((
                    ImageNode::new(mark),
                    block(left, top, width, 141.67 * scale),
                ));
                p.spawn(block(left, top + 151. * scale, width, 33. * scale))
                    .with_children(|p| {
                        p.spawn(label(
                            "THE SLUMBERING CITY",
                            &regular,
                            18. * scale,
                            5.4 * scale,
                            GOLD,
                        ));
                    });
            }
            let heading = match menu.page {
                Page::Home | Page::Briefing(_) => None,
                Page::Load(i) => Some(format!(
                    "LOAD CAMPAIGN    /    {} OF {}",
                    i / PER_PAGE + 1,
                    menu.saves.len().div_ceil(PER_PAGE)
                )),
                Page::Trials(i) => Some(format!(
                    "DEVELOPER PLAYTESTS    /    {} OF {}",
                    i / PER_PAGE + 1,
                    menu.count().div_ceil(PER_PAGE)
                )),
                Page::Settings => Some("SETTINGS    /    THIS SESSION".into()),
            };
            if let Some(heading) = heading {
                p.spawn(block(left, top + 192. * scale, width, 25. * scale))
                    .with_children(|p| {
                        p.spawn(label(heading, &bold, 13. * scale, 1.55 * scale, DIM));
                    });
            }
            let actions = menu.actions();
            let columns = actions.len() as f32;
            for (row, action) in actions.into_iter().enumerate() {
                let enabled = menu.enabled(action);
                let background = if enabled { shade(0.44) } else { shade(0.19) };
                let mut node = if reading.is_some() {
                    // Side by side under the sheet, with the way forward last.
                    let gap = 12. * scale;
                    let each = (width - gap * (columns - 1.)) / columns;
                    block(
                        left + row as f32 * (each + gap),
                        (briefing::TOP + briefing::HEIGHT + 11.) * scale,
                        each,
                        44. * scale,
                    )
                } else {
                    block(
                        left + 21. * scale,
                        top + (228. + row as f32 * 51.) * scale,
                        width - 42. * scale,
                        44. * scale,
                    )
                };
                node.border = UiRect::all(px(1));
                let mut button = p.spawn((
                    node,
                    BackgroundColor(background),
                    BorderColor::all(GOLD.with_alpha(if enabled { 0.33 } else { 0.13 })),
                ));
                if enabled {
                    button.insert(action);
                }
                button.with_children(|p| {
                    let slot = matches!(action, Action::Slot(_));
                    let font = if slot { &regular } else { &bold };
                    let size = if slot { 16. } else { 19. };
                    p.spawn((
                        Caption(action),
                        label(
                            caption(&menu, action, &preferences, fullscreen),
                            font,
                            size * scale,
                            if slot { 0. } else { 0.6 * scale },
                            if enabled { CREAM } else { DIM.with_alpha(0.65) },
                        ),
                    ));
                });
            }
            let keys = |p: &mut ChildSpawnerCommands, keys: &[Keycap], text: &str| {
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(6. * scale),
                    ..default()
                })
                .with_children(|p| {
                    for &key in keys {
                        compact(p, &bold, key);
                    }
                    p.spawn(label(text, &regular, 14. * scale, 0.25 * scale, DIM));
                });
            };
            let hint = block(left, top + 538. * scale, width, 24. * scale);
            if reading.is_none() {
                p.spawn(hint).with_children(|p| {
                    p.spawn((
                        Hint,
                        label(
                            "",
                            &regular,
                            15. * scale,
                            0.,
                            if menu.error.is_some() {
                                Color::srgb(1., 0.68, 0.54)
                            } else {
                                DIM
                            },
                        ),
                    ));
                });
            }
            let mut footer = block(left, size.y - 47. * scale, width, 23. * scale);
            footer.column_gap = px(26. * scale);
            p.spawn(footer).with_children(|p| {
                let select = if reading.is_some() {
                    [BRIEFING_PREVIOUS, BRIEFING_NEXT]
                } else {
                    [TITLE_PREVIOUS, TITLE_NEXT[0]]
                }
                .map(Keycap::from);
                keys(p, &select, "Select");
                keys(p, &[ENTER], "Confirm");
                keys(p, &[ESC], "Back");
            });
            if size.x > 850. * scale {
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(37. * scale),
                        bottom: px(29. * scale),
                        ..default()
                    },
                    label(
                        "VIGIL     /     So that the city may sleep.",
                        &regular,
                        16. * scale,
                        0.8 * scale,
                        CREAM,
                    ),
                ));
            }
        });
}

#[derive(Component)]
pub(super) struct Hint;

pub(super) fn highlight(
    menu: Res<Menu>,
    mut buttons: Query<(&Action, &mut BackgroundColor, &mut BorderColor)>,
    mut captions: Query<(&Caption, &mut TextColor)>,
    mut hints: Query<&mut Text, With<Hint>>,
) {
    let hint = menu.error.clone().unwrap_or_else(|| match menu.selected {
        Action::Continue => format!(
            "Resume {}",
            menu.saves[0]
                .path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
        ),
        Action::New => "The Morning Shift   ·   Begin in a new save".into(),
        Action::Scenario(0) => "East Ward   ·   The Last Tram   ·   The Dry Ledger".into(),
        Action::Scenario(_) => "Standalone   ·   No campaign changes".into(),
        Action::Trials => "Standalone scenarios   ·   No campaign changes".into(),
        Action::Slot(i) => menu.saves[i]
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        _ => "".into(),
    });
    for mut text in &mut hints {
        text.set_if_neq(Text::new(hint.chars().take(48).collect::<String>()));
    }
    for (&action, mut bg, mut rim) in &mut buttons {
        let active = menu.selected == action;
        bg.set_if_neq(BackgroundColor(if active {
            GOLD
        } else {
            INK.with_alpha(0.48)
        }));
        rim.set_if_neq(BorderColor::all(GOLD.with_alpha(if active {
            1.
        } else {
            0.33
        })));
    }
    for (caption, mut color) in &mut captions {
        if menu.enabled(caption.0) {
            color.set_if_neq(TextColor(if caption.0 == menu.selected {
                INK
            } else {
                CREAM
            }));
        }
    }
}
