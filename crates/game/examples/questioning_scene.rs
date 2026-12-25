//! Renders questioning a captive, a statement, the counts in a dossier, and knocking out a
//! civilian (ADR 0027), and business with the lender (ADR 0053), to check them by eye:
//!   cargo run -p megacity-tactics --example questioning_scene -- <output-dir> [city|lender|battle] [width height scale]

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, WindowResolution};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::city::CityLayer;
use sim::battle::{Battle, Captive, Command, Outcome, Side, Unit, UnitKind};
use sim::city::Campaign;
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::fog::Facing;
use sim::grid::GridPos;
use sim::headquarters::Room;
use sim::projects::Project;
use sim::prototype_map::{prototype_map, prototype_state};
use sim::replay::SimState;
use sim::results::mission_report;
use sim::soldiers::{Lineup, Service};
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

/// Whether to visit the lender instead of the cells.
#[derive(Resource)]
struct Lender(bool);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// An agent in the street with a bystander at their side.
fn scene() -> SimState {
    let battle = Battle::with_civilians(
        vec![
            Unit::with_facing(UnitId(1), Side::Squad, at(8, 13), 10, 20, Facing::East),
            Unit::with_facing(UnitId(11), Side::Enemy, at(22, 1), 8, 1, Facing::East),
        ],
        vec![
            Civilian::new(CivilianId(1), at(9, 13), Affiliation::Public),
            Civilian::new(CivilianId(2), at(12, 15), Affiliation::Public),
        ],
    );
    SimState::mission(prototype_map(), 3, battle, 0)
}

/// A campaign holding a gunman, a Window and a Vatborn, with the Window's study filed.
fn holding() -> Campaign {
    let (mut c, _) = Campaign::prototype();
    for room in [Room::Quarters, Room::Laboratory, Room::Containment] {
        while c.restore(room).is_err() {
            c.wait().expect("a quiet day");
        }
    }
    while c.containment().1 == 0 || c.funding() < 60 {
        c.wait().expect("a quiet day");
    }
    let case = c.districts().iter().find(|d| c.incident(d.id).is_some());
    let district = case.expect("an open case").id;
    let plan = c.launch(district).expect("an open case");
    let mut report = mission_report(&c.start_operation(plan), plan.context);
    report.outcome = Some(Outcome::SquadWon);
    report.field = None;
    report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
        .map(|agent| Service::returned(agent, 0, false))
        .collect();
    report.captives = [UnitKind::Standard, UnitKind::Window, UnitKind::Vatborn]
        .into_iter()
        .zip(10..)
        .map(|(kind, id)| Captive {
            unit: UnitId(id),
            kind,
            large: false,
        })
        .collect();
    c.debrief(&report).expect("a finished case");
    c.research(Project::WindowAutopsy).expect("a sample");
    c.wait().expect("a quiet day");
    c
}

/// The next day, with the gunman and the Window both done.
fn told(mut c: Campaign) -> Campaign {
    for held in c.captives().to_vec() {
        if held.kind != UnitKind::Vatborn {
            c.question(held.id).expect("something to learn");
        }
    }
    c.wait().expect("a quiet day");
    while c.districts().iter().all(|d| c.incident(d.id).is_none()) {
        c.wait().expect("a quiet day");
    }
    c
}

/// A campaign that has spent nearly everything.
fn short() -> Campaign {
    let (mut c, _) = Campaign::prototype();
    while c.can_borrow().is_err() {
        let ready = Room::ALL
            .into_iter()
            .find(|&r| c.clone().restore(r).is_ok());
        match ready {
            Some(room) => c.restore(room).expect("a free crew"),
            None => {
                c.wait().expect("a quiet day");
            }
        }
    }
    c
}

/// The same campaign with a loan, after an Investigation in which the Tallymen took someone.
fn proven() -> Campaign {
    let mut c = short();
    c.borrow().expect("a loan");
    for _ in 0..200 {
        let ids: Vec<_> = c.districts().iter().map(|d| d.id).collect();
        for district in ids {
            let mut trial = c.clone();
            let Ok(plan) = trial.launch(district) else {
                continue;
            };
            if plan.crew != Some(sim::crews::Crew::Tallymen)
                || plan.task != sim::objectives::Task::Investigation
            {
                continue;
            }
            let mut report = mission_report(&trial.start_operation(plan), plan.context);
            report.outcome = Some(Outcome::SquadWon);
            report.civilians_taken = 1;
            report.field = None;
            report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
                .map(|agent| Service::returned(agent, 0, false))
                .collect();
            trial.debrief(&report).expect("a finished case");
            return trial;
        }
        c.wait().expect("a quiet day");
        if c.loan().is_none() && c.can_borrow().is_ok() {
            c.borrow().expect("a loan");
        }
    }
    panic!("no such case");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let mode = args.next().unwrap_or_else(|| "city".into());
    let city = mode != "battle";
    let size: Vec<f32> = args.filter_map(|a| a.parse().ok()).collect();
    let [width, height, scale] = size.try_into().unwrap_or([1280., 720., 1.]);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new((width * scale) as u32, (height * scale) as u32)
                    .with_scale_factor_override(scale),
                ..default()
            }),
            ..default()
        }),
    )
    .add_plugins(MapViewPlugin {
        grid: prototype_map(),
        focus: (10.0, 13.0),
    })
    .add_plugins(BattlePlugin {
        state: if city { prototype_state() } else { scene() },
        enemy_delay: std::time::Duration::from_millis(100),
    })
    .insert_resource(Out(out))
    .insert_resource(Lender(mode == "lender"));
    app.insert_resource(megacity_tactics::results::prototype_faction_names());
    if city {
        let save =
            std::env::temp_dir().join(format!("questioning-scene-{}.json", std::process::id()));
        app.add_plugins(megacity_tactics::results::ResultsPlugin)
            .add_plugins(megacity_tactics::city::CityPlugin);
        megacity_tactics::saves::install(&mut app, save).expect("a new campaign");
        app.add_systems(
            PreUpdate,
            drive_city
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else {
        app.add_systems(PreUpdate, drive_battle.after(bevy::input::InputSystems));
    }
    app.run();
}

fn capture(commands: &mut Commands, out: &Out, name: &str) {
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{}/{name}.png", out.0)));
}

/// Press the control that carries this text, or take a picture.
enum Step {
    Press(&'static str),
    Key(KeyCode),
    Shot(&'static str),
    Load(fn() -> Campaign),
}

#[allow(clippy::too_many_arguments)]
fn drive_city(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    lender: Res<Lender>,
    mut city: ResMut<CityLayer>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    labels: Query<(&Text, &UiGlobalTransform)>,
    mut exit: MessageWriter<AppExit>,
) {
    use Step::*;
    const START: u32 = 60;
    const STEP: u32 = 16;
    let visits = [
        Load(short),
        Key(KeyCode::KeyB),
        Shot("1-offer"),
        Press("Evenhand · borrow 60"),
        Shot("2-terms"),
        Press("Borrow 60, repay 75"),
        Shot("3-owing"),
        Key(KeyCode::Escape),
        Key(KeyCode::Escape),
        Load(proven),
        Key(KeyCode::KeyB),
        Press("Evenhand · proof on file"),
        Shot("4-proof"),
        Press("Publish it"),
        Shot("5-published"),
    ];
    let cells = [
        Load(holding),
        Key(KeyCode::KeyB),
        Press("Captives · 3 held"),
        Shot("1-gunman"),
        Press("Ask who hired them"),
        Shot("2-asking"),
        Press("Next"),
        Shot("3-window"),
        Press("Next"),
        Shot("4-vatborn"),
        Key(KeyCode::Escape),
        Key(KeyCode::Escape),
        Load(|| told(holding())),
        Shot("5-map"),
        Press("Dossier"),
        Shot("6-dossier"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyB),
        Shot("7-ledger"),
        Press("Statements · 1 on file"),
        Shot("8-statement"),
    ];
    *frame += 1;
    let Some(since) = frame.checked_sub(START) else {
        return;
    };
    let steps = if lender.0 { &visits[..] } else { &cells[..] };
    let Some(step) = steps.get((since / STEP) as usize) else {
        exit.write(AppExit::Success);
        return;
    };
    match (since % STEP, step) {
        (0, Key(key)) => keys.press(*key),
        (1, Key(key)) => keys.release(*key),
        (0, Press(label)) => {
            let Some((_, place)) = labels.iter().find(|(text, _)| text.0 == *label) else {
                error!("No control says {label}");
                return;
            };
            window.set_physical_cursor_position(Some(place.translation.as_dvec2()));
        }
        (2, Press(_)) => mouse.press(MouseButton::Left),
        (3, Press(_)) => mouse.release(MouseButton::Left),
        (0, Load(campaign)) => city.campaign = campaign(),
        (12, Shot(name)) => capture(&mut commands, &out, name),
        _ => {}
    }
}

fn drive_battle(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let (unit, civilian) = (UnitId(1), CivilianId(1));
    match *frame {
        100 | 112 => keys.press(KeyCode::Enter),
        101 | 113 => keys.release(KeyCode::Enter),
        106 => keys.press(KeyCode::ArrowUp),
        107 => keys.release(KeyCode::ArrowUp),
        // Down to Subdue, whose price shows before it is confirmed.
        118 => keys.press(KeyCode::ArrowDown),
        119 => keys.release(KeyCode::ArrowDown),
        130 => capture(&mut commands, &out, "9-civilian-menu"),
        135 => keys.press(KeyCode::Escape),
        136 => keys.release(KeyCode::Escape),
        140 => sim.send(Command::SubdueCivilian { unit, civilian }),
        146 => capture(&mut commands, &out, "10-knocked-out"),
        160 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
