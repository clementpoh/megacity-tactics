//! Title and slot selection. No campaign journal is attached until a successful launch.
mod briefing;
mod disclosure;
mod paper;
use super::{CityPanel, Screen, Selection};
use crate::{
    battle_view::{BattlePaused, BattleSim},
    controls::{
        BACK, BRIEFING_NEXT, BRIEFING_PREVIOUS, SELECT, TITLE_ACCEPT, TITLE_NEXT, TITLE_PREVIOUS,
    },
    playtest::{self, Study},
    saves,
};
use bevy::{
    prelude::*,
    window::{MonitorSelection, WindowMode},
};
use std::path::PathBuf;

/// Directory containing campaign journals. No file is selected at startup.
pub struct TitlePlugin(pub PathBuf);

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        saves::register(app);
        app.insert_resource(Directory(self.0.clone()))
            .init_resource::<Preferences>()
            .add_systems(Startup, open)
            .add_systems(
                PreUpdate,
                (
                    input.run_if(not(resource_exists::<disclosure::Desk>)),
                    disclosure::input.run_if(resource_exists::<disclosure::Desk>),
                )
                    .after(bevy::input::InputSystems)
                    .after(bevy::ui::UiSystems::Focus)
                    .run_if(resource_exists::<Menu>),
            )
            .add_systems(
                Update,
                (paper::draw, paper::highlight)
                    .chain()
                    .run_if(resource_exists::<Menu>)
                    .run_if(not(resource_exists::<disclosure::Desk>)),
            )
            .add_systems(
                Update,
                disclosure::draw.run_if(resource_exists::<disclosure::Desk>),
            )
            // Transition after every gameplay input reader has finished with the frame.
            .add_systems(Last, launch.run_if(resource_exists::<Pending>))
            .add_systems(
                Last,
                return_from_trials.run_if(resource_exists::<Developer>),
            );
    }
}

#[derive(Resource)]
struct Directory(PathBuf);
#[derive(Resource, Default)]
pub(crate) struct Preferences {
    pub muted: bool,
    pub still: bool,
}

#[derive(Resource)]
struct Developer(Menu);

#[derive(Clone, Copy)]
enum Scenario {
    Checkpoints,
    Disclosure,
    Morning,
    EarlyWard,
    ThirdShift,
    TwoTaps,
    Study(Study),
    Section(&'static str),
}

fn scenarios() -> Vec<(&'static str, Scenario)> {
    let mut list = vec![
        ("Political missions", Scenario::Checkpoints),
        ("The Morning Shift", Scenario::Morning),
        ("Orchard Row", Scenario::Study(Study::Orchard)),
        ("Two Taps", Scenario::TwoTaps),
        ("Stoker", Scenario::Study(Study::Stoker)),
        ("Selective disclosure", Scenario::Disclosure),
        ("Large Stoker", Scenario::Study(Study::LargeStoker)),
        ("Bulwark", Scenario::Study(Study::Bulwark)),
        ("Vatborn", Scenario::Study(Study::Vatborn)),
        ("Raid on the office", Scenario::Study(Study::Office)),
    ];
    list.push(("Below — The Third Shift", Scenario::ThirdShift));
    list.push(("The Early Ward", Scenario::EarlyWard));
    list.push(("Borer", Scenario::Study(Study::Borer)));
    list.push(("Husk", Scenario::Study(Study::Husk)));
    list.push(("Murmuration", Scenario::Study(Study::Murmuration)));
    list.extend(playtest::sections().map(|(name, _)| (name, Scenario::Section(name))));
    list
}

fn start_scenario(world: &mut World, scenario: Scenario) {
    match scenario {
        Scenario::Morning => crate::battle_view::morning::start(world),
        Scenario::EarlyWard => world
            .resource_mut::<BattleSim>()
            .launch(playtest::early_ward()),
        Scenario::ThirdShift => world
            .resource_mut::<BattleSim>()
            .launch(playtest::third_shift()),
        Scenario::TwoTaps => world
            .resource_mut::<BattleSim>()
            .launch(playtest::two_taps()),
        Scenario::Study(study) => world.resource_mut::<BattleSim>().launch_study(study),
        Scenario::Section(key) => {
            let (_, plan) = playtest::sections()
                .find(|(name, _)| *name == key)
                .expect("registered section");
            world.resource_mut::<BattleSim>().launch(plan);
        }
        Scenario::Disclosure => {
            world.init_resource::<disclosure::Desk>();
            return;
        }
        Scenario::Checkpoints => {
            world.resource_mut::<Selection>().screen = Screen::Playtests { failed: false };
            return;
        }
    }
    let site = world.resource::<BattleSim>().location();
    world.insert_resource(super::PlayingTrial(site));
    world.insert_resource(crate::fog::FogMemory::default());
    world.remove_resource::<BattlePaused>();
}

#[derive(Resource)]
enum Pending {
    New,
    Load(PathBuf),
    Scenario(Scenario),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    /// Read before a new campaign opens its save. Leaving it creates nothing.
    Briefing(usize),
    Load(usize),
    Trials(usize),
    Settings,
}
const PER_PAGE: usize = 4;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Action {
    Continue,
    New,
    Turn,
    Skip,
    Begin,
    Load,
    Slot(usize),
    Scenario(usize),
    More,
    Settings,
    Sound,
    Motion,
    Display,
    Trials,
    Back,
    Exit,
}

#[derive(Resource)]
pub(crate) struct Menu {
    page: Page,
    saves: Vec<saves::Listing>,
    scenarios: Vec<(&'static str, Scenario)>,
    selected: Action,
    error: Option<String>,
}

impl Menu {
    fn count(&self) -> usize {
        if matches!(self.page, Page::Trials(_)) {
            self.scenarios.len()
        } else {
            self.saves.len()
        }
    }

    fn row(&self, i: usize) -> Action {
        if matches!(self.page, Page::Trials(_)) {
            Action::Scenario(i)
        } else {
            Action::Slot(i)
        }
    }

    fn actions(&self) -> Vec<Action> {
        use Action::*;
        match self.page {
            Page::Home => vec![Continue, New, Load, Settings, Trials, Exit],
            Page::Briefing(i) if i + 1 < briefing::PAGES => vec![Back, Skip, Turn],
            Page::Briefing(_) => vec![Back, Begin],
            Page::Settings => vec![Sound, Motion, Display, Back],
            Page::Load(start) | Page::Trials(start) => {
                let mut rows: Vec<_> = (start..(start + PER_PAGE).min(self.count()))
                    .map(|i| self.row(i))
                    .collect();
                if self.count() > PER_PAGE {
                    rows.push(More);
                }
                rows.push(Back);
                rows
            }
        }
    }

    fn enabled(&self, action: Action) -> bool {
        !self.saves.is_empty() || !matches!(action, Action::Continue | Action::Load)
    }

    /// Open a page of the briefing with the way forward selected.
    fn brief(&mut self, page: usize) {
        self.page = Page::Briefing(page);
        self.selected = self.actions().pop().unwrap_or(Action::Back);
        self.error = None;
    }

    fn go(&mut self, page: Page, selected: Action) {
        self.page = page;
        self.selected = selected;
        self.error = None;
    }
}

fn open(mut commands: Commands, dir: Res<Directory>) {
    let (saves, error) = match saves::listings(&dir.0) {
        Ok(list) => (list, None),
        Err(e) => {
            warn!("Cannot list campaigns: {e}");
            (vec![], Some("Cannot read the saves folder.".into()))
        }
    };
    commands.insert_resource(Menu {
        page: Page::Home,
        selected: if saves.is_empty() {
            Action::New
        } else {
            Action::Continue
        },
        saves,
        scenarios: scenarios(),
        error,
    });
}

fn return_from_trials(world: &mut World) {
    if world.contains_resource::<super::PlayingTrial>()
        || world.resource::<Selection>().screen != Screen::Map
    {
        return;
    }
    let Some(Developer(menu)) = world.remove_resource::<Developer>() else {
        return;
    };
    let panels: Vec<_> = world
        .query_filtered::<Entity, With<CityPanel>>()
        .iter(world)
        .collect();
    for e in panels {
        world.despawn(e);
    }
    world.insert_resource(menu);
}

#[allow(clippy::too_many_arguments)]
fn input(
    mut commands: Commands,
    mut menu: ResMut<Menu>,
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window>,
    mut preferences: ResMut<Preferences>,
    mut exit: MessageWriter<AppExit>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform, &Action)>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut last: Local<Option<Vec2>>,
) {
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    let moved = last.is_some() && *last != cursor;
    *last = cursor;
    let mut pressed = None;
    if let Some(point) = cursor {
        for (node, transform, &action) in &buttons {
            if node.contains_point(*transform, point) {
                if moved {
                    menu.selected = action;
                }
                if mouse.just_pressed(SELECT) {
                    pressed = Some(action);
                }
            }
        }
    }
    let reading = matches!(menu.page, Page::Briefing(_));
    let previous =
        keys.just_pressed(TITLE_PREVIOUS) || reading && keys.just_pressed(BRIEFING_PREVIOUS);
    let next = keys.any_just_pressed(TITLE_NEXT) || reading && keys.just_pressed(BRIEFING_NEXT);
    if next || previous {
        let mut actions = menu.actions();
        actions.retain(|&a| menu.enabled(a));
        let i = actions
            .iter()
            .position(|&a| a == menu.selected)
            .unwrap_or_default();
        let step = if previous { actions.len() - 1 } else { 1 };
        menu.selected = actions[(i + step) % actions.len()];
    }
    let action = if keys.just_pressed(BACK) && menu.page != Page::Home {
        Action::Back
    } else if keys.any_just_pressed(TITLE_ACCEPT) {
        menu.selected
    } else if let Some(a) = pressed {
        a
    } else {
        return;
    };
    if !menu.enabled(action) {
        return;
    }
    match action {
        Action::Continue | Action::Slot(_) => {
            let i = if let Action::Slot(i) = action { i } else { 0 };
            commands.insert_resource(Pending::Load(menu.saves[i].path.clone()));
        }
        Action::New => menu.brief(0),
        Action::Turn => {
            if let Page::Briefing(i) = menu.page {
                menu.brief(i + 1);
            }
        }
        Action::Skip | Action::Begin => commands.insert_resource(Pending::New),
        Action::Load => menu.go(Page::Load(0), Action::Slot(0)),
        Action::More => {
            if let Page::Load(start) | Page::Trials(start) = menu.page {
                let next = if start + PER_PAGE < menu.count() {
                    start + PER_PAGE
                } else {
                    0
                };
                let page = if matches!(menu.page, Page::Trials(_)) {
                    Page::Trials(next)
                } else {
                    Page::Load(next)
                };
                let row = menu.row(next);
                menu.go(page, row);
            }
        }
        Action::Back => {
            if let Page::Briefing(i @ 1..) = menu.page {
                menu.brief(i - 1);
                return;
            }
            let parent = if matches!(menu.page, Page::Trials(_)) {
                Action::Trials
            } else if menu.page == Page::Settings {
                Action::Settings
            } else if reading {
                Action::New
            } else {
                Action::Load
            };
            menu.go(Page::Home, parent);
        }
        Action::Settings => menu.go(Page::Settings, Action::Sound),
        Action::Display => {
            if let Ok(mut window) = windows.single_mut() {
                window.mode = if window.mode == WindowMode::Windowed {
                    WindowMode::BorderlessFullscreen(MonitorSelection::Current)
                } else {
                    WindowMode::Windowed
                };
            }
        }
        Action::Motion => preferences.still = !preferences.still,
        Action::Sound => preferences.muted = !preferences.muted,
        Action::Trials => menu.go(Page::Trials(0), Action::Scenario(0)),
        Action::Scenario(i) => commands.insert_resource(Pending::Scenario(menu.scenarios[i].1)),
        Action::Exit => {
            exit.write(AppExit::Success);
        }
    }
}

fn launch(world: &mut World) {
    let Some(pending) = world.remove_resource::<Pending>() else {
        return;
    };
    let developer = matches!(pending, Pending::Scenario(_));
    let result = match pending {
        Pending::Load(path) => saves::load(world, path),
        Pending::New => {
            let directory = world.resource::<Directory>().0.clone();
            saves::new_opening(world, &directory)
        }
        Pending::Scenario(scenario) => {
            start_scenario(world, scenario);
            Ok(())
        }
    };
    if let Err(error) = result {
        warn!("Campaign selection failed: {error}");
        let mut menu = world.resource_mut::<Menu>();
        // The briefing has no room for an error, so report it on the menu.
        if matches!(menu.page, Page::Briefing(_)) {
            menu.go(Page::Home, Action::New);
        }
        menu.error = Some(
            match error.kind() {
                std::io::ErrorKind::NotFound => "Save missing. Choose another campaign.",
                std::io::ErrorKind::InvalidData => "Invalid or incompatible save. Choose another.",
                _ => "Cannot open campaign. Check the saves folder.",
            }
            .into(),
        );
        return;
    }
    // The filing desk stays in title mode, keeping the city paused.
    if !world.contains_resource::<disclosure::Desk>() {
        let menu = world.remove_resource::<Menu>().expect("title choice");
        if developer {
            world.insert_resource(Developer(menu));
        }
    }
    let roots: Vec<_> = world
        .query_filtered::<Entity, With<paper::Root>>()
        .iter(world)
        .collect();
    for root in roots {
        world.despawn(root);
    }
}
