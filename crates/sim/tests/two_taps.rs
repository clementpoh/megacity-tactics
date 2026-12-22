//! The manifest lead works with a new hire even if no founder returns.
#![cfg(test)]
use sim::{
    battle::{
        Command,
        taps::{GATE, Identification, LAST, LIFT, Lead, Ledger, Order, Passage, bay},
    },
    city::{Campaign, FIRST_LEAD_DAY, Finding, INCIDENT_DAYS, Inspector},
    grid::PartKind,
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
    for _ in 0..50 {
        let b = s.battle().unwrap();
        let from = b.unit(UNIT).unwrap().pos();
        if from == bay(x) {
            return;
        }
        let path = find_path(s.grid(), from, bay(x), |p| !b.grid_free(p)).unwrap();
        let cmd = Command::Move {
            unit: UNIT,
            to: path.steps[0],
        };
        let ok = b.check(s.grid(), cmd).is_ok();
        send(s, if ok { cmd } else { Command::EndTurn });
    }
    panic!("could not reach bay {x}");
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
