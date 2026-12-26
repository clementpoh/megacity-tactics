//! What allies lend that nobody else knows about (ADR 0057).
#![allow(clippy::unwrap_used)]

use sim::{
    ap::UNITS_PER_AP,
    battle::{
        Battle, BattleError, Command, KEY_AP, PLACE_AP, STUN_AP, STUN_RADIUS, Side, Status, Unit,
        UnitKind,
    },
    civilians::{Affiliation, Civilian, CivilianId, Movement},
    equipment::{Armour, Belt, Item, Loadout, Pouch},
    events::{Event, apply_with_events},
    fog::Facing,
    grid::{
        Embedded, EmbeddedSystem, FactionId, Flow, GridPos, KEYSTONE_RADIUS, MapPart, Material,
        PartKind, Storey, Surface, TileGrid, TileGridBuilder,
    },
    replay::{Command::Battle as Order, SimState, state_hash},
    results::{MissionContext, Stance, mission_report},
    turn::UnitId,
};

const AGENT: UnitId = UnitId(1);
const FRIEND: UnitId = UnitId(2);
const FOE: UnitId = UnitId(3);
const HORROR: UnitId = UnitId(4);
const FAR: UnitId = UnitId(5);
const OWNER: FactionId = FactionId(4);
const VALUE: u32 = 8;

fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

fn part(kind: PartKind, hp: u16) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: Some(OWNER),
        value: VALUE,
        hp,
        embedded: None,
    }
}

/// Open floors 12 by 7, with walls at `walls` and an exit in the far corner. A raised floor
/// needs a wall below it to hold it up.
fn map(levels: u8, walls: &[GridPos]) -> TileGridBuilder {
    let mut b = TileGridBuilder::new(12, 7, levels);
    for z in 0..levels {
        for y in 0..7 {
            for x in 0..12 {
                b.place(at(x, y, z), part(PartKind::Floor, 10));
            }
        }
    }
    for &p in walls {
        b.place(p, part(PartKind::Wall, 20));
    }
    b.exit(at(11, 6, 0));
    b
}

fn agent(item: Belt, pos: GridPos) -> Unit {
    let kit = Loadout {
        armour: Armour::None,
        belt: [Belt::None; 2],
        ..Loadout::default()
    };
    Unit::with_facing(AGENT, Side::Squad, pos, 10, 20, Facing::East)
        .with_loadout(kit.with(Item::Belt(Pouch::First, item)))
}

fn mission(grid: TileGrid, units: Vec<Unit>, people: Vec<Civilian>) -> SimState {
    let battle = Battle::with_civilians(units, people).with_salvage();
    SimState::mission(grid, 1, battle, 0)
}

fn battle(s: &SimState) -> &Battle {
    s.battle().unwrap()
}

fn unit(s: &SimState, id: UnitId) -> &Unit {
    battle(s).unit(id).unwrap()
}

fn give(s: &mut SimState, command: Command) -> Vec<Event> {
    apply_with_events(s, &Order(command)).unwrap()
}

fn refused(s: &SimState, command: Command) -> BattleError {
    battle(s).check(s.grid(), command).unwrap_err()
}

fn down(s: &SimState, id: UnitId) -> bool {
    battle(s).has_status(id, Status::KnockedDown)
}

/// The events until the agent acts again.
fn next_turn(s: &mut SimState) -> Vec<Event> {
    let round = battle(s).round_number();
    let mut events = Vec::new();
    while battle(s).round_number() == round || battle(s).active() != Some(AGENT) {
        events.extend(give(s, Command::EndTurn));
    }
    events
}

fn spent(s: &mut SimState, command: Command) -> (u16, Vec<Event>) {
    let before = battle(s).ap_units(AGENT);
    let events = give(s, command);
    (before - battle(s).ap_units(AGENT), events)
}

/// Step west along the row to `to`.
fn walk(s: &mut SimState, to: GridPos) {
    while unit(s, AGENT).pos() != to {
        let from = unit(s, AGENT).pos();
        let to = GridPos {
            x: from.x - 1,
            ..from
        };
        give(s, Command::Move { unit: AGENT, to });
    }
}

const STUN: Command = Command::Stun { unit: AGENT };

#[test]
fn a_crowd_stunner_floors_everyone_near_it_except_horrors_and_hurts_nobody() {
    let person = |id, x, y| Civilian::new(CivilianId(id), at(x, y, 0), Affiliation::Public);
    let mut s = mission(
        // Somebody behind the wall is safe.
        map(1, &[at(5, 2, 0)]).build(),
        vec![
            agent(Belt::CrowdStunner, at(5, 3, 0)),
            Unit::new(FRIEND, Side::Squad, at(4, 3, 0), 10, 9),
            Unit::new(FOE, Side::Enemy, at(5 + STUN_RADIUS, 3, 0), 10, 8),
            Unit::new(HORROR, Side::Enemy, at(5, 4, 0), 10, 7).with_kind(UnitKind::Silt),
            Unit::new(FAR, Side::Enemy, at(6 + STUN_RADIUS, 3, 0), 10, 6),
        ],
        vec![person(1, 4, 4), person(2, 5, 1)],
    );
    let quiet = state_hash(&s);
    assert_eq!(battle(&s).stunned(s.grid(), AGENT), [FRIEND, FOE]);
    let (cost, events) = spent(&mut s, STUN);
    assert_eq!(cost, STUN_AP * UNITS_PER_AP);
    assert!(events.contains(&Event::Stunned {
        unit: AGENT,
        at: at(5, 3, 0),
        people: 1,
    }));
    for (id, falls) in [
        (AGENT, false),
        (FRIEND, true),
        (FOE, true),
        (HORROR, false),
        (FAR, false),
    ] {
        assert_eq!(down(&s, id), falls, "{id:?}");
        assert_eq!(unit(&s, id).hp(), 10, "{id:?}");
    }
    assert_ne!(state_hash(&s), quiet);
    let floored = |s: &SimState, id| battle(s).crowd().get(CivilianId(id)).unwrap().is_dazed();
    assert!(floored(&s, 1) && !floored(&s, 2));
    assert_eq!(refused(&s, STUN), BattleError::Unavailable, "one a mission");

    // The noise frightens the person on the floor, who only gets up at the end of the round.
    next_turn(&mut s);
    let person = *battle(&s).crowd().get(CivilianId(1)).unwrap();
    assert_eq!(person.pos(), at(4, 4, 0));
    assert_eq!(person.movement(), Movement::Fleeing);
    assert!(!person.is_dazed() && !person.is_hurt());
    assert!(!down(&s, FOE) && !down(&s, FRIEND));
    next_turn(&mut s);
    assert_ne!(
        battle(&s).crowd().get(CivilianId(1)).map(Civilian::pos),
        Some(at(4, 4, 0))
    );
}

const POOL: GridPos = GridPos { x: 1, y: 5, z: 0 };

fn key(at: GridPos, flow: Flow) -> Command {
    Command::TurnKey {
        unit: AGENT,
        at,
        flow,
    }
}

/// A wall across column 5 with a doorway at (5, 5) and a water main in it at (5, 3).
fn plumbed() -> TileGridBuilder {
    let walls: Vec<_> = (0..7).filter(|&y| y != 5).map(|y| at(5, y, 0)).collect();
    let mut b = map(1, &walls);
    let mut pipe = part(PartKind::Wall, 20);
    pipe.embedded = Some(Embedded {
        system: EmbeddedSystem::WaterMain,
        owner: Some(OWNER),
        value: 200,
    });
    b.place(at(5, 3, 0), pipe).pool(POOL);
    b
}

#[test]
fn a_mains_key_floods_or_drains_the_agents_room_and_breaks_nothing() {
    let main = at(5, 3, 0);
    let units = || {
        vec![
            agent(Belt::MainsKey, at(4, 3, 0)).with_loadout(Loadout {
                belt: [Belt::MainsKey; 2],
                ..Loadout::default()
            }),
            Unit::new(FOE, Side::Enemy, at(1, 1, 0), 10, 5),
        ]
    };
    let mut s = mission(plumbed().build(), units(), vec![]);
    assert_eq!(
        refused(&s, key(at(5, 4, 0), Flow::Flood)),
        BattleError::NotTargetable
    );
    give(&mut s, Command::Ignite { unit: FOE });
    let (cost, events) = spent(&mut s, key(main, Flow::Flood));
    assert_eq!(cost, KEY_AP * UNITS_PER_AP);
    assert!(events.contains(&Event::TurnedKey {
        unit: AGENT,
        at: main,
        flow: Flow::Flood,
    }));
    for y in 0..7 {
        for x in 0..5 {
            assert_eq!(s.grid().surface(at(x, y, 0)), Some(Surface::Water));
        }
        for x in 6..12 {
            assert_eq!(s.grid().surface(at(x, y, 0)), None, "the next room");
        }
    }
    assert_eq!(s.grid().surface(at(5, 5, 0)), None, "the doorway");
    assert!(!battle(&s).has_status(FOE, Status::Burning));
    assert_eq!(s.grid().get(main).unwrap().kind, PartKind::Wall);
    let context = MissionContext {
        district_owner: OWNER,
        stance: Stance::Requested,
    };
    let report = mission_report(&s, context);
    assert!(report.collateral.is_empty(), "nobody is billed for water");

    // Draining takes back all but the pools that are always there.
    let (_, _) = spent(&mut s, key(main, Flow::Drain));
    for y in 0..7 {
        for x in 0..5 {
            let left = (at(x, y, 0) == POOL).then_some(Surface::Water);
            assert_eq!(s.grid().surface(at(x, y, 0)), left);
        }
    }
    assert_eq!(
        refused(&s, key(main, Flow::Flood)),
        BattleError::Unavailable,
        "each key turns once"
    );
}

fn keystone(at: GridPos, storey: Storey) -> Command {
    Command::PlaceKeystone {
        unit: AGENT,
        at,
        storey,
    }
}

/// Two floors on two pillars, at (2, 0) and (5, 3).
fn pillared() -> TileGrid {
    let mut b = map(2, &[at(2, 0, 0), at(5, 3, 0), at(5, 3, 1)]);
    b.exit(at(11, 6, 1));
    b.build()
}

#[test]
fn a_keystone_charge_drops_the_floor_it_holds_up_and_spares_whoever_is_beside_it() {
    let pillar = at(5, 3, 0);
    let mut s = mission(
        pillared(),
        vec![
            agent(Belt::KeystoneCharge, at(4, 3, 0)),
            Unit::new(FOE, Side::Enemy, at(6, 3, 1), 10, 8),
            Unit::new(HORROR, Side::Enemy, at(5, 5, 0), 10, 7),
            Unit::new(FAR, Side::Enemy, at(7, 4, 1), 10, 6),
        ],
        vec![],
    );
    let cut = s.grid().keystone_drop(pillar, Storey::Above);
    assert!(cut.iter().all(|p| p.z == 1));
    assert_eq!(
        cut.len(),
        12,
        "two steps each way, and the wall above stays"
    );
    let (cost, _) = spent(&mut s, keystone(pillar, Storey::Above));
    assert_eq!(cost, PLACE_AP * UNITS_PER_AP);
    let charge = battle(&s).charges()[0];
    assert_eq!(charge.keystone, Some(Storey::Above));
    walk(&mut s, at(2, 3, 0));
    let events = next_turn(&mut s);
    assert!(events.contains(&Event::ChargeWentOff { at: pillar }));
    for p in cut {
        assert_eq!(s.grid().get(p), None, "{p:?}");
    }
    assert_eq!(s.grid().get(pillar).unwrap().kind, PartKind::Rubble);
    assert_eq!(unit(&s, FOE).pos().z, 0, "it fell");
    assert!(unit(&s, FOE).hp() < 10);
    assert!(unit(&s, HORROR).hp() < 10, "it was underneath");
    assert_eq!(unit(&s, FAR).pos(), at(7, 4, 1), "out of reach");
    assert_eq!(unit(&s, FAR).hp(), 10);
    assert_eq!(unit(&s, AGENT).hp(), 10);
}

#[test]
fn a_keystone_charge_can_take_the_floor_from_under_its_pillar() {
    let pillar = at(5, 3, 1);
    let units = |z| {
        vec![
            agent(Belt::KeystoneCharge, at(4, 3, z)),
            Unit::new(FOE, Side::Enemy, at(5, 4, 1), 10, 5),
        ]
    };
    let mut s = mission(pillared(), units(1), vec![]);
    assert_eq!(
        refused(&s, keystone(pillar, Storey::Above)),
        BattleError::Unavailable,
        "there is only the roof"
    );
    assert_eq!(
        refused(&s, keystone(at(4, 4, 1), Storey::Below)),
        BattleError::NotTargetable
    );
    give(&mut s, keystone(pillar, Storey::Below));
    walk(&mut s, at(4 - KEYSTONE_RADIUS, 3, 1));
    next_turn(&mut s);
    assert_eq!(s.grid().get(pillar), None);
    assert_eq!(unit(&s, FOE).pos().z, 0);
    assert_eq!(unit(&s, AGENT).pos().z, 1);
    // The ground never falls.
    let s = mission(pillared(), units(0), vec![]);
    assert_eq!(
        refused(&s, keystone(at(5, 3, 0), Storey::Below)),
        BattleError::Unavailable
    );
}

#[test]
fn the_building_is_paid_for_when_a_keystone_brings_it_down() {
    let mut s = mission(
        pillared(),
        vec![
            agent(Belt::KeystoneCharge, at(4, 3, 0)),
            Unit::new(FOE, Side::Enemy, at(0, 6, 1), 10, 5),
        ],
        vec![],
    );
    give(&mut s, keystone(at(5, 3, 0), Storey::Above));
    next_turn(&mut s);
    let context = MissionContext {
        district_owner: OWNER,
        stance: Stance::Requested,
    };
    let report = mission_report(&s, context);
    let billed: u32 = report.collateral.iter().map(|(_, value)| value).sum();
    // The pillar and twelve cells of floor, and whatever they broke below.
    assert!(billed >= 13 * VALUE, "{billed}");
}
