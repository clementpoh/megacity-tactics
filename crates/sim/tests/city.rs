//! The minimal city layer (ADR 0015): heat carries from one mission to the next, days
//! pass, and an exposé and an inquiry change what the agency can do.

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use proptest::prelude::*;
use sim::battle::Outcome;
use sim::city::{
    Campaign, CityError, CityEvent, DAILY_GRANT, EXPOSE_FUNDING_CUT, IGNORED_STANDING,
    INCIDENT_DAYS, INQUIRY_DAYS, START_FUNDING, prototype_districts,
};
use sim::heat::{DECAY_PER_DAY, DistrictId, EXPOSE_AT, INQUIRY_AT};

use sim::results::{MissionReport, StandingChange};
use sim::scrutiny::{Band, PRESS_ARRIVES};

/// A finished mission's report, with only the numbers the city reads.
fn report(plan: &sim::city::MissionPlan, heat_added: u32, cover_up_cost: u32) -> MissionReport {
    MissionReport {
        outcome: Some(Outcome::SquadWon),
        collateral: BTreeMap::new(),
        public_witnesses: 0,
        press_witnesses: 0,
        faction_witnesses: BTreeMap::new(),
        evacuated: 0,
        injury_cost: 0,
        civilians_hurt: 0,
        standing: StandingChange {
            faction: plan.context.district_owner,
            stance: plan.context.stance,
            from_outcome: 10,
            from_collateral: -4,
        },
        scrutiny: plan.heat + heat_added,
        heat_added,
        press_on_site: false,
        scrutiny_band: Band::of(plan.heat + heat_added),
        cover_up_cost,
    }
}

/// The first district with an open incident.
fn open(c: &Campaign) -> DistrictId {
    c.districts()
        .iter()
        .map(|d| d.id)
        .find(|d| c.incident(*d).is_some())
        .expect("the city always has an open incident in these tests")
}

/// Wait until `district` has an incident, so a mission can go there.
fn wait_for_incident(c: &mut Campaign, district: DistrictId) {
    for _ in 0..200 {
        if c.incident(district).is_some() {
            return;
        }
        c.wait().expect("no mission is under way");
    }
    panic!("no incident in {district:?} after 200 days");
}

#[test]
fn a_campaign_starts_with_funding_and_incidents_to_choose_from() {
    let (c, events) = Campaign::prototype();
    assert_eq!(c.day(), 1);
    assert_eq!(c.funding(), START_FUNDING);
    let open = c
        .districts()
        .iter()
        .filter(|d| c.incident(d.id).is_some())
        .count();
    assert_eq!(open, 2, "two incidents, so the first choice is a real one");
    assert_eq!(events.len(), 2);
}

#[test]
fn heat_carries_from_one_mission_to_the_next_in_the_same_district() {
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let plan = c.launch(d).expect("district has an incident");
    assert_eq!(plan.heat, 0);
    c.debrief(&report(&plan, 7, 30))
        .expect("mission is under way");
    // The mission's day passes after the debrief, so a day's decay is already off.
    assert_eq!(c.heat(d), 7 - DECAY_PER_DAY);
    assert_eq!(c.day(), 2);

    wait_for_incident(&mut c, d);
    let heat_now = c.heat(d);
    let next = c.launch(d).expect("district has an incident");
    assert_eq!(
        next.heat, heat_now,
        "the next mission starts from the heat left"
    );

    // And the battle starts with it: past the press threshold the crew is already there.
    let state = next
        .location
        .mission(next.context.district_owner, next.heat, next.seed);
    assert_eq!(state.district_heat(), next.heat);
    if next.heat >= PRESS_ARRIVES {
        let battle = state.battle().expect("a mission has a battle");
        assert!(battle.crowd().has_press());
    }
}

#[test]
fn waiting_decays_heat_and_pays_the_grant() {
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let plan = c.launch(d).expect("incident");
    c.debrief(&report(&plan, 5, 0)).expect("mission");
    let funding = c.funding();
    let heat = c.heat(d);
    c.wait().expect("no mission");
    assert_eq!(c.heat(d), heat - DECAY_PER_DAY);
    assert_eq!(c.funding(), funding + DAILY_GRANT);
}

#[test]
fn a_debrief_pays_the_cover_up_and_applies_the_standing_change() {
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let plan = c.launch(d).expect("incident");
    let owner = plan.context.district_owner;
    let events = c.debrief(&report(&plan, 2, 45)).expect("mission");
    assert_eq!(c.funding(), START_FUNDING - 45 + DAILY_GRANT);
    assert_eq!(c.standing(owner), 10 - 4);
    assert!(events.contains(&CityEvent::MissionDebriefed {
        location: plan.location,
        district: d,
        heat_added: 2,
        disclosure: sim::results::Disclosure::Suppress,
        compensation: 0,
        cover_up_paid: 45,
        faction: owner,
        standing: 6,
    }));
}

#[test]
fn an_expose_cuts_funding() {
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let plan = c.launch(d).expect("incident");
    let events = c.debrief(&report(&plan, EXPOSE_AT, 0)).expect("mission");
    assert!(events.contains(&CityEvent::Expose {
        district: d,
        funding_cut: EXPOSE_FUNDING_CUT,
    }));
    assert_eq!(
        c.funding(),
        START_FUNDING - EXPOSE_FUNDING_CUT + DAILY_GRANT
    );
    assert_eq!(
        c.closed_for(d),
        None,
        "an exposé alone does not close the district"
    );
}

#[test]
fn an_inquiry_closes_the_district_until_it_ends() {
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let plan = c.launch(d).expect("incident");
    let events = c.debrief(&report(&plan, INQUIRY_AT, 0)).expect("mission");
    assert!(events.contains(&CityEvent::InquiryOpened {
        district: d,
        days: INQUIRY_DAYS,
    }));
    // Climbing straight past both lines runs the exposé too.
    assert!(events.iter().any(|e| matches!(e, CityEvent::Expose { .. })));
    // The mission's own day already counts against the inquiry.
    assert_eq!(c.closed_for(d), Some(INQUIRY_DAYS - 1));
    assert_eq!(
        c.incident(d),
        None,
        "no incidents open in a closed district"
    );
    assert_eq!(c.launch(d), Err(CityError::DistrictClosed));

    for _ in 1..INQUIRY_DAYS {
        assert!(c.closed_for(d).is_some());
        c.wait().expect("no mission");
    }
    assert_eq!(c.closed_for(d), None, "the inquiry has ended");
}

#[test]
fn an_incident_left_too_long_goes_to_its_owner_at_a_cost_in_standing() {
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let location = c.incident(d).expect("open").location;
    let owner = location
        .building()
        .owner(c.district(d).expect("listed").owner);
    let days = c.incident(d).expect("open").days_left;
    assert_eq!(days, INCIDENT_DAYS);
    let mut events = Vec::new();
    for _ in 0..days {
        events.extend(c.wait().expect("no mission"));
    }
    assert!(events.contains(&CityEvent::IncidentIgnored {
        location,
        district: d,
        owner,
        standing: IGNORED_STANDING,
    }));
    assert!(c.standing(owner) <= IGNORED_STANDING);
}

#[test]
fn commands_out_of_order_are_refused_and_change_nothing() {
    let (mut c, _) = Campaign::prototype();
    let quiet = c
        .districts()
        .iter()
        .map(|d| d.id)
        .find(|d| c.incident(*d).is_none())
        .expect("two of four districts are quiet");
    let before = c.clone();
    assert_eq!(c.launch(quiet), Err(CityError::NoIncident));
    assert_eq!(c.launch(DistrictId(99)), Err(CityError::UnknownDistrict));
    let plan = c.launch(open(&before)).expect("incident");
    let unfinished = MissionReport {
        outcome: None,
        ..report(&plan, 0, 0)
    };
    let mid = c.clone();
    assert_eq!(c.debrief(&unfinished), Err(CityError::MissionUnfinished));
    assert_eq!(c.wait(), Err(CityError::MissionUnderway));
    assert_eq!(c.launch(quiet), Err(CityError::MissionUnderway));
    assert_eq!(c, mid);
    c.debrief(&report(&plan, 0, 0)).expect("mission");
    let after = c.clone();
    assert_eq!(c.debrief(&report(&plan, 0, 0)), Err(CityError::NoMission));
    assert_eq!(c, after);
    let mut fresh = before.clone();
    assert_eq!(fresh.launch(quiet), Err(CityError::NoIncident));
    assert_eq!(fresh, before);
}

#[test]
fn a_district_mission_is_fought_on_its_owners_property() {
    use sim::prototype_map::{DISTRICT_OWNER, prototype_map, prototype_map_owned_by};
    let water = sim::prototype_map::WATER_MONOPOLY;
    let owned = |g: &sim::grid::TileGrid, f| {
        g.iter()
            .filter(|(_, part)| part.is_some_and(|p| p.owner == Some(f)))
            .count()
    };
    let base = prototype_map();
    let theirs = prototype_map_owned_by(water);
    assert_eq!(owned(&theirs, DISTRICT_OWNER), 0);
    assert_eq!(
        owned(&theirs, water),
        owned(&base, water) + owned(&base, DISTRICT_OWNER),
        "the owner's streets and walls move to the district's owner; utilities keep theirs"
    );
}

#[test]
fn the_roster_is_four_placeholder_districts_with_distinct_ids() {
    let ds = prototype_districts();
    assert_eq!(ds.len(), 4);
    let mut ids: Vec<_> = ds.iter().map(|d| d.id).collect();
    ids.dedup();
    assert_eq!(ids.len(), 4);
}

#[derive(Clone, Debug)]
enum Step {
    Wait,
    /// Launch at the n-th open incident, then debrief with this heat and cover-up.
    Mission(usize, u32, u32),
}

fn step_strategy() -> impl Strategy<Value = Step> {
    prop_oneof![
        Just(Step::Wait),
        (0usize..4, 0u32..20, 0u32..100).prop_map(|(i, h, c)| Step::Mission(i, h, c)),
    ]
}

/// Play `steps`, returning the campaign and the events it reported.
fn play(seed: u64, steps: &[Step]) -> (Campaign, Vec<CityEvent>) {
    let (mut c, mut events) = Campaign::new(prototype_districts(), seed);
    for s in steps {
        match s {
            Step::Wait => events.extend(c.wait().expect("no mission between steps")),
            Step::Mission(i, heat, cost) => {
                let open: Vec<_> = c
                    .districts()
                    .iter()
                    .map(|d| d.id)
                    .filter(|d| c.incident(*d).is_some())
                    .collect();
                let Some(d) = open.get(i % open.len().max(1)) else {
                    events.extend(c.wait().expect("no mission"));
                    continue;
                };
                let plan = c.launch(*d).expect("open incident");
                events.extend(c.debrief(&report(&plan, *heat, *cost)).expect("mission"));
            }
        }
    }
    (c, events)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// The same seed and the same choices give the same campaign.
    #[test]
    fn campaigns_are_deterministic(seed in any::<u64>(), steps in prop::collection::vec(step_strategy(), 0..40)) {
        prop_assert_eq!(play(seed, &steps), play(seed, &steps));
    }

    /// Funding is the start, plus every grant, less every cover-up and every exposé's
    /// cut: nothing else moves it.
    #[test]
    fn funding_is_fully_accounted_for(seed in any::<u64>(), steps in prop::collection::vec(step_strategy(), 0..40)) {
        let (c, events) = play(seed, &steps);
        let mut expected = START_FUNDING;
        for e in &events {
            match e {
                CityEvent::GrantPaid { amount } => expected += amount,
                CityEvent::MissionDebriefed { cover_up_paid, compensation, .. } => expected -= cover_up_paid + compensation,
                CityEvent::Expose { funding_cut, .. } => expected -= funding_cut,
                _ => {}
            }
        }
        prop_assert_eq!(c.funding(), expected);
    }

    /// A closed district never has an incident, a district has at most one, and the
    /// clock moves exactly one day per step.
    #[test]
    fn closed_districts_are_quiet_and_days_advance_one_per_step(seed in any::<u64>(), steps in prop::collection::vec(step_strategy(), 0..40)) {
        let (c, _) = play(seed, &steps);
        for d in c.districts() {
            if c.closed_for(d.id).is_some() {
                prop_assert!(c.incident(d.id).is_none());
            }
        }
        prop_assert_eq!(c.day(), 1 + steps.len() as u64);
    }
}

#[test]
fn disclosure_forecasts_match_payment_heat_and_fallout() {
    use sim::{grid::FactionId, results::Disclosure::*};
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let plan = c.launch(d).expect("case");
    let mut r = report(&plan, EXPOSE_AT - 2, 15);
    r.collateral.extend([
        (plan.context.district_owner, 500),
        (FactionId(200), 201),
        (FactionId(201), 99),
        (FactionId(202), 100),
    ]);
    assert_eq!(
        r.claims().collect::<Vec<_>>(),
        vec![(FactionId(200), 20), (FactionId(202), 10)]
    );
    for (choice, price, extra, cut) in [
        (Suppress, 15, 0, 0),
        (Selective, 8, 1, 0),
        (Publish, 0, 3, EXPOSE_FUNDING_CUT),
    ] {
        let mut city = c.clone();
        let forecast = r.settlement(choice);
        let events = city.debrief_with(&r, choice).expect("debrief");
        assert_eq!(forecast.cover_up_paid, price);
        assert_eq!(forecast.compensation, 30);
        assert_eq!(forecast.heat_added, r.heat_added + extra);
        assert_eq!(
            city.funding(),
            START_FUNDING + DAILY_GRANT - price - 30 - cut
        );
        assert_eq!(city.heat(d), forecast.heat_added - DECAY_PER_DAY);
        assert!(events.iter().any(
            |e| matches!(e, CityEvent::MissionDebriefed{disclosure,..} if *disclosure==choice)
        ));
        assert_eq!(city.debrief_with(&r, choice), Err(CityError::NoMission));
    }
    r.cover_up_cost = 0;
    assert_eq!(r.settlement(Suppress), r.settlement(Publish));
}

#[test]
fn reputation_changes_future_invitations_at_the_property_owner() {
    use sim::{
        city::{FRIENDLY, HOSTILE, invitation},
        results::Stance::*,
    };
    assert_eq!(invitation(FRIENDLY - 1), None);
    assert_eq!(invitation(HOSTILE + 1), None);
    for (standing, stance) in [(FRIENDLY, Requested), (HOSTILE, Uninvited)] {
        let (mut c, _) = Campaign::prototype();
        let mut verified = 0;
        for _ in 0..100 {
            let d = open(&c);
            let plan = c.launch(d).expect("launch");
            let mut r = report(&plan, 0, 0);
            r.standing.from_outcome = standing;
            r.standing.from_collateral = 0;
            let events = c.debrief(&r).expect("mission");
            for event in events {
                if let CityEvent::IncidentOpened {
                    location,
                    district,
                    stance: actual,
                } = event
                {
                    let host = location
                        .building()
                        .owner(c.district(district).expect("district").owner);
                    if invitation(c.standing(host)) == Some(stance) {
                        assert_eq!(actual, stance);
                        assert_eq!(c.incident(district).expect("new case").stance, stance);
                        verified += 1;
                    }
                }
            }
        }
        assert!(verified > 0);
    }
}

#[test]
fn restoring_the_office_on_grants_alone_takes_nine_days() {
    use sim::headquarters::{Room::*, RoomStatus};
    let (mut c, _) = Campaign::prototype();
    let day = c.day();
    for room in [Workshop, Quarters, Laboratory] {
        c.restore(room).expect("funded work");
        c.wait().expect("construction day");
    }
    for _ in 0..4 {
        c.wait().expect("saving up");
    }
    assert_eq!(c.restore(Containment), Err(CityError::InsufficientFunds));
    c.wait().expect("eighth grant");
    c.restore(Containment).expect("last room");
    assert_eq!(c.funding(), 0);
    c.wait().expect("completion day");
    assert_eq!(c.day() - day, 9);
    assert_eq!(
        c.headquarters().status(Containment, c.day()),
        RoomStatus::Open
    );
    assert!(c.standings().any(|(_, s)| s < 0));
}
