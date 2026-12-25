//! The playable research web (ADR 0016): what opens a project, what it costs, and what a
//! finished one gives the stores and the squad.

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::unwrap_used, clippy::panic)]

use proptest::prelude::*;
use sim::{
    battle::{
        BULWARK_HP, Battle, Captive, Command, Outcome, Side, Status, Unit, UnitKind, bulwark_study,
    },
    catalogue::{Card, Encounters, Fact},
    city::*,
    civilians::{Affiliation, Civilian, CivilianId, Nature},
    equipment::{
        Armour, BULWARK_POINTS, Backpack, Belt, COMPOSITE_POINTS, Item, Loadout, MainWeapon, Pouch,
        Secondary,
    },
    events::{Event, apply_with_events_decided},
    fog::Facing,
    grid::{
        Cloud, Embedded, EmbeddedSystem, GridPos, MapPart, Material, PartKind, Surface, TileGrid,
        TileGridBuilder,
    },
    headquarters::Room,
    heat::DistrictId,
    makers::{
        self, CELL_PRICE, CHARGE_PRICE, MARKET_PRICE, Maker, PACK_PRICE, PRICE, RESTRICTED,
        RESTRICTED_DAY, RESTRICTED_PRICE, STIM_PRICE,
    },
    projects::{Briefing, Project, SIGNALS_DAYS, Track},
    ranged::{ShotMode, shot_details},
    replay::{Command as Step, SimState, apply, replay, state_hash},
    results::{MissionReport, StandingChange},
    scrutiny::Band,
    silt::silt,
    sites::{CAISSON, PAX, RESERVE},
    soldiers::{Service, SoldierId},
    staff::WEEK,
    turn::UnitId,
};
use std::collections::BTreeMap;

const AGENT: UnitId = UnitId(1);
const SCOUT: UnitId = UnitId(2);
const ENEMY: UnitId = UnitId(10);

/// A win over `kinds`, with `taken` of the same creatures brought home alive.
fn report(plan: &MissionPlan, kinds: &[(Card, u32)], taken: &[UnitKind]) -> MissionReport {
    MissionReport {
        gear: None,
        captives: taken
            .iter()
            .zip(10..)
            .map(|(&kind, id)| Captive {
                unit: UnitId(id),
                kind,
                large: kind == UnitKind::Bulwark,
            })
            .collect(),
        assistance: vec![],
        encounters: Encounters::from_iter(kinds.iter().copied()),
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

fn start() -> Campaign {
    let (mut c, _) = Campaign::prototype();
    // Keep the authored Amarant cases out of these ordinary ones.
    c.preserve_escape_from(10_000);
    c
}

fn open(c: &mut Campaign) -> DistrictId {
    loop {
        let mut districts = c.districts().iter().map(|d| d.id);
        if let Some(d) = districts.find(|&d| c.incident(d).is_some()) {
            return d;
        }
        c.wait().unwrap();
    }
}

fn win(
    c: &mut Campaign,
    kinds: &[(Card, u32)],
    taken: &[UnitKind],
) -> (DistrictId, Vec<CityEvent>) {
    let d = open(c);
    let plan = c.launch(d).unwrap();
    (d, c.debrief(&report(&plan, kinds, taken)).unwrap())
}

fn save_up(c: &mut Campaign, price: i32) {
    while c.funding() < price {
        c.wait().unwrap();
    }
}

fn restore(c: &mut Campaign, room: Room) {
    save_up(c, room.price());
    c.restore(room).unwrap();
    for _ in 0..room.days() {
        c.wait().unwrap();
    }
}

fn finish(c: &mut Campaign, project: Project) {
    save_up(c, project.cost());
    c.research(project).unwrap();
    for _ in 0..project.days() {
        assert!(!c.researched(project));
        c.wait().unwrap();
    }
    assert_eq!(c.project(project), ProjectStatus::Complete);
}

#[test]
fn human_work_is_open_on_the_first_day_and_the_rest_stays_hidden() {
    let c = start();
    let shown: Vec<_> = Project::ALL
        .into_iter()
        .filter(|&p| c.project(p) != ProjectStatus::Hidden)
        .collect();
    // The Bureau already owns a rifle and a plate, so it can copy both.
    use Project::*;
    assert_eq!(
        shown,
        [Composites, Signals, Training, GunPattern, PlatePattern]
    );
    for p in [Composites, Signals, Training] {
        assert_eq!(c.can_research(p), Ok(()));
    }
    assert_eq!(c.can_research(GunPattern), Err(CityError::WorkshopClosed));
    assert_eq!(c.can_research(SealedSuit), Err(CityError::NoProject));
}

#[test]
fn the_engineers_finish_one_project_before_the_next() {
    let mut c = start();
    let before = c.funding();
    c.research(Project::Signals).unwrap();
    assert_eq!(c.funding(), before - Project::Signals.cost());
    assert_eq!(c.workbench(), Some(Project::Signals));
    let frozen = c.clone();
    for (again, why) in [
        (Project::Training, CityError::EngineersBusy),
        (Project::Signals, CityError::NoProject),
    ] {
        assert_eq!(c.research(again), Err(why));
        assert_eq!(c, frozen, "a refused order changes nothing");
    }
    let mut news = Vec::new();
    for _ in 0..Project::Signals.days() {
        news = c.wait().unwrap();
    }
    assert!(news.contains(&CityEvent::ResearchFiled(Project::Signals)));
    assert_eq!(c.research(Project::Training), Ok(()));
    assert_eq!(c.researcher_exposure(), 0, "human work is safe");
}

#[test]
fn signals_gives_new_cases_an_extra_day() {
    let mut c = start();
    finish(&mut c, Project::Signals);
    let known: Vec<_> = c.districts().iter().map(|d| c.incident(d.id)).collect();
    for _ in 0..8 {
        c.wait().unwrap();
        let districts: Vec<_> = c.districts().iter().map(|d| d.id).collect();
        for (d, old) in districts.into_iter().zip(&known) {
            if let Some(case) = c.incident(d)
                && old.is_none()
            {
                assert_eq!(case.days_left, INCIDENT_DAYS + SIGNALS_DAYS);
                return;
            }
        }
    }
    panic!("no new case opened");
}

#[test]
fn a_finished_pattern_ends_the_shortage() {
    let mut c = start();
    let rifle = Item::Main(MainWeapon::MarksmanRifle);
    let quiet = Item::Secondary(Secondary::SuppressedPistol);
    restore(&mut c, Room::Workshop);
    finish(&mut c, Project::GunPattern);
    assert_eq!(c.supply(rifle), Supply::Unlimited);
    assert_eq!(c.supply(quiet), Supply::Limited { free: 2, owned: 2 });
    for id in 1..=4 {
        c.equip(SoldierId(id), rifle).unwrap();
    }
    finish(&mut c, Project::QuietRounds);
    assert_eq!(c.supply(quiet), Supply::Unlimited);
}

#[test]
fn every_item_has_a_maker_and_a_patrol_suit_has_its_own() {
    for item in Item::all() {
        assert_eq!(makers::maker(item).is_none(), item.is_empty(), "{item:?}");
        // What the Bureau has to invent, it makes itself, and it cooks its own steam.
        let own = makers::maker(item) == Some(Maker::Bureau);
        let steam = matches!(item, Item::Belt(_, Belt::SteamCanister));
        assert_eq!(own, steam || item.invention().is_some(), "{item:?}");
    }
    let suit = Item::Armour(Armour::SealedSuit);
    assert_eq!(makers::patrol_maker(suit), Some(Maker::Conservancy));
    let pistol = Item::Secondary(Secondary::Pistol);
    assert_eq!(makers::patrol_maker(pistol), makers::maker(pistol));
}

const SOLD: [Item; 4] = [
    Item::Main(MainWeapon::MarksmanRifle),
    Item::Secondary(Secondary::SuppressedPistol),
    Item::Armour(Armour::Plate),
    Item::Belt(Pouch::First, Belt::BreachingCharge),
];

#[test]
fn a_bought_item_joins_the_stores() {
    let mut c = start();
    let plate = Item::Armour(Armour::Plate);
    c.equip(SoldierId(1), plate).unwrap();
    assert_eq!(c.equip(SoldierId(2), plate), Err(CityError::OutOfStock));
    let funds = c.funding();
    c.buy(plate).unwrap();
    assert_eq!(c.funding(), funds - PRICE);
    assert_eq!(c.supply(plate), Supply::Limited { free: 1, owned: 2 });
    c.equip(SoldierId(2), plate).unwrap();

    while c.funding() >= PRICE {
        c.buy(plate).unwrap();
    }
    let before = c.clone();
    assert_eq!(c.buy(plate), Err(CityError::InsufficientFunds));
    assert_eq!(c, before);
}

#[test]
fn only_scarce_items_with_an_outside_maker_are_sold() {
    let mut c = start();
    for item in Item::all() {
        let expected = match item {
            _ if item.is_for_friends() => Err(CityError::NotForSale),
            Item::Belt(_, Belt::BreachingCharge) => Ok(CHARGE_PRICE),
            Item::Belt(_, Belt::FieldStim) => Ok(STIM_PRICE),
            Item::Main(MainWeapon::CellCarbine) => Ok(CELL_PRICE),
            Item::Backpack(pack) if pack != Backpack::None => Ok(PACK_PRICE),
            _ if SOLD.contains(&item) || item.is_open_range() => Ok(PRICE),
            _ => Err(CityError::NotForSale),
        };
        assert_eq!(c.can_buy(item), expected, "{item:?}");
    }
    restore(&mut c, Room::Workshop);
    finish(&mut c, Project::GunPattern);
    assert_eq!(c.buy(SOLD[0]), Err(CityError::NotForSale));

    let d = open(&mut c);
    c.launch(d).unwrap();
    assert_eq!(c.buy(SOLD[2]), Err(CityError::MissionUnderway));
}

#[test]
fn a_maker_the_bureau_has_angered_refuses() {
    for (item, faction) in SOLD.into_iter().zip([RESERVE, PAX, CAISSON, CAISSON]) {
        for level in [HOSTILE, HOSTILE + 1] {
            let mut c = start();
            let d = open(&mut c);
            let plan = c.launch(d).unwrap();
            let mut report = report(&plan, &[], &[]);
            report.standing.faction = faction;
            report.standing.from_collateral = level;
            c.debrief(&report).unwrap();
            // Whatever else the filing did, bring the maker to exactly `level`.
            let drift = level - c.standing(faction);
            if drift != 0 {
                let d = open(&mut c);
                let plan = c.launch(d).unwrap();
                report = self::report(&plan, &[], &[]);
                report.standing.faction = faction;
                report.standing.from_collateral = drift;
                c.debrief(&report).unwrap();
            }
            save_up(&mut c, CHARGE_PRICE);
            assert_eq!(c.standing(faction), level);
            let owned = c.supply(item);
            if level == HOSTILE {
                assert_eq!(c.buy(item), Err(CityError::SupplierRefuses));
                assert_eq!(c.supply(item), owned);
                // Purchases made before makers could refuse still replay.
                if let Item::Belt(_, kind) = item {
                    c.buy_pre_makers(kind).unwrap();
                }
            } else {
                c.buy(item).unwrap();
            }
        }
    }
}

#[test]
fn the_ferrymen_sell_scarce_guns_and_plate_to_anyone() {
    for item in Item::all() {
        let shotgun = Item::Main(MainWeapon::Shotgun);
        let wanted = [SOLD[0], SOLD[1], SOLD[2], shotgun].contains(&item);
        let expected = if wanted {
            Ok(MARKET_PRICE)
        } else {
            Err(CityError::NotForSale)
        };
        assert_eq!(start().can_smuggle(item), expected, "{item:?}");
    }
    for level in [-STANDING_LIMIT, STANDING_LIMIT] {
        let mut c = start();
        let d = open(&mut c);
        let plan = c.launch(d).unwrap();
        let mut report = report(&plan, &[], &[]);
        report.standing.faction = RESERVE;
        report.standing.from_collateral = 3 * level;
        c.debrief(&report).unwrap();
        assert_eq!(c.standing(RESERVE), level);
        save_up(&mut c, MARKET_PRICE);
        let refused = c.can_buy(SOLD[0]) == Err(CityError::SupplierRefuses);
        assert_eq!(refused, level < 0);
        let (funds, before) = (c.funding(), c.standing(RESERVE));
        let Supply::Limited { owned, .. } = c.supply(SOLD[0]) else {
            panic!("the rifle is scarce");
        };
        c.smuggle(SOLD[0]).unwrap();
        // The same price for a friend, and nobody hears about it.
        assert_eq!(c.funding(), funds - MARKET_PRICE);
        assert_eq!(c.standing(RESERVE), before);
        assert!(
            matches!(c.supply(SOLD[0]), Supply::Limited { owned: now, .. } if now == owned + 1)
        );
    }
    let mut c = start();
    let d = open(&mut c);
    c.launch(d).unwrap();
    assert_eq!(c.smuggle(SOLD[0]), Err(CityError::MissionUnderway));
}

#[test]
fn the_ferrymen_have_one_restricted_item_a_week_after_two_weeks() {
    let mut c = start();
    while c.day() < RESTRICTED_DAY {
        assert_eq!(c.restricted_goods(), None);
        for item in RESTRICTED {
            assert_eq!(c.can_smuggle(item), Err(CityError::NotForSale));
        }
        c.wait().unwrap();
    }
    save_up(&mut c, RESTRICTED_PRICE);
    let mut seen = vec![];
    for _ in RESTRICTED {
        let item = c.restricted_goods().unwrap();
        assert!(!seen.contains(&item), "a different one each week");
        seen.push(item);
        // Every other restricted item has to wait.
        for other in RESTRICTED {
            assert_eq!(c.smuggled_price(other).is_some(), other == item);
        }
        // Nobody has bought it, so it is there until the week is over.
        while c.restricted_goods() == Some(item) {
            c.wait().unwrap();
        }
        assert_eq!((c.day() - RESTRICTED_DAY) % WEEK, 0);
    }
    assert_eq!(seen[0], c.restricted_goods().unwrap(), "and round again");
}

#[test]
fn a_restricted_item_is_sold_once() {
    let mut c = start();
    while c.day() < RESTRICTED_DAY || c.funding() < 2 * RESTRICTED_PRICE {
        c.wait().unwrap();
    }
    while c.restricted_goods() != Some(Item::Armour(Armour::SealedSuit)) {
        c.wait().unwrap();
    }
    let suit = Item::Armour(Armour::SealedSuit);
    let funds = c.funding();
    assert_eq!(c.can_buy(suit), Err(CityError::NotForSale), "no friend");
    c.smuggle(suit).unwrap();
    assert_eq!(c.funding(), funds - RESTRICTED_PRICE);
    assert_eq!(c.supply(suit), Supply::Limited { free: 1, owned: 1 });
    c.equip(SoldierId(1), suit).unwrap();
    assert_eq!(c.restricted_goods(), None);
    assert_eq!(c.smuggle(suit), Err(CityError::NotForSale));
    // Ordinary guns are still there.
    assert_eq!(c.can_smuggle(SOLD[0]), Ok(MARKET_PRICE));
    let day = c.day();
    while c.restricted_goods().is_none() {
        c.wait().unwrap();
    }
    assert!(c.day() - day <= WEEK);
    // What a faction keeps for its friends turns up as well.
    for item in Item::all().filter(|item| item.is_for_friends()) {
        assert!(RESTRICTED.contains(&item.stored()), "{item:?}");
    }
    // Creature technology and the Bureau's own inventions are never among them.
    for item in RESTRICTED {
        assert!(makers::price(item).is_some() || item == suit, "{item:?}");
    }
}

#[test]
fn an_item_waits_for_the_research_that_makes_it() {
    let mut c = start();
    let weave = Item::Armour(Armour::Composite);
    assert_eq!(c.supply(weave), Supply::Locked(Project::Composites));
    assert_eq!(c.equip(SoldierId(1), weave), Err(CityError::NotInvented));
    finish(&mut c, Project::Composites);
    for id in 1..=3 {
        c.equip(SoldierId(id), weave).unwrap();
    }
    assert_eq!(c.supply(weave), Supply::Limited { free: 0, owned: 3 });
    assert_eq!(c.equip(SoldierId(4), weave), Err(CityError::OutOfStock));
}

#[test]
fn the_first_body_of_each_kind_opens_one_study() {
    for (card, study) in [
        (Card::Window, Project::WindowAutopsy),
        (Card::Silt, Project::SiltSample),
        (Card::Bulwark, Project::PlateGraft),
    ] {
        let mut c = start();
        // Seeing one is not enough.
        win(&mut c, &[(card, 0)], &[]);
        assert_eq!(c.project(study), ProjectStatus::Hidden);
        let (first, news) = win(&mut c, &[(card, 2)], &[]);
        let sample = CityEvent::SampleRecovered {
            study,
            district: first,
        };
        assert!(news.contains(&sample));
        assert_eq!(c.project_source(study), Some(first));
        assert_eq!(c.can_research(study), Err(CityError::LabClosed));
        let (_, news) = win(&mut c, &[(card, 1)], &[]);
        assert!(
            !news
                .iter()
                .any(|e| matches!(e, CityEvent::SampleRecovered { .. }))
        );
        assert_eq!(c.project_source(study), Some(first));
    }
}

#[test]
fn a_lost_field_leaves_the_body_behind() {
    let mut c = start();
    let d = open(&mut c);
    let plan = c.launch(d).unwrap();
    let mut lost = report(&plan, &[(Card::Silt, 3)], &[]);
    lost.outcome = Some(Outcome::EnemyWon);
    c.debrief(&lost).unwrap();
    assert_eq!(c.project(Project::SiltSample), ProjectStatus::Hidden);
}

/// Restore the rooms research needs and recover a Silt.
fn silt_on_file() -> Campaign {
    let mut c = start();
    for room in [Room::Quarters, Room::Laboratory] {
        restore(&mut c, room);
    }
    win(&mut c, &[(Card::Silt, 1)], &[]);
    c
}

#[test]
fn a_human_project_and_a_study_combine_into_the_sealed_suit() {
    let suit = Item::Armour(Armour::SealedSuit);
    let mut c = silt_on_file();
    finish(&mut c, Project::Composites);
    assert_eq!(c.project(Project::SealedSuit), ProjectStatus::Hidden);
    let source = c.project_source(Project::SiltSample).unwrap();
    let spread = c.conditions(source).spread;
    save_up(&mut c, 0);
    c.research(Project::SiltSample).unwrap();
    assert_eq!(c.conditions(source).spread, spread + STUDY_SPREAD);
    assert_eq!(c.researcher_exposure(), STUDY_EXPOSURE);
    c.wait().unwrap();
    assert_eq!(c.project(Project::SealedSuit), ProjectStatus::Open);
    assert_eq!(c.supply(suit), Supply::Locked(Project::SealedSuit));
    finish(&mut c, Project::SealedSuit);
    assert_eq!(c.researcher_exposure(), 2 * STUDY_EXPOSURE);
    assert_eq!(c.supply(suit), Supply::Limited { free: 2, owned: 2 });
}

#[test]
fn a_study_runs_beside_the_engineers() {
    let mut c = silt_on_file();
    save_up(&mut c, 60);
    c.research(Project::Training).unwrap();
    c.research(Project::SiltSample).unwrap();
    assert_eq!(c.workbench(), Some(Project::Training));
}

#[test]
fn an_unfinished_study_leaves_with_the_only_captive_of_its_kind() {
    let sale = |c: &mut Campaign| {
        let id = c.captives().iter().find(|h| h.sample).unwrap().id;
        let away = c.fates(id).into_iter().find(|f| matches!(f, Fate::Sell(_)));
        c.settle_captive(id, away.unwrap()).unwrap();
    };
    let silt = [UnitKind::Silt];
    let mut c = start();
    win(&mut c, &[(Card::Silt, 1)], &silt);
    assert_eq!(c.project(Project::SiltSample), ProjectStatus::Open);
    sale(&mut c);
    assert_eq!(c.project(Project::SiltSample), ProjectStatus::Hidden);

    // One killed beside it leaves a body, so the captive can go.
    let mut c = start();
    win(&mut c, &[(Card::Silt, 2)], &silt);
    assert!(!c.captives()[0].sample);

    // A second captive takes the first one's place.
    let mut c = start();
    win(&mut c, &[(Card::Silt, 2)], &[UnitKind::Silt; 2]);
    assert_eq!(c.captives().iter().filter(|h| h.sample).count(), 1);
    sale(&mut c);
    assert_eq!(c.project(Project::SiltSample), ProjectStatus::Open);
    sale(&mut c);
    assert_eq!(c.project(Project::SiltSample), ProjectStatus::Hidden);
}

#[test]
fn a_study_adds_its_own_line_to_the_catalogue() {
    let mut c = silt_on_file();
    let marked = |c: &Campaign| {
        let cards = c.catalogue();
        let silt = cards.iter().find(|e| e.card == Card::Silt).unwrap();
        silt.lines.iter().any(|l| l.fact == Fact::MarkedUnderWater)
    };
    assert!(!marked(&c));
    save_up(&mut c, Project::SiltSample.cost());
    finish(&mut c, Project::SiltSample);
    assert!(marked(&c));
}

#[test]
fn a_dispatch_carries_what_the_squad_was_taught() {
    let mut c = start();
    let mut untaught = c.clone();
    finish(&mut c, Project::Training);
    let d = open(&mut c);
    let plan = c.launch(d).unwrap();
    let briefing = plan.lineup.unwrap().briefing();
    assert!(briefing.has(Project::Training));
    let agent = plan.start().battle().unwrap().unit(AGENT).unwrap().clone();
    assert_eq!(agent.briefing(), briefing);

    let d = open(&mut untaught);
    let plan = untaught.launch(d).unwrap();
    let mut taught = plan;
    taught.lineup = plan
        .lineup
        .map(|l| l.briefed(Briefing::of([Project::Training])));
    assert_ne!(state_hash(&plan.start()), state_hash(&taught.start()));
}

// In the field.

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind, system: Option<EmbeddedSystem>) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 10,
        embedded: system.map(|system| Embedded {
            system,
            owner: None,
            value: 0,
        }),
    }
}

fn street(systems: &[(GridPos, EmbeddedSystem)], walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(9, 5, 1);
    for y in 0..5 {
        for x in 0..9 {
            b.place(at(x, y), part(PartKind::Floor, None));
        }
    }
    for &(p, system) in systems {
        b.place(p, part(PartKind::Wall, Some(system)));
    }
    for &p in walls {
        b.place(p, part(PartKind::Wall, None));
    }
    b.build()
}

fn burst(p: GridPos) -> Step {
    Step::Damage { at: p, amount: 99 }
}

fn agent(id: UnitId, p: GridPos, facing: Facing, initiative: u8, known: &[Project]) -> Unit {
    Unit::with_facing(id, Side::Squad, p, 10, initiative, facing)
        .with_loadout(Loadout::default())
        .with_briefing(Briefing::of(known.iter().copied()))
}

fn wearing(armour: Armour) -> Unit {
    agent(AGENT, at(5, 3), Facing::North, 9, &[])
        .with_loadout(Loadout::default().with(Item::Armour(armour)))
}

#[test]
fn a_sealed_suit_keeps_its_wearer_standing_in_live_water() {
    // The main floods down to (5, 1), and the conduit beside it makes that water live.
    let main = (at(4, 0), EmbeddedSystem::WaterMain);
    let conduit = (at(6, 1), EmbeddedSystem::PowerConduit);
    for (armour, stands) in [(Armour::Composite, false), (Armour::SealedSuit, true)] {
        let mut unit = wearing(armour);
        unit = Unit::with_facing(AGENT, Side::Squad, at(5, 2), 10, 9, Facing::North)
            .with_loadout(unit.loadout().unwrap());
        let enemy = Unit::new(ENEMY, Side::Enemy, at(0, 4), 10, 1);
        let s = SimState::mission(
            street(&[main, conduit], &[]),
            1,
            Battle::new(vec![unit, enemy]),
            0,
        );
        let mut s = replay(s, &[burst(main.0), burst(conduit.0)]);
        let cell = at(5, 1);
        assert!(matches!(
            s.grid().surface(cell),
            Some(Surface::ElectrifiedWater { .. })
        ));
        let step = Step::Battle(Command::Move {
            unit: AGENT,
            to: cell,
        });
        let events = apply_with_events_decided(&mut s, &step, true).unwrap();
        let fell = events.contains(&Event::KnockedDown { unit: AGENT });
        assert_eq!(fell, !stands, "{armour:?}");
        assert_eq!(s.battle().unwrap().active() == Some(AGENT), stands);
        // It also holds when the wearer's next turn starts in the water.
        if stands {
            for _ in 0..2 {
                apply(&mut s, &Step::Battle(Command::EndTurn)).unwrap();
            }
            let b = s.battle().unwrap();
            assert_eq!(b.active(), Some(AGENT));
            assert!(!b.has_status(AGENT, Status::KnockedDown));
        }
    }
}

#[test]
fn bulwark_plate_is_as_strong_as_plate_without_the_bulk() {
    let cost = |armour| {
        let battle = Battle::new(vec![wearing(armour)]);
        let grid = street(&[], &[]);
        battle
            .movement_cost(&grid, AGENT, at(5, 3), at(5, 2))
            .unwrap()
    };
    assert_eq!(BULWARK_POINTS, Armour::Plate.points());
    assert_eq!(cost(Armour::BulwarkPlate), cost(Armour::Vest));
    assert!(cost(Armour::Plate) > cost(Armour::BulwarkPlate));
    let push = |armour| wearing(armour).knockback_distance(1);
    assert_eq!(push(Armour::BulwarkPlate), push(Armour::Plate));
    // The weave sits between the vest and the plate.
    assert!(COMPOSITE_POINTS > Armour::Vest.points() && COMPOSITE_POINTS < BULWARK_POINTS);
}

#[test]
fn a_studied_plate_opens_to_an_aimed_shot_from_the_front() {
    let known = Briefing::of([Project::PlateGraft]);
    for (mode, damage) in [
        (ShotMode::Quick, 0),
        (ShotMode::Standard, 0),
        (ShotMode::Aimed, 4),
    ] {
        let study = bulwark_study();
        let units = study.battle().unwrap().units().cloned().map(|u| {
            if u.side() == Side::Squad {
                u.with_briefing(known)
            } else {
                u
            }
        });
        let battle = Battle::new(units.collect());
        let mut s = SimState::mission(study.grid().clone(), 1, battle, 0);
        let b = s.battle().unwrap();
        assert_eq!(b.active(), Some(AGENT));
        let (preview, _) = shot_details(
            s.grid(),
            b.unit(AGENT).unwrap(),
            b.unit(ENEMY).unwrap(),
            mode,
        )
        .unwrap();
        assert_eq!(preview.damage, damage);
        let shot = Step::Battle(mode.command(AGENT, ENEMY));
        apply_with_events_decided(&mut s, &shot, true).unwrap();
        let left = s.battle().unwrap().unit(ENEMY).unwrap().hp();
        assert_eq!(left, BULWARK_HP - damage);
    }
}

/// The agent at (0, 1) and an enemy at (7, 1) with steam between them. The scout on row 3
/// has a clear view when `scout_sees`.
fn steamed(known: &[Project], scout_sees: bool, facing: Facing, walls: &[GridPos]) -> SimState {
    let main = (at(4, 0), EmbeddedSystem::WaterMain);
    let gas = (at(5, 0), EmbeddedSystem::GasLine);
    let look = if scout_sees {
        Facing::East
    } else {
        Facing::West
    };
    let battle = Battle::new(vec![
        agent(AGENT, at(0, 1), facing, 9, known),
        agent(SCOUT, at(3, 3), look, 8, &[]),
        Unit::with_facing(ENEMY, Side::Enemy, at(7, 1), 30, 1, Facing::West),
    ]);
    let s = SimState::mission(street(&[main, gas], walls), 1, battle, 0);
    let s = replay(s, &[burst(main.0), burst(gas.0)]);
    assert!(matches!(
        s.grid().cloud(at(5, 1)),
        Some(Cloud::Steam { .. })
    ));
    s
}

#[test]
fn linked_sights_shoot_where_a_teammate_is_looking() {
    let linked = &[Project::LinkedSights][..];
    let shoots = |s: &SimState| {
        let shot = Command::Shoot {
            unit: AGENT,
            target: ENEMY,
        };
        s.battle().unwrap().check(s.grid(), shot).is_ok()
    };
    use Facing::{East, West};
    assert!(shoots(&steamed(linked, true, East, &[])), "through steam");
    assert!(
        shoots(&steamed(linked, true, West, &[])),
        "behind the agent"
    );
    assert!(!shoots(&steamed(&[], true, East, &[])), "not trained");
    assert!(
        !shoots(&steamed(linked, false, East, &[])),
        "nobody looking"
    );
    let wall = &[at(2, 1)];
    assert!(
        !shoots(&steamed(linked, true, East, wall)),
        "a wall stops it"
    );
}

#[test]
fn a_reaction_shot_never_borrows_a_teammates_eyes() {
    let mut s = steamed(&[Project::LinkedSights], true, Facing::East, &[]);
    apply(&mut s, &Step::Battle(Command::Watch { unit: AGENT })).unwrap();
    apply(&mut s, &Step::Battle(Command::EndTurn)).unwrap();
    let b = s.battle().unwrap();
    assert_eq!(b.active(), Some(ENEMY));
    let step = Step::Battle(Command::Move {
        unit: ENEMY,
        to: at(8, 1),
    });
    let events = apply_with_events_decided(&mut s, &step, true).unwrap();
    let shot = |e: &Event| matches!(e, Event::Hit { attacker, .. } | Event::Missed { attacker, .. } if *attacker == AGENT);
    assert!(!events.iter().any(shot));
}

#[test]
fn studies_mark_what_was_hidden_from_the_squad() {
    let main = at(4, 0);
    let scene = |known: &[Project]| {
        let window = |id, x| {
            Civilian::new(CivilianId(id), at(x, 3), Affiliation::Public).with_nature(Nature::Window)
        };
        let person = Civilian::new(CivilianId(3), at(4, 4), Affiliation::Public);
        let battle = Battle::with_civilians(
            vec![
                agent(AGENT, at(2, 3), Facing::East, 9, known),
                silt(ENEMY, at(4, 1), 1),
                silt(UnitId(11), at(8, 4), 1),
            ],
            // One in front of the agent, one behind.
            vec![window(1, 4), window(2, 0), person],
        );
        let grid = street(&[(main, EmbeddedSystem::WaterMain)], &[]);
        replay(SimState::mission(grid, 1, battle, 0), &[burst(main)])
    };
    let s = scene(&[Project::WindowAutopsy, Project::SiltSample]);
    let b = s.battle().unwrap();
    assert_eq!(b.window_tells(s.grid()), [CivilianId(1)]);
    assert_eq!(b.silt_pools(s.grid()), [at(4, 1)], "not the one on land");
    let s = scene(&[]);
    let b = s.battle().unwrap();
    assert!(b.window_tells(s.grid()).is_empty() && b.silt_pools(s.grid()).is_empty());
}

#[test]
fn codes_name_one_project_each_and_every_parent_can_be_reached() {
    for p in Project::ALL {
        assert_eq!(Project::from_code(p.code()), Some(p));
        assert!(p.cost() > 0 && p.days() > 0);
        assert!(p.parents().iter().all(|parent| *parent < p));
        let studied = usize::from(p.case_study().is_some());
        assert_eq!(p.track() == Track::Hybrid, p.parents().len() + studied == 2);
    }
}

proptest! {
    /// Any orders at all: the engineers hold one project, nothing finishes before its
    /// parents, and funding only pays for orders that were accepted.
    #[test]
    fn the_web_never_skips_a_step(orders in prop::collection::vec(0usize..18, 1..60)) {
        let mut c = silt_on_file();
        for order in orders {
            let funds = c.funding();
            match Project::ALL.get(order) {
                Some(&p) => {
                    let allowed = c.can_research(p);
                    prop_assert_eq!(c.research(p), allowed);
                    let paid = if allowed.is_ok() { p.cost() } else { 0 };
                    prop_assert_eq!(c.funding(), funds - paid);
                }
                None => {
                    c.wait().unwrap();
                }
            }
            let begun = |p: &Project| {
                matches!(c.project(*p), ProjectStatus::Working(_) | ProjectStatus::Complete)
            };
            let bench = |p: &Project| {
                p.track() != Track::Unknown && matches!(c.project(*p), ProjectStatus::Working(_))
            };
            prop_assert!(Project::ALL.iter().filter(|p| bench(p)).count() <= 1);
            for p in Project::ALL.iter().filter(|p| begun(p)) {
                prop_assert!(p.parents().iter().all(|&q| c.researched(q)));
            }
        }
    }
}
