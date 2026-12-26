//! Trading research to factions, and what they do with it (ADR 0016, "Sharing").
#![allow(clippy::unwrap_used, clippy::panic)]

use proptest::prelude::*;
use sim::{
    battle::{Side, Unit, UnitKind},
    city::*,
    equipment::{Armour, Backpack, Belt, Item, MainWeapon, Pouch, Secondary},
    grid::FactionId,
    headquarters::Room,
    issue::{Gifts, Grade, Issue},
    projects::{Project, Track},
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
    ranged::{MARKSMAN_RIFLE, PISTOL},
    sites::{CAISSON, PANORAMA, PAX, RESERVE, SENATE},
};

fn seeded(seed: u64) -> Campaign {
    Campaign::new(prototype_districts(), seed).0
}

fn wait(c: &mut Campaign, days: u64) -> Vec<CityEvent> {
    (0..days).flat_map(|_| c.wait().unwrap()).collect()
}

/// Pay for a project and see it through.
fn finish(c: &mut Campaign, project: Project) {
    while c.funding() < project.cost() {
        c.wait().unwrap();
    }
    c.research(project).unwrap();
    wait(c, project.days());
    assert!(c.researched(project));
}

fn workshop(c: &mut Campaign) {
    for room in [Room::Quarters, Room::Workshop] {
        while c.restore(room).is_err() {
            c.wait().unwrap();
        }
        wait(c, room.days());
    }
}

const WEAVE: Knowledge = Knowledge::Project(Project::Composites);
const SIGNALS: Knowledge = Knowledge::Project(Project::Signals);

fn resold(news: &[CityEvent]) -> Option<FactionId> {
    news.iter().find_map(|e| match e {
        CityEvent::FindingSoldOn { buyer, .. } => Some(*buyer),
        _ => None,
    })
}

#[test]
fn a_finding_pays_once_in_funds_favour_or_gear() {
    let (mut c, _) = Campaign::prototype();
    let refused = c.share(WEAVE, PAX, Payment::Funds);
    assert_eq!(refused, Err(CityError::NoProject));
    finish(&mut c, Project::Composites);
    assert_eq!(c.findings().collect::<Vec<_>>(), [WEAVE]);

    let mut paid = c.clone();
    paid.share(WEAVE, PAX, Payment::Funds).unwrap();
    assert_eq!(paid.funding(), c.funding() + WEAVE.price());
    assert_eq!(paid.standing(PAX), c.standing(PAX));

    let mut liked = c.clone();
    liked.share(WEAVE, PAX, Payment::Favour).unwrap();
    assert_eq!(liked.funding(), c.funding());
    assert_eq!(liked.standing(PAX), c.standing(PAX) + WEAVE.favour());

    let pistol = Item::Secondary(Secondary::SuppressedPistol);
    assert_eq!(c.spare(PAX), Some(pistol));
    let mut armed = c.clone();
    armed.share(WEAVE, PAX, Payment::Gear).unwrap();
    let owned = |c: &Campaign| match c.supply(pistol) {
        Supply::Limited { owned, .. } => owned,
        other => panic!("{other:?}"),
    };
    assert_eq!(owned(&armed), owned(&c) + 1);

    for c in [&mut paid, &mut liked, &mut armed] {
        assert!(c.traded(WEAVE) && c.knows(PAX, WEAVE));
        // The Bureau keeps the armour it made.
        assert!(c.researched(Project::Composites));
        let before = c.clone();
        for faction in [PAX, CAISSON] {
            let again = c.share(WEAVE, faction, Payment::Funds);
            assert_eq!(again, Err(CityError::AlreadyShared));
        }
        assert_eq!(*c, before, "a refusal changes nothing");
    }
}

#[test]
fn only_a_maker_pays_in_gear_and_only_in_what_can_run_out() {
    let (mut c, _) = Campaign::prototype();
    let spare = |c: &Campaign, f| c.spare(f);
    assert_eq!(
        spare(&c, RESERVE),
        Some(Item::Main(MainWeapon::MarksmanRifle))
    );
    assert_eq!(spare(&c, CAISSON), Some(Item::Armour(Armour::Plate)));
    let sealed = Item::Armour(Armour::SealedSuit);
    assert_eq!(spare(&c, WATER_MONOPOLY), Some(sealed));
    let stim = Item::Belt(Pouch::First, Belt::FieldStim);
    assert_eq!(spare(&c, BIOTECH_HOUSE), Some(stim));
    // Of two kinds, the cheaper one.
    let pistol = Item::Secondary(Secondary::SuppressedPistol);
    assert_eq!(spare(&c, PAX), Some(pistol));
    let jammer = Item::Backpack(Backpack::Jammer);
    assert_eq!(spare(&c, PANORAMA), Some(jammer));
    // A faction with nothing better pays with what it sells to anybody.
    let loudhailer = Item::Secondary(Secondary::Loudhailer);
    assert_eq!(spare(&c, SENATE), Some(loudhailer));
    let cell = Item::Belt(Pouch::First, Belt::SpareCell);
    assert_eq!(spare(&c, POWER_UTILITY), Some(cell));
    assert_eq!(spare(&c, FactionId(99)), None);
    finish(&mut c, Project::Signals);
    // The Bureau can wear the Conservancy's suit before it can make one.
    assert_eq!(c.supply(sealed), Supply::Locked(Project::SealedSuit));
    c.share(SIGNALS, WATER_MONOPOLY, Payment::Gear).unwrap();
    assert_eq!(c.supply(sealed), Supply::Limited { free: 1, owned: 1 });

    // With its own pattern the Bureau has no use for more.
    workshop(&mut c);
    finish(&mut c, Project::GunPattern);
    let shotgun = Item::Main(MainWeapon::Shotgun);
    assert_eq!(c.spare(RESERVE), Some(shotgun));
}

#[test]
fn an_owner_is_never_offered_its_own_finding_and_minds_who_gets_it() {
    let owner = |p| Knowledge::Project(p).owner();
    assert_eq!(owner(Project::GunPattern), Some(RESERVE));
    assert_eq!(owner(Project::QuietRounds), Some(PAX));
    assert_eq!(owner(Project::PlatePattern), Some(CAISSON));
    assert_eq!(owner(Project::PlateGraft), Some(BIOTECH_HOUSE));
    assert_eq!(Knowledge::VatbornTissue.owner(), Some(BIOTECH_HOUSE));
    for own in Knowledge::all().filter(|k| matches!(k.track(), Track::Starting | Track::Hybrid)) {
        assert_eq!(own.owner(), None, "{own:?}");
    }

    let (mut c, _) = Campaign::prototype();
    workshop(&mut c);
    finish(&mut c, Project::PlatePattern);
    let plate = Knowledge::Project(Project::PlatePattern);
    assert!(c.knows(CAISSON, plate));
    assert!(!c.takers(plate).contains(&CAISSON));
    let refused = c.can_share(plate, CAISSON, Payment::Funds);
    assert_eq!(refused, Err(CityError::NoTrade));
    let before = c.standing(CAISSON);
    c.share(plate, SENATE, Payment::Funds).unwrap();
    assert_eq!(c.standing(CAISSON), before + EXPOSED_OWNER_STANDING);
}

#[test]
fn a_faction_that_will_not_deal_with_the_bureau_buys_nothing() {
    let (mut c, _) = Campaign::prototype();
    finish(&mut c, Project::Composites);
    // Ignored cases wear down whoever owns the addresses.
    let hostile = loop {
        let gone = |f: &FactionId| c.standing(*f) <= HOSTILE;
        if let Some(f) = sim::factions::TEAMS.into_iter().find(gone) {
            break f;
        }
        c.wait().unwrap();
    };
    assert!(!c.takers(WEAVE).contains(&hostile));
    let refused = c.can_share(WEAVE, hostile, Payment::Favour);
    assert_eq!(refused, Err(CityError::NoTrade));
}

#[test]
fn a_faction_decides_once_whether_to_sell_a_finding_on() {
    let mut sold = 0;
    for seed in 1..=60 {
        let mut c = seeded(seed);
        finish(&mut c, Project::Composites);
        c.share(WEAVE, PAX, Payment::Funds).unwrap();
        let mut kept = c.clone();
        assert_eq!(resold(&wait(&mut c, RESALE_DAYS - 1)), None);
        let buyer = resold(&wait(&mut c, 1));
        let told: Vec<_> = c.audience(WEAVE).map(|(f, how)| (f, how.from)).collect();
        assert!(told.contains(&(PAX, None)));
        assert_eq!(told.len(), 1 + usize::from(buyer.is_some()));
        if let Some(buyer) = buyer {
            sold += 1;
            assert_ne!(buyer, PAX);
            assert!(told.contains(&(buyer, Some(PAX))));
            assert!(!c.gifts_to(buyer).is_empty());
        }
        // Nobody passes it on again.
        assert_eq!(resold(&wait(&mut c, 2 * RESALE_DAYS)), None);
        // The same campaign always goes the same way.
        assert_eq!(resold(&wait(&mut kept, RESALE_DAYS)), buyer);
    }
    assert!((18..=42).contains(&sold), "{sold} of 60 at one in two");
}

#[test]
fn friends_keep_a_confidence_more_often_and_harmless_findings_go_nowhere() {
    let (mut c, _) = Campaign::prototype();
    assert_eq!(c.resale_chance(PAX), RESALE_CHANCE);
    for project in [Project::Signals, Project::Composites, Project::Training] {
        finish(&mut c, project);
    }
    let best = c.takers(WEAVE).into_iter().max_by_key(|&f| c.standing(f));
    let friend = best.unwrap();
    for finding in c.findings().collect::<Vec<_>>() {
        c.share(finding, friend, Payment::Favour).unwrap();
    }
    assert!(c.standing(friend) >= FRIENDLY);
    assert_eq!(c.resale_chance(friend), FRIEND_RESALE_CHANCE);
    let (_, how) = c.audience(SIGNALS).next().unwrap();
    assert_eq!(how.decides, None);
    assert!(!SIGNALS.is_risky() && WEAVE.is_risky());
}

#[test]
fn a_licence_pays_every_week_until_the_holder_sells_it_on() {
    let mut ended = 0;
    for seed in 1..=30 {
        let mut c = seeded(seed);
        finish(&mut c, Project::Composites);
        let mut sold = c.clone();
        sold.share(WEAVE, PAX, Payment::Funds).unwrap();
        let before = c.funding();
        c.share(WEAVE, PAX, Payment::Licence).unwrap();
        assert_eq!(c.funding(), before, "nothing in advance");
        let licence = c.licence(WEAVE).unwrap();
        assert_eq!((licence.holder, licence.due), (PAX, c.day() + LICENCE_DAYS));
        for f in c.takers(WEAVE) {
            let again = c.share(WEAVE, f, Payment::Licence);
            assert_eq!(again, Err(CityError::AlreadyShared), "one holder");
        }

        let mut news = wait(&mut c, LICENCE_DAYS - 1);
        let fees = |news: &[CityEvent]| {
            let fee = |e: &CityEvent| match e {
                CityEvent::LicencePaid { amount, .. } => Some(*amount),
                _ => None,
            };
            news.iter().filter_map(fee).collect::<Vec<_>>()
        };
        assert_eq!(fees(&news), []);
        news.extend(wait(&mut c, 3 * LICENCE_DAYS + 1));
        wait(&mut sold, 4 * LICENCE_DAYS);
        let fee = WEAVE.fee().unwrap();
        if resold(&news).is_some() {
            ended += 1;
            assert_eq!(fees(&news), []);
            assert!(c.licence(WEAVE).is_none());
            let end = CityEvent::LicenceEnded {
                finding: WEAVE,
                holder: PAX,
            };
            assert!(news.contains(&end));
            // Their patrols keep what they learned.
            assert!(!c.gifts_to(PAX).is_empty());
        } else if c.licence(WEAVE).is_some() {
            assert_eq!(fees(&news), [fee; 4]);
            assert_eq!(c.funding(), sold.funding() - WEAVE.price() + 4 * fee);
        }
    }
    assert!(ended > 0 && ended < 30, "{ended}");
}

#[test]
fn only_the_bureaus_own_inventions_can_be_licensed() {
    for finding in Knowledge::all() {
        let Knowledge::Project(project) = finding else {
            assert_eq!(finding.fee(), None);
            continue;
        };
        let invented = matches!(project.track(), Track::Starting | Track::Hybrid);
        assert_eq!(finding.fee().is_some(), invented, "{project:?}");
        // Selling is worth more for the first three weeks, a licence after that.
        if let Some(fee) = finding.fee() {
            assert!(3 * fee <= finding.price() && 4 * fee > finding.price());
        }
    }
    let (mut c, _) = Campaign::prototype();
    workshop(&mut c);
    finish(&mut c, Project::PlatePattern);
    let plate = Knowledge::Project(Project::PlatePattern);
    let refused = c.can_share(plate, PAX, Payment::Licence);
    assert_eq!(refused, Err(CityError::NoTrade));
}

/// The gunman and the rest of a patrol that `employer` sent on the first day.
fn patrol(employer: FactionId, grade: Grade, gifts: Gifts) -> Vec<Unit> {
    let (mut c, _) = Campaign::prototype();
    let mut open = c.districts().iter().map(|d| d.id);
    let district = open.find(|&d| c.incident(d).is_some()).unwrap();
    let mut plan = c.launch(district).unwrap();
    plan.issue = Some(Issue {
        employer,
        grade,
        gifts,
        signature: None,
    });
    let state = plan.start();
    let mut patrol: Vec<_> = state
        .battle()
        .unwrap()
        .units()
        .filter(|u| u.side() == Side::Enemy && u.kind() == UnitKind::Standard)
        .cloned()
        .collect();
    patrol.sort_by_key(|u| u.weapon().is_none());
    patrol
}

#[test]
fn a_shared_project_turns_up_on_the_gunman_of_its_new_owner() {
    let plain = patrol(PAX, Grade::Street, Gifts::default());
    assert_eq!(plain[0].weapon(), Some(PISTOL));
    assert_eq!(plain[0].suit(), Armour::None);

    let all = Gifts::of(Project::ALL);
    let taught = patrol(PAX, Grade::Street, all);
    assert_eq!(taught[0].weapon(), Some(MARKSMAN_RIFLE));
    assert!(taught[0].is_drilled());
    assert_eq!(
        taught[0].armour(),
        Armour::BulwarkPlate.points().max(Armour::Plate.points())
    );
    for (before, after) in plain.iter().zip(&taught).skip(1) {
        assert_eq!(before.weapon(), after.weapon());
        assert_eq!(before.suit(), after.suit(), "only the gunman gets it");
    }
    // A weaker suit never replaces the employer's own.
    let weave = Gifts::of([Project::Composites]);
    assert_eq!(patrol(CAISSON, Grade::Full, weave)[0].suit(), Armour::Plate);
    assert_eq!(patrol(PAX, Grade::Full, weave)[0].suit(), Armour::Composite);
    // Work that a patrol cannot use is no gift.
    assert!(Gifts::of([Project::Signals, Project::QuietRounds]).is_empty());
}

#[test]
fn a_dispatch_meets_what_its_employer_was_given() {
    let (mut c, _) = Campaign::prototype();
    finish(&mut c, Project::Composites);
    let mut open = c.districts().iter().map(|d| d.id).collect::<Vec<_>>();
    open.retain(|&d| c.incident(d).is_some());
    let mut met = 0;
    for d in open {
        let Some(issue) = c.clone().launch(d).unwrap().issue else {
            continue;
        };
        assert!(issue.gifts.is_empty());
        if !c.takers(WEAVE).contains(&issue.employer) {
            continue;
        }
        let mut shared = c.clone();
        shared
            .share(WEAVE, issue.employer, Payment::Favour)
            .unwrap();
        let after = shared.launch(d).unwrap().issue.unwrap();
        assert_eq!(after.employer, issue.employer);
        assert!(after.gifts.has(Project::Composites));
        met += 1;
    }
    assert!(met > 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Whatever is traded, each finding pays once and the cases still open as they would have.
    #[test]
    fn trading_never_pays_twice_or_moves_a_case(
        seed in 1_u64..500,
        picks in prop::collection::vec((0_usize..9, 0_usize..Payment::ALL.len()), 3),
    ) {
        let mut c = seeded(seed);
        for project in [Project::Signals, Project::Training, Project::Composites] {
            finish(&mut c, project);
        }
        let mut quiet = c.clone();
        let mut income = 0;
        for (finding, (who, how)) in c.findings().collect::<Vec<_>>().into_iter().zip(picks) {
            let takers = c.takers(finding);
            let faction = takers[who % takers.len()];
            let gear = c.spare(faction).is_some();
            let payment = Some(Payment::ALL[how]).filter(|&p| gear || p != Payment::Gear);
            let payment = payment.unwrap_or(Payment::Funds);
            c.share(finding, faction, payment).unwrap();
            if payment == Payment::Funds {
                // The first fee comes later than this test looks.
                income += finding.price();
            }
            for f in c.takers(finding) {
                prop_assert!(c.share(finding, f, Payment::Funds).is_err());
            }
        }
        prop_assert_eq!(c.funding(), quiet.funding() + income);
        for _ in 0..3 {
            c.wait().unwrap();
            quiet.wait().unwrap();
            for d in c.districts() {
                let at = |c: &Campaign| c.incident(d.id).map(|i| (i.location, i.task));
                prop_assert_eq!(at(&c), at(&quiet));
            }
        }
    }
}
