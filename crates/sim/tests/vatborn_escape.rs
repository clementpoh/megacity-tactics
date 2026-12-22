//! Exercise the dispatched isolation wing, including extraction and replay.
#[path = "../examples/campaign_balance/orders.rs"]
mod orders;
use sim::{
    battle::{Outcome, UnitKind, VATBORN_HP, VATBORN_VALUE},
    city::{Campaign, CityError, CityEvent, ESCAPE_DAY, Research, STUDY_COST, SpecimenChoice},
    headquarters::Room,
    objectives::Task,
    prototype_map::BIOTECH_HOUSE,
    results::Disclosure,
    sites::Location,
};

fn pending() -> Option<Campaign> {
    let (mut c, _) = Campaign::prototype();
    let d = Location::ISOLATION_WING.building().district();
    for _ in 0..8 {
        if c.incident(d).is_some_and(|i| i.vatborn_escape) {
            return Some(c);
        }
        c.wait().ok()?;
    }
    None
}

#[test]
fn escape_uses_one_regular_case_and_expires_without_a_body() {
    let d = Location::ISOLATION_WING.building().district();
    let mut c = pending().expect("no breach");
    assert!(c.day() >= ESCAPE_DAY);
    let case = c.incident(d).unwrap();
    assert_eq!(case.location, Location::ISOLATION_WING);
    assert_eq!(case.task, Task::Combat);
    assert_eq!(case.days_left, sim::city::INCIDENT_DAYS);
    assert!(case.contact.is_none());
    assert!(c.stoker_intel(d).is_none());
    for _ in 0..case.days_left {
        c.wait().unwrap();
    }
    for _ in 0..15 {
        assert!(!c.incident(d).is_some_and(|i| i.vatborn_escape));
        c.wait().unwrap();
    }
    assert_eq!(c.vatborn_research(), Research::Missing);
    assert_eq!(c.study_vatborn(), Err(CityError::NoSample));
}

#[test]
fn cleared_wing_offers_exactly_one_body_and_the_lab_can_file_u3() {
    let d = Location::ISOLATION_WING.building().district();
    let mut c = pending().expect("no breach");
    let plan = c.launch(d).unwrap();
    assert!(plan.vatborn_escape && plan.stoker.is_none());
    assert_eq!(plan.context.district_owner, BIOTECH_HOUSE);
    let start = c.start_operation(plan);
    {
        let battle = start.battle().unwrap();
        let mut escaped = battle.units().filter(|u| u.kind() == UnitKind::Vatborn);
        assert_eq!(escaped.next().unwrap().hp(), VATBORN_HP);
        assert!(escaped.next().is_none());
    }
    let report = orders::run(plan, start, true, false, "isolation wing")
        .unwrap()
        .unwrap();
    assert_eq!(report.outcome, Some(Outcome::SquadWon));
    assert!(report.collateral.get(&BIOTECH_HOUSE).copied().unwrap_or(0) >= VATBORN_VALUE);
    let policy = Disclosure::Publish;
    let mut give = c.clone();
    assert_eq!(
        c.file_report(&report, policy, None),
        Err(CityError::InvalidCustody)
    );
    assert_eq!(c, give);
    let returned = give
        .file_report(&report, policy, Some(SpecimenChoice::Return))
        .unwrap();
    assert!(returned.contains(&CityEvent::SpecimenFiled(SpecimenChoice::Return)));
    let kept = c
        .file_report(&report, policy, Some(SpecimenChoice::Retain))
        .unwrap();
    assert!(kept.contains(&CityEvent::SpecimenFiled(SpecimenChoice::Retain)));
    assert_eq!(give.funding() - c.funding(), 15);
    assert_eq!(give.standing(BIOTECH_HOUSE) - c.standing(BIOTECH_HOUSE), 16);
    assert_eq!(give.study_vatborn(), Err(CityError::NoSample));
    assert_eq!(
        c.file_report(&report, policy, Some(SpecimenChoice::Return)),
        Err(CityError::NoMission)
    );
    assert_eq!(c.vatborn_research(), Research::Recovered(d));
    assert_eq!(c.study_vatborn(), Err(CityError::LabClosed));
    c.restore(Room::Quarters).unwrap();
    c.wait().unwrap();
    c.restore(Room::Laboratory).unwrap();
    c.wait().unwrap();
    c.wait().unwrap();
    let (funds, spread) = (c.funding(), c.conditions(d).spread);
    c.study_vatborn().unwrap();
    assert_eq!(c.funding(), funds - STUDY_COST);
    assert_eq!(c.conditions(d).spread, (spread + 5).min(100));
    assert_eq!(c.researcher_exposure(), 1);
    assert_eq!(c.study_vatborn(), Err(CityError::NoSample));
    assert!(c.wait().unwrap().contains(&CityEvent::VatbornCatalogued));
    assert_eq!(c.vatborn_research(), Research::Complete(d));
    assert_eq!(c.heat_research(), Research::Missing);
    assert_eq!(c.study_vatborn(), Err(CityError::NoSample));
}

#[test]
fn abandoning_the_escape_never_awards_a_specimen() {
    let mut c = pending().expect("no breach");
    let d = Location::ISOLATION_WING.building().district();
    let plan = c.launch(d).unwrap();
    let mut state = c.start_operation(plan);
    let unit = state.battle().unwrap().active().unwrap();
    sim::replay::apply(
        &mut state,
        &sim::replay::Command::Battle(sim::battle::Command::Abandon { unit }),
    )
    .unwrap();
    let report = sim::results::mission_report(&state, plan.context);
    assert_eq!(report.outcome, Some(Outcome::EnemyWon));
    let before = c.clone();
    for choice in [SpecimenChoice::Return, SpecimenChoice::Retain] {
        assert_eq!(
            c.file_report(&report, Disclosure::Suppress, Some(choice)),
            Err(CityError::InvalidCustody)
        );
        assert_eq!(c, before);
    }
    let events = c.file_report(&report, Disclosure::Suppress, None).unwrap();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, CityEvent::SpecimenFiled(_)))
    );
    assert_eq!(c.vatborn_research(), Research::Missing);
}
