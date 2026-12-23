//! Physical shortcuts are separate from captions and never own input.
//! The surrounding control still handles its entire hit rectangle.
use crate::controls::{self, BACK, CONFIRM, CONTEXT, SELECT};
use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keycap {
    Key(KeyCode),
    LeftClick,
    RightClick,
    Wheel,
}

impl From<KeyCode> for Keycap {
    fn from(code: KeyCode) -> Self {
        Self::Key(code)
    }
}

pub(crate) const ENTER: Keycap = Keycap::Key(CONFIRM);
pub(crate) const ESC: Keycap = Keycap::Key(BACK);

/// Characters on the key, for layouts that make room for long names.
pub(crate) fn length(key: KeyCode) -> usize {
    controls::label(key).chars().count()
}

/// Highlight the key when the pointer is anywhere on this control.
#[derive(Component)]
pub(crate) struct KeyButton;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Style {
    Regular,
    Compact,
    Disabled,
}

#[derive(Component)]
struct Disabled;

const FACE: Color = Color::srgb(0.045, 0.155, 0.205);
const EDGE: Color = Color::srgb(0.33, 0.53, 0.56);
const MINT: Color = Color::srgb(0.43, 0.94, 0.78);
const IVORY: Color = Color::srgb(1., 0.98, 0.88);

pub(crate) fn cap(p: &mut ChildSpawnerCommands, font: &Handle<Font>, key: impl Into<Keycap>) {
    draw(p, font, key.into(), Style::Regular);
}

pub(crate) fn compact(p: &mut ChildSpawnerCommands, font: &Handle<Font>, key: impl Into<Keycap>) {
    draw(p, font, key.into(), Style::Compact);
}

pub(crate) fn draw(p: &mut ChildSpawnerCommands, font: &Handle<Font>, key: Keycap, style: Style) {
    let small = style == Style::Compact;
    let disabled = style == Style::Disabled;
    let height = if small { 17. } else { 21. };
    let ink = if disabled {
        Color::srgb(0.58, 0.67, 0.69)
    } else {
        IVORY
    };
    let mut node = p.spawn((
        key,
        Node {
            height: px(height),
            min_width: px(height + 1.),
            padding: UiRect::horizontal(px(if small { 3. } else { 5. })),
            border: UiRect {
                bottom: px(if small { 2. } else { 3. }),
                ..UiRect::all(px(1))
            },
            border_radius: BorderRadius::all(px(4)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.,
            ..default()
        },
        BackgroundColor(FACE),
        BorderColor::all(if disabled {
            Color::srgb(0.22, 0.32, 0.35)
        } else {
            EDGE
        }),
    ));
    if disabled {
        node.insert(Disabled);
    }
    node.with_children(|p| match key {
        Keycap::Key(code) => {
            if let Some(degrees) = controls::arrow_rotation(code) {
                arrow(p, degrees, ink);
            } else {
                p.spawn((
                    Text::new(controls::label(code)),
                    TextFont::from_font_size(if small { 11. } else { 12. }).with_font(font.clone()),
                    TextColor(ink),
                ));
            }
        }
        _ => mouse(p, key),
    });
}

// Draw at UI scale so the arrow has the same weight in every direction,
// independent of the font's symbol coverage.
fn arrow(p: &mut ChildSpawnerCommands, degrees: f32, ink: Color) {
    p.spawn((
        Node {
            width: px(10),
            height: px(10),
            ..default()
        },
        UiTransform::from_rotation(Rot2::degrees(degrees)),
    ))
    .with_children(|p| {
        for (left, top, width, angle) in [(0., 4., 9., 0.), (4., 2., 6., 45.), (4., 6., 6., -45.)] {
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(left),
                    top: px(top),
                    width: px(width),
                    height: px(2),
                    border_radius: BorderRadius::all(px(1)),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(angle)),
                BackgroundColor(ink),
            ));
        }
    });
}

fn mouse(p: &mut ChildSpawnerCommands, key: Keycap) {
    p.spawn((
        Node {
            width: px(11),
            height: px(14),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(5)),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        BorderColor::all(IVORY),
    ))
    .with_children(|p| {
        for part in [Keycap::LeftClick, Keycap::Wheel, Keycap::RightClick] {
            let wheel = part == Keycap::Wheel;
            p.spawn((
                Node {
                    width: px(if wheel { 2 } else { 3 }),
                    height: px(if wheel { 5 } else { 6 }),
                    margin: UiRect::top(px(if wheel { 1 } else { 0 })),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(if part == key { MINT } else { FACE }),
            ));
        }
    });
}

pub(crate) struct KeycapPlugin;

impl Plugin for KeycapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, highlight.after(bevy::ui::UiSystems::Layout));
    }
}

type CapParts = (
    &'static Keycap,
    &'static ChildOf,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static mut BorderColor,
    &'static mut BackgroundColor,
);

fn highlight(
    windows: Query<&Window>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    wheel: Option<Res<AccumulatedMouseScroll>>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform), With<KeyButton>>,
    mut caps: Query<CapParts, Without<Disabled>>,
) {
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    for (&key, parent, node, transform, mut border, mut face) in &mut caps {
        let pressed = match key {
            Keycap::Key(k) => keys
                .as_ref()
                .is_some_and(|keys| keys.any_pressed(controls::pair(k))),
            Keycap::LeftClick => mouse.as_ref().is_some_and(|m| m.pressed(SELECT)),
            Keycap::RightClick => mouse.as_ref().is_some_and(|m| m.pressed(CONTEXT)),
            Keycap::Wheel => wheel.as_ref().is_some_and(|w| w.delta != Vec2::ZERO),
        };
        let (bounds, pose) = buttons.get(parent.parent()).unwrap_or((node, transform));
        let hover = cursor.is_some_and(|point| bounds.contains_point(*pose, point));
        border.set_if_neq(BorderColor::all(if pressed || hover { MINT } else { EDGE }));
        face.set_if_neq(BackgroundColor(if pressed {
            Color::srgb(0.06, 0.36, 0.32)
        } else {
            FACE
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keycaps_follow_button_hover_and_either_modifier_unless_disabled() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, KeycapPlugin))
            .init_resource::<ButtonInput<KeyCode>>();
        let mut window = Window::default();
        window.set_cursor_position(Some(Vec2::new(140., 100.)));
        let window = app.world_mut().spawn(window).id();
        let button = app
            .world_mut()
            .commands()
            .spawn((
                KeyButton,
                Node::default(),
                UiGlobalTransform::from_translation(Vec2::splat(100.)),
            ))
            .with_children(|p| {
                for style in [Style::Regular, Style::Disabled] {
                    draw(p, &Handle::default(), KeyCode::ShiftLeft.into(), style);
                }
            })
            .id();
        app.world_mut().flush();
        // Only the parent has a hit rectangle in this headless layout.
        app.world_mut()
            .get_mut::<ComputedNode>(button)
            .unwrap()
            .size = Vec2::new(120., 40.);
        let children = app.world().get::<Children>(button).unwrap();
        let (active, disabled) = (children[0], children[1]);
        let border = |app: &App, id| *app.world().get::<BorderColor>(id).unwrap();
        let face = |app: &App, id| app.world().get::<BackgroundColor>(id).unwrap().0;
        let muted = border(&app, disabled);
        app.update();
        assert_eq!(border(&app, active), BorderColor::all(MINT));
        assert_eq!(face(&app, active), FACE);
        assert_eq!(border(&app, disabled), muted);

        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(None);
        for shift in [KeyCode::ShiftRight, KeyCode::ShiftLeft] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(shift);
            app.update();
            assert_ne!(face(&app, active), FACE);
            assert_eq!(border(&app, active), BorderColor::all(MINT));
            assert_eq!(border(&app, disabled), muted);
            assert_eq!(face(&app, disabled), FACE);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .release(shift);
            app.update();
            assert_eq!(face(&app, active), FACE);
            assert_eq!(border(&app, active), BorderColor::all(EDGE));
        }
    }
}
