//! The manifest lead works with a new hire even if no founder returns.
#![cfg(test)]
use sim::{
    battle::{
        Command,
        shift::{self, Brief, Das, Roll, Tomas},
        taps::{GATE, Identification, LAST, LIFT, Lead, Ledger, Order, Passage, bay},
    },
    city::{
        Campaign, CityError, CityEvent, FIRST_LEAD_DAY, Finding, INCIDENT_DAYS, Inspector,
        Research, Returnees, STUDY_COST, STUDY_EXPOSURE, STUDY_SPREAD,
    },
    grid::{GridPos, PartKind},
    path::find_path,
    replay::{self, SimState},
    results::mission_report,
    sites::Building,
    turn::UnitId,
};

const UNIT: UnitId = UnitId(1);

fn send(s: &mut SimState, c: Command) {
    let result = replay::apply(s, &replay::Command::Battle(c));
    assert!(result.is_ok(), "{c:?} failed with {result:?}");
}

fn await_manifest(c: &mut Campaign) {
    for _ in 0..10 {
        if let Some(lead) = c
            .incident(Building::Caisson.district())
            .and_then(|i| i.two_taps)
        {
            assert_eq!(lead, Lead::Manifest);
            assert!(c.day() >= FIRST_LEAD_DAY);
            return;
        }
        c.wait().unwrap();
    }
    panic!("missing manifest");
}

fn replacement() -> Campaign {
    let mut c = Campaign::opening(sim::city::PROTOTYPE_SEED);
    let plan = c.mission().unwrap();
    let mut s = c.start_operation(plan);
    send(&mut s, Command::Abandon { unit: UNIT });
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    assert_eq!(c.inspector_file(Inspector::Okoro), Some(Finding::MealSlip));
    c.recruit().unwrap();
    await_manifest(&mut c);
    assert_eq!(
        c.inspector_file(Inspector::Okoro),
        Some(Finding::LocalSearch)
    );
    c
}

fn walk(s: &mut SimState, x: u16) {
    walk_to(s, bay(x));
}

fn walk_to(s: &mut SimState, target: GridPos) {
    for _ in 0..100 {
        let b = s.battle().unwrap();
        let from = b.unit(UNIT).unwrap().pos();
        if from == target {
            return;
        }
        let path = find_path(s.grid(), from, target, |p| !b.grid_free(p)).unwrap();
        let cmd = Command::Move {
            unit: UNIT,
            to: path.steps[0],
        };
        let ok = b.check(s.grid(), cmd).is_ok();
        send(s, if ok { cmd } else { Command::EndTurn });
    }
    panic!("could not reach {target:?}");
}

#[test]
fn ignored_manifest_returns_and_the_log_identifies_tomas_without_a_founder() {
    let mut c = replacement();
    let district = Building::Caisson.district();
    for _ in 0..INCIDENT_DAYS {
        c.wait().unwrap();
    }
    assert!(c.incident(district).is_none_or(|i| i.two_taps.is_none()));
    await_manifest(&mut c);
    let plan = c.launch(district).unwrap();
    let mut s = c.start_operation(plan);
    let follow = Command::Passage {
        unit: UNIT,
        order: Order::Follow,
    };
    assert!(s.battle().unwrap().check(s.grid(), follow).is_err());
    assert_eq!(s.grid().get(GATE).unwrap().kind, PartKind::Wall);
    walk(&mut s, LIFT);
    assert_eq!(s.grid().get(GATE).unwrap().kind, PartKind::Floor);
    let encounter = s.battle().unwrap().two_taps().unwrap();
    assert_eq!(encounter.identified, Some(Identification::LiftLog));
    assert_eq!(encounter.passage, Passage::Walking(LIFT));
    send(&mut s, follow);
    assert!(s.battle().unwrap().check(s.grid(), follow).is_err());
    for _ in 0..40 {
        let b = s.battle().unwrap();
        if b.two_taps().unwrap().passage == Passage::Departed && b.active() == Some(UNIT) {
            break;
        }
        send(&mut s, Command::EndTurn);
    }
    let t = s.battle().unwrap().two_taps().unwrap();
    assert_eq!(t.passage, Passage::Departed);
    assert_eq!(t.ledger, Ledger::WithTomas);
    assert!(t.traced);
    send(&mut s, Command::Abandon { unit: UNIT });
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    assert_eq!(c.inspector_file(Inspector::Das), Some(Finding::Missing));
    for _ in 0..8 {
        c.wait().unwrap();
        assert!(c.incident(district).is_none_or(|i| i.two_taps.is_none()));
        assert_eq!(c.opening_file().unwrap().encounter, Some(t));
    }
}

#[test]
fn holding_the_last_lift_recovers_the_stolen_ledger_without_tracing_or_winning() {
    let mut c = replacement();
    let plan = c.launch(Building::Caisson.district()).unwrap();
    let mut s = c.start_operation(plan);
    walk(&mut s, LIFT);
    walk(&mut s, LAST);
    let hold = Command::Passage {
        unit: UNIT,
        order: Order::Hold,
    };
    assert!(s.battle().unwrap().check(s.grid(), hold).is_err());
    for _ in 0..40 {
        let b = s.battle().unwrap();
        if b.check(s.grid(), hold).is_ok() {
            break;
        }
        send(&mut s, Command::EndTurn);
    }
    assert_eq!(
        s.battle().unwrap().two_taps().unwrap().ledger,
        Ledger::WithTomas
    );
    send(&mut s, hold);
    let b = s.battle().unwrap();
    let t = b.two_taps().unwrap();
    assert_eq!(t.passage, Passage::Custody);
    assert_eq!(t.ledger, Ledger::Secured);
    assert!(!t.traced);
    assert_eq!(b.outcome(), None);
    assert!(!b.primary_complete());
    send(&mut s, Command::Abandon { unit: UNIT });
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    assert_eq!(
        c.inspector_file(Inspector::Das),
        Some(Finding::LowerRegister)
    );
    assert_eq!(
        c.inspector_file(Inspector::Okoro),
        Some(Finding::LocalSearch)
    );
    assert_eq!(c.opening_file().unwrap().encounter, Some(t));
}

#[test]
fn leaving_before_contact_preserves_the_lead_and_refuses_a_mismatched_report() {
    let mut c = replacement();
    let district = Building::Caisson.district();
    let plan = c.launch(district).unwrap();
    let mut s = c.start_operation(plan);
    // Withdraw west without visiting the lift.
    for x in [1, 0] {
        send(
            &mut s,
            Command::Move {
                unit: UNIT,
                to: sim::grid::GridPos { x, y: 4, z: 0 },
            },
        );
    }
    send(&mut s, Command::Extract { unit: UNIT });
    let report = mission_report(&s, plan.context);
    let mut wrong = report.clone();
    wrong.field.as_mut().unwrap().taps.as_mut().unwrap().lead = Lead::Okoro;
    let before = c.clone();
    assert!(c.debrief(&wrong).is_err());
    assert_eq!(c, before);
    c.debrief(&report).unwrap();
    assert_eq!(
        c.opening_file().unwrap().encounter.unwrap().passage,
        Passage::Waiting
    );
    await_manifest(&mut c);
    let plan = c.launch(district).unwrap();
    assert_eq!(
        c.start_operation(plan)
            .battle()
            .unwrap()
            .two_taps()
            .unwrap()
            .identified,
        None
    );
}

fn await_shift(c: &mut Campaign) {
    for _ in 0..12 {
        if c.incident(Building::Caisson.district())
            .is_some_and(|i| i.third_shift.is_some())
        {
            return;
        }
        c.wait().unwrap();
    }
    panic!("missing B42 call");
}

fn until_round(s: &mut SimState, round: u32) {
    for _ in 0..100 {
        let b = s.battle().unwrap();
        if b.round_number() >= round && b.active() == Some(UNIT) {
            return;
        }
        send(s, Command::EndTurn);
    }
    panic!("round {round} never started");
}

#[test]
fn emergency_reaches_das_without_a_sighting_and_keeps_the_first_encounter() {
    let mut c = replacement();
    let district = Building::Caisson.district();
    await_shift(&mut c);
    assert!(c.day() >= 8);
    for _ in 0..INCIDENT_DAYS {
        c.wait().unwrap();
    }
    assert!(c.incident(district).is_none_or(|i| i.third_shift.is_none()));
    await_shift(&mut c);
    let plan = c.launch(district).unwrap();
    let mut s = c.start_operation(plan);
    let b = s.battle().unwrap();
    let initial = b.third_shift().unwrap();
    assert_eq!(initial.brief.tomas(), Tomas::Unseen);
    assert!(!b.objective().markers(b).contains(&shift::POST));
    for p in [shift::GATE, shift::ENTRY] {
        assert_eq!(s.grid().get(p).unwrap().kind, PartKind::Wall);
    }
    let adjacent = GridPos {
        x: 14,
        ..shift::POST
    };
    assert!(
        find_path(s.grid(), b.unit(UNIT).unwrap().pos(), adjacent, |p| !b
            .grid_free(p))
        .is_some()
    );
    walk_to(&mut s, shift::DESK);
    until_round(&mut s, 8);
    let b = s.battle().unwrap();
    assert!(b.objective().markers(b).contains(&shift::POST));
    assert!(b.third_shift().unwrap().read);
    assert_eq!(b.third_shift().unwrap().roll, Roll::AtClock);
    assert_eq!(s.grid().get(shift::GATE).unwrap().kind, PartKind::Wall);
    send(&mut s, Command::Abandon { unit: UNIT });
    let report = mission_report(&s, plan.context);
    let mut wrong = report.clone();
    wrong
        .field
        .as_mut()
        .unwrap()
        .shift
        .as_mut()
        .unwrap()
        .shift
        .brief = Brief::PURSUIT;
    let before = c.clone();
    assert!(c.debrief(&wrong).is_err());
    assert_eq!(c, before);
    c.debrief(&report).unwrap();
    assert_eq!(c.opening_file().unwrap().below.unwrap().das, Das::Missing);
    assert_eq!(c.inspector_file(Inspector::Das), Some(Finding::Missing));
    await_manifest(&mut c);
    for _ in 0..8 {
        c.wait().unwrap();
        assert!(c.incident(district).is_none_or(|i| i.third_shift.is_none()));
    }
}

#[test]
fn free_tomas_opens_the_gate_then_takes_only_an_unsecured_roll() {
    let mut c = replacement();
    let district = Building::Caisson.district();
    let plan = c.launch(district).unwrap();
    let mut s = c.start_operation(plan);
    walk(&mut s, LIFT);
    send(
        &mut s,
        Command::Passage {
            unit: UNIT,
            order: Order::Follow,
        },
    );
    walk_to(&mut s, GridPos { x: 0, y: 4, z: 0 });
    let extract = Command::Extract { unit: UNIT };
    if s.battle().unwrap().check(s.grid(), extract).is_err() {
        let next = s.battle().unwrap().round_number() + 1;
        until_round(&mut s, next);
    }
    send(&mut s, extract);
    let day = c.day();
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    await_shift(&mut c);
    assert!(c.day() >= day + 2);
    let plan = c.launch(district).unwrap();
    let mut s = c.start_operation(plan);
    let brief = s.battle().unwrap().third_shift().unwrap().brief;
    assert_eq!(brief.tomas(), Tomas::Free);
    assert!(brief.traced() && !brief.ledger());
    assert_eq!(s.grid().get(shift::ENTRY).unwrap().kind, PartKind::Floor);
    let mut early = c.start_operation(plan);
    walk_to(&mut early, shift::CLOCK);
    until_round(&mut early, 8);
    assert_eq!(
        early.battle().unwrap().third_shift().unwrap().roll,
        Roll::Bureau
    );
    until_round(&mut s, 3);
    assert_eq!(s.grid().get(shift::GATE).unwrap().kind, PartKind::Wall);
    until_round(&mut s, 4);
    assert_eq!(s.grid().get(shift::GATE).unwrap().kind, PartKind::Floor);
    until_round(&mut s, 7);
    let at_clock = s.battle().unwrap().third_shift().unwrap();
    assert_eq!(at_clock.gallery(7), Some(LAST));
    assert_eq!(at_clock.roll, Roll::AtClock);
    until_round(&mut s, 8);
    let taken = s.battle().unwrap().third_shift().unwrap();
    assert_eq!(taken.gallery(8), None);
    assert_eq!(taken.roll, Roll::Tomas);
    assert!(!taken.read);
    walk_to(&mut s, shift::DESK);
    let copy = s.battle().unwrap().third_shift().unwrap();
    assert!(copy.read);
    assert_eq!(copy.roll, Roll::Tomas);
    send(&mut s, Command::Abandon { unit: UNIT });
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    check_report(&mut c, Returnees::Porter);
    let case = c.opening_file().unwrap().below.unwrap();
    assert_eq!(case.shift.roll, Roll::Tomas);
    assert!(case.shift.read);
}

#[test]
fn das_stays_safe_when_the_last_agent_is_lost_without_reading_the_clock() {
    let mut c = replacement();
    await_shift(&mut c);
    let plan = c.launch(Building::Caisson.district()).unwrap();
    let mut s = c.start_operation(plan);
    // Use the southern route, leaving both stations and the gate alone.
    walk_to(&mut s, GridPos { x: 1, y: 9, z: 0 });
    walk_to(
        &mut s,
        GridPos {
            x: 14,
            ..shift::POST
        },
    );
    let call = Command::Evacuate {
        unit: UNIT,
        civilian: sim::objectives::STAFF,
    };
    if s.battle().unwrap().check(s.grid(), call).is_err() {
        let next = s.battle().unwrap().round_number() + 1;
        until_round(&mut s, next);
    }
    send(&mut s, call);
    for _ in 0..50 {
        let b = s.battle().unwrap();
        if b.primary_complete() && b.active() == Some(UNIT) {
            break;
        }
        send(&mut s, Command::EndTurn);
    }
    send(&mut s, Command::Abandon { unit: UNIT });
    let report = mission_report(&s, plan.context);
    assert_eq!(report.outcome, Some(sim::battle::Outcome::EnemyWon));
    c.debrief(&report).unwrap();
    let r = c.opening_file().unwrap().below.unwrap();
    assert!(!r.shift.read);
    assert_eq!(r.shift.roll, Roll::AtClock);
    assert_eq!(c.inspector_file(Inspector::Das), Some(Finding::Safe));
    check_report(&mut c, Returnees::Das);
}

fn check_report(c: &mut Campaign, account: Returnees) {
    let file = c.opening_file();
    let filed = c.day();
    for _ in 0..2 {
        assert!(!c.wait().unwrap().contains(&CityEvent::ReturneesObserved));
        assert_eq!(c.returnees(), None);
    }
    assert!(c.wait().unwrap().contains(&CityEvent::ReturneesObserved));
    assert_eq!(c.day(), filed + 3);
    assert_eq!(c.returnees(), Some(account));
    assert!(!c.wait().unwrap().contains(&CityEvent::ReturneesObserved));
    assert_eq!(c.opening_file(), file);
}

#[test]
fn a_separate_incident_opens_one_assessment_without_evidence_or_rescues() {
    use sim::headquarters::Room;
    let mut c = replacement();
    let district = Building::Caisson.district();
    await_shift(&mut c);
    assert_eq!(c.assess_exposure(), Err(CityError::NoSample));
    let plan = c.launch(district).unwrap();
    let mut s = c.start_operation(plan);
    send(&mut s, Command::Abandon { unit: UNIT });
    c.debrief(&mission_report(&s, plan.context)).unwrap();
    let file = c.opening_file();
    assert!(!file.unwrap().below.unwrap().shift.read);
    check_report(&mut c, Returnees::Porter);
    assert_eq!(c.assessment(), Research::Recovered(district));
    let before = c.clone();
    assert_eq!(c.assess_exposure(), Err(CityError::LabClosed));
    assert_eq!(c, before);
    for room in [Room::Quarters, Room::Laboratory] {
        while c.funding() < room.price() {
            let before = c.funding();
            c.wait().unwrap();
            assert!(c.funding() > before);
        }
        c.restore(room).unwrap();
        for _ in 0..room.days() {
            c.wait().unwrap();
        }
    }
    while c.funding() < STUDY_COST {
        let before = c.clone();
        assert_eq!(c.assess_exposure(), Err(CityError::InsufficientFunds));
        assert_eq!(c, before);
        c.wait().unwrap();
        assert!(c.funding() > before.funding());
    }
    let before = c.clone();
    c.assess_exposure().unwrap();
    assert_eq!(c.funding(), before.funding() - STUDY_COST);
    assert_eq!(
        c.conditions(district).spread,
        (before.conditions(district).spread + STUDY_SPREAD).min(100)
    );
    assert_eq!(c.researcher_exposure(), STUDY_EXPOSURE);
    let ordered = c.clone();
    assert_eq!(c.assess_exposure(), Err(CityError::NoSample));
    assert_eq!(c, ordered);
    let events = c.wait().unwrap();
    assert!(events.contains(&CityEvent::BaselineFiled));
    assert_eq!(c.assessment(), Research::Complete(district));
    assert_eq!(c.returnees(), Some(Returnees::Porter));
    assert_eq!(c.inspector_file(Inspector::Das), Some(Finding::Missing));
    assert_eq!(
        c.inspector_file(Inspector::Okoro),
        Some(Finding::LocalSearch)
    );
    assert_eq!(c.opening_file(), file);
    assert_eq!(c.assess_exposure(), Err(CityError::NoSample));
    assert!(!c.wait().unwrap().contains(&CityEvent::BaselineFiled));
}

#[test]
fn shift_recordings_keep_all_seven_combinations_of_prior_leads() {
    for code in 0..=6 {
        let brief = Brief::decode(code).unwrap();
        assert_eq!(brief.code(), code);
        assert_eq!(brief.traced(), matches!(code, 2 | 4 | 6));
        assert_eq!(brief.ledger(), code >= 3);
        assert_eq!(brief.tomas() == Tomas::InCustody, code >= 5);
    }
    assert_eq!(Brief::decode(7), None);
}
