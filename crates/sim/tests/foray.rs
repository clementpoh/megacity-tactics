//! Raids the Bureau starts itself (ADR 0056).

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::unwrap_used, clippy::panic)]

use proptest::prelude::*;
use sim::{
    battle::{Captive, Outcome, Side, UnitKind},
    city::*,
    equipment::{Belt, Item, Pouch},
    grid::FactionId,
    headquarters::Room,
    issue::Grade,
    objectives::Task,
    results::{
        Disclosure, JUSTIFIED_RAID_STANDING, MissionReport, RAID_HEAT, RAID_STANDING, Raid, Stance,
        mission_report,
    },
    sites::{Building, RESERVE},
    soldiers::{Service, SoldierId},
    turn::UnitId,
};

const SQUAD: [SoldierId; 4] = [SoldierId(1), SoldierId(2), SoldierId(3), SoldierId(4)];

/// What the mission reports if it stops on its first turn with `outcome`.
fn report(c: &Campaign, plan: MissionPlan, outcome: Outcome) -> MissionReport {
    let state = c.start_operation(plan);
    let mut report = mission_report(&state, plan.context);
    report.standing = sim::results::standing_change(plan.context, Some(outcome), 0);
    report.outcome = Some(outcome);
    report.field = None;
    report.gear = None;
    report.soldiers = plan
        .lineup
        .into_iter()
        .flat_map(|l| l.members())
        .map(|before| Service::returned(before, 0, false))
        .collect();
    report
}

fn raid(c: &mut Campaign, site: Building, goal: Goal, outcome: Outcome) -> Vec<CityEvent> {
    let plan = c.raid(site, goal, &SQUAD).unwrap();
    let filed = report(c, plan, outcome);
    c.debrief(&filed).unwrap()
}

fn owner(c: &Campaign, site: Building) -> FactionId {
    site.owner(c.district(site.district()).unwrap().owner)
}

/// A landmark whose case, if its district has one, is somewhere else.
fn quiet(c: &Campaign, goal: Goal) -> Building {
    let mut sites = Building::LANDMARKS.into_iter();
    sites.find(|&b| c.can_raid(b, goal).is_ok()).unwrap()
}

fn is_guard(plan: MissionPlan) -> bool {
    plan.issue.unwrap().employer == plan.context.district_owner && plan.crew.is_none()
}

#[test]
fn every_building_can_be_raided_for_either_goal_and_only_its_own_guards_defend_it() {
    let (c, _) = Campaign::prototype();
    let mut raided = 0;
    for site in Building::all() {
        let case = c.incident(site.district());
        if case.is_some_and(|a| a.location.building() == site) {
            assert_eq!(c.can_raid(site, Goal::Gear), Err(CityError::CaseOpen));
            continue;
        }
        for goal in Goal::ALL {
            let mut c = c.clone();
            let plan = c.raid(site, goal, &SQUAD).unwrap();
            assert_eq!(plan.location.building(), site);
            assert!(is_guard(plan), "{site:?}");
            assert!(plan.issue.unwrap().grade >= Grade::House);
            assert_eq!(plan.team, None);
            raided += 1;
        }
    }
    assert!(raided > 900, "{raided}");
}

#[test]
fn a_raid_is_an_ordinary_mission_with_something_to_reach() {
    let (c, _) = Campaign::prototype();
    for site in Building::LANDMARKS {
        for goal in Goal::ALL {
            let mut c = c.clone();
            let Ok(plan) = c.raid(site, goal, &SQUAD) else {
                continue;
            };
            let state = c.start_operation(plan);
            let battle = state.battle().unwrap();
            assert_eq!(battle.objective().task(), goal.task());
            let places = battle.objective().markers(battle).len();
            assert_eq!(
                places,
                if goal == Goal::Evidence { 2 } else { 1 },
                "{site:?}"
            );
            assert!(battle.living(Side::Enemy) > 0, "{site:?}");
        }
    }
}

#[test]
fn a_raid_leaves_the_case_in_its_district_open_and_the_clock_running() {
    let (mut c, _) = Campaign::prototype();
    let site = Building::LANDMARKS
        .into_iter()
        .find(|&b| {
            c.incident(b.district()).is_some_and(|a| a.days_left > 1)
                && c.can_raid(b, Goal::Gear).is_ok()
        })
        .unwrap();
    let before = c.incident(site.district()).unwrap();
    raid(&mut c, site, Goal::Gear, Outcome::SquadWon);
    let q = c.senate_review().quarter;
    assert_eq!((q.days, q.wins, q.defeats), (1, 0, 0));
    let after = c.incident(site.district()).unwrap();
    assert_eq!(after.location, before.location);
    assert_eq!(after.days_left, before.days_left - 1);
}

#[test]
fn a_raid_earns_no_fee_and_costs_standing_and_heat_even_when_it_fails() {
    for outcome in [Outcome::SquadWon, Outcome::EnemyWon] {
        let (mut c, _) = Campaign::prototype();
        let site = quiet(&c, Goal::Gear);
        let (host, funds) = (owner(&c, site), c.funding());
        let spread = c.conditions(site.district()).spread;
        let news = raid(&mut c, site, Goal::Gear, outcome);
        assert_eq!(c.funding(), funds + DAILY_GRANT, "{outcome:?}");
        assert_eq!(c.standing(host), RAID_STANDING, "{outcome:?}");
        assert_eq!(c.conditions(site.district()).spread, spread);
        assert!(news.iter().any(|e| matches!(
            e,
            CityEvent::MissionDebriefed { raid: Some(_), payment: 0, heat_added, .. }
                if *heat_added >= RAID_HEAT
        )));
        let took = news
            .iter()
            .any(|e| matches!(e, CityEvent::GearRecovered { .. }));
        assert_eq!(took, outcome == Outcome::SquadWon);
    }
}

#[test]
fn a_raid_for_gear_fills_the_stores_with_what_the_owner_carries() {
    let (mut c, _) = Campaign::prototype();
    let stim = Item::Belt(Pouch::First, Belt::FieldStim);
    assert_eq!(c.supply(stim), Supply::Limited { free: 0, owned: 0 });
    let amarant = Building::Amarant;
    let haul = c.raid_haul(owner(&c, amarant)).unwrap();
    assert_eq!(haul, (stim, 1), "one stim costs as much as two rifles");
    if c.can_raid(amarant, Goal::Gear).is_ok() {
        raid(&mut c, amarant, Goal::Gear, Outcome::SquadWon);
        assert_eq!(c.supply(stim), Supply::Limited { free: 1, owned: 1 });
    }
    assert_eq!(c.raid_haul(RESERVE).unwrap().1, 2);
}

#[test]
fn papers_prove_what_the_owner_did_and_leave_a_clue() {
    let (mut c, _) = Campaign::prototype();
    let site = quiet(&c, Goal::Evidence);
    let host = owner(&c, site);
    let clues = c.evidence().len();
    let news = raid(&mut c, site, Goal::Evidence, Outcome::SquadWon);
    let [statement] = c.statements() else {
        panic!("one statement");
    };
    assert_eq!(statement.accused, host);
    assert_ne!(statement.recipient, host);
    assert_eq!(statement.source, Source::Papers);
    assert!(news.contains(&CityEvent::PapersSeized {
        accused: host,
        recipient: statement.recipient,
    }));
    assert!(c.evidence().len() > clues);
}

#[test]
fn a_hostile_owner_costs_less_standing_and_no_proof() {
    let (mut c, _) = Campaign::prototype();
    let site = quiet(&c, Goal::Evidence);
    let host = owner(&c, site);
    raid(&mut c, site, Goal::Evidence, Outcome::SquadWon);
    // The first raid made them hostile, so the papers are kept.
    assert_eq!(c.raid_cause(host), Some(Cause::Hostile));
    assert_eq!(c.statements().len(), 1);
    let mut open = None;
    while open.is_none() {
        c.wait().unwrap();
        let mut sites = Building::all().filter(|&b| owner(&c, b) == host);
        open = sites.find(|&b| c.can_raid(b, Goal::Evidence).is_ok());
    }
    let again = open.unwrap();
    let before = c.standing(host);
    let plan = c.raid(again, Goal::Evidence, &SQUAD).unwrap();
    let stance = Stance::Raid(Raid {
        goal: Goal::Evidence,
        justified: true,
    });
    assert_eq!(plan.context.stance, stance);
    assert_eq!(c.statements().len(), 1);
    let filed = report(&c, plan, Outcome::EnemyWon);
    c.debrief(&filed).unwrap();
    let after = (before + JUSTIFIED_RAID_STANDING).max(-STANDING_LIMIT);
    assert_eq!(c.standing(host), after);
}

#[test]
fn the_owner_is_on_alert_for_a_week_wherever_it_has_a_building() {
    let (mut c, _) = Campaign::prototype();
    let site = quiet(&c, Goal::Gear);
    let host = owner(&c, site);
    raid(&mut c, site, Goal::Gear, Outcome::EnemyWon);
    // The mission's own day has passed.
    for left in (1..ALERT_DAYS).rev() {
        assert_eq!(c.on_alert(host), Some(left));
        for other in Building::all().filter(|&b| owner(&c, b) == host) {
            assert!(c.can_raid(other, Goal::Gear).is_err());
        }
        c.wait().unwrap();
    }
    assert_eq!(c.on_alert(host), None);
}

#[test]
fn a_guard_taken_in_a_raid_has_nobody_to_name_and_goes_home_without_thanks() {
    let (mut c, _) = Campaign::prototype();
    for room in [
        Room::Workshop,
        Room::Quarters,
        Room::Laboratory,
        Room::Containment,
    ] {
        while c.restore(room).is_err() {
            c.wait().unwrap();
        }
    }
    while c.containment().1 == 0 {
        c.wait().unwrap();
    }
    let site = quiet(&c, Goal::Gear);
    let host = owner(&c, site);
    let plan = c.raid(site, Goal::Gear, &SQUAD).unwrap();
    let mut filed = report(&c, plan, Outcome::SquadWon);
    filed.captives = [10, 11]
        .map(|id| Captive {
            unit: UnitId(id),
            kind: UnitKind::Standard,
            large: false,
        })
        .into();
    c.debrief(&filed).unwrap();
    let [first, second] = c.captives() else {
        panic!("two guards");
    };
    let (first, second) = (first.id, second.id);
    assert_eq!(c.can_question(first), Err(CityError::NothingToLearn));
    assert_eq!(c.fates(first), [Fate::Return, Fate::Ransom]);
    let (standing, funds) = (c.standing(host), c.funding());
    c.settle_captive(first, Fate::Return).unwrap();
    assert_eq!(c.standing(host), standing);
    c.settle_captive(second, Fate::Ransom).unwrap();
    assert!(c.funding() > funds);
    assert_eq!(c.standing(host), standing + GUARD_RANSOM_STANDING);
}

#[test]
fn refused_raids_change_nothing() {
    let (mut c, _) = Campaign::prototype();
    let before = c.clone();
    let site = quiet(&c, Goal::Gear);
    assert_eq!(c.raid(site, Goal::Gear, &[]), Err(CityError::WrongSquad));
    assert_eq!(c, before);
    let plan = c.raid(site, Goal::Gear, &SQUAD).unwrap();
    assert_eq!(plan.task, Task::Infiltration);
    let underway = c.clone();
    let other = Building::Pax;
    assert_eq!(
        c.raid(other, Goal::Gear, &SQUAD),
        Err(CityError::MissionUnderway)
    );
    assert_eq!(c, underway);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]
    #[test]
    fn the_same_raid_replays_exactly(seed in 1_u64..500, pick in 0_usize..400, evidence: bool) {
        let goal = if evidence { Goal::Evidence } else { Goal::Gear };
        let (c, _) = Campaign::new(prototype_districts(), seed);
        let site = Building::all().nth(pick).unwrap();
        let (mut a, mut b) = (c.clone(), c);
        let first = a.raid(site, goal, &SQUAD);
        prop_assert_eq!(first, b.raid(site, goal, &SQUAD));
        if let Ok(plan) = first {
            let filed = report(&a, plan, Outcome::SquadWon);
            a.debrief_with(&filed, Disclosure::Suppress).unwrap();
            b.debrief_with(&filed, Disclosure::Suppress).unwrap();
            prop_assert_eq!(a, b);
        }
    }
}

#[test]
fn an_inquiry_expires_even_a_four_day_case_once() {
    use sim::{outposts::Outpost, projects::Project};
    let mut c = Campaign::prototype().0;
    c.lease(Outpost::Workshop).unwrap();
    c.research(Project::Signals).unwrap();
    let d = Outpost::Workshop.district();
    for _ in 0..60 {
        if c.incident(d).is_some_and(|case| case.days_left == 4) {
            let site = Building::all()
                .find(|&b| b.district() == d && c.can_raid(b, Goal::Gear).is_ok())
                .unwrap();
            let plan = c.raid(site, Goal::Gear, &SQUAD).unwrap();
            let mut filed = report(&c, plan, Outcome::SquadWon);
            filed.heat_added = sim::heat::INQUIRY_AT;
            let news = c.debrief(&filed).unwrap();
            assert!(c.closed_for(d).is_some());
            assert_eq!(c.incident(d), None);
            assert_eq!(
                news.iter()
                    .filter(
                        |e| matches!(e,CityEvent::IncidentIgnored{district,..} if *district == d)
                    )
                    .count(),
                1
            );
            return;
        }
        c.wait().unwrap();
    }
    panic!("no extended case");
}
