//! The Catalogue's facts describe the units the game really fields (ADR 0050).
mod support;
use sim::{
    battle::{
        Battle, Command, Footprint, Side, Unit, UnitKind, bulwark_study, large_stoker_study,
        vatborn_study,
    },
    catalogue::{Card, EXPERIENCE, Encounters, Entry, Fact, Learned, Subject},
    city::Campaign,
    civilians::{Affiliation, Civilian, CivilianId, Nature},
    grid::{Cloud, GridPos, MapPart, Material, PartKind, Surface, TileGrid, TileGridBuilder},
    replay::{self, SimState},
    results::{Disclosure, MissionReport, mission_report},
    silt::silt,
    soldiers::Service,
    turn::UnitId,
};
use std::collections::BTreeSet;
use support::at;

fn creature(state: &SimState) -> Option<Unit> {
    let mut units = state.battle()?.units();
    units.find(|u| u.kind() != UnitKind::Standard).cloned()
}

#[test]
fn creature_cards_match_the_units_in_play() {
    let units = [
        Some(silt(UnitId(1), at(0, 0), 3)),
        creature(&large_stoker_study()),
        creature(&bulwark_study()),
        creature(&vatborn_study()),
    ];
    for unit in units {
        let unit = unit.unwrap();
        let card = Card::of_unit(unit.kind()).unwrap();
        let has = |fact| card.lines().iter().any(|l| l.fact == fact);
        assert!(has(Fact::Hp(unit.hp())), "{card:?} hit points");
        assert_eq!(
            has(Fact::LargeBody),
            unit.footprint() == Footprint::Square,
            "{card:?} body"
        );
    }
}

#[test]
fn every_creature_surface_and_cloud_has_a_card() {
    use sim::battle::HeatOrgan;
    assert_eq!(Card::of_unit(UnitKind::Standard), None);
    let mapped: BTreeSet<_> = [
        UnitKind::Silt,
        UnitKind::Window,
        UnitKind::Stoker(HeatOrgan::Unknown),
        UnitKind::Bulwark,
        UnitKind::Vatborn,
        UnitKind::Borer,
        UnitKind::Husk(sim::battle::HuskState::Living),
        UnitKind::Murmuration,
    ]
    .into_iter()
    .filter_map(Card::of_unit)
    .chain([
        Card::of_surface(Surface::Water),
        Card::of_surface(Surface::ElectrifiedWater { rounds: 1 }),
        Card::of_surface(Surface::Fire { rounds: 1 }),
        Card::of_cloud(Cloud::Steam { rounds: 1 }),
        Card::of_surface(Surface::Oil),
        Card::of_surface(Surface::BurningOil { rounds: 1 }),
        Card::of_surface(Surface::Foam { rounds: 1 }),
        Card::of_cloud(Cloud::Gas { rounds: 1 }),
        Card::Carbine,
    ])
    .collect();
    assert_eq!(mapped, Card::ALL.iter().copied().collect());
}

const AGENT: GridPos = at(0, 0);

/// A dry floor. A wall across x = 4 hides everything beyond it from the agent.
fn floor(walled: bool) -> TileGrid {
    let mut b = TileGridBuilder::new(9, 3, 1);
    for y in 0..3 {
        for x in 0..9 {
            let kind = if walled && x == 4 {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            b.place(
                at(x, y),
                MapPart {
                    kind,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 20,
                    embedded: None,
                },
            );
        }
    }
    b.build()
}

fn mission(grid: TileGrid, enemies: Vec<Unit>, civilians: Vec<Civilian>) -> SimState {
    let mut units = vec![Unit::new(UnitId(1), Side::Squad, AGENT, 40, 9)];
    units.extend(enemies);
    SimState::mission(grid, 1, Battle::with_civilians(units, civilians), 0)
}

fn end_turns(state: &mut SimState, turns: usize) {
    for _ in 0..turns {
        let _ = replay::apply(state, &replay::Command::Battle(Command::EndTurn));
    }
}

fn seen(state: &SimState) -> Vec<(Card, u32)> {
    let battle = state.battle().into_iter();
    battle.flat_map(|b| b.encounters().iter()).collect()
}

/// Silt standing in view on dry ground until it dries out.
fn dried(count: u16) -> SimState {
    let silts = (0..count).map(|i| silt(UnitId(10 + i), at(5 + i, 1), 3));
    let mut state = mission(floor(false), silts.collect(), vec![]);
    end_turns(&mut state, 20);
    state
}

#[test]
fn the_team_reports_only_the_creatures_it_saw() {
    let mut open = mission(floor(false), vec![silt(UnitId(10), at(6, 1), 3)], vec![]);
    assert_eq!(seen(&open), [(Card::Silt, 0)]);
    end_turns(&mut open, 20);
    assert!(open.battle().unwrap().unit(UnitId(10)).is_none());
    assert_eq!(seen(&open), [(Card::Silt, 1)]);

    let mut hidden = mission(floor(true), vec![silt(UnitId(10), at(6, 1), 3)], vec![]);
    end_turns(&mut hidden, 20);
    assert!(hidden.battle().unwrap().unit(UnitId(10)).is_none());
    assert_eq!(seen(&hidden), []);

    let person = Unit::new(UnitId(10), Side::Enemy, at(6, 1), 10, 3);
    assert_eq!(seen(&mission(floor(false), vec![person], vec![])), []);
}

#[test]
fn an_unturned_window_never_reaches_the_catalogue() {
    let crowd = |nature| {
        vec![Civilian::new(CivilianId(1), at(3, 1), Affiliation::Public).with_nature(nature)]
    };
    let horror = || vec![silt(UnitId(10), at(6, 1), 3)];
    let mut hidden = mission(floor(false), horror(), crowd(Nature::Window));
    let person = mission(floor(false), horror(), crowd(Nature::Human));
    assert_eq!(seen(&hidden), seen(&person));
    for _ in 0..20 {
        let turned = |s: &SimState| {
            let mut units = s.battle().unwrap().units();
            units.any(|u| u.kind() == UnitKind::Window)
        };
        let known = seen(&hidden).iter().any(|(card, _)| *card == Card::Window);
        assert_eq!(known, turned(&hidden));
        if known {
            return;
        }
        end_turns(&mut hidden, 1);
    }
    panic!("the Window never turned in view");
}

/// Answer any open case, walk out of it, and file `encounters` as what the team saw.
fn file(c: &mut Campaign, encounters: &Encounters) -> Option<MissionReport> {
    let district = loop {
        let open = c.districts().iter().find(|d| c.incident(d.id).is_some());
        if let Some(d) = open {
            break d.id;
        }
        c.wait().ok()?;
    };
    let plan = c.launch(district).ok()?;
    let mut state = c.start_operation(plan);
    while let Some(unit) = state
        .battle()
        .filter(|b| b.outcome().is_none())
        .and_then(Battle::active)
    {
        let side = state.battle()?.unit(unit)?.side();
        let order = if side == Side::Squad {
            Command::Abandon { unit }
        } else {
            Command::EndTurn
        };
        replay::apply(&mut state, &replay::Command::Battle(order)).ok()?;
    }
    let mut report = mission_report(&state, plan.context);
    report.encounters = encounters.clone();
    // Everyone gets home, so the same squad can answer the next call.
    report.field = None;
    let squad = plan.lineup.into_iter().flat_map(|l| l.members());
    report.soldiers = squad.map(|s| Service::returned(s, 0, false)).collect();
    c.debrief_with(&report, Disclosure::Suppress).ok()?;
    Some(report)
}

fn entry(c: &Campaign, card: Card) -> Option<Entry> {
    c.catalogue().into_iter().find(|e| e.card == card)
}

fn creatures(c: &Campaign) -> Vec<Card> {
    let cards = c.catalogue().into_iter().map(|e| e.card);
    cards
        .filter(|card| card.subject() == Subject::Creature)
        .collect()
}

#[test]
fn a_failed_mission_still_files_its_first_sighting() {
    let (mut c, _) = Campaign::prototype();
    let known = c.catalogue();
    assert_eq!(creatures(&c), []);
    assert_eq!(known.len(), 8, "the carbine and seven hazards");
    assert!(
        known
            .iter()
            .all(|e| e.file.is_none() && e.lines == e.card.lines())
    );

    let sighting = mission(floor(false), vec![silt(UnitId(10), at(6, 1), 3)], vec![]);
    let day = c.day();
    let report = file(&mut c, sighting.battle().unwrap().encounters()).unwrap();
    assert_ne!(report.outcome, Some(sim::battle::Outcome::SquadWon));
    assert_eq!(creatures(&c), [Card::Silt]);
    let silt = entry(&c, Card::Silt).unwrap();
    let record = silt.file.unwrap();
    assert_eq!((record.first_seen, record.defeated), (day, 0));
    assert!(silt.lines.iter().all(|l| l.learned == Learned::Sight));
    assert!(!silt.lines.iter().any(|l| l.fact == Fact::KilledByLiveWater));

    c.wait().unwrap();
    file(&mut c, sighting.battle().unwrap().encounters()).unwrap();
    let again = entry(&c, Card::Silt).unwrap().file.unwrap();
    assert_eq!(again.first_seen, day);
}

#[test]
fn defeats_across_missions_fill_in_what_a_team_could_see() {
    let (mut c, _) = Campaign::prototype();
    let pair = dried(2);
    let one = dried(1);
    assert_eq!(seen(&pair), [(Card::Silt, 2)]);
    file(&mut c, pair.battle().unwrap().encounters()).unwrap();
    let partial = entry(&c, Card::Silt).unwrap();
    assert!(partial.lines.len() < Card::Silt.lines().len());
    file(&mut c, one.battle().unwrap().encounters()).unwrap();
    let full = entry(&c, Card::Silt).unwrap();
    assert_eq!(full.file.unwrap().defeated, EXPERIENCE);
    // Only the laboratory's finding is still to come.
    let watched: Vec<_> = (Card::Silt.lines().into_iter())
        .filter(|l| !matches!(l.learned, Learned::Finding(_)))
        .collect();
    assert!(watched.len() < Card::Silt.lines().len());
    assert_eq!(full.lines, watched);
}
