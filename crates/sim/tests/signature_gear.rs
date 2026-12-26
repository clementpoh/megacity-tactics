//! The one item a patrol brings from its employer from day 14 (ADR 0022,
//! `docs/design/patrol-gear.md`), and what enemies do with it.
#![allow(clippy::unwrap_used, clippy::panic)]

mod support;
use sim::{
    battle::{Battle, Command, DOSE_HP, Side, Unit, UnitKind},
    city::{Campaign, MissionPlan, Rule},
    crews::Crew,
    enemy_ai::plan_turn,
    equipment::{Belt, HAMMER_DAMAGE},
    fog::Facing,
    grid::{EmbeddedSystem, GridPos, TileGrid},
    issue::{Gifts, Grade, Issue, Signature},
    projects::Project,
    ranged::{CLOSE_RANGE, MARKSMAN_RIFLE, PISTOL, SHOTGUN, distance},
    replay::state_hash,
    sites::{CAISSON, RESERVE},
    turn::UnitId,
};
use support::{at, map, open, room, service_wall, unit, wall};

const FOE: UnitId = UnitId(1);
const AGENT: UnitId = UnitId(2);

fn ordinary(signature: Signature, crew: Option<Crew>) -> MissionPlan {
    let (mut c, _) = Campaign::prototype();
    let mut open = c.districts().iter().map(|d| d.id);
    let district = open.find(|&d| c.incident(d).is_some()).unwrap();
    let mut plan = c.launch(district).unwrap();
    plan.issue = Some(Issue {
        employer: RESERVE,
        grade: Grade::Full,
        gifts: Gifts::default(),
        signature: Some(signature),
    });
    plan.crew = crew;
    plan.goods = false;
    plan.breach = false;
    plan
}

fn patrol(plan: MissionPlan) -> Vec<Unit> {
    let state = plan.start();
    let b = state.battle().unwrap();
    let mut patrol: Vec<_> = b
        .units()
        .filter(|u| u.side() == Side::Enemy && u.kind() == UnitKind::Standard)
        .cloned()
        .collect();
    patrol.sort_by_key(Unit::id);
    patrol
}

#[test]
fn somebody_without_a_gun_carries_the_item_after_the_gangs_own_errand() {
    for item in [Signature::Hammer, Signature::Tonic] {
        // The first of them collects a debtor, breaks a main or sets a charge.
        for (crew, carrier) in [
            (Some(Crew::Tallymen), 11),
            (Some(Crew::OldGarrison), 11),
            (Some(Crew::QuietHours), 10),
            (None, 10),
        ] {
            let people = patrol(ordinary(item, crew));
            let has = |u: &&Unit| match item {
                Signature::Hammer => u.has_hammer(),
                _ => u.holds(Belt::Tonic),
            };
            let carriers: Vec<_> = people.iter().filter(has).map(|u| u.id().0).collect();
            assert_eq!(carriers, [carrier], "{item:?} {crew:?}");
            let guns: Vec<_> = people.iter().filter_map(Unit::weapon).collect();
            assert_eq!(guns, [MARKSMAN_RIFLE], "{item:?} {crew:?}");
        }
    }
}

#[test]
fn a_shotgun_replaces_the_gunmans_gun_unless_the_bureau_taught_a_better_one() {
    let mut plan = ordinary(Signature::Shotgun, None);
    let guns = |plan| -> Vec<_> { patrol(plan).iter().filter_map(Unit::weapon).collect() };
    assert_eq!(guns(plan), [SHOTGUN]);
    if let Some(issue) = &mut plan.issue {
        issue.gifts = Gifts::of([Project::GunPattern]);
    }
    assert_eq!(guns(plan), [MARKSMAN_RIFLE]);
}

#[test]
fn a_mission_from_before_the_items_starts_without_one() {
    let (mut c, _) = Campaign::prototype();
    let launched = loop {
        let open: Vec<_> = c.districts().iter().map(|d| d.id).collect();
        let found = open.into_iter().find_map(|d| {
            let mut attempt = c.clone();
            let plan = attempt.launch(d).ok()?;
            // Whoever carries it has to be left once creatures and errands are counted.
            let mut without = plan;
            without.issue.as_mut()?.signature = None;
            (state_hash(&plan.start()) != state_hash(&without.start())).then_some((attempt, plan))
        });
        if let Some(found) = found {
            break found;
        }
        assert!(c.day() < 40, "nobody brought anything");
        c.wait().unwrap();
    };
    let (mut c, plan) = launched;
    assert!(plan.issue.unwrap().signature.is_some());
    let old = c.play_without(Rule::Signature).unwrap();
    assert_eq!(old.issue.unwrap().signature, None);
    assert_eq!(old.issue.unwrap().employer, plan.issue.unwrap().employer);
}

/// A foe at (`x`, `y`) who faces an agent and has their employer's item.
fn duel(item: Option<Signature>, foe: GridPos, agent: GridPos) -> Battle {
    let mut me = Unit::with_facing(FOE, Side::Enemy, foe, 8, 9, Facing::East);
    if let Some(item) = item {
        me = me.with_signature(item);
    }
    Battle::new(vec![me, unit(AGENT.0, Side::Squad, agent, 5)])
}

fn blows(plan: &[Command]) -> Vec<GridPos> {
    plan.iter()
        .filter_map(|c| match c {
            Command::AttackPart { at, .. } => Some(*at),
            _ => None,
        })
        .collect()
}

/// Play enemy turns, and nothing for the squad, until `done` or six rounds have passed.
fn play(b: &mut Battle, grid: &mut TileGrid, done: impl Fn(&Battle) -> bool) -> Vec<Command> {
    let mut orders = Vec::new();
    for _ in 0..12 {
        if done(b) {
            break;
        }
        if b.active() != Some(FOE) {
            b.apply(grid, Command::EndTurn).unwrap();
            continue;
        }
        for order in plan_turn(grid, b) {
            b.apply(grid, order)
                .unwrap_or_else(|e| panic!("planned {order:?} was refused: {e:?}"));
            orders.push(order);
        }
    }
    orders
}

/// A window in a long wall between the two of them, with the way round at the far end.
fn divided() -> (TileGrid, GridPos, GridPos) {
    let low = sim::grid::MapPart {
        hp: HAMMER_DAMAGE,
        ..support::part(sim::grid::PartKind::Prop)
    };
    let mut parts: Vec<_> = (0..14).map(|y| (at(5, y), wall())).collect();
    parts[2].1 = low;
    (map(12, 16, 1, &parts), at(3, 2), at(8, 2))
}

#[test]
fn a_hammer_goes_through_what_is_in_the_way_and_then_strikes() {
    let (grid, foe, agent) = divided();
    let struck = |b: &Battle| b.unit(AGENT).is_none_or(|u| u.hp() < 10);

    let mut b = duel(Some(Signature::Hammer), foe, agent);
    let mut g = grid.clone();
    let orders = play(&mut b, &mut g, struck);
    assert_eq!(blows(&orders), [at(5, 2)], "{orders:?}");
    assert!(struck(&b), "{orders:?}");

    // Nobody else on a patrol breaks anything to get at the squad.
    let mut b = duel(None, foe, agent);
    let orders = play(&mut b, &mut grid.clone(), struck);
    assert_eq!(blows(&orders), []);
}

#[test]
fn a_hammer_stays_down_when_there_is_an_open_way() {
    let grid = room(12, 5, &[at(5, 0), at(5, 1), at(5, 3), at(5, 4)]);
    let mut b = duel(Some(Signature::Hammer), at(3, 2), at(8, 2));
    let orders = play(&mut b, &mut grid.clone(), |b| {
        b.unit(AGENT).is_none_or(|u| u.hp() < 10)
    });
    assert_eq!(blows(&orders), []);
}

#[test]
fn a_hammer_is_kept_off_pipes_and_cables() {
    let mut parts: Vec<_> = (0..14)
        .map(|y| {
            (
                at(5, y),
                service_wall(5, Some(EmbeddedSystem::PowerConduit)),
            )
        })
        .collect();
    parts[2].1 = service_wall(5, Some(EmbeddedSystem::WaterMain));
    let grid = map(12, 16, 1, &parts);
    let mut b = duel(Some(Signature::Hammer), at(3, 2), at(8, 2));
    let orders = play(&mut b, &mut grid.clone(), |_| false);
    assert_eq!(blows(&orders), []);
}

#[test]
fn a_tonic_is_drunk_only_when_it_brings_an_agent_within_reach() {
    let grid = open(20, 5);
    let start = at(2, 2);
    let doses = |orders: &[Command]| {
        orders
            .iter()
            .filter(|c| matches!(c, Command::Dose { .. }))
            .count()
    };
    let strikes = |orders: &[Command]| orders.iter().any(|c| matches!(c, Command::Attack { .. }));
    let mut drunk = Vec::new();
    for x in 3..11 {
        let agent = at(x, 2);
        let mut plain = duel(None, start, agent);
        let mut b = duel(Some(Signature::Tonic), start, agent);
        let without = plan_turn(&grid, &plain);
        let with = plan_turn(&grid, &b);
        if doses(&with) == 1 {
            drunk.push(x);
            assert!(!strikes(&without), "{x}: {without:?}");
            assert!(strikes(&with), "{x}: {with:?}");
            let hp = b.unit(FOE).unwrap().hp();
            let mut g = grid.clone();
            for order in with {
                b.apply(&mut g, order).unwrap();
            }
            assert_eq!(b.unit(FOE).unwrap().hp(), hp - DOSE_HP);
            assert!(!b.has_dose(FOE), "one each");
        } else {
            assert_eq!(strikes(&without), strikes(&with), "{x}");
        }
        plain.apply(&mut grid.clone(), Command::EndTurn).unwrap();
    }
    assert!(!drunk.is_empty());
    assert!(drunk.windows(2).all(|w| w[1] == w[0] + 1), "{drunk:?}");
}

#[test]
fn a_shotgun_closes_in_when_it_can_still_fire() {
    let grid = open(14, 7);
    let from = at(2, 3);
    let shot_from = |gun, agent: GridPos| {
        let me = Unit::with_facing(FOE, Side::Enemy, from, 8, 9, Facing::East).with_weapon(gun);
        let b = Battle::new(vec![me, unit(AGENT.0, Side::Squad, agent, 5)]);
        let plan = plan_turn(&grid, &b);
        assert!(plan.iter().any(|c| matches!(c, Command::Shoot { .. })));
        let steps = plan.iter().rev().find_map(|c| match c {
            Command::Move { to, .. } => Some(*to),
            _ => None,
        });
        distance(steps.unwrap_or(from), agent)
    };
    assert_eq!(shot_from(SHOTGUN, at(5, 3)), CLOSE_RANGE);
    assert_eq!(shot_from(PISTOL, at(5, 3)), 3, "a pistol has no reason to");
    // Too far to get there and still fire, so it fires from where it is.
    assert_eq!(shot_from(SHOTGUN, at(6, 3)), 4);
}

#[test]
fn a_turned_carrier_has_forgotten_the_item() {
    let (grid, foe, agent) = divided();
    for item in [Signature::Hammer, Signature::Tonic] {
        let me = Unit::with_facing(FOE, Side::Enemy, foe, 8, 9, Facing::East);
        let me = me.with_signature(item).with_kind(UnitKind::Window);
        let mut b = Battle::new(vec![me, unit(AGENT.0, Side::Squad, agent, 5)]);
        let orders = play(&mut b, &mut grid.clone(), |_| false);
        assert_eq!(blows(&orders), []);
        assert!(!orders.iter().any(|c| matches!(c, Command::Dose { .. })));
    }
}

#[test]
fn caisson_is_the_one_with_hammers() {
    assert_eq!(Signature::of(CAISSON), Some(Signature::Hammer));
}
