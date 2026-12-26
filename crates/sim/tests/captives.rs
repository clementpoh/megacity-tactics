//! What becomes of enemies brought home alive (ADR 0027): places to hold them, handing
//! them back, ransom, sale, and the studies that leave with them.

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::unwrap_used, clippy::panic)]

use proptest::prelude::*;
use sim::{
    battle::{Captive, HeatOrgan, Outcome, UnitKind},
    city::*,
    civilians::Nature,
    grid::FactionId,
    headquarters::Room,
    heat::DistrictId,
    prototype_map::BIOTECH_HOUSE,
    results::{Disclosure, MissionReport, StandingChange},
    scrutiny::Band,
    sites::{Building, PANORAMA, SENATE, SKYWARD},
    soldiers::Service,
    turn::UnitId,
};
use std::collections::BTreeMap;

const STOKER: UnitKind = UnitKind::Stoker(HeatOrgan::Unknown);
const CREATURES: [UnitKind; 5] = [
    UnitKind::Silt,
    UnitKind::Window,
    STOKER,
    UnitKind::Vatborn,
    UnitKind::Bulwark,
];

/// Long enough to restore every room before the Vatborn escapes.
const LATE: u64 = 30;

/// A clean win that brings `kinds` home alive.
fn report(plan: &MissionPlan, kinds: &[UnitKind]) -> MissionReport {
    MissionReport {
        gear: None,
        captives: kinds
            .iter()
            .zip(10..)
            .map(|(&kind, id)| Captive {
                unit: UnitId(id),
                kind,
                large: kind == UnitKind::Bulwark,
            })
            .collect(),
        assistance: vec![],
        encounters: Default::default(),
        field: None,
        soldiers: plan
            .lineup
            .into_iter()
            .flat_map(|l| l.members())
            .map(|before| Service::returned(before, 0, false))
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
            from_outcome: 0,
            from_deaths: 0,
            from_missing: 0,
            from_collateral: 0,
        },
        scrutiny: 0,
        heat_added: 0,
        press_on_site: false,
        scrutiny_band: Band::of(0),
        cover_up_cost: 0,
    }
}

fn open(c: &Campaign) -> DistrictId {
    let mut districts = c.districts().iter().map(|d| d.id);
    districts.find(|&d| c.incident(d).is_some()).unwrap()
}

/// Win the first open case and file it, returning the news.
fn capture(c: &mut Campaign, kinds: &[UnitKind]) -> (MissionPlan, Vec<CityEvent>) {
    let plan = c.launch(open(c)).unwrap();
    let news = c.debrief(&report(&plan, kinds)).unwrap();
    (plan, news)
}

fn holding(kinds: &[UnitKind]) -> Campaign {
    let (mut c, _) = Campaign::prototype();
    capture(&mut c, kinds);
    c
}

fn first(c: &Campaign) -> Held {
    c.captives()[0]
}

/// Restore every room up to Containment, taking no cases.
fn with_containment() -> Campaign {
    restored(PROTOTYPE_SEED)
}

fn restored(seed: u64) -> Campaign {
    let (mut c, _) = Campaign::new(prototype_districts(), seed);
    c.preserve_escape_from(LATE);
    for room in [Room::Quarters, Room::Laboratory, Room::Containment] {
        while c.funding() < room.price() {
            c.wait().unwrap();
        }
        c.restore(room).unwrap();
        for _ in 0..room.days() {
            c.wait().unwrap();
        }
    }
    assert_eq!(c.containment(), (0, CONTAINMENT_PLACES));
    while !c.districts().iter().any(|d| c.incident(d.id).is_some()) {
        c.wait().unwrap();
    }
    c
}

#[test]
fn captives_arrive_with_the_filed_report() {
    let (mut c, _) = Campaign::prototype();
    let (plan, news) = capture(&mut c, &[UnitKind::Standard, UnitKind::Silt]);
    assert!(news.contains(&CityEvent::CaptivesTaken { count: 2 }));
    let [gunman, silt] = c.captives() else {
        panic!("two captives")
    };
    assert_ne!(gunman.id, silt.id);
    assert_eq!(silt.owner, None);
    assert_eq!(silt.district, plan.district);

    let employer = gunman.owner.unwrap();
    assert_ne!(employer, plan.context.district_owner);
    assert_ne!(employer, SENATE);
    assert_ne!(Some(employer), plan.team);

    let (mut quiet, _) = Campaign::prototype();
    let (_, news) = capture(&mut quiet, &[]);
    assert!(quiet.captives().is_empty());
    assert!(
        !news
            .iter()
            .any(|e| matches!(e, CityEvent::CaptivesTaken { .. }))
    );
}

#[test]
fn without_a_cell_the_day_waits_until_the_captive_is_settled() {
    let mut c = holding(&[UnitKind::Silt]);
    let before = c.clone();
    assert_eq!(c.containment(), (1, 0));
    assert_eq!(c.wait(), Err(CityError::NoCell));
    let next = open(&c);
    assert_eq!(c.launch(next), Err(CityError::NoCell));
    assert_eq!(c, before);
    let id = first(&c).id;
    c.settle_captive(id, Fate::PutDown).unwrap();
    assert!(c.wait().is_ok());
}

#[test]
fn containment_holds_four_and_a_large_body_takes_two_places() {
    let mut c = with_containment();
    capture(
        &mut c,
        &[UnitKind::Bulwark, UnitKind::Silt, UnitKind::Standard],
    );
    assert_eq!(c.containment(), (4, CONTAINMENT_PLACES));
    c.clone().wait().unwrap();
    let mut over = with_containment();
    capture(
        &mut over,
        &[UnitKind::Bulwark, UnitKind::Bulwark, UnitKind::Silt],
    );
    assert_eq!(over.wait(), Err(CityError::NoCell));
}

#[test]
fn a_held_horror_adds_spread_each_day_and_exposure_but_a_person_does_not() {
    for (kind, spread, exposure) in [
        (UnitKind::Silt, HELD_SPREAD, HELD_EXPOSURE),
        (UnitKind::Standard, 0, 0),
    ] {
        let mut c = with_containment();
        let (plan, _) = capture(&mut c, &[kind]);
        assert_eq!(c.researcher_exposure(), exposure);
        // A case left unanswered elsewhere cannot reach this district's figure today.
        let before = c.conditions(plan.district).spread;
        c.wait().unwrap();
        assert_eq!(c.conditions(plan.district).spread, before + spread);
    }
}

#[test]
fn an_owner_thanks_us_for_a_return_and_pays_a_ransom() {
    for kind in [UnitKind::Vatborn, UnitKind::Bulwark] {
        let c = holding(&[kind]);
        let held = first(&c);
        assert!(held.crew.is_none() && c.client_known(held));
        let owner = held.owner.unwrap();
        for (fate, standing, funds) in [
            (Fate::Return, CAPTIVE_RETURN_STANDING, 0),
            (Fate::Ransom, RANSOM_STANDING, held.ransom()),
        ] {
            let mut after = c.clone();
            after.settle_captive(held.id, fate).unwrap();
            assert_eq!(after.standing(owner), c.standing(owner) + standing);
            assert_eq!(after.funding(), c.funding() + funds);
            assert_eq!(after.secrecy(), c.secrecy());
            assert!(after.captives().is_empty());
        }
    }
}

#[test]
fn a_group_pays_for_its_own_and_its_client_owes_nothing() {
    let mut c = in_the_cells(&[UnitKind::Standard, UnitKind::Standard]);
    let [talker, other] = [c.captives()[0], c.captives()[1]];
    let crew = c.captives()[0].crew;
    assert!(crew.is_some() && crew == other.crew);
    let standings = |c: &Campaign| -> Vec<i32> {
        let teams = sim::factions::TEAMS.iter();
        teams.map(|&f| c.standing(f)).collect()
    };
    let ransom = |c: &Campaign| {
        let mut after = c.clone();
        after.settle_captive(other.id, Fate::Ransom).unwrap();
        assert_eq!(after.funding(), c.funding() + other.ransom());
        assert_eq!(standings(&after), standings(c));
    };

    // Until somebody talks, no choice can say who the client is.
    assert!(!c.client_known(other));
    assert_eq!(
        c.settle_captive(other.id, Fate::Return),
        Err(CityError::NoCaptive)
    );
    ransom(&c);

    // One statement opens the way back for everyone on the raid, even once it is used.
    c.question(talker.id).unwrap();
    c.wait().unwrap();
    let statement = c.statements()[0];
    assert_eq!(statement.crew, crew);
    let talked = crew.map(Milestone::Talked).unwrap();
    assert_eq!(c.reached(talked), Some(c.day()), "the Daybook hears of it");
    c.use_statement(statement.id, StatementUse::Share).unwrap();
    for held in [talker, other] {
        assert!(c.client_known(held));
        assert!(c.fates(held.id).contains(&Fate::Return));
    }
    ransom(&c);
}

#[test]
fn a_mission_recalled_to_the_old_rules_keeps_an_open_employer() {
    let (mut c, _) = Campaign::prototype();
    c.launch(open(&c)).unwrap();
    let named = c.play_without(sim::city::Rule::Goods).unwrap();
    assert!(named.crew.is_some());
    assert_eq!(named.start().battle().unwrap().crew(), named.crew);
    let plan = c.play_without(sim::city::Rule::Crew).unwrap();
    assert_eq!(
        plan,
        MissionPlan {
            crew: None,
            ..named
        }
    );
    assert_eq!(
        sim::replay::state_hash(&plan.start()),
        sim::replay::state_hash(&named.start()),
        "a name changes nothing in the fight"
    );
    c.debrief(&report(&plan, &[UnitKind::Standard])).unwrap();
    let held = first(&c);
    let before = c.standing(held.owner.unwrap());
    assert!(c.client_known(held));
    assert!(c.fates(held.id).contains(&Fate::Return));
    c.settle_captive(held.id, Fate::Ransom).unwrap();
    assert_eq!(c.standing(held.owner.unwrap()), before + RANSOM_STANDING);
}

#[test]
fn a_wild_horror_can_only_be_kept_sold_or_put_down() {
    for kind in [UnitKind::Silt, UnitKind::Window, STOKER] {
        let mut c = holding(&[kind]);
        let id = first(&c).id;
        assert_eq!(
            c.fates(id),
            [
                Fate::Sell(BIOTECH_HOUSE),
                Fate::Sell(PANORAMA),
                Fate::Sell(SKYWARD),
                Fate::PutDown
            ]
        );
        let before = c.clone();
        for fate in [Fate::Return, Fate::Ransom, Fate::Sell(SENATE)] {
            assert_eq!(c.settle_captive(id, fate), Err(CityError::NoCaptive));
        }
        assert_eq!(c, before);
    }
}

#[test]
fn selling_a_horror_leaks_the_secret_and_spreads_where_the_buyer_lives() {
    for (buyer, site, spread) in [
        (BIOTECH_HOUSE, Building::Amarant, SALE_SPREAD),
        (PANORAMA, Building::Panorama, SALE_SPREAD),
        (SKYWARD, Building::Skyward, SKYWARD_SPREAD),
    ] {
        let mut c = holding(&[UnitKind::Window]);
        let held = first(&c);
        let before = c.clone();
        c.settle_captive(held.id, Fate::Sell(buyer)).unwrap();
        assert_eq!(c.funding(), before.funding() + held.price(buyer));
        assert_eq!(c.secrecy(), before.secrecy() - SALE_SECRECY);
        let at = site.district();
        assert_eq!(
            c.conditions(at).spread,
            before.conditions(at).spread + spread
        );
        assert!(held.price(SKYWARD) > held.price(PANORAMA));
    }
}

#[test]
fn a_person_is_sold_to_the_people_they_raided_and_their_employer_finds_out() {
    let mut c = holding(&[UnitKind::Standard]);
    let held = first(&c);
    let owner = held.owner.unwrap();
    assert_eq!(
        c.fates(held.id),
        [Fate::Ransom, Fate::Sell(held.host)],
        "nobody has said whose they are"
    );
    let before = c.clone();
    c.settle_captive(held.id, Fate::Sell(held.host)).unwrap();
    assert!(held.price(held.host) > held.ransom());
    assert_eq!(c.funding(), before.funding() + held.price(held.host));
    assert_eq!(
        c.standing(owner),
        before.standing(owner) + SOLD_AWAY_STANDING
    );
    assert_eq!(c.secrecy(), before.secrecy());
    for d in c.districts() {
        assert_eq!(c.conditions(d.id), before.conditions(d.id));
    }
}

#[test]
fn amarant_property_sold_elsewhere_offends_amarant() {
    let mut c = holding(&[UnitKind::Bulwark]);
    let id = first(&c).id;
    assert!(!c.fates(id).contains(&Fate::Sell(BIOTECH_HOUSE)));
    let before = c.standing(BIOTECH_HOUSE);
    c.settle_captive(id, Fate::Sell(PANORAMA)).unwrap();
    assert_eq!(c.standing(BIOTECH_HOUSE), before + SOLD_AWAY_STANDING);
}

#[test]
fn a_hostile_faction_buys_nothing_but_still_takes_its_own_back() {
    let mut c = holding(&[
        UnitKind::Bulwark,
        UnitKind::Bulwark,
        UnitKind::Bulwark,
        UnitKind::Silt,
    ]);
    let ids: Vec<_> = c.captives().iter().map(|h| h.id).collect();
    for &id in &ids[..2] {
        c.settle_captive(id, Fate::Sell(PANORAMA)).unwrap();
    }
    assert!(c.standing(BIOTECH_HOUSE) <= HOSTILE);
    assert!(!c.fates(ids[3]).contains(&Fate::Sell(BIOTECH_HOUSE)));
    assert!(c.fates(ids[2]).contains(&Fate::Return));
}

/// Wait for the Vatborn, answer the call and bring it home alive.
fn escape(mut c: Campaign, choice: SpecimenChoice) -> Campaign {
    let d = Building::Amarant.district();
    let breach = |c: &Campaign| {
        c.incident(d)
            .is_some_and(|i| i.graft == Some(Graft::Vatborn))
    };
    for _ in 0..60 {
        if breach(&c) {
            break;
        }
        c.wait().unwrap();
    }
    assert!(breach(&c));
    let plan = c.launch(d).unwrap();
    let report = report(&plan, &[UnitKind::Vatborn]);
    c.file_report(&report, Disclosure::Suppress, Some(choice))
        .unwrap();
    c
}

#[test]
fn a_vatborn_handed_back_in_the_report_never_reaches_the_cells() {
    assert!(
        escape(Campaign::prototype().0, SpecimenChoice::Return)
            .captives()
            .is_empty()
    );
    let kept = escape(Campaign::prototype().0, SpecimenChoice::Retain);
    assert!(first(&kept).sample);
    assert!(matches!(kept.vatborn_research(), Research::Recovered(_)));
}

#[test]
fn an_unfinished_study_leaves_with_its_captive_unless_the_body_stays() {
    let c = escape(Campaign::prototype().0, SpecimenChoice::Retain);
    let id = first(&c).id;
    for fate in c.fates(id) {
        let mut after = c.clone();
        after.settle_captive(id, fate).unwrap();
        let expected = if fate == Fate::PutDown {
            c.vatborn_research()
        } else {
            Research::Missing
        };
        assert_eq!(after.vatborn_research(), expected, "{fate:?}");
    }
}

#[test]
fn a_finished_study_survives_the_sale() {
    let mut c = escape(with_containment(), SpecimenChoice::Retain);
    c.study_vatborn().unwrap();
    c.wait().unwrap();
    assert!(matches!(c.vatborn_research(), Research::Complete(_)));
    let id = first(&c).id;
    c.settle_captive(id, Fate::Sell(SKYWARD)).unwrap();
    assert!(matches!(c.vatborn_research(), Research::Complete(_)));
}

#[test]
fn nobody_is_settled_during_a_mission_or_twice() {
    let mut c = with_containment();
    capture(&mut c, &[UnitKind::Silt]);
    let id = first(&c).id;
    let district = open(&c);
    let mut away = c.clone();
    away.launch(district).unwrap();
    assert_eq!(
        away.settle_captive(id, Fate::PutDown),
        Err(CityError::MissionUnderway)
    );
    c.settle_captive(id, Fate::PutDown).unwrap();
    assert_eq!(
        c.settle_captive(id, Fate::PutDown),
        Err(CityError::NoCaptive)
    );
}

proptest! {
    /// Whatever comes home, some choice always clears the cells so the day can go on.
    #[test]
    fn a_captive_can_always_be_settled(picks in prop::collection::vec((0_usize..6, 0_usize..8), 1..8)) {
        let kinds: Vec<_> = picks
            .iter()
            .map(|&(k, _)| *CREATURES.get(k).unwrap_or(&UnitKind::Standard))
            .collect();
        let mut c = holding(&kinds);
        for (_, choice) in picks {
            let id = first(&c).id;
            let fates = c.fates(id);
            prop_assert!(!fates.is_empty());
            c.settle_captive(id, fates[choice % fates.len()]).unwrap();
        }
        prop_assert!(c.captives().is_empty());
        prop_assert!(c.wait().is_ok());
    }
}

#[test]
fn employers_vary_between_cases() {
    let employers: std::collections::BTreeSet<Option<FactionId>> = (1..20)
        .map(|seed| {
            let (mut c, _) = Campaign::new(prototype_districts(), seed);
            capture(&mut c, &[UnitKind::Standard]);
            first(&c).owner
        })
        .collect();
    assert!(employers.len() > 2 && !employers.contains(&None));
}

/// Bring `kinds` back to a house with room for them, then let the news settle.
fn in_the_cells(kinds: &[UnitKind]) -> Campaign {
    let mut c = with_containment();
    capture(&mut c, kinds);
    c
}

#[test]
fn a_questioned_gunman_names_the_employer_once_for_the_whole_raid() {
    let mut c = in_the_cells(&[UnitKind::Standard, UnitKind::Standard]);
    let [talker, silent] = [c.captives()[0], c.captives()[1]];
    let before = c.clone();
    c.question(talker.id).unwrap();
    assert_eq!(c.funding(), before.funding());
    assert_eq!(c.researcher_exposure(), before.researcher_exposure());
    assert_eq!(c.questioning(talker.id), Some(QUESTION_DAYS));
    // The other one was hired for the same job.
    assert_eq!(c.question(silent.id), Err(CityError::NothingToLearn));
    assert!(c.statements().is_empty());

    let news = c.wait().unwrap();
    let (accused, recipient) = (talker.owner.unwrap(), talker.host);
    assert!(news.contains(&CityEvent::CaptiveTalked { accused, recipient }));
    let [statement] = c.statements() else {
        panic!("one statement")
    };
    assert_eq!(
        (statement.accused, statement.recipient),
        (accused, recipient)
    );
    for id in [talker.id, silent.id] {
        assert_eq!(c.question(id), Err(CityError::NothingToLearn));
    }

    // Handing back someone who has talked earns less. The silent one is worth the same.
    for (id, thanks) in [
        (talker.id, TALKED_RETURN_STANDING),
        (silent.id, CAPTIVE_RETURN_STANDING),
    ] {
        let before = c.standing(accused);
        c.settle_captive(id, Fate::Return).unwrap();
        assert_eq!(c.standing(accused), before + thanks);
    }
    assert_eq!(c.statements().len(), 1, "it outlives the captive");
}

#[test]
fn a_statement_is_shared_or_sold_back_once() {
    // Weeks of unanswered calls sour most factions, and a sour one pays for nothing.
    let mut offers = std::collections::BTreeMap::new();
    for seed in 1..20 {
        let mut c = restored(seed);
        capture(&mut c, &[UnitKind::Standard]);
        c.question(first(&c).id).unwrap();
        c.wait().unwrap();
        let s = c.statements()[0];
        let pays = c.statement_uses(s.id).contains(&StatementUse::Silence);
        assert_eq!(pays, c.standing(s.accused) > HOSTILE);
        offers.insert(pays, c);
    }
    assert_eq!(offers.len(), 2);
    let c = offers.remove(&true).unwrap();
    let s = c.statements()[0];

    let mut shared = c.clone();
    shared.use_statement(s.id, StatementUse::Share).unwrap();
    assert_eq!(
        shared.standing(s.recipient),
        c.standing(s.recipient) + SHARED_STANDING
    );
    assert_eq!(
        shared.standing(s.accused),
        c.standing(s.accused) + ACCUSED_STANDING
    );
    assert_eq!(
        (shared.funding(), shared.secrecy()),
        (c.funding(), c.secrecy())
    );

    let mut quiet = c.clone();
    quiet.use_statement(s.id, StatementUse::Silence).unwrap();
    assert_eq!(quiet.funding(), c.funding() + s.price());
    assert_eq!(
        quiet.standing(s.accused),
        c.standing(s.accused) + SILENCE_STANDING
    );
    assert_eq!(quiet.standing(s.recipient), c.standing(s.recipient));

    for mut used in [shared, quiet] {
        assert!(used.statements().is_empty());
        assert_eq!(
            used.use_statement(s.id, StatementUse::Share),
            Err(CityError::NoStatement)
        );
    }
}

#[test]
fn a_captive_who_leaves_before_the_day_ends_says_nothing() {
    let mut c = in_the_cells(&[UnitKind::Standard, UnitKind::Standard]);
    let [leaves, stays] = [c.captives()[0].id, c.captives()[1].id];
    c.question(leaves).unwrap();
    c.settle_captive(leaves, Fate::Ransom).unwrap();
    assert_eq!(
        c.can_question(stays),
        Ok(()),
        "somebody else can still talk"
    );
    c.wait().unwrap();
    assert!(c.statements().is_empty());
}

#[test]
fn nobody_can_be_questioned_without_containment() {
    let mut c = holding(&[UnitKind::Standard]);
    let before = c.clone();
    assert_eq!(c.question(first(&c).id), Err(CityError::NoCell));
    assert_eq!(c, before);
}

/// Hold a Window whose body has already been studied.
fn studied_window() -> Campaign {
    let mut c = in_the_cells(&[UnitKind::Window]);
    let id = first(&c).id;
    assert_eq!(c.question(id), Err(CityError::StudyFirst));
    while c.funding() < 2 * STUDY_COST {
        c.wait().unwrap();
    }
    c.research(sim::projects::Project::WindowAutopsy).unwrap();
    c.wait().unwrap();
    c
}

#[test]
fn watching_a_live_creature_is_a_second_stage_of_its_study() {
    let mut c = studied_window();
    let held = first(&c);
    let before = c.clone();
    c.question(held.id).unwrap();
    assert_eq!(c.funding(), before.funding() - STUDY_COST);
    assert_eq!(
        c.researcher_exposure(),
        before.researcher_exposure() + STUDY_EXPOSURE
    );
    assert_eq!(
        c.conditions(held.district).spread,
        before.conditions(held.district).spread + STUDY_SPREAD
    );
    let exposure = c.researcher_exposure();
    let news = c.wait().unwrap();
    assert!(news.contains(&CityEvent::LiveFindingFiled(LiveFinding::Window)));
    assert!(c.learned(LiveFinding::Window));
    assert_eq!(c.researcher_exposure(), exposure);
    assert_eq!(c.question(held.id), Err(CityError::NothingToLearn));
    c.settle_captive(held.id, Fate::PutDown).unwrap();
    assert!(c.learned(LiveFinding::Window), "findings are permanent");
}

/// The case boards read the finding instead of storing a copy (ADR 0016).
#[test]
fn a_watched_stoker_is_evidence_about_the_power_draw() {
    use sim::boards::{Clue, Thread};
    let mut c = with_containment();
    let stoker = |c: &Campaign| {
        let mut ids = c.districts().iter().map(|d| d.id);
        ids.find(|&d| c.stoker_intel(d).is_some() && c.closed_for(d).is_none())
    };
    let source = loop {
        match stoker(&c) {
            Some(d) => break d,
            None => c.wait().unwrap(),
        };
    };
    let plan = c.launch(source).unwrap();
    c.debrief(&report(&plan, &[STOKER])).unwrap();
    while c.study_heat_organ().is_err() {
        c.wait().unwrap();
    }
    c.wait().unwrap();
    while c.question(first(&c).id).is_err() {
        c.wait().unwrap();
    }
    let clue = (Clue::LiveStoker, source);
    assert!(
        !c.evidence().contains(&clue),
        "nobody has finished watching"
    );
    c.wait().unwrap();
    c.settle_captive(first(&c).id, Fate::PutDown).unwrap();
    assert!(c.evidence().contains(&clue));
    assert_eq!(Clue::LiveStoker.answers(), Some(Thread::Demand));
}

#[test]
fn a_watched_window_counts_the_others_at_each_open_case() {
    let mut c = studied_window();
    let quiet = c.clone();
    c.question(first(&c).id).unwrap();
    c.wait().unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..12 {
        for d in c.districts().to_vec() {
            assert!(quiet.case_signs(d.id).is_empty());
            if c.incident(d.id).is_none() || c.closed_for(d.id).is_some() {
                assert!(c.incident(d.id).is_some() || c.case_signs(d.id).is_empty());
                continue;
            }
            // Read from the map, and true of the mission that leaves today.
            let signs = c.case_signs(d.id);
            let state = c.clone().launch(d.id).unwrap().start();
            let battle = state.battle().unwrap();
            let people = battle.crowd().present().iter();
            let there = battle
                .units()
                .filter(|u| u.kind() == UnitKind::Window)
                .count()
                + people.filter(|p| p.nature() == Nature::Window).count();
            assert_eq!(
                signs,
                [(LiveFinding::Window, there)],
                "nobody watched a Silt"
            );
            seen.insert(there);
        }
        c.wait().unwrap();
    }
    assert!(!seen.is_empty());
}

#[test]
fn a_watched_vatborn_is_proof_against_amarant() {
    let mut c = escape(with_containment(), SpecimenChoice::Retain);
    let id = first(&c).id;
    assert_eq!(c.question(id), Err(CityError::StudyFirst));
    c.study_vatborn().unwrap();
    c.wait().unwrap();
    c.question(id).unwrap();
    c.wait().unwrap();
    let s = c.statements()[0];
    assert!(s.horror);
    assert_eq!((s.accused, s.recipient), (BIOTECH_HOUSE, SENATE));
    let mut shared = c.clone();
    shared.use_statement(s.id, StatementUse::Share).unwrap();
    assert_eq!(shared.secrecy(), c.secrecy() - SALE_SECRECY);
    // Keeping the Vatborn already cost most of the goodwill Amarant had.
    let pays = c.statement_uses(s.id).contains(&StatementUse::Silence);
    assert_eq!(pays, c.standing(BIOTECH_HOUSE) > HOSTILE);
}

#[test]
fn a_bulwark_has_nothing_to_show_yet() {
    let mut c = in_the_cells(&[UnitKind::Bulwark]);
    assert_eq!(c.question(first(&c).id), Err(CityError::NothingToLearn));
}
