//! The card catalogue on day one, then the mail, the headquarters button and every page
//! after a campaign that has met three creatures and all five hired groups, and drawn an
//! inquiry.
use super::*;
use bevy::ui::UiGlobalTransform;
use sim::{
    battle::{Battle, Command, HeatOrgan, Outcome, Side, Unit, UnitKind},
    catalogue::Encounters,
    city::{Campaign, HeatResearch, Milestone, prototype_districts},
    crews::Crew,
    equipment::{Item, MainWeapon},
    grid::GridPos,
    headquarters::Room,
    replay::{self, SimState, apply_with_roll},
    results::{Disclosure, mission_report},
    soldiers::Service,
    turn::UnitId,
};

/// One agent finishing off one creature.
fn hunt(kind: UnitKind) -> Encounters {
    let at = |x| GridPos { x, y: 0, z: 0 };
    let agent = Unit::new(UnitId(1), Side::Squad, at(0), 10, 9);
    let prey = Unit::new(UnitId(2), Side::Enemy, at(1), 1, 1).with_kind(kind);
    let mut map = sim::grid::TileGridBuilder::new(3, 1, 1);
    for x in 0..3 {
        map.place(
            at(x),
            sim::grid::MapPart {
                kind: sim::grid::PartKind::Floor,
                material: sim::grid::Material::Concrete,
                owner: None,
                value: 0,
                hp: 20,
                embedded: None,
            },
        );
    }
    let mut state = SimState::mission(map.build(), 1, Battle::new(vec![agent, prey]), 0);
    let attack = Command::Attack {
        unit: UnitId(1),
        target: UnitId(2),
    };
    apply_with_roll(&mut state, &replay::Command::Battle(attack), Some(true)).expect("attack");
    state.battle().expect("battle").encounters().clone()
}

/// An agent looking at one of a hired group.
fn meeting(crew: Crew) -> Encounters {
    let at = |x| GridPos { x, y: 13, z: 0 };
    let agent = Unit::new(UnitId(1), Side::Squad, at(9), 10, 9);
    let gunman = Unit::new(UnitId(2), Side::Enemy, at(11), 8, 1);
    let battle = Battle::new(vec![agent, gunman]).with_crew(crew);
    let state = SimState::mission(sim::prototype_map::prototype_map(), 1, battle, 0);
    state.battle().expect("battle").encounters().clone()
}

/// Win whichever case is open, reporting what the team met there.
fn win(c: &mut Campaign, met: Encounters, heat: u32) {
    let district = loop {
        if let Some(d) = c.districts().iter().find(|d| c.incident(d.id).is_some()) {
            break d.id;
        }
        c.wait().expect("a day");
    };
    let plan = c.launch(district).expect("dispatch");
    let mut report = mission_report(&c.start_operation(plan), plan.context);
    report.outcome = Some(Outcome::SquadWon);
    report.field = None;
    report.heat_added = heat;
    let squad = plan.lineup.into_iter().flat_map(|l| l.members());
    report.soldiers = squad.map(|s| Service::returned(s, 0, false)).collect();
    report.encounters = met;
    c.debrief_with(&report, Disclosure::Suppress)
        .expect("debrief");
}

fn veteran() -> Campaign {
    let (mut c, _) = Campaign::new(prototype_districts(), 1);
    let kinds = [
        UnitKind::Silt,
        UnitKind::Stoker(HeatOrgan::Unknown),
        UnitKind::Window,
    ];
    for kind in kinds.into_iter().cycle() {
        let met = c.catalogue().iter().filter(|e| e.file.is_some()).count();
        if c.heat_research() != HeatResearch::Missing && met == kinds.len() && c.day() > 9 {
            break;
        }
        win(&mut c, hunt(kind), 0);
        c.wait().expect("a day");
    }
    for crew in Crew::ALL {
        win(&mut c, meeting(crew), 0);
    }
    win(&mut c, hunt(UnitKind::Silt), sim::heat::INQUIRY_AT);
    for room in [Room::Quarters, Room::Laboratory] {
        while c.restore(room).is_err() {
            c.wait().expect("a day");
        }
    }
    while c.study_heat_organ().is_err() {
        c.wait().expect("a day");
    }
    while !matches!(c.heat_research(), HeatResearch::Complete(_)) {
        c.wait().expect("a day");
    }
    // Spend enough for Evenhand to write.
    let rifle = Item::Main(MainWeapon::MarksmanRifle);
    while c.reached(Milestone::LoanOffered).is_none() {
        if c.buy(rifle).or_else(|_| c.smuggle(rifle)).is_err() {
            c.wait().expect("a day");
        }
    }
    c
}

/// Eleven cards, five hired groups, thirty-five items at most and every article but the
/// returned, six frames
/// each.
const END: usize = 114 + 6 * 83 + 5;

pub fn drive(
    mut frame: Local<usize>,
    (mut keys, mut mouse): (
        ResMut<ButtonInput<KeyCode>>,
        ResMut<ButtonInput<MouseButton>>,
    ),
    mut city: ResMut<CityLayer>,
    mut commands: Commands,
    (camera, mut window): (Single<&RenderTarget, With<Camera3d>>, Single<&mut Window>),
    labels: Query<(&Text, &UiGlobalTransform)>,
    (out, mut exit): (Res<Output>, MessageWriter<AppExit>),
) {
    *frame += 1;
    keys.reset_all();
    mouse.reset_all();
    // Give fonts and materials time to load first.
    match *frame {
        80 | 84 => keys.press(KeyCode::Escape),
        86 | 94 => keys.press(KeyCode::KeyM),
        52 | 96 => keys.press(KeyCode::KeyB),
        60 | 100 => {
            let (_, at) = labels
                .iter()
                .find(|(t, _)| t.0.starts_with("Daybook"))
                .expect("the headquarters button");
            window.set_physical_cursor_position(Some(at.translation.as_dvec2()));
        }
        61 | 101 => mouse.press(MouseButton::Left),
        82 => city.campaign = veteran(),
        59 | 75 | 92 | 99 => capture(&mut commands, &camera, &out, *frame),
        n if n > END => {
            exit.write(AppExit::Success);
        }
        // Turn every page, leaving each picture time to load.
        n if n >= 110 => match n % 6 {
            0 => capture(&mut commands, &camera, &out, n),
            1 if n < END - 6 => keys.press(KeyCode::ArrowRight),
            _ => {}
        },
        _ => {}
    }
}
