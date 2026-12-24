//! Belt items (ADR 0024): the steam canister, the breaching charge, and stocking them.
#![allow(clippy::unwrap_used)]

use sim::{
    battle::{Battle, BattleError, Command, PLACE_AP, Side, THROW_AP, THROW_RANGE, Unit},
    city::{Campaign, CityError, START_FUNDING, Supply},
    equipment::{Armour, Belt, CHARGE_PRICE, Item, Loadout, Pouch, VEST_POINTS},
    events::{Event, apply_with_events_decided},
    fog::Facing,
    grid::{
        CHARGE_BLAST, Cloud, GridPos, MapPart, Material, PartKind, STEAM_ROUNDS, TileGridBuilder,
    },
    los::has_line_of_sight,
    replay::{Command::Battle as Order, SimState, StepError, state_hash},
    scrutiny::{EXPLOSION_ROUND, total},
    soldiers::SoldierId,
    turn::UnitId,
};

const AGENT: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);
const FRIEND: UnitId = UnitId(3);
/// A wall below the agent, with floor on both sides.
const WALL: GridPos = GridPos { x: 2, y: 3, z: 0 };

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// A 16 x 5 floor with one wall. The agent stands beside it with `belt`, and acts first.
fn scene(belt: [Belt; 2], enemy: GridPos) -> SimState {
    let part = |kind| MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    };
    let mut b = TileGridBuilder::new(16, 5, 1);
    for y in 0..5 {
        for x in 0..16 {
            b.place(at(x, y), part(PartKind::Floor));
        }
    }
    b.place(WALL, part(PartKind::Wall));
    let kit = Loadout {
        armour: Armour::None,
        belt,
        ..Loadout::default()
    };
    let unit =
        |id, side, p, initiative, facing| Unit::with_facing(id, side, p, 10, initiative, facing);
    let battle = Battle::new(vec![
        unit(AGENT, Side::Squad, at(2, 2), 9, Facing::East).with_loadout(kit),
        unit(ENEMY, Side::Enemy, enemy, 5, Facing::West),
        unit(FRIEND, Side::Squad, at(15, 4), 2, Facing::West).with_loadout(kit),
    ]);
    SimState::mission(b.build(), 1, battle, 0)
}

fn give(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), true)
}

fn hp(s: &SimState, id: UnitId) -> u16 {
    s.battle().unwrap().unit(id).unwrap().hp()
}

fn refused(s: &SimState, command: Command) -> BattleError {
    s.battle().unwrap().check(s.grid(), command).unwrap_err()
}

fn steamy(s: &SimState) -> Vec<GridPos> {
    let cloud = |p: &GridPos| matches!(s.grid().cloud(*p), Some(Cloud::Steam { .. }));
    s.grid().iter().map(|(p, _)| p).filter(cloud).collect()
}

fn throw(to: GridPos) -> Command {
    Command::Throw {
        unit: AGENT,
        at: to,
    }
}

const PLACE: Command = Command::PlaceCharge {
    unit: AGENT,
    at: WALL,
};
const CANISTER: [Belt; 2] = [Belt::SteamCanister, Belt::None];
const CHARGE: [Belt; 2] = [Belt::None, Belt::BreachingCharge];

#[test]
fn a_canister_lands_exactly_where_aimed_and_hides_people_for_two_rounds() {
    let mut s = scene(CANISTER, at(12, 2));
    let (from, target) = (at(2, 2), at(6, 2));
    let before = s.battle().unwrap().ap(AGENT);
    assert!(has_line_of_sight(s.grid(), from, at(12, 2)));
    let events = give(&mut s, throw(target)).unwrap();
    assert_eq!(
        events,
        [Event::Threw {
            unit: AGENT,
            at: target
        }]
    );
    let mut cross = vec![target, at(5, 2), at(7, 2), at(6, 1), at(6, 3)];
    cross.sort();
    let mut filled = steamy(&s);
    filled.sort();
    assert_eq!(filled, cross);
    assert_eq!(u16::from(before - s.battle().unwrap().ap(AGENT)), THROW_AP);
    assert!(!has_line_of_sight(s.grid(), from, at(12, 2)));

    // Used up, and it was the only one.
    assert_eq!(refused(&s, throw(target)), BattleError::Unavailable);
    for round in 1..=STEAM_ROUNDS {
        assert!(!steamy(&s).is_empty(), "round {round}");
        for _ in 0..3 {
            give(&mut s, Command::EndTurn).unwrap();
        }
    }
    assert!(steamy(&s).is_empty());
}

#[test]
fn a_throw_needs_a_canister_range_and_a_clear_view() {
    let s = scene(CANISTER, at(14, 0));
    let reach = 2 + THROW_RANGE;
    assert!(
        s.battle()
            .unwrap()
            .check(s.grid(), throw(at(reach, 2)))
            .is_ok()
    );
    assert_eq!(
        refused(&s, throw(at(reach + 1, 2))),
        BattleError::OutOfRange
    );
    assert_eq!(refused(&s, throw(WALL)), BattleError::NotTargetable);
    assert_eq!(
        refused(&s, throw(at(0, 2))),
        BattleError::Blocked,
        "behind the agent"
    );
    let mut south = s.clone();
    let facing = Facing::South;
    give(
        &mut south,
        Command::Turn {
            unit: AGENT,
            facing,
        },
    )
    .unwrap();
    assert_eq!(
        refused(&south, throw(at(2, 4))),
        BattleError::Blocked,
        "past the wall"
    );
    assert_eq!(refused(&s, throw(at(40, 2))), BattleError::OffMap);
    let empty = scene(CHARGE, at(12, 2));
    assert_eq!(refused(&empty, throw(at(5, 2))), BattleError::Unavailable);
}

#[test]
fn a_charge_goes_off_at_the_start_of_its_placers_next_turn() {
    // The enemy stands on the far side of the wall.
    let mut s = scene(CHARGE, at(2, 4));
    let quiet = total(&s);
    let before = s.battle().unwrap().ap(AGENT);
    give(&mut s, PLACE).unwrap();
    assert_eq!(u16::from(before - s.battle().unwrap().ap(AGENT)), PLACE_AP);
    assert_eq!(refused(&s, PLACE), BattleError::Unavailable, "used up");
    for turn in [AGENT, ENEMY] {
        assert_eq!(s.battle().unwrap().active(), Some(turn));
        give(&mut s, Command::EndTurn).unwrap();
        assert_eq!(s.grid().get(WALL).unwrap().kind, PartKind::Wall);
    }
    assert_eq!(total(&s), quiet, "placing it draws nothing");
    let events = give(&mut s, Command::EndTurn).unwrap();
    assert!(events.contains(&Event::ChargeWentOff { at: WALL }));
    assert_eq!(s.battle().unwrap().active(), Some(AGENT));
    assert_eq!(s.grid().get(WALL).unwrap().kind, PartKind::Rubble);
    // It catches whoever is beside it, the placer included.
    for id in [AGENT, ENEMY] {
        assert_eq!(hp(&s, id), 10 - CHARGE_BLAST.unit_damage);
    }
    assert_eq!(hp(&s, FRIEND), 10);
    assert_eq!(total(&s) - quiet, EXPLOSION_ROUND);
    assert!(s.battle().unwrap().charges().is_empty());
}

#[test]
fn a_charge_needs_a_wall_or_prop_in_reach() {
    let s = scene(CHARGE, at(12, 2));
    let place = |p| Command::PlaceCharge { unit: AGENT, at: p };
    assert_eq!(refused(&s, place(at(2, 1))), BattleError::NotTargetable);
    assert_eq!(refused(&s, place(at(9, 2))), BattleError::OutOfRange);
    let empty = scene(CANISTER, at(12, 2));
    assert_eq!(refused(&empty, PLACE), BattleError::Unavailable);
}

#[test]
fn delaying_a_turn_does_not_set_off_its_own_charge() {
    let mut s = scene(CHARGE, at(12, 2));
    give(&mut s, PLACE).unwrap();
    give(&mut s, Command::Delay { unit: AGENT }).unwrap();
    give(&mut s, Command::EndTurn).unwrap();
    give(&mut s, Command::EndTurn).unwrap();
    // The rest of the same turn.
    assert_eq!(s.battle().unwrap().active(), Some(AGENT));
    assert_eq!(s.grid().get(WALL).unwrap().kind, PartKind::Wall);
    give(&mut s, Command::EndTurn).unwrap();
    assert_eq!(s.grid().get(WALL).unwrap().kind, PartKind::Rubble);
}

#[test]
fn a_charge_still_goes_off_when_its_placer_is_down_or_dead() {
    for extraction in [false, true] {
        let mut s = scene(CHARGE, at(2, 1));
        if extraction {
            // Agents bleed out in place here. Otherwise they leave the battle at once.
            s = s.with_extraction(None);
        }
        give(&mut s, PLACE).unwrap();
        give(&mut s, Command::EndTurn).unwrap();
        for _ in 0..2 {
            // Each blow takes 4 of the agent's 10 hit points.
            let _ = give(
                &mut s,
                Command::Attack {
                    unit: ENEMY,
                    target: AGENT,
                },
            );
        }
        give(&mut s, Command::EndTurn).unwrap();
        assert_eq!(s.grid().get(WALL).unwrap().kind, PartKind::Wall);
        give(&mut s, Command::EndTurn).unwrap();
        // Back to the agent for a last blow, on the round the charge is due.
        assert_eq!(s.grid().get(WALL).unwrap().kind, PartKind::Rubble);
        let down = s
            .battle()
            .unwrap()
            .unit(AGENT)
            .is_none_or(|u| u.down().is_some());
        assert!(down, "extraction {extraction}");
        assert_eq!(s.battle().unwrap().active(), Some(ENEMY));
    }
}

#[test]
fn what_is_left_on_a_belt_and_a_waiting_charge_are_part_of_the_state() {
    let hash = |belt| state_hash(&scene(belt, at(12, 2)));
    let mut all: Vec<_> = [
        [Belt::None, Belt::None],
        CANISTER,
        CHARGE,
        [Belt::BreachingCharge, Belt::None],
    ]
    .map(hash)
    .into();
    let mut s = scene(CHARGE, at(12, 2));
    give(&mut s, PLACE).unwrap();
    all.push(state_hash(&s));
    let n = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), n);
}

#[test]
fn everyone_has_one_canister_and_two_charges_are_shared_until_more_are_bought() {
    let (mut c, _) = Campaign::prototype();
    let agents = c.roster().members().len();
    let belt = |pouch, item| Item::Belt(pouch, item);
    let canister = belt(Pouch::Second, Belt::SteamCanister);
    let charge = belt(Pouch::Second, Belt::BreachingCharge);
    for m in c.roster().members() {
        assert_eq!(m.loadout.belt, CANISTER);
    }
    // Every canister is on a belt already, so a second one is somebody else's.
    let limited = |free, owned| Supply::Limited { free, owned };
    assert_eq!(c.supply(canister), limited(0, agents));
    let [a, b, d] = [1, 2, 3].map(SoldierId);
    assert_eq!(c.equip(a, canister), Err(CityError::OutOfStock));
    c.equip(b, belt(Pouch::First, Belt::None)).unwrap();
    c.equip(a, canister).unwrap();

    assert_eq!(c.supply(charge), limited(2, 2));
    c.equip(b, belt(Pouch::First, Belt::BreachingCharge))
        .unwrap();
    c.equip(b, charge).unwrap();
    assert_eq!(c.equip(d, charge), Err(CityError::OutOfStock));

    assert_eq!(c.buy(Belt::SteamCanister), Err(CityError::NotForSale));
    c.buy(Belt::BreachingCharge).unwrap();
    assert_eq!(c.funding(), START_FUNDING - CHARGE_PRICE);
    assert_eq!(c.supply(charge), limited(1, 3));
    c.equip(d, charge).unwrap();
    while c.can_buy(Belt::BreachingCharge).is_ok() {
        c.buy(Belt::BreachingCharge).unwrap();
    }
    assert!((0..CHARGE_PRICE).contains(&c.funding()));
    assert_eq!(
        c.buy(Belt::BreachingCharge),
        Err(CityError::InsufficientFunds)
    );
}

#[test]
fn a_belt_goes_into_the_field_unless_the_dispatch_is_older() {
    let (mut c, _) = Campaign::prototype();
    let a = SoldierId(1);
    let charge = Item::Belt(Pouch::Second, Belt::BreachingCharge);
    c.equip(a, charge).unwrap();
    let mut districts = c.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| c.incident(d).is_some()).unwrap();
    let mut old = c.clone();
    let belt = |plan: sim::city::MissionPlan| {
        let start = plan.start();
        let unit = start.battle().unwrap().unit(AGENT).unwrap();
        assert_eq!(unit.armour(), VEST_POINTS);
        unit.belt().collect::<Vec<_>>()
    };
    let plan = c.launch_with_squad(district, &[a]).unwrap();
    assert!(plan.lineup.unwrap().has_belts());
    assert_eq!(belt(plan), [Belt::SteamCanister, Belt::BreachingCharge]);
    assert_eq!(
        c.buy(Belt::BreachingCharge),
        Err(CityError::MissionUnderway)
    );

    let plan = old.launch_pre_belts(district, &[a]).unwrap();
    assert!(!plan.lineup.unwrap().has_belts());
    assert_eq!(belt(plan), []);
}
