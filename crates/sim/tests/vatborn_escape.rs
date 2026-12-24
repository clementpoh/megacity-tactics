//! Exercise the dispatched isolation wing, including extraction and replay.
#[path = "../examples/campaign_balance/orders.rs"]
mod orders;
use sim::catalogue::{Card, Entry, Fact};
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
        if c.incident(d)
            .is_some_and(|i| i.graft == Some(sim::city::Graft::Vatborn))
        {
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
        assert!(
            !c.incident(d)
                .is_some_and(|i| i.graft == Some(sim::city::Graft::Vatborn))
        );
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
    assert!(plan.graft == Some(sim::city::Graft::Vatborn) && plan.stoker.is_none());
    assert_eq!(plan.context.district_owner, BIOTECH_HOUSE);
    let start = c.start_operation(plan);
    {
        let battle = start.battle().unwrap();
        let mut escaped = battle.units().filter(|u| u.kind() == UnitKind::Vatborn);
        assert_eq!(escaped.next().unwrap().hp(), VATBORN_HP);
        assert!(escaped.next().is_none());
    }
    let (report, _) = orders::run(
        plan,
        start,
        orders::Strategy {
            loud: true,
            ..Default::default()
        },
        "isolation wing",
    )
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
    // The team met it in the wing, and the study names its owner on the card.
    let card = |c: &Campaign| {
        let mut known = c.catalogue().into_iter();
        known.find(|e| e.card == Card::Vatborn).expect("seen")
    };
    let finding = |e: &Entry| {
        e.lines
            .iter()
            .any(|l| l.fact == Fact::AmarantLoss(VATBORN_VALUE))
    };
    assert_eq!(card(&c).file.expect("reported").defeated, 1);
    assert!(finding(&card(&c)) && !finding(&card(&give)));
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

#[test]
fn bulwark_waits_for_the_vatborn_case_and_never_repeats() {
    use sim::city::{BREACH_DAY, Graft, INCIDENT_DAYS, prototype_districts};
    let d = Location::PACKING_BAY.building().district();
    for seed in 1..=6 {
        let (mut c, _) = Campaign::new(prototype_districts(), seed);
        // Even if the first call arrives late, it retains its full deadline.
        c.preserve_escape_from(BREACH_DAY + 1);
        let mut sequence = Vec::new();
        for _ in 0..26 {
            if let Some(i) = c.incident(d)
                && let Some(graft) = i.graft
                && i.days_left == INCIDENT_DAYS
            {
                sequence.push((graft, c.day()));
            }
            c.wait().unwrap();
        }
        assert_eq!(sequence.len(), 2);
        assert_eq!(sequence[0].0, Graft::Vatborn);
        assert_eq!(sequence[1].0, Graft::Bulwark);
        assert!(sequence[0].1 > BREACH_DAY);
        assert!(sequence[1].1 >= sequence[0].1 + u64::from(INCIDENT_DAYS));
        assert_eq!(c.vatborn_research(), Research::Missing);
    }
}

#[test]
fn packing_bay_fits_one_mobile_bulwark_on_either_dispatch_day() {
    use sim::battle::{BULWARK_HP, Footprint};
    use sim::city::{BREACH_DAY, Graft, INCIDENT_DAYS, prototype_districts};
    let d = Location::PACKING_BAY.building().district();
    for seed in 1..=8 {
        let (mut c, _) = Campaign::new(prototype_districts(), seed);
        while c
            .incident(d)
            .is_none_or(|i| i.graft != Some(Graft::Bulwark))
        {
            assert!(c.day() < 16);
            c.wait().unwrap();
        }
        assert!(c.day() >= BREACH_DAY);
        assert_eq!(c.incident(d).unwrap().days_left, INCIDENT_DAYS);
        for _ in 0..INCIDENT_DAYS {
            let mut dispatch = c.clone();
            let plan = dispatch.launch(d).unwrap();
            assert_eq!(plan.graft, Some(Graft::Bulwark));
            assert_eq!(plan.task, Task::Combat);
            assert_eq!(plan.location, Location::PACKING_BAY);
            assert_eq!(plan.context.district_owner, BIOTECH_HOUSE);
            assert!(plan.stoker.is_none() && plan.contact.is_none());
            let s = dispatch.start_operation(plan);
            let b = s.battle().unwrap();
            let mut large = b.units().filter(|u| u.footprint() == Footprint::Square);
            let beast = large.next().unwrap();
            assert!(large.next().is_none());
            assert_eq!(beast.kind(), UnitKind::Bulwark);
            assert_eq!(beast.hp(), BULWARK_HP);
            assert!(beast.facing().step().is_some());
            for cell in beast.cells() {
                assert!(sim::path::is_standable(s.grid(), cell) && !s.grid().is_exit(cell));
                assert_eq!(b.units().filter(|u| u.occupies(cell)).count(), 1);
                assert!(!b.crowd().present().iter().any(|p| p.pos() == cell));
            }
            assert!(sim::grid::neighbours_on_level(beast.pos()).any(|at| {
                Footprint::Square.cells(at).all(|p| {
                    sim::path::is_standable(s.grid(), p) && (beast.occupies(p) || b.grid_free(p))
                })
            }));
            c.wait().unwrap();
        }
    }
}

#[test]
fn clearing_the_breach_charges_one_graft_and_offers_no_vatborn_body() {
    use sim::city::{Graft, prototype_districts};
    let (mut city, _) = Campaign::new(prototype_districts(), 1);
    let d = Location::PACKING_BAY.building().district();
    for _ in 1..10 {
        city.wait().unwrap();
    }
    let plan = city.launch(d).unwrap();
    assert_eq!(plan.graft, Some(Graft::Bulwark));
    let (report, _) = orders::run(
        plan,
        // On the sturdier old map stray shots break none of Amarant's glass, so the graft is
        // the whole bill.
        city.start_operation(plan).without_collapse(),
        orders::Strategy {
            loud: true,
            ..Default::default()
        },
        "packing bay",
    )
    .unwrap()
    .unwrap();
    assert_eq!(report.outcome, Some(Outcome::SquadWon));
    assert_eq!(
        report.collateral.get(&BIOTECH_HOUSE),
        Some(&sim::battle::BULWARK_VALUE)
    );
    assert_eq!(
        city.file_report(&report, Disclosure::Suppress, Some(SpecimenChoice::Retain)),
        Err(CityError::InvalidCustody)
    );
    let events = city
        .file_report(&report, Disclosure::Suppress, None)
        .unwrap();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, CityEvent::SpecimenFiled(_)))
    );
    assert_eq!(city.vatborn_research(), Research::Missing);
    assert_eq!(city.heat_research(), Research::Missing);
}
