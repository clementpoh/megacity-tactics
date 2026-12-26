//! Renders the research page, sharing a finding, the case boards, the staff and outposts pages, Senate reviews, what a friendly faction offers, a raid on the office, the new gear and the battle markers, to check them by eye:
//!   cargo run -p megacity-tactics --example research_scene -- <output-dir> [city|board|bureau|senate|friends|allies|loan|raid|battle] [width height scale]

#[path = "support/office.rs"]
mod office;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, WindowResolution};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use megacity_tactics::city::CityLayer;
use sim::battle::{Battle, Outcome, Side, Unit};
use sim::boards::Thread;
use sim::catalogue::{Card, Encounters};
use sim::city::{Campaign, CityEvent, Graft, Knowledge, Payment, SpecimenChoice};
use sim::civilians::{Affiliation, Civilian, CivilianId, Nature};
use sim::equipment::{Armour, Belt, Item, MainWeapon, Pouch};
use sim::fog::Facing;
use sim::grid::{FactionId, GridPos};
use sim::headquarters::Room;
use sim::projects::{Briefing, Project};
use sim::prototype_map::{prototype_map, prototype_state, pump_street_gap};
use sim::replay::SimState;
use sim::results::{Disclosure, mission_report};
use sim::sites::{PAX, RESERVE};
use sim::soldiers::{Lineup, Service};
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

#[derive(Resource)]
struct Mode(String);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// Two agents briefed on Windows and Silt: one of each is waiting in the street.
fn scene() -> SimState {
    let briefing = Briefing::of([Project::WindowAutopsy, Project::SiltSample]);
    let agent = |id, y| {
        Unit::with_facing(UnitId(id), Side::Squad, at(8, y), 10, 20, Facing::East)
            .with_weapon(sim::ranged::CARBINE)
            .with_briefing(briefing)
    };
    let person = |id, x, y| Civilian::new(CivilianId(id), at(x, y), Affiliation::Public);
    let battle = Battle::with_civilians(
        vec![
            agent(1, 13),
            agent(2, 14),
            sim::silt::silt(UnitId(11), at(12, 11), 1),
        ],
        vec![
            person(1, 12, 13).with_nature(Nature::Window),
            person(2, 12, 15),
        ],
    );
    SimState::mission(pump_street_gap(12), 3, battle, 0)
}

/// The Reserve becomes a friend because the Bureau gives it three findings.
/// Also returns the letter that says so.
fn befriended() -> (Campaign, Vec<CityEvent>) {
    let (mut c, mut news) = Campaign::prototype();
    for project in [Project::Composites, Project::Signals, Project::Training] {
        c.research(project).expect("a starting project");
        for _ in 0..project.days() {
            news = c.wait().expect("a quiet night");
        }
        c.share(Knowledge::Project(project), RESERVE, Payment::Favour)
            .expect("a finding to give");
    }
    news.extend(c.wait().expect("a quiet night"));
    news.retain(|e| matches!(e, CityEvent::FriendMade(_)));
    (c, news)
}

/// Clean wins for `ally` until it makes its first request, and then until it is one.
/// Also returns that day's letters.
fn courted(ally: FactionId, sealed: bool) -> (Campaign, Vec<CityEvent>) {
    let (mut c, _) = Campaign::prototype();
    let news = court(&mut c, ally, sealed);
    (c, news)
}

/// The evening a friend tells of tomorrow's case, or of raiders. Only that letter is kept.
fn tipped(raid: bool) -> (Campaign, Vec<CityEvent>) {
    if raid {
        let (c, _) = office::raided(0, Vec::new());
        let target = c.raid_expected().expect("raiders on the way").target;
        let tip = sim::city::Tip::Raid(target);
        return (c, vec![CityEvent::TipOff { from: RESERVE, tip }]);
    }
    let (mut c, mut news) = courted(RESERVE, false);
    while !news.iter().any(|e| matches!(e, CityEvent::TipOff { .. })) {
        assert!(c.day() < 90, "nobody told us anything");
        news = c.wait().expect("a quiet night");
    }
    news.retain(|e| matches!(e, CityEvent::TipOff { .. }));
    (c, news)
}

/// The same in a campaign that is already under way.
fn court(c: &mut Campaign, ally: FactionId, sealed: bool) -> Vec<CityEvent> {
    use sim::{city::Errand, disclosure::Filing};
    loop {
        let wanted = match c.request(ally).map(|r| r.errand) {
            Some(Errand::TakeCase(at)) => Some(at.building().district()),
            _ => None,
        };
        let first = || c.districts().iter().find(|d| c.incident(d.id).is_some());
        let news = if let Some(district) = wanted.or_else(|| first().map(|d| d.id)) {
            let plan = c.launch(district).expect("an open case");
            let mut report = mission_report(&c.start_operation(plan), plan.context);
            report.outcome = Some(Outcome::SquadWon);
            report.standing.faction = ally;
            report.standing.from_outcome = 10;
            report.field = None;
            report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
                .map(|agent| Service::returned(agent, 0, false))
                .collect();
            let filing = Filing::Account(Disclosure::Suppress);
            c.file_report(&report, filing, None).expect("a report")
        } else {
            c.wait().expect("a quiet night")
        };
        assert!(c.day() < 90, "nobody asked");
        if sealed && c.is_ally(ally) || !sealed && c.request(ally).is_some() {
            return news;
        }
        if sealed && wanted.is_none() && c.request(ally).is_some() {
            let _ = c.grant_request(ally);
            if c.is_ally(ally) {
                return news;
            }
        }
    }
}

/// A campaign that answers its calls, has met every creature and finished most of its web.
fn veteran() -> Campaign {
    use sim::disclosure::Filing;
    let (mut c, _) = Campaign::prototype();
    let mut met = false;
    let first = [
        Item::Main(MainWeapon::CellCarbine),
        Item::Belt(Pouch::First, Belt::FieldStim),
    ];
    for item in first {
        c.buy(item).expect("funds for a first look");
    }
    while c.day() < 120 {
        for room in Room::ALL {
            let _ = c.restore(room);
        }
        let _ = c.study_heat_organ();
        let _ = c.study_vatborn();
        for project in Project::ALL {
            if !matches!(project, Project::LinkedSights | Project::QuietRounds) {
                let _ = c.research(project);
            }
        }
        let done = [
            Project::SealedSuit,
            Project::BulwarkPlate,
            Project::MuscleGrafts,
            Project::HeatCell,
            Project::CuttingRig,
            Project::LastStand,
        ];
        if done.into_iter().all(|p| c.researched(p)) {
            break;
        }
        // Any one case shows the creatures that need no case of their own.
        let wanted = c.districts().iter().find(|d| {
            c.incident(d.id).is_some_and(|case| {
                !met || c.stoker_intel(d.id).is_some() || case.graft == Some(Graft::Vatborn)
            })
        });
        let any = || c.districts().iter().find(|d| c.incident(d.id).is_some());
        if let Some(district) = wanted.or_else(any).map(|d| d.id) {
            met = true;
            let plan = c.launch(district).expect("an open case");
            let mut report = mission_report(&c.start_operation(plan), plan.context);
            report.outcome = Some(Outcome::SquadWon);
            report.field = None;
            report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
                .map(|agent| Service::returned(agent, 0, false))
                .collect();
            report.encounters = Encounters::from_iter([
                (Card::Silt, 2),
                (Card::Window, 1),
                (Card::Bulwark, 1),
                (Card::Borer, 1),
                (Card::Husk, 1),
                (Card::Murmuration, 1),
            ]);
            let body = (plan.graft == Some(Graft::Vatborn)).then_some(SpecimenChoice::Retain);
            let filing = Filing::Account(Disclosure::Suppress);
            c.file_report(&report, filing, body)
                .expect("a finished case");
        } else {
            c.wait().expect("no mission");
        }
    }
    let agent = c.roster().members()[0].soldier.id;
    let suit = Item::Armour(Armour::SealedSuit);
    c.equip(agent, suit).expect("a finished suit");
    c
}

/// Win cases and check links until `questions` are answered, with some false leads.
fn detective(questions: usize) -> Campaign {
    let mut c = veteran();
    let answered = |c: &Campaign| Thread::all().filter(|&t| c.answer(t).is_some()).count();
    while answered(&c) < questions {
        let pairs = c.evidence().into_iter().flat_map(|(clue, _)| {
            Thread::all().map(move |thread| sim::city::Link { clue, thread })
        });
        let open: Vec<_> = pairs.filter(|&l| c.can_test(l).is_ok()).collect();
        let right = open.iter().find(|l| l.clue.answers() == Some(l.thread));
        if let Some(&link) = right
            .filter(|_| !c.day().is_multiple_of(3))
            .or(open.first())
        {
            c.test_link(link).expect("an open link");
        }
        let case = c.districts().iter().find(|d| c.incident(d.id).is_some());
        let Some(district) = case.map(|d| d.id) else {
            c.wait().expect("no mission");
            continue;
        };
        let plan = c.launch(district).expect("an open case");
        let mut report = mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(Outcome::SquadWon);
        report.field = None;
        report.soldiers = (plan.lineup.into_iter().flat_map(Lineup::members))
            .map(|agent| Service::returned(agent, 0, false))
            .collect();
        c.debrief(&report).expect("a finished case");
    }
    c
}

/// Restore Quarters, then sign two people and lease two rooms.
fn employer() -> Campaign {
    use sim::{outposts::Outpost, staff::Profession};
    let (mut c, _) = Campaign::prototype();
    c.lease(Outpost::Annex).expect("a willing landlord");
    c.lease(Outpost::Workshop).expect("a willing landlord");
    c.restore(Room::Quarters).expect("a free crew");
    c.wait().expect("no mission");
    c.employ(Profession::Engineer).expect("a free post");
    c.research(Project::Signals).expect("a free desk");
    while c.funding() < 60 && c.day() < 40 {
        c.wait().expect("no mission");
    }
    let _ = c.employ(Profession::Medic);
    let _ = c.research(Project::Training);
    let _ = c.research(Project::Composites);
    c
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
        grid: if city {
            prototype_map()
        } else {
            pump_street_gap(12)
        },
        focus: (10.0, 13.0),
    })
    .add_plugins(BattlePlugin {
        state: if city { prototype_state() } else { scene() },
        enemy_delay: std::time::Duration::from_millis(100),
    })
    .insert_resource(Out(out))
    .insert_resource(Mode(mode))
    .insert_resource(megacity_tactics::results::prototype_faction_names());
    if city {
        let save = std::env::temp_dir().join(format!("research-scene-{}.json", std::process::id()));
        app.add_plugins(megacity_tactics::results::ResultsPlugin)
            .add_plugins(megacity_tactics::city::CityPlugin)
            .insert_resource(megacity_tactics::results::prototype_faction_names());
        megacity_tactics::saves::install(&mut app, save).expect("a new campaign");
        app.add_systems(
            PreUpdate,
            drive_city
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else {
        app.add_systems(PreUpdate, drive_battle);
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
    Skip,
    /// Jump to a campaign with people on the payroll and two leases.
    Hire,
    /// The evening of a Senate forecast or vote.
    Review(u64),
    /// Jump to a campaign with a friendly faction.
    Friends,
    /// The evening of a friend's tip-off, about tomorrow's case or about raiders.
    Tip(bool),
    /// Win this faction over, until it asks for something or until it is an ally.
    Court(FactionId, bool),
    /// Win over one more ally.
    CourtToo(FactionId),
    /// Jump to a stage of a raid on the office.
    Raid(usize),
    /// Jump to a campaign with this many questions answered.
    Solve(usize),
}

#[allow(clippy::too_many_arguments)]
fn drive_city(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mode: Res<Mode>,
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
    let casework = [
        Key(KeyCode::KeyB),
        Press("Case board"),
        Shot("1-first-day"),
        Key(KeyCode::Escape),
        Solve(2),
        Shot("2-ledger"),
        Press("Case board"),
        Shot("3-act-one"),
        Key(KeyCode::Escape),
        Solve(7),
        Press("Case board"),
        Shot("4-act-two"),
        Press("What connects these cases?"),
        Shot("5-finished"),
        Key(KeyCode::Escape),
        Solve(15),
        Press("Case board"),
        Shot("6-act-three"),
    ];
    let steps = [
        Key(KeyCode::KeyB),
        Shot("1-ledger"),
        Press("Research"),
        Shot("2-first-day"),
        Press("30 funds / 2d"),
        Shot("3-under-way"),
        Skip,
        Shot("4-later"),
        Key(KeyCode::ArrowRight),
        Shot("4-later-creatures"),
        Key(KeyCode::ArrowRight),
        Shot("4-later-technology"),
        Press("Share"),
        Press("Pax Mutual"),
        Shot("9-share"),
        Press("License it"),
        Shot("10-shared"),
        Key(KeyCode::Escape),
        Key(KeyCode::ArrowLeft),
        Key(KeyCode::ArrowRight),
        Key(KeyCode::KeyE),
        Shot("5-equipment"),
        Press("Greaves carbine"),
        Key(KeyCode::ArrowRight),
        Key(KeyCode::ArrowRight),
        Shot("6-cell-carbine"),
        Key(KeyCode::Escape),
        Press("BELT 1"),
        Key(KeyCode::ArrowDown),
        Shot("7-field-stim"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyE),
        Shot("8-file"),
    ];
    let raid = [
        Raid(0),
        Shot("1-map-warned"),
        Key(KeyCode::KeyM),
        Shot("2-letter"),
        Key(KeyCode::Escape),
        Raid(1),
        Shot("3-map-raided"),
        Press("Go to the door"),
        Shot("4-door"),
        Key(KeyCode::Escape),
        Raid(2),
        Key(KeyCode::KeyM),
        Shot("5-news"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyB),
        Shot("6-ledger"),
        Press("Staff and outposts"),
        Shot("7-staff"),
    ];
    let senate = [
        Review(60),
        Key(KeyCode::KeyB),
        Shot("1-ledger"),
        Key(KeyCode::Digit2),
        Shot("2-forecast"),
        Review(90),
        Shot("3-probation"),
        Review(180),
        Shot("4-extension"),
        Key(KeyCode::Escape),
        Shot("5-ledger"),
    ];
    let bureau = [
        Key(KeyCode::KeyB),
        Shot("1-ledger"),
        Press("Directory"),
        Shot("1-directory"),
        Press("Staff"),
        Shot("2-no-posts"),
        Hire,
        Shot("3-staff"),
        Press("Outposts"),
        Shot("4-outposts"),
        Key(KeyCode::Escape),
        Press("Research"),
        Shot("5-research"),
    ];
    let friends = [
        Friends,
        Key(KeyCode::KeyM),
        Shot("1-letter"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyB),
        Press("Research"),
        Shot("2-offers"),
        Press("Licence / 20 funds"),
        Shot("3-licensed"),
    ];
    let allies = [
        Court(PAX, false),
        Key(KeyCode::KeyM),
        Shot("1-letter"),
        Press("Answer"),
        Shot("2-request"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyB),
        Shot("3-ledger"),
        Key(KeyCode::Escape),
        Court(PAX, true),
        Key(KeyCode::KeyM),
        Shot("4-allied"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyB),
        Press("Factions · 1 ally"),
        Shot("5-ally"),
        Press("Senate of Daymark"),
        Shot("6-rival"),
    ];
    // Borrow the stunner for the first agent on the roster.
    let loan = [
        Court(PAX, true),
        Key(KeyCode::KeyM),
        Shot("loan-1-letter"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyB),
        Press("Factions · 1 ally"),
        Shot("loan-2-ally"),
        Key(KeyCode::Escape),
        CourtToo(sim::prototype_map::WATER_MONOPOLY),
        Key(KeyCode::ArrowLeft),
        Key(KeyCode::ArrowRight),
        Key(KeyCode::KeyE),
        Key(KeyCode::ArrowDown),
        Key(KeyCode::ArrowDown),
        Key(KeyCode::ArrowDown),
        Key(KeyCode::ArrowDown),
        Key(KeyCode::Enter),
        Shot("loan-3-belt"),
        Key(KeyCode::ArrowDown),
        Key(KeyCode::ArrowDown),
        Key(KeyCode::ArrowRight),
        Shot("loan-4-card"),
        Key(KeyCode::KeyP),
        Key(KeyCode::Enter),
        Shot("loan-5-borrowed"),
    ];
    let vatborn = [
        Court(sim::prototype_map::BIOTECH_HOUSE, true),
        Key(KeyCode::KeyM),
        Shot("vatborn-1-letter"),
        Key(KeyCode::Escape),
        Key(KeyCode::KeyB),
        Press("Factions · 1 ally"),
        Shot("vatborn-2-ally"),
    ];
    let tips = [
        Tip(false),
        Key(KeyCode::KeyM),
        Shot("tip-1-case"),
        Key(KeyCode::Escape),
        Tip(true),
        Key(KeyCode::KeyM),
        Shot("tip-2-raid"),
    ];
    let steps: &[Step] = match mode.0.as_str() {
        "tips" => &tips,
        "allies" => &allies,
        "loan" => &loan,
        "vatborn" => &vatborn,
        "board" => &casework,
        "bureau" => &bureau,
        "senate" => &senate,
        "friends" => &friends,
        "raid" => &raid,
        _ => &steps,
    };
    *frame += 1;
    let Some(since) = frame.checked_sub(START) else {
        return;
    };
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
        (0, Skip) => city.campaign = veteran(),
        (0, Hire) => city.campaign = employer(),
        (0, Review(day)) => {
            while city.campaign.day() <= *day {
                let events = city.campaign.wait().expect("no mission");
                city.report(events);
            }
        }
        (0, Raid(stage)) => {
            let (campaign, news) = office::raided(*stage, vec![Room::Workshop]);
            city.campaign = campaign;
            city.report(news);
        }
        (0, Friends) => {
            let (campaign, news) = befriended();
            city.campaign = campaign;
            city.report(news);
        }
        (0, Tip(raid)) => {
            let (campaign, news) = tipped(*raid);
            city.campaign = campaign;
            city.report(news);
        }
        (0, Court(ally, sealed)) => {
            let (campaign, mut news) = courted(*ally, *sealed);
            news.retain(|e| {
                matches!(
                    e,
                    CityEvent::RequestMade(_)
                        | CityEvent::RequestDone(_)
                        | CityEvent::AllianceMade(_)
                )
            });
            city.campaign = campaign;
            city.report(news);
        }
        (0, CourtToo(ally)) => {
            court(&mut city.campaign, *ally, true);
        }
        (0, Solve(questions)) => city.campaign = detective(*questions),
        (12, Shot(name)) => capture(&mut commands, &out, name),
        _ => {}
    }
}

fn drive_battle(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        90 => capture(&mut commands, &out, "6-marked"),
        110 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
