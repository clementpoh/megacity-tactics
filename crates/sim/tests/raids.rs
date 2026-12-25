//! Raids on the office in a campaign (ADR 0017): what brings them, who defends, and what the
//! building and its people lose.
#![allow(clippy::unwrap_used, clippy::panic)]

use proptest::prelude::*;
use sim::{
    battle::{Captive, Outcome, UnitKind, raid::Custody},
    city::*,
    headquarters::{REPAIR_DAYS, Room, RoomStatus},
    heat::DistrictId,
    office::Aftermath,
    results::{MissionReport, mission_report},
    sites::Location,
    soldiers::Service,
    staff::Profession,
    turn::UnitId,
};

const HOME: DistrictId = DistrictId(0);

fn start(seed: u64) -> Campaign {
    let (mut c, _) = Campaign::new(prototype_districts(), seed);
    c.preserve_escape_from(10_000);
    c
}

/// Everyone comes home from `plan`, with `taken` people brought in alive.
fn report(c: &Campaign, plan: MissionPlan, outcome: Outcome, taken: u16) -> MissionReport {
    let mut report = mission_report(&c.start_operation(plan), plan.context);
    report.outcome = Some(outcome);
    report.field = None;
    report.soldiers = plan
        .lineup
        .into_iter()
        .flat_map(|l| l.members())
        .map(|before| Service::returned(before, 0, false))
        .collect();
    report.captives = (0..taken)
        .map(|i| Captive {
            unit: UnitId(10 + i),
            kind: UnitKind::Standard,
            large: false,
        })
        .collect();
    report
}

/// Answer the first open case, or let a day pass.
fn play(c: &mut Campaign, taken: u16) -> Vec<CityEvent> {
    let mut districts = c.districts().iter().map(|d| d.id);
    match districts.find(|&d| c.incident(d).is_some()) {
        Some(district) if c.raid_today().is_none() => {
            let plan = c.launch(district).unwrap();
            let report = report(c, plan, Outcome::SquadWon, taken);
            c.debrief(&report).unwrap()
        }
        _ => c.wait().unwrap(),
    }
}

fn open_room(c: &mut Campaign, room: Room) {
    while c.funding() < room.price() {
        play(c, 0);
    }
    c.restore(room).unwrap();
    while c.headquarters().status(room, c.day()) != RoomStatus::Open {
        play(c, 0);
    }
}

/// A Bureau with cells, one of each professional, and nobody locked up.
fn established(seed: u64) -> Campaign {
    let mut c = start(seed);
    for room in [
        Room::Quarters,
        Room::Workshop,
        Room::Laboratory,
        Room::Containment,
    ] {
        open_room(&mut c, room);
    }
    for profession in Profession::ALL {
        while c.can_employ(profession).is_err() {
            play(&mut c, 0);
        }
        c.employ(profession).unwrap();
    }
    c
}

/// The morning the raiders come for a gunman in the cells, and the news of the day before.
fn raided(seed: u64) -> (Campaign, Raiders) {
    let (mut c, raid) = warned(seed, 0);
    let news = play(&mut c, 0);
    assert!(news.contains(&CityEvent::RaidersArrived(raid.target)));
    assert_eq!(c.raid_today(), Some(raid));
    (c, raid)
}

fn warned(seed: u64, reserve: i32) -> (Campaign, Raiders) {
    let mut c = established(seed);
    while c.funding() < reserve {
        play(&mut c, 0);
    }
    while c.captives().is_empty() {
        play(&mut c, 1);
    }
    let held = c.captives()[0];
    let mut news = Vec::new();
    while c.raid_expected().is_none() {
        news = play(&mut c, 0);
    }
    let raid = c.raid_expected().unwrap();
    assert_eq!(raid.target, Target::Captive(held.id));
    assert_eq!(Some(raid.crew), held.crew);
    assert!(news.contains(&CityEvent::RaidWarning(raid.target)));
    assert!(c.day() >= RAID_DAY && c.day() >= held.day + FOUND_DAYS);
    assert_eq!(c.raid_today(), None, "the letter comes a day early");
    (c, raid)
}

fn defend(c: &mut Campaign, outcome: Outcome, after: Aftermath) -> Vec<CityEvent> {
    let plan = c.launch(HOME).unwrap();
    let mut report = report(c, plan, outcome, 0);
    report.raid = Some(after);
    c.debrief(&report).unwrap()
}

#[test]
fn raiders_at_the_door_come_before_everything_else() {
    let (c, raid) = raided(1);
    let mut stuck = c.clone();
    let Target::Captive(id) = raid.target else {
        panic!("someone is in the cells")
    };
    assert_eq!(stuck.wait(), Err(CityError::RaidersAtDoor));
    assert_eq!(stuck.launch(DistrictId(3)), Err(CityError::RaidersAtDoor));
    assert_eq!(
        stuck.settle_captive(id, Fate::Ransom),
        Err(CityError::RaidersAtDoor)
    );
    let blocked = Err(CityError::RaidersAtDoor);
    assert_eq!(stuck.recruit().map(|_| ()), blocked);
    assert_eq!(stuck.borrow(), blocked);
    assert_eq!(stuck.repay(), blocked);
    for verdict in sim::city::LenderVerdict::ALL {
        assert_eq!(stuck.settle_lender(verdict), blocked);
    }
    assert_eq!(stuck.restore(Room::Workshop), blocked);
    assert_eq!(stuck.employ(Profession::Engineer).map(|_| ()), blocked);
    assert_eq!(stuck.question(id), blocked);
    assert_eq!(
        stuck.license_pattern(sim::projects::Project::PlatePattern),
        blocked
    );
    assert_eq!(stuck.lease(sim::outposts::Outpost::Clinic), blocked);
    assert_eq!(stuck.research(sim::projects::Project::Signals), blocked);
    assert_eq!(
        stuck.share(Knowledge::HeatOrgan, sim::sites::PAX, Payment::Funds),
        blocked
    );
    assert_eq!(c, stuck, "a refusal changes nothing");
    assert_eq!(c.incident(HOME).unwrap().location, Location::OFFICE);
    let plan = stuck.launch(HOME).unwrap();
    assert_eq!(plan.crew, Some(raid.crew));
    let state = stuck.start_operation(plan);
    let battle = state.battle().unwrap();
    assert_eq!(battle.raid().unwrap().prize(), raid.target.prize());
    // The staff are in the building.
    assert_eq!(battle.crowd().present().len(), 3);
}

/// The Crown Circle can be flooded and overrun while the office itself is dry.
#[test]
fn nothing_loose_in_the_district_joins_a_raid() {
    let mut raids = 0;
    for seed in 1..6 {
        let mut c = established(seed);
        for _ in 0..60 {
            if c.raid_today().is_some() {
                raids += 1;
                let mut fight = c.clone();
                let plan = fight.launch(HOME).unwrap();
                assert_eq!((plan.stoker, plan.large_stoker), (None, false));
                assert_eq!(plan.conditions, Some(Default::default()));
                let state = fight.start_operation(plan);
                let battle = state.battle().unwrap();
                assert!(battle.units().all(|u| u.kind() == UnitKind::Standard));
                assert!(
                    battle.uses_cover(),
                    "raiders keep their guns in a recording"
                );
                c.stand_aside().unwrap();
            }
            // Cases go unanswered, so the districts get worse.
            let caught = c.captives().is_empty() && c.day() % 14 == 1;
            if caught {
                play(&mut c, 1);
            } else {
                c.wait().unwrap();
            }
        }
        assert!(c.conditions(HOME).spread >= sim::pressure::FLOODED);
    }
    assert!(raids > 5);
}

#[test]
fn letting_the_captive_go_calls_the_raid_off() {
    let mut c = established(1);
    while c.captives().is_empty() {
        play(&mut c, 1);
    }
    while c.raid_expected().is_none() {
        play(&mut c, 0);
    }
    c.settle_captive(c.captives()[0].id, Fate::Ransom).unwrap();
    let news = play(&mut c, 0);
    assert!(news.contains(&CityEvent::RaidCalledOff));
    assert_eq!(c.raid_expected(), None);
}

#[test]
fn a_bureau_that_keeps_nothing_is_left_alone() {
    let mut c = established(1);
    for _ in 0..30 {
        play(&mut c, 0);
        assert_eq!(c.raid_expected(), None);
    }
}

#[test]
fn holding_the_office_keeps_the_captive_and_the_next_raid_is_two_weeks_off() {
    let (mut c, raid) = raided(1);
    let came = c.day();
    let (funds, secrecy) = (c.funding(), c.secrecy());
    let news = defend(&mut c, Outcome::SquadWon, Aftermath::default());
    let over = CityEvent::RaidOver {
        target: raid.target,
        taken: false,
    };
    assert!(news.contains(&over));
    assert_eq!(c.captives().len(), 1);
    assert!(
        c.funding() - funds <= DAILY_GRANT,
        "nobody pays the Bureau to defend itself"
    );
    assert_eq!(c.secrecy(), secrecy);
    assert_eq!(c.day(), came + 1);
    while c.raid_expected().is_none() {
        play(&mut c, 0);
    }
    assert_eq!(c.day(), came + RAID_INTERVAL);
}

#[test]
fn losing_or_standing_aside_costs_the_captive() {
    let (c, _) = raided(1);
    let mut lost = c.clone();
    defend(
        &mut lost,
        Outcome::EnemyWon,
        Aftermath {
            custody: Some(Custody::Lost),
            ..Default::default()
        },
    );
    assert!(lost.captives().is_empty());
    let mut quiet = c.clone();
    quiet.stand_aside().unwrap();
    assert!(quiet.captives().is_empty());
    assert_eq!(quiet.day(), c.day(), "it takes no time");
    assert_eq!(quiet.staff().len(), 3);
    assert!(quiet.wait().is_ok());
}

#[test]
fn staff_can_be_killed_for_good_or_miss_a_few_days() {
    let (mut c, _) = raided(1);
    let [engineer, scientist, medic] = c.staff() else {
        panic!("three people work here")
    };
    let (engineer, scientist, medic) = (*engineer, *scientist, *medic);
    let news = defend(
        &mut c,
        Outcome::SquadWon,
        Aftermath {
            dead: vec![0],
            hurt: vec![1],
            ..Default::default()
        },
    );
    assert!(news.contains(&CityEvent::StaffKilled(engineer.id)));
    assert!(news.contains(&CityEvent::StaffWounded(scientist.id)));
    assert_eq!(c.staff(), [scientist, medic]);
    assert_eq!(c.fallen_staff(), [engineer]);
    assert_eq!(c.employed(Profession::Engineer), 0);
    assert_eq!(c.employed(Profession::Scientist), 0, "in bed");
    assert_eq!(c.staff_rest(scientist.id), Some(STAFF_RECOVERY_DAYS));
    let bill = c.weekly_bill();
    for _ in 0..STAFF_RECOVERY_DAYS {
        c.wait().unwrap();
    }
    assert_eq!(c.employed(Profession::Scientist), 1);
    assert_eq!(c.weekly_bill(), bill, "wounded staff are still paid");
}

#[test]
fn a_wrecked_room_closes_until_it_is_repaired_at_half_price() {
    let (mut c, _) = raided(1);
    defend(
        &mut c,
        Outcome::SquadWon,
        Aftermath {
            wrecked: vec![Room::Workshop, Room::Containment],
            ..Default::default()
        },
    );
    let status = |c: &Campaign, room| c.headquarters().status(room, c.day());
    assert_eq!(status(&c, Room::Workshop), RoomStatus::Wrecked);
    assert_eq!(status(&c, Room::Laboratory), RoomStatus::Open);
    // The cells still hold whoever is in them, so nobody has to be let go.
    assert_eq!(c.containment(), (1, CONTAINMENT_PLACES));
    while c.funding() < Room::Workshop.price() / 2 {
        c.wait().unwrap();
    }
    let funds = c.funding();
    c.restore(Room::Workshop).unwrap();
    assert_eq!(funds - c.funding(), Room::Workshop.price() / 2);
    for _ in 0..REPAIR_DAYS {
        c.wait().unwrap();
    }
    assert_eq!(status(&c, Room::Workshop), RoomStatus::Open);
}

#[test]
fn work_in_a_wrecked_room_waits_and_is_not_lost() {
    use sim::projects::Project;
    let (mut c, _) = warned(1, Project::PlatePattern.cost() + 30);
    let project = Project::ALL
        .into_iter()
        .find(|&p| {
            p.track().room().is_some() && c.project_days(p) >= 2 && c.can_research(p).is_ok()
        })
        .expect("something to work on");
    let room = project.track().room();
    let left = |c: &Campaign| match c.project(project) {
        ProjectStatus::Working(days) => days,
        other => panic!("{other:?}"),
    };
    c.research(project).unwrap();
    play(&mut c, 0);
    assert!(c.raid_today().is_some());
    let before = left(&c);
    defend(
        &mut c,
        Outcome::SquadWon,
        Aftermath {
            wrecked: room.into_iter().collect(),
            ..Default::default()
        },
    );
    assert_eq!(left(&c), before);
    c.wait().unwrap();
    assert_eq!(left(&c), before);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]

    /// However a campaign goes, a raid never blocks it for good, and never comes early.
    #[test]
    fn a_raid_can_always_be_dealt_with(seed in 1_u64..500, fight in any::<bool>()) {
        let mut c = established(seed);
        let mut last = None;
        for _ in 0..35 {
            if c.raid_today().is_some() {
                prop_assert!(c.day() > RAID_DAY);
                if let Some(day) = last.replace(c.day()) {
                    prop_assert!(c.day() - day >= RAID_INTERVAL);
                }
                if fight && c.roster().lineup(c.day()).is_some() {
                    defend(&mut c, Outcome::SquadWon, Aftermath::default());
                } else {
                    c.stand_aside().unwrap();
                }
                prop_assert_eq!(c.raid_today(), None);
            } else {
                let room = c.containment().0 < CONTAINMENT_PLACES;
                play(&mut c, u16::from(room));
            }
        }
    }
}
