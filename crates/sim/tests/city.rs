//! The minimal city layer (ADR 0015): heat carries from one mission to the next, days
//! pass, and an exposé and an inquiry change what the agency can do.

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use proptest::prelude::*;
use sim::battle::{CHALK_SPREAD, Outcome};
use sim::city::{
    Campaign, CityError, CityEvent, DAILY_GRANT, EXPOSE_FUNDING_CUT, GOODS_FUNDS, IGNORED_STANDING,
    INCIDENT_DAYS, INQUIRY_DAYS, START_FUNDING, VICTORY_PAYMENT, prototype_districts,
};
use sim::heat::{DECAY_PER_DAY, DistrictId, EXPOSE_AT, INQUIRY_AT};

use sim::results::{MissionReport, StandingChange};
use sim::scrutiny::{Band, PRESS_ARRIVES};

/// A finished mission's report, with only the numbers the city reads.
fn report(plan: &sim::city::MissionPlan, heat_added: u32, cover_up_cost: u32) -> MissionReport {
    MissionReport {
        gear: None,
        captives: vec![],
        assistance: vec![],
        encounters: Default::default(),
        field: None,
        soldiers: plan
            .lineup
            .into_iter()
            .flat_map(|l| l.members())
            .map(|before| sim::soldiers::Service::returned(before, 0, false))
            .collect(),
        outcome: Some(Outcome::SquadWon),
        collateral: BTreeMap::new(),
        sabotage: BTreeMap::new(),
        public_witnesses: 0,
        press_witnesses: 0,
        faction_witnesses: BTreeMap::new(),
        evacuated: 0,
        teams: Vec::new(),
        raid: None,
        protection: None,
        injury_cost: 0,
        civilians_hurt: 0,
        civilians_dead: 0,
        civilians_taken: 0,
        goods: false,
        chalk: 0,
        secret_spread: 0,
        vatborn_lost: false,
        standing: StandingChange {
            faction: plan.context.district_owner,
            stance: plan.context.stance,
            from_outcome: 10,
            from_deaths: 0,
            from_missing: 0,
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
fn a_crate_brought_home_is_sold() {
    let (mut c, _) = Campaign::prototype();
    let plan = c.launch(open(&c)).unwrap();
    let filed = |goods| {
        let mut c = c.clone();
        let report = MissionReport {
            goods,
            ..report(&plan, 0, 0)
        };
        let events = c.debrief(&report).unwrap();
        let sold = events.contains(&CityEvent::GoodsSold(GOODS_FUNDS));
        (sold, c.funding(), c.standing(plan.context.district_owner))
    };
    let (sold, with, liked) = filed(true);
    let (lost, without, same) = filed(false);
    assert!(sold && !lost);
    assert_eq!(with - without, GOODS_FUNDS);
    assert_eq!(liked, same, "losing it offends nobody");
}

#[test]
fn each_chalked_doorway_adds_to_the_districts_spread() {
    let (mut c, _) = Campaign::prototype();
    let district = open(&c);
    let plan = c.launch(district).unwrap();
    let filed = |chalk| {
        let mut c = c.clone();
        let report = MissionReport {
            chalk,
            ..report(&plan, 0, 0)
        };
        let events = c.debrief(&report).unwrap();
        let told = events.contains(&CityEvent::ChalkSpread {
            district,
            amount: chalk * CHALK_SPREAD,
        });
        (told, c.conditions(district).spread)
    };
    let (told, plain) = filed(0);
    assert!(!told);
    assert_eq!(filed(3), (true, plain + 3 * CHALK_SPREAD));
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
    assert_eq!(
        c.funding(),
        START_FUNDING - 45 + VICTORY_PAYMENT + DAILY_GRANT
    );
    assert_eq!(c.standing(owner), 10 - 4);
    assert!(events.contains(&CityEvent::MissionDebriefed {
        raid: None,
        location: plan.location,
        district: d,
        heat_added: 2,
        disclosure: sim::results::Disclosure::Suppress,
        compensation: 0,
        cover_up_paid: 45,
        payment: VICTORY_PAYMENT,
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
        START_FUNDING - EXPOSE_FUNDING_CUT + VICTORY_PAYMENT + DAILY_GRANT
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
fn the_campaign_remembers_the_day_each_kind_of_event_first_happened() {
    use sim::city::Milestone::*;
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let before = [Expose, Inquiry, Published, MissedCall, Alarm].map(|m| c.reached(m));
    assert_eq!(before, [None; 5]);
    let plan = c.launch(d).expect("incident");
    c.debrief(&report(&plan, EXPOSE_AT, 0)).expect("mission");
    assert_eq!(c.reached(Expose), Some(c.day()));
    assert_eq!(c.reached(Inquiry), None, "the heat stopped short of it");
    assert_eq!(c.reached(Published), None, "the report was suppressed");

    let first = c.day();
    for _ in 0..INCIDENT_DAYS {
        c.wait().expect("no mission");
    }
    let missed = c
        .reached(MissedCall)
        .expect("nobody answered the other case");
    let plan = loop {
        if let Some(d) = c.districts().iter().find(|d| c.incident(d.id).is_some()) {
            break c.launch(d.id).expect("incident");
        }
        c.wait().expect("no mission");
    };
    c.debrief(&report(&plan, 2 * INQUIRY_AT, 0))
        .expect("mission");
    assert_eq!(c.reached(Expose), Some(first), "only the first one counts");
    assert_eq!(c.reached(Inquiry), Some(c.day()));
    assert_eq!(c.reached(MissedCall), Some(missed));
}

/// What a mission reports when an agent on one side of a wall, or none, faces a gunman.
fn sighting(crew: Option<sim::crews::Crew>, wall: bool) -> sim::catalogue::Encounters {
    use sim::battle::{Battle, Side, Unit};
    use sim::grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder};
    use sim::turn::UnitId;
    let at = |x| GridPos { x, y: 0, z: 0 };
    let part = |kind| MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    };
    let mut map = TileGridBuilder::new(3, 1, 1);
    for x in 0..3 {
        map.place(at(x), part(PartKind::Floor));
    }
    if wall {
        map.place(at(1), part(PartKind::Wall));
    }
    let mut battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0), 8, 9),
        Unit::new(UnitId(2), Side::Enemy, at(2), 8, 1),
    ]);
    if let Some(crew) = crew {
        battle = battle.with_crew(crew);
    }
    let state = sim::replay::SimState::mission(map.build(), 1, battle, 0);
    state.battle().expect("a battle").encounters().clone()
}

#[test]
fn meeting_a_hired_group_is_remembered_and_a_glimpse_is_needed() {
    use sim::city::Milestone::{Met, Talked};
    use sim::crews::Crew;
    assert_eq!(sighting(Some(Crew::Sumpers), true).crew(), None);
    assert_eq!(sighting(None, false).crew(), None, "nobody with a name");
    let seen = sighting(Some(Crew::Sumpers), false);
    assert_eq!(seen.crew(), Some(Crew::Sumpers));

    let (mut c, _) = Campaign::prototype();
    let plan = c.launch(open(&c)).expect("incident");
    let mut filed = report(&plan, 0, 0);
    filed.encounters = seen;
    c.debrief(&filed).expect("mission");
    assert!(c.reached(Met(Crew::Sumpers)).is_some());
    assert_eq!(c.reached(Talked(Crew::Sumpers)), None);
    for crew in Crew::ALL.into_iter().filter(|&crew| crew != Crew::Sumpers) {
        assert_eq!(c.reached(Met(crew)), None, "{crew:?}");
    }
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
                CityEvent::MissionDebriefed { cover_up_paid, compensation,payment, .. } => expected += payment-cover_up_paid-compensation,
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
            START_FUNDING + DAILY_GRANT - price + VICTORY_PAYMENT - 30 - cut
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
fn restoring_the_office_on_grants_alone_takes_ten_days() {
    use sim::headquarters::{Room::*, RoomStatus};
    let (mut c, _) = Campaign::prototype();
    let day = c.day();
    for room in [Workshop, Quarters, Laboratory] {
        c.restore(room).expect("funded work");
        c.wait().expect("construction day");
    }
    for _ in 0..5 {
        c.wait().expect("saving up");
    }
    assert_eq!(c.restore(Containment), Err(CityError::InsufficientFunds));
    c.wait().expect("ninth grant");
    c.restore(Containment).expect("last room");
    assert_eq!(c.funding(), 0);
    c.wait().expect("completion day");
    assert_eq!(c.day() - day, 10);
    assert_eq!(
        c.headquarters().status(Containment, c.day()),
        RoomStatus::Open
    );
    assert!(c.standings().any(|(_, s)| s < 0));
}

#[test]
fn secrecy_changes_the_press_clock_and_hearings_keep_the_campaign_playable() {
    use sim::results::Disclosure::*;
    let (mut c, _) = Campaign::prototype();
    for (choice, expected) in [
        (Suppress, 100),
        (Selective, 97),
        (Publish, 88),
        (Publish, 79),
        (Publish, 70),
    ] {
        let plan = c.launch(open(&c)).unwrap();
        c.debrief_with(&report(&plan, 0, 5), choice).unwrap();
        assert_eq!(c.secrecy(), expected);
    }
    let mut example = c.clone();
    let mut plan = example.launch(open(&example)).unwrap();
    plan.heat = 4;
    assert_eq!(plan.start().press_threshold(), 4);
    assert!(plan.start().battle().unwrap().crowd().has_press());
    for _ in 0..8 {
        let plan = c.launch(open(&c)).unwrap();
        c.debrief_with(&report(&plan, 0, 5), Publish).unwrap();
    }
    assert_eq!(c.secrecy(), 0);
    let mut plan = c.launch(open(&c)).unwrap();
    plan.heat = 0;
    assert!(plan.start().battle().unwrap().crowd().has_press());
    let events = c.debrief(&report(&plan, 0, 5)).unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, CityEvent::MissionDebriefed { payment: 5, .. }))
    );
    let next = c.launch(open(&c)).unwrap();
    let events = c.debrief(&report(&next, 0, 0)).unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, CityEvent::MissionDebriefed { payment: 10, .. }))
    );
}

#[test]
fn routine_and_injury_only_filings_do_not_reveal_the_horror() {
    let (mut c, _) = Campaign::prototype();
    for cost in [0, 10] {
        let plan = c.launch(open(&c)).unwrap();
        let mut r = report(&plan, 0, cost);
        r.injury_cost = cost;
        c.debrief_with(&r, sim::results::Disclosure::Publish)
            .unwrap();
        assert_eq!(c.secrecy(), 100);
    }
}

#[test]
fn spread_is_local_and_heat_decay_cannot_erase_it() {
    let (mut c, _) = Campaign::prototype();
    let d = open(&c);
    let plan = c.launch(d).unwrap();
    let mut failed = report(&plan, 0, 0);
    failed.outcome = Some(Outcome::EnemyWon);
    c.debrief(&failed).unwrap();
    assert_eq!(c.conditions(d).spread, 10);
    assert_eq!(c.funding(), START_FUNDING + DAILY_GRANT);
    assert!(
        c.districts()
            .iter()
            .filter(|x| x.id != d)
            .all(|x| c.conditions(x.id).spread == 0)
    );
    for _ in 0..200 {
        let old: Vec<_> = c
            .districts()
            .iter()
            .map(|x| (x.id, c.conditions(x.id).spread))
            .collect();
        let events = c.wait().unwrap();
        for (id, before) in old {
            let missed = events
                .iter()
                .any(|e| matches!(e,CityEvent::IncidentIgnored{district,..} if *district==id));
            assert_eq!(
                c.conditions(id).spread,
                (before + if missed { 5 } else { 0 }).min(100)
            );
            assert_eq!(c.heat(id), 0);
        }
    }
    assert!(
        c.districts()
            .iter()
            .all(|d| c.conditions(d.id).spread == 100)
    );
}

#[test]
fn pre_pressure_missions_keep_their_old_bills_and_grants() {
    use sim::results::mission_report;
    let (mut c, _) = Campaign::prototype();
    let mut checked = false;
    for _ in 0..30 {
        let mut legacy = c.clone();
        let p = legacy.launch_pre_pressure(open(&c)).unwrap();
        let mut copy = p;
        copy.conditions = Some(Default::default());
        let mut old = p;
        old.heat = 6;
        copy.heat = 6;
        let bill = mission_report(&old.start(), p.context).cover_up_cost;
        if bill > 0 {
            assert_eq!(
                bill,
                2 * mission_report(&copy.start(), p.context).cover_up_cost
            );
            let funds = legacy.funding();
            legacy.debrief(&report(&p, 0, bill)).unwrap();
            assert_eq!(legacy.funding(), funds + 15 - bill as i32);
            checked = true;
            break;
        }
        c.wait_legacy().unwrap();
    }
    assert!(checked);
}

#[test]
fn outbreaks_bias_new_calls_without_replacing_the_whole_case_mix() {
    use sim::objectives::Task;
    // Keep the schedule aligned with the pre-spread control so only
    // outbreak bias can change the seeded task.
    let (mut outbreak, _) = Campaign::with_pacing(
        prototype_districts(),
        sim::city::PROTOTYPE_SEED,
        sim::city::Pacing::Original,
    );
    let mut control = outbreak.clone();
    let mut forced = 0;
    let mut retained = 0;
    for _ in 0..200 {
        let events = outbreak.wait().expect("day");
        control.wait_legacy().expect("same day without spread");
        for event in events {
            if let CityEvent::IncidentOpened { district, .. } = event {
                let actual = outbreak.incident(district).expect("open");
                let original = control.incident(district).expect("same seeded district");
                assert_eq!(original.location, actual.location);
                if actual.task != original.task {
                    assert!(outbreak.conditions(district).spread >= 30);
                    assert_eq!(actual.task, Task::Containment);
                    forced += 1;
                } else if outbreak.conditions(district).spread >= 30
                    && actual.task != Task::Containment
                {
                    retained += 1;
                }
            }
        }
    }
    assert!(forced > 0 && retained > 0);
}

#[test]
fn alarm_can_attract_investigators_even_in_a_cool_district() {
    use sim::{
        results::Disclosure,
        sites::{PANORAMA, PAX},
    };
    let mut changed = false;
    for seed in 1..=100 {
        let (mut calm, _) = Campaign::new(prototype_districts(), seed);
        let mut alarmed = calm.clone();
        for _ in 0..7 {
            let id = open(&calm);
            let p = calm.launch(id).expect("case");
            let q = alarmed.launch(id).expect("same case");
            // Give the control the same total heat that publishing produces.
            calm.debrief(&report(&p, 3, 5)).expect("suppress");
            alarmed
                .debrief_with(&report(&q, 0, 5), Disclosure::Publish)
                .expect("publish");
        }
        assert_eq!(alarmed.secrecy(), 37);
        // Day six opened two cases. The seventh debrief already
        // assigned crews. Compare only the first difference in district
        // order before competition for crews changes later assignments.
        for d in calm.districts() {
            assert_eq!(calm.heat(d.id), alarmed.heat(d.id));
            let crew = |c: &Campaign| c.incident(d.id).and_then(|i| i.team);
            if crew(&calm) != crew(&alarmed) {
                assert!(matches!(crew(&alarmed), Some(PANORAMA | PAX)));
                assert!(calm.heat(d.id) < PRESS_ARRIVES);
                changed = true;
                break;
            }
        }
    }
    assert!(changed);
}

#[test]
fn competing_cases_share_a_deadline_and_respect_district_capacity() {
    let (mut c, _) = Campaign::prototype();
    let opened = |events: &[CityEvent]| {
        events
            .iter()
            .filter(|e| matches!(e, CityEvent::IncidentOpened { .. }))
            .count()
    };
    assert_eq!(opened(&c.wait().unwrap()), 1);
    let events = c.wait().unwrap();
    assert_eq!(opened(&events), 2);
    let fresh: Vec<_> = c
        .districts()
        .iter()
        .filter(|d| c.incident(d.id).is_some_and(|i| i.days_left == 2))
        .map(|d| d.id)
        .collect();
    assert_eq!(fresh.len(), 2);
    c.wait().unwrap();
    for id in &fresh {
        assert_eq!(c.incident(*id).unwrap().days_left, 1);
    }
    let plan = c.launch(fresh[0]).unwrap();
    let events = c.debrief(&report(&plan, 0, 0)).unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e,CityEvent::IncidentIgnored{district,..} if *district==fresh[1]))
    );
    assert_eq!(c.conditions(fresh[1]).spread, 5);

    let (mut small, _) = Campaign::new(prototype_districts()[..1].to_vec(), 1);
    assert_eq!(opened(&small.wait().unwrap()), 0);
    assert_eq!(opened(&small.wait().unwrap()), 1);
}

#[test]
fn alarm_uses_starting_secrecy_and_only_reduces_the_victory_fee() {
    use sim::{city::Pacing, results::Disclosure::*};
    for (pacing, fee) in [
        (Pacing::Original, 20),
        (Pacing::OverlapOnly, 20),
        (Pacing::CurrentFrom(1), 10),
    ] {
        let (mut c, _) = Campaign::with_pacing(prototype_districts(), 1, pacing);
        for choice in [
            Publish, Publish, Publish, Publish, Publish, Publish, Selective, Selective,
        ] {
            let plan = c.launch(open(&c)).unwrap();
            let events = c.debrief_with(&report(&plan, 0, 5), choice).unwrap();
            let recovery = if plan.graft == Some(sim::city::Graft::Vatborn) {
                sim::city::RETURN_FEE
            } else {
                0
            };
            assert!(events.iter().any(|e|
                matches!(e, CityEvent::MissionDebriefed { payment, .. } if *payment == 20 + recovery)
            ));
        }
        assert_eq!(c.secrecy(), 40);
        assert_eq!(c.victory_fee(), fee);
        let plan = c.launch(open(&c)).unwrap();
        let before = c.funding();
        let mut loss = c.clone();
        let mut r = report(&plan, 0, 0);
        c.debrief(&r).unwrap();
        assert_eq!(c.funding() - before, DAILY_GRANT + fee);
        r.outcome = Some(Outcome::EnemyWon);
        loss.debrief(&r).unwrap();
        assert_eq!(loss.funding() - before, DAILY_GRANT);
    }
}

fn next_stoker(c: &mut Campaign) -> DistrictId {
    for _ in 0..100 {
        if let Some(d) = c
            .districts()
            .iter()
            .find(|d| c.stoker_intel(d.id).is_some())
        {
            return d.id;
        }
        c.wait().expect("waiting between cases");
    }
    panic!("no Stoker case in the prototype campaign")
}

#[test]
fn stoker_samples_require_a_successful_case_and_a_restored_lab() {
    use sim::city::{HeatResearch, StokerIntel};
    use sim::objectives::Task;
    for task in Task::ALL {
        assert!(!StokerIntel::eligible(task, 9));
        assert_eq!(
            StokerIntel::eligible(task, 10),
            matches!(task, Task::Combat | Task::Investigation)
        );
    }
    let (mut c, _) = Campaign::prototype();
    let d = next_stoker(&mut c);
    let mut old = c.clone();
    let legacy = old.launch_pre_research(d).unwrap();
    assert_eq!(legacy.stoker, None);
    old.debrief(&report(&legacy, 0, 0)).unwrap();
    assert_eq!(old.heat_research(), HeatResearch::Missing);
    let earlier = c.clone().launch_pre_large(d).unwrap();
    assert!(!earlier.large_stoker);
    assert!(earlier.start().battle().unwrap().units().any(|u| matches!(
        u.kind(),
        sim::battle::UnitKind::Stoker(_)
    ) && u.footprint()
        == sim::battle::Footprint::Single));
    let plan = c.launch(d).unwrap();
    assert_eq!(plan.stoker, Some(StokerIntel::Unstudied));
    assert!(plan.large_stoker);
    let mut loss = c.clone();
    let mut r = report(&plan, 0, 0);
    r.outcome = Some(Outcome::EnemyWon);
    loss.debrief(&r).unwrap();
    assert_eq!(loss.heat_research(), HeatResearch::Missing);
    assert_eq!(loss.study_heat_organ(), Err(CityError::NoSample));
    assert_eq!(c.study_heat_organ(), Err(CityError::MissionUnderway));
    let events = c.debrief(&report(&plan, 0, 0)).unwrap();
    assert!(events.contains(&CityEvent::HeatOrganRecovered(d)));
    let before = c.clone();
    assert_eq!(c.study_heat_organ(), Err(CityError::LabClosed));
    assert_eq!(c, before);
    let next = next_stoker(&mut c);
    let second = c.launch(next).unwrap();
    assert_eq!(second.stoker, Some(StokerIntel::Unstudied));
    let events = c.debrief(&report(&second, 0, 0)).unwrap();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, CityEvent::HeatOrganRecovered(_)))
    );
    assert_eq!(c.heat_research(), HeatResearch::Recovered(d));
}

#[test]
fn a_paid_study_takes_one_city_day_and_briefs_every_later_squad() {
    use sim::battle::{HeatOrgan, UnitKind};
    use sim::city::{HeatResearch, StokerIntel};
    use sim::headquarters::Room;
    let (mut c, _) = Campaign::prototype();
    c.restore(Room::Quarters).unwrap();
    c.wait().unwrap();
    c.restore(Room::Laboratory).unwrap();
    let source = next_stoker(&mut c);
    let plan = c.launch(source).unwrap();
    let kind = |plan: sim::city::MissionPlan| {
        let s = plan.start();
        let mut organs = s.battle().unwrap().units().filter_map(|u| match u.kind() {
            UnitKind::Stoker(organ) => Some(organ),
            _ => None,
        });
        let organ = organs.next();
        assert!(organs.next().is_none());
        organ
    };
    assert_eq!(kind(plan), Some(HeatOrgan::Unknown));
    c.debrief(&report(&plan, 0, 0)).unwrap();
    let day = c.day();
    let funds = c.funding();
    let spread = c.conditions(source).spread;
    let mut poor = c.clone();
    let d = open(&poor);
    let costly = poor.launch(d).unwrap();
    poor.debrief(&report(&costly, 0, 500)).unwrap();
    let before = poor.clone();
    assert_eq!(poor.study_heat_organ(), Err(CityError::InsufficientFunds));
    assert_eq!(poor, before);
    c.study_heat_organ().unwrap();
    assert_eq!(c.funding(), funds - 10);
    assert_eq!(c.conditions(source).spread, spread + 5);
    assert_eq!(c.researcher_exposure(), 1);
    assert_eq!(
        c.heat_research(),
        HeatResearch::Studying {
            source,
            ready_day: day + 1
        }
    );
    let ordered = c.clone();
    assert_eq!(c.study_heat_organ(), Err(CityError::NoSample));
    assert_eq!(c, ordered);
    for mission in [false, true] {
        let mut trial = ordered.clone();
        let news = if mission {
            let p = trial.launch(open(&trial)).unwrap();
            trial.debrief(&report(&p, 0, 0)).unwrap()
        } else {
            trial.wait().unwrap()
        };
        assert!(news.contains(&CityEvent::HeatOrganCatalogued));
        assert_eq!(trial.heat_research(), HeatResearch::Complete(source));
        assert!(
            !trial
                .wait()
                .unwrap()
                .contains(&CityEvent::HeatOrganCatalogued)
        );
        let d = next_stoker(&mut trial);
        let later = trial.launch(d).unwrap();
        assert_eq!(later.stoker, Some(StokerIntel::Catalogued));
        assert_eq!(kind(later), Some(HeatOrgan::Exposed));
        assert_eq!(kind(plan), Some(HeatOrgan::Unknown));
    }
}

#[test]
fn team_losses_affect_only_the_employer_and_future_cooperation() {
    use sim::{
        factions::{Cooperation, Progress},
        results::TeamReport,
        sites::PAX,
    };
    let (mut c, _) = Campaign::prototype();
    let plan = c.launch(open(&c)).expect("dispatch");
    let mut clean = c.clone();
    let mut r = report(&plan, 0, 0);
    clean.debrief(&r).expect("ordinary debrief");
    r.teams.push(TeamReport {
        faction: PAX,
        progress: Progress::StoodDown,
        lost: 2,
    });
    c.debrief(&r).expect("team debrief");
    assert_eq!(c.standing(PAX), clean.standing(PAX) - 2);
    for (f, value) in clean.standings() {
        if f != PAX {
            assert_eq!(c.standing(f), value);
        }
    }
    assert_eq!(c.funding(), clean.funding());
    assert_eq!(
        Cooperation::from_standing(sim::city::HOSTILE + 1),
        Cooperation::Open
    );
    assert_eq!(
        Cooperation::from_standing(sim::city::HOSTILE),
        Cooperation::Reserved
    );
}

mod testimony {
    use super::*;
    use sim::{
        disclosure::{Filing::Testimony, Route::*, Support::*},
        results::Disclosure,
        sites::{PANORAMA, PAX, SENATE},
    };

    fn witness(c: &mut Campaign, heat: u32) -> MissionReport {
        let plan = c.launch(open(c)).expect("launch a case with witnesses");
        let mut r = report(&plan, heat, 30);
        r.public_witnesses = 3;
        r
    }

    #[test]
    fn each_route_prices_testimony_and_combines_recipient_and_host_standing() {
        let (mut base, _) = Campaign::new(prototype_districts(), 1);
        let r = witness(&mut base, 0);
        for (route, fee, charge, extra, loss, host_delta, pax, press, senate) in [
            (Suppress, 20, 30, 0, 0, 1, 0, 0, 0),
            (Pax, 20, 15, 1, 3, -1, 2, 0, 0),
            (Panorama, 20, 15, 1, 3, -2, 0, 2, 0),
            (Senate, 30, 15, 1, 3, 0, 0, -2, 2),
            (Publish, 20, 0, 3, 9, -3, 0, 0, -1),
        ] {
            let mut c = base.clone();
            let events = c.debrief_with(&r, Testimony(route)).unwrap();
            assert_eq!(c.secrecy(), 100 - loss);
            assert_eq!(c.support(), route.support());
            assert!(events.iter().any(|event| matches!(*event,
                CityEvent::MissionDebriefed {payment,cover_up_paid,heat_added,..}
                if (payment,cover_up_paid,heat_added)==(fee,charge,extra))));
            // Compare to the same filing without the route to isolate other events on the day.
            let mut plain = base.clone();
            plain.debrief_with(&r, route.disclosure()).unwrap();
            let host = r.standing.faction;
            for faction in [host, PAX, PANORAMA, SENATE] {
                let delta = [
                    (host, host_delta),
                    (PAX, pax),
                    (PANORAMA, press),
                    (SENATE, senate),
                ]
                .into_iter()
                .filter(|(f, _)| *f == faction)
                .map(|(_, v)| v)
                .sum::<i32>();
                assert_eq!(c.standing(faction), plain.standing(faction) + delta);
            }
        }
        let mut press_host = r;
        press_host.standing.faction = PANORAMA;
        let events = base.debrief_with(&press_host, Testimony(Panorama)).unwrap();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, CityEvent::MissionDebriefed { standing: 6, .. }))
        );
    }

    #[test]
    fn pax_survives_wait_and_refusal_then_reduces_only_new_mission_heat_once() {
        let (mut c, _) = Campaign::new(prototype_districts(), 1);
        let r = witness(&mut c, 0);
        c.debrief_with(&r, Testimony(Pax)).unwrap();
        c.wait().unwrap();
        let mut next = witness(&mut c, 1);
        let before = c.clone();
        next.injury_cost = next.cover_up_cost;
        next.public_witnesses = 0;
        assert_eq!(
            c.debrief_with(&next, Testimony(Senate)),
            Err(CityError::NoTestimony)
        );
        assert_eq!(c, before);
        let events = c.debrief_with(&next, Disclosure::Publish).unwrap();
        assert!(events.contains(&CityEvent::SupportSettled {
            support: PaxLead,
            saved: 1
        }));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, CityEvent::MissionDebriefed { heat_added: 3, .. }))
        );
        assert_eq!(c.support(), None);
        let third = witness(&mut c, 4);
        let events = c.debrief_with(&third, Testimony(Suppress)).unwrap();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, CityEvent::MissionDebriefed { heat_added: 4, .. }))
        );
    }

    #[test]
    fn panorama_never_pays_injuries_and_can_be_replaced_on_the_following_report() {
        let (mut c, _) = Campaign::new(prototype_districts(), 1);
        let r = witness(&mut c, 0);
        c.debrief_with(&r, Testimony(Panorama)).unwrap();
        let mut second = witness(&mut c, 2);
        second.injury_cost = 21;
        let dry = c.clone();
        let events = c.debrief_with(&second, Testimony(Pax)).unwrap();
        // Half of 30 is 15. Half of 21 rounded up is 11, so only 4 is eligible.
        assert!(events.contains(&CityEvent::SupportSettled {
            support: SourceProtection,
            saved: 4
        }));
        assert!(events.iter().any(|event| matches!(
            event,
            CityEvent::MissionDebriefed {
                cover_up_paid: 11,
                ..
            }
        )));
        assert_eq!(c.support(), Some(PaxLead));
        let mut dry = dry;
        second.injury_cost = 0;
        let events = dry.debrief_with(&second, Testimony(Suppress)).unwrap();
        assert!(events.contains(&CityEvent::SupportSettled {
            support: SourceProtection,
            saved: 10
        }));
        assert_eq!(dry.support(), None);
    }

    #[test]
    fn senate_stipend_is_immediate_but_protection_is_only_for_the_next_case() {
        let (mut c, _) = Campaign::new(prototype_districts(), 1);
        let r = witness(&mut c, EXPOSE_AT);
        let first = c.debrief_with(&r, Testimony(Senate)).unwrap();
        assert!(first.iter().any(|e| matches!(
            e,
            CityEvent::Expose {
                funding_cut: 60,
                ..
            }
        )));
        assert_eq!(c.funding(), START_FUNDING + 20 + 10 - 15 - 60 + DAILY_GRANT);
        let mut next = witness(&mut c, EXPOSE_AT);
        let mut quiet = c.clone();
        let events = c.debrief_with(&next, Testimony(Suppress)).unwrap();
        assert!(events.iter().any(|e| matches!(
            e,
            CityEvent::Expose {
                funding_cut: 30,
                ..
            }
        )));
        assert!(events.contains(&CityEvent::SupportSettled {
            support: SenateCover,
            saved: 30
        }));
        assert_eq!(c.support(), None);
        next.heat_added = 0;
        next.cover_up_cost = 0;
        next.public_witnesses = 0;
        let events = quiet.debrief(&next).unwrap();
        assert!(events.contains(&CityEvent::SupportSettled {
            support: SenateCover,
            saved: 0
        }));
        assert_eq!(quiet.support(), None);
    }
}

#[test]
fn senate_probation_extends_without_ending_play_and_a_good_quarter_clears_it() {
    use sim::city::{FORECAST_LEAD, QUARTER_DAYS, Verdict};
    // This seed ignores 134 calls yet has not alienated the Senate on day 90.
    let (mut city, _) = Campaign::new(prototype_districts(), 4);
    let mut expired = 0;
    for day in 1..=QUARTER_DAYS * 2 {
        let events = city.wait().expect("waiting remains legal");
        expired += events
            .iter()
            .filter(|e| matches!(e, CityEvent::IncidentIgnored { .. }))
            .count() as u32;
        let briefing = events.iter().find_map(|e| match e {
            CityEvent::SenateForecast(r) => Some(*r),
            _ => None,
        });
        assert_eq!(
            briefing.is_some(),
            day % QUARTER_DAYS == QUARTER_DAYS - FORECAST_LEAD
        );
        if let Some(r) = briefing {
            assert_eq!(r, city.senate_review());
            assert_eq!(r.vote_day, day + FORECAST_LEAD);
            assert!(r.neglect());
        }
        if day % QUARTER_DAYS == 0 {
            let vote = city.last_vote().expect("completed vote");
            assert!(events.contains(&CityEvent::SenateVote(vote)));
            assert_eq!(vote.review.quarter.expired, expired);
            assert_eq!(vote.review.vote_day, day);
            assert_eq!(vote.review.quarter.days, QUARTER_DAYS);
            if day == QUARTER_DAYS {
                assert!(vote.review.standing > sim::city::HOSTILE);
                assert_eq!(vote.verdict, Verdict::Probation);
            } else {
                assert_eq!(vote.verdict, Verdict::Extended);
            }
            assert_eq!(city.senate_review().quarter, Default::default());
            assert_eq!(city.senate_review().vote_day, day + QUARTER_DAYS);
            expired = 0;
        }
        assert_eq!(city.on_probation(), day >= QUARTER_DAYS);
        assert_eq!(city.funding(), START_FUNDING + day as i32 * DAILY_GRANT);
    }
    for _ in 0..QUARTER_DAYS {
        let plan = city
            .launch(open(&city))
            .expect("probation permits dispatch");
        city.debrief(&report(&plan, 0, 0)).expect("successful case");
    }
    let vote = city.last_vote().expect("third vote");
    assert_eq!(vote.review.quarter.wins, QUARTER_DAYS as u32);
    assert_eq!(vote.verdict, Verdict::Cleared);
    assert!(!city.on_probation());
}

#[test]
fn senate_counts_closed_cases_and_settled_balances_once() {
    let (mut city, _) = Campaign::prototype();
    let plan = city.launch(open(&city)).expect("first call");
    let mut loss = report(&plan, 0, 500);
    loss.outcome = Some(Outcome::EnemyWon);
    city.debrief(&loss).expect("defeat");
    let first = city.senate_review().quarter;
    assert_eq!((first.wins, first.defeats, first.debt_days), (0, 1, 1));
    assert!(city.debrief(&loss).is_err());
    assert_eq!(city.senate_review().quarter, first);
    let plan = city.launch(open(&city)).expect("next case");
    let events = city.debrief(&report(&plan, 0, 0)).expect("victory");
    let second = city.senate_review().quarter;
    assert_eq!((second.wins, second.defeats, second.debt_days), (1, 1, 2));
    assert_eq!(
        second.expired,
        first.expired
            + events
                .iter()
                .filter(|e| matches!(e, CityEvent::IncidentIgnored { .. }))
                .count() as u32
    );
}

#[test]
fn senate_needs_a_shortfall_hostility_and_another_concern_or_complete_neglect() {
    use sim::city::{HOSTILE, Quarter, SenateReview};
    let mut r = SenateReview {
        vote_day: 90,
        standing: HOSTILE,
        secrecy: 100,
        quarter: Quarter {
            days: 60,
            wins: 10,
            defeats: 10,
            expired: 10,
            debt_days: 30,
        },
        outbreaks: 2,
        districts: 4,
    };
    assert_eq!(r.quarter.wins_needed(), 0);
    r.quarter.expired += 1;
    assert!(!r.adverse());
    assert_eq!(r.quarter.wins_needed(), 1);
    r.quarter.expired += 2;
    assert_eq!(r.quarter.wins_needed(), 2);
    r.quarter.debt_days += 1;
    assert!(r.adverse());
    r.quarter.debt_days = 0;
    r.outbreaks = 3;
    assert!(r.adverse());
    r.outbreaks = 0;
    r.secrecy = sim::pressure::PANIC_LEVEL;
    assert!(r.adverse());
    r.standing += 1;
    assert!(!r.adverse());
    r.standing = HOSTILE;
    r.quarter.wins += r.quarter.wins_needed();
    assert!(!r.adverse());
    r.quarter = Quarter::default();
    assert!(!r.adverse());
}
