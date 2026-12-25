//! Orchard Row uses the ordinary movement, fog and interaction rules.
use sim::{
    battle::{Command, Side},
    civilians::CivilianId,
    fog::{sees, squad_view},
    grid::{Fixture, GridPos},
    orchard::{EXITS, LIFT, Party, STAIRS, VENT, mission},
    path::{find_path, stairs_link},
    replay::{self, SimState},
    turn::UnitId,
};

fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

#[test]
fn both_stairs_reach_the_service_exit_on_dry_ground_without_the_lift() {
    let six = mission(Party::Six);
    assert_eq!(six.battle().unwrap().living(Side::Squad), 6);
    let state = mission(Party::Four);
    let grid = state.grid();
    let b = state.battle().unwrap();
    assert_eq!(b.living(Side::Squad), 4);
    assert_eq!(b.crowd().present().len(), 9);
    assert_eq!(b.objective().markers(b), grid.exits());
    assert_eq!(grid.exits(), EXITS);
    assert_eq!(grid.fixture(VENT), Some(Fixture::Vent));
    assert_eq!(grid.fixture(LIFT), Some(Fixture::Lift));
    let mut links = Vec::new();
    for (p, _) in grid.iter().filter(|(p, _)| p.z == 0) {
        if stairs_link(grid, p, GridPos { z: 1, ..p }) {
            links.push(p);
        }
    }
    assert_eq!(links, STAIRS);
    for stair in STAIRS {
        let closed = |p: GridPos| {
            grid.permanent_pool(p)
                || GridPos { z: 1, ..p } == LIFT
                || (STAIRS.contains(&p) && p != stair)
        };
        for exit in &EXITS[..2] {
            let path = find_path(grid, *exit, EXITS[2], closed).unwrap();
            assert!(path.steps.contains(&stair));
        }
    }
    for c in b.crowd().present() {
        assert!(
            EXITS[..2]
                .iter()
                .all(|exit| find_path(grid, c.pos(), *exit, |p| p.z != 1).is_some())
        );
    }
}

fn send(s: &mut SimState, c: Command) {
    let result = replay::apply(s, &replay::Command::Battle(c));
    assert!(result.is_ok(), "{c:?} failed with {result:?}");
}

fn next_round(s: &mut SimState) {
    let round = s.battle().map(sim::battle::Battle::round_number);
    for _ in 0..12 {
        send(s, Command::EndTurn);
        if s.battle().map(sim::battle::Battle::round_number) != round {
            return;
        }
    }
    assert_ne!(s.battle().map(sim::battle::Battle::round_number), round);
}

#[test]
fn steam_delays_the_sighting_and_can_be_renewed_after_riding_the_lift() {
    let mut s = mission(Party::Four);
    let b = s.battle().unwrap();
    let queue = b.crowd().get(CivilianId(1)).unwrap().pos();
    let silt = b.unit(UnitId(13)).unwrap().pos();
    assert_eq!(b.crowd().witnesses().count(), 0);
    assert!(!squad_view(s.grid(), b).contains(&silt));
    assert!(!sees(s.grid(), queue, silt));
    let unit = UnitId(1);
    for to in [at(5, 3, 1), at(6, 4, 1), at(7, 5, 1)] {
        send(&mut s, Command::Move { unit, to });
    }
    next_round(&mut s);
    send(&mut s, Command::Interact { unit, at: LIFT });
    assert_eq!(
        s.battle().unwrap().unit(unit).unwrap().pos(),
        GridPos { z: 0, ..LIFT }
    );
    send(
        &mut s,
        Command::Move {
            unit,
            to: at(9, 6, 0),
        },
    );
    next_round(&mut s);
    assert!(sees(s.grid(), queue, silt));
    assert!(
        s.battle()
            .unwrap()
            .crowd()
            .witnesses()
            .any(|c| c.id() == CivilianId(1))
    );
    for to in [at(10, 7, 0), at(11, 8, 0), at(11, 9, 0)] {
        send(&mut s, Command::Move { unit, to });
    }
    send(&mut s, Command::Interact { unit, at: VENT });
    assert!(!sees(s.grid(), queue, silt));
}

#[test]
fn clearing_the_queue_before_the_steam_lifts_prevents_a_turn() {
    // Six agents fill the aisle, so the commuter walks out of sight of the pool.
    // `early_evacuation_counts_but_cannot_skip_contact` clears the queue with four.
    let mut s = mission(Party::Six);
    let unit = UnitId(1);
    let civilian = CivilianId(1);
    for x in 5..=7 {
        send(
            &mut s,
            Command::Move {
                unit,
                to: at(x, 3, 1),
            },
        );
    }
    send(&mut s, Command::Evacuate { unit, civilian });
    for _ in 0..3 {
        next_round(&mut s);
    }
    let b = s.battle().unwrap();
    assert!(
        !b.crowd().witnesses().any(|c| c.id() == civilian),
        "{:?}",
        b.crowd().get(civilian)
    );
    assert_eq!(b.living(Side::Enemy), 1);
}

#[test]
fn the_lift_takes_nobody_and_all_four_can_come_home() {
    use sim::{battle::withdrawal::Fate, city::Campaign, results::mission_report};
    let mut city = Campaign::opening(sim::city::PROTOTYPE_SEED);
    let plan = city.mission().unwrap();
    let names = |c: &Campaign| -> Vec<_> {
        let members = c.roster().members().iter();
        members.map(|m| m.soldier.id.given_name()).collect()
    };
    let four = ["Sera", "Tomas", "Imani", "Vale"];
    assert_eq!(names(&city), four);
    let state = city.start_operation(plan);
    let b = state.battle().unwrap();
    assert_eq!(b.living(Side::Squad), 4);
    assert!(b.objective().searching());
    // Tomas called the lift and is beside it, on open floor.
    assert_eq!(b.unit(UnitId(2)).unwrap().pos(), at(6, 5, 1));
    let mut away = state.clone();
    send(&mut away, Command::Abandon { unit: UnitId(1) });
    let mut report = mission_report(&away, plan.context);
    for (i, (_, fate)) in report.field.as_mut().unwrap().agents.iter_mut().enumerate() {
        *fate = Fate::Extracted;
        let before = report.soldiers[i].before();
        report.soldiers[i] = sim::soldiers::Service::returned(before, 0, false);
    }
    city.debrief(&report).unwrap();
    assert_eq!(names(&city), four);
    assert!(city.roster().missing().is_empty());
    assert!(
        city.service_entries()
            .all(|e| e.event != sim::city::ServiceEvent::MissingAtLift)
    );
}

#[test]
fn a_campaign_from_before_the_change_still_loses_tomas() {
    use sim::{city::Campaign, soldiers::TOMAS};
    let city = Campaign::opening_without_tomas(sim::city::PROTOTYPE_SEED);
    assert_eq!(city.changed(), sim::city::Changed::Tomas);
    assert_eq!(city.roster().members().len(), 5);
    assert!(
        city.history(TOMAS)
            .any(|e| e.event == sim::city::ServiceEvent::MissingAtLift)
    );
    // Ren and Cass came along, so the first applicant is an ordinary one.
    let applicant = city.roster().candidate(1).unwrap();
    assert_eq!(applicant.id.founder(), None);
    let state = city.start_operation(city.mission().unwrap());
    let b = state.battle().unwrap();
    assert_eq!(b.living(Side::Squad), 5);
    assert!(b.unit(UnitId(2)).is_none());
}

#[test]
fn ren_and_cass_are_the_first_two_hires_then_ordinary_applicants() {
    use sim::{
        city::{Campaign, CityError},
        results::mission_report,
        soldiers::{CASS, RECRUIT_COST, REN},
    };
    let mut city = Campaign::opening(sim::city::PROTOTYPE_SEED);
    let plan = city.mission().unwrap();
    let mut state = city.start_operation(plan);
    send(&mut state, Command::Abandon { unit: UnitId(1) });
    city.debrief(&mission_report(&state, plan.context)).unwrap();
    let mut hired = Vec::new();
    for expected in [Some(REN), Some(CASS), None, None] {
        while city.funding() < RECRUIT_COST {
            city.wait().unwrap();
        }
        let funds = city.funding();
        let offer = city.roster().candidate(city.day()).unwrap();
        if let Some(id) = expected {
            assert_eq!(offer.id, id);
        } else {
            assert_eq!(offer.id.founder(), None);
        }
        let free = city.aid_available();
        assert_eq!(city.recruit(), Ok(offer));
        assert_eq!(funds - city.funding(), if free { 0 } else { RECRUIT_COST });
        assert!(!hired.contains(&offer.id));
        hired.push(offer.id);
    }
    // The limit is the ordinary one, whoever is next in line.
    let full = Campaign::opening(sim::city::PROTOTYPE_SEED);
    assert_eq!(full.roster().members().len(), 4);
    while city.roster().members().len() < sim::soldiers::ROSTER_LIMIT {
        while city.funding() < RECRUIT_COST {
            city.wait().unwrap();
        }
        city.recruit().unwrap();
    }
    assert_eq!(city.recruit(), Err(CityError::RosterFull));
}

#[test]
fn six_arrivals_keep_both_stairs_and_the_other_five_badges() {
    let state = sim::orchard::search(Party::Six);
    let b = state.battle().unwrap();
    assert_eq!(b.living(Side::Squad), 5);
    for i in [1, 3, 4, 5, 6] {
        assert!(b.unit(UnitId(i)).is_some());
    }
    assert!(b.unit(UnitId(2)).is_none());
    assert_eq!(b.unit(UnitId(1)).unwrap().pos(), at(7, 5, 1));
    assert_eq!(b.crowd().witnesses().count(), 0);
    assert_eq!(b.living(Side::Enemy), 1);
    assert!(b.objective().searching());
    assert_eq!(
        b.objective().markers(b),
        STAIRS.map(|p| GridPos { z: 1, ..p })
    );
    for z in 0..2 {
        assert_eq!(state.grid().fixture(GridPos { z, ..LIFT }), None);
    }
    for p in STAIRS {
        assert!(stairs_link(state.grid(), p, GridPos { z: 1, ..p }));
    }
    assert!(
        b.check(
            state.grid(),
            Command::Interact {
                unit: UnitId(1),
                at: LIFT
            }
        )
        .is_err()
    );
}

fn wait_for(s: &mut SimState, id: u16) {
    while s.battle().is_some_and(|b| b.active() != Some(UnitId(id))) {
        send(s, Command::EndTurn);
    }
}

fn steps(s: &mut SimState, id: u16, route: &[GridPos]) {
    for &to in route {
        send(
            s,
            Command::Move {
                unit: UnitId(id),
                to,
            },
        );
    }
}

#[test]
fn the_duty_desk_is_optional_and_the_first_sighting_sticks() {
    let mut s = sim::orchard::search(Party::Four);
    wait_for(&mut s, 3);
    steps(&mut s, 3, &[at(2, 6, 1), at(1, 7, 1)]);
    send(&mut s, Command::EndTurn);
    send(
        &mut s,
        Command::Turn {
            unit: UnitId(4),
            facing: sim::fog::Facing::North,
        },
    );
    next_round(&mut s);
    wait_for(&mut s, 3);
    steps(&mut s, 3, &[STAIRS[0], at(2, 7, 0)]);
    let b = s.battle().unwrap();
    assert!(b.objective().search().unwrap().radio);
    assert!(b.objective().searching());
    assert_eq!(b.objective().markers(b), [at(10, 9, 0)]);
    next_round(&mut s);
    wait_for(&mut s, 3);
    steps(
        &mut s,
        3,
        &[at(3, 7, 0), at(4, 7, 0), at(5, 7, 0), at(6, 7, 0)],
    );
    let b = s.battle().unwrap();
    assert!(squad_view(s.grid(), b).contains(&b.unit(UnitId(13)).unwrap().pos()));
    assert!(!b.objective().searching());
    assert_eq!(b.objective().markers(b), EXITS);
    send(
        &mut s,
        Command::Turn {
            unit: UnitId(3),
            facing: sim::fog::Facing::West,
        },
    );
    let b = s.battle().unwrap();
    assert!(!squad_view(s.grid(), b).contains(&b.unit(UnitId(13)).unwrap().pos()));
    assert!(b.objective().search().unwrap().contact);
    assert!(b.outcome().is_none());
}

#[test]
fn early_evacuation_counts_but_cannot_skip_contact() {
    use sim::objectives::Objective;
    let mut s = sim::orchard::search(Party::Four).with_extraction(None);
    steps(&mut s, 1, &[at(6, 4, 1), at(7, 3, 1)]);
    send(
        &mut s,
        Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(1),
        },
    );
    next_round(&mut s);
    send(
        &mut s,
        Command::Turn {
            unit: UnitId(1),
            facing: sim::fog::Facing::North,
        },
    );
    send(&mut s, Command::EndTurn);
    for (id, route, person) in [
        (3, [at(4, 5, 1), at(4, 4, 1)], 4),
        (4, [at(3, 3, 1), at(3, 2, 1)], 21),
    ] {
        wait_for(&mut s, id);
        steps(&mut s, id, &route);
        send(
            &mut s,
            Command::Evacuate {
                unit: UnitId(id),
                civilian: CivilianId(person),
            },
        );
        if id == 3 {
            send(
                &mut s,
                Command::Turn {
                    unit: UnitId(id),
                    facing: sim::fog::Facing::North,
                },
            );
        }
        send(&mut s, Command::EndTurn);
    }
    for _ in 0..10 {
        if Objective::evacuated(s.battle().unwrap()) >= 3 {
            break;
        }
        next_round(&mut s);
    }
    let b = s.battle().unwrap();
    assert!(Objective::evacuated(b) >= 3);
    assert!(b.objective().searching());
    assert_eq!(b.outcome(), None);
    // The Silt is still down there, whoever else has turned.
    assert!(b.unit(UnitId(13)).is_some());
    steps(&mut s, 1, &[at(8, 3, 1)]);

    let b = s.battle().unwrap();
    assert!(b.primary_complete());
    assert_eq!(b.outcome(), None);
    assert_eq!(b.living(Side::Squad), 4);
    assert!(!b.objective().search().unwrap().radio);
}

#[test]
fn opening_records_radio_and_a_wipe_leaves_the_inspector_call_open() {
    use sim::{
        city::{Campaign, CityError, Disposition},
        results::mission_report,
        sites::Building,
        soldiers::TOMAS,
    };
    let mut city = Campaign::opening(sim::city::PROTOTYPE_SEED);
    let plan = city.mission().unwrap();
    assert!(
        city.districts()
            .iter()
            .all(|d| city.incident(d.id).is_none())
    );
    let mut state = city.start_operation(plan);
    wait_for(&mut state, 3);
    steps(&mut state, 3, &[at(2, 6, 1), at(1, 7, 1)]);
    next_round(&mut state);
    wait_for(&mut state, 3);
    steps(&mut state, 3, &[STAIRS[0], at(2, 7, 0)]);
    send(&mut state, Command::Abandon { unit: UnitId(3) });
    let report = mission_report(&state, plan.context);
    let mut wrong = report.clone();
    wrong.field.as_mut().unwrap().agents[1].0 = UnitId(5);
    let before = city.clone();
    assert_eq!(city.debrief(&wrong), Err(CityError::WrongSquad));
    assert_eq!(city, before);
    city.debrief(&report).unwrap();
    assert_eq!(city.debrief(&report), Err(CityError::NoMission));
    let file = city.opening_file().unwrap();
    assert!(file.search.radio);
    assert!(!file.search.contact);
    assert_eq!(city.day(), 1);
    assert!(city.roster().members().is_empty());
    assert_eq!(city.roster().missing().len(), 4);
    // Tomas went missing like anyone else here, and can be found like anyone else.
    assert!(city.roster().missing().iter().any(|(s, _)| s.id == TOMAS));
    assert_eq!(city.memorial().count(), 0);
    let mut ignored = city.clone();
    for _ in 0..sim::city::INCIDENT_DAYS {
        ignored.wait().unwrap();
    }
    assert_eq!(
        ignored.inspector_disposition(),
        Some(Disposition::HandledLocally)
    );
    let recruit = city.recruit().unwrap();
    assert_eq!(recruit.id, sim::soldiers::REN);
    let rescue = city.launch(Building::Caisson.district()).unwrap();
    assert_eq!(rescue.contact.unwrap().agent, TOMAS);
    assert_eq!(rescue.lineup.unwrap().at(UnitId(1)).unwrap(), recruit);
    let mut state = city.start_operation(rescue);
    send(&mut state, Command::Abandon { unit: UnitId(1) });
    city.debrief(&mission_report(&state, rescue.context))
        .unwrap();
    assert_eq!(city.inspector_disposition(), Some(Disposition::Unconfirmed));
    assert_eq!(city.day(), 2);
}

#[test]
fn opening_settles_injury_death_and_disclosure_before_the_first_day() {
    use sim::{
        battle::withdrawal::Fate,
        city::{Campaign, CityEvent, START_FUNDING},
        results::{Disclosure, mission_report},
        soldiers::{RECOVERY_DAYS, Service},
    };
    let before = Campaign::opening(sim::city::PROTOTYPE_SEED);
    let plan = before.mission().unwrap();
    let mut state = before.start_operation(plan);
    send(&mut state, Command::Abandon { unit: UnitId(1) });
    // Mix outcomes at the report boundary. The actual search has no forced injuries.
    let mut report = mission_report(&state, plan.context);
    let agents = &mut report.field.as_mut().unwrap().agents;
    agents[0].1 = Fate::Dead;
    for (i, (_, fate)) in agents.iter_mut().enumerate().skip(1) {
        let before = report.soldiers[i].before();
        report.soldiers[i] = Service::returned(before, 2, i == 1);
        *fate = Fate::Extracted;
    }
    report.cover_up_cost = 12;
    for policy in [
        Disclosure::Suppress,
        Disclosure::Selective,
        Disclosure::Publish,
    ] {
        let mut city = before.clone();
        let bill = report.settlement(policy);
        let events = city.debrief_with(&report, policy).unwrap();
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, CityEvent::GrantPaid { .. }))
        );
        assert_eq!(
            city.funding(),
            START_FUNDING - bill.cover_up_paid - bill.compensation
        );
        assert_eq!(city.heat(plan.district), bill.heat_added);
        assert_eq!(city.opening_file().unwrap().disclosure, policy);
        assert_eq!(city.day(), 1);
        assert_eq!(city.memorial().next().unwrap().agent.given_name(), "Sera");
        let roster = city.roster();
        assert_eq!(roster.losses(), 1);
        assert_eq!(roster.members().len(), 3);
        let patient = roster.members()[0];
        assert_eq!(patient.soldier.id.given_name(), "Tomas");
        assert_eq!(patient.ready_day, 1 + RECOVERY_DAYS);
        assert_eq!(roster.lineup(1).unwrap().members().count(), 2);
        assert_eq!(
            roster.lineup(1 + RECOVERY_DAYS).unwrap().members().count(),
            3
        );
    }
}

#[test]
fn the_opening_is_authored_and_the_seed_varies_what_follows() {
    use sim::{
        city::Campaign,
        results::{Disclosure, mission_report},
    };
    let after = |seed| {
        let mut city = Campaign::opening(seed);
        let plan = city.mission().unwrap();
        let mut state = city.start_operation(plan);
        let start = sim::replay::state_hash(&state);
        send(&mut state, Command::Abandon { unit: UnitId(1) });
        city.debrief_with(&mission_report(&state, plan.context), Disclosure::Suppress)
            .unwrap();
        for _ in 0..4 {
            city.wait().unwrap();
        }
        let calls: Vec<_> = city
            .districts()
            .iter()
            .map(|d| city.incident(d.id))
            .collect();
        (start, calls)
    };
    let (first, second) = (after(7), after(u64::MAX));
    assert_eq!(first.0, second.0);
    assert_ne!(first.1, second.1);
    assert_eq!(after(7), first);
}

#[test]
fn the_dead_lift_is_solid_on_both_floors() {
    use sim::{los, path};
    let shaft = [LIFT, GridPos { z: 0, ..LIFT }];
    let state = sim::orchard::search(Party::Four);
    let grid = state.grid();
    let unit = UnitId(1);
    // Sera starts on the landing, right beside the west shutter.
    assert_eq!(
        state.battle().unwrap().unit(unit).unwrap().pos(),
        at(7, 5, 1)
    );
    assert!(
        state
            .battle()
            .unwrap()
            .check(grid, Command::Move { unit, to: LIFT })
            .is_err()
    );
    for p in shaft {
        assert!(!path::is_standable(grid, p), "{p:?}");
        let (west, east) = (GridPos { x: 7, ..p }, GridPos { x: 9, ..p });
        assert_eq!(los::trace(grid, west, east), Err(los::Obstruction::Wall(p)));
    }
    // The pool stays in view over the open edge, but never through the lift.
    let pool = at(10, 9, 0);
    assert_eq!(
        los::trace(grid, at(7, 3, 1), pool),
        Err(los::Obstruction::Wall(LIFT))
    );
    // The working lift is an open platform on the same cells.
    let working = mission(Party::Four);
    assert!(shaft.iter().all(|&p| path::is_standable(working.grid(), p)));
    // Recordings made before the shutters were solid keep their open cells.
    let old = sim::orchard::unguarded_search();
    assert!(shaft.iter().all(|&p| path::is_standable(old.grid(), p)));
}

#[test]
fn the_first_mission_uses_the_same_crowd_rules_as_later_ones() {
    for state in [
        sim::orchard::mission(Party::Four),
        sim::orchard::campaign_search(Party::Four),
        sim::orchard::campaign_search(Party::Six),
    ] {
        let battle = state.battle().unwrap();
        assert!(state.persistent_exits());
        assert!(battle.uses_cover());
        assert!(battle.counts_unrest());
    }
}
