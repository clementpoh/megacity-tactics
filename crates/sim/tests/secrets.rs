//! What allies lend that nobody else knows about (ADR 0057).
#![allow(clippy::unwrap_used)]

use sim::{
    ap::UNITS_PER_AP,
    battle::{
        Battle, BattleError, Command, KEY_AP, LAMP_RADIUS, LAMP_ROUNDS, LAMP_SPREAD, LITANY_AP,
        LITANY_RADIUS, LITANY_SPREAD, PLACE_AP, PROJECT_AP, PROJECT_RANGE, SEAL_AP, STUN_AP,
        STUN_RADIUS, Side, Status, THROW_AP, Unit, UnitKind,
    },
    civilians::{Affiliation, Civilian, CivilianId, Movement},
    enemy_ai::plan_turn,
    equipment::{Armour, Belt, Item, Loadout, MainWeapon, Pouch},
    events::{Event, apply_with_events, apply_with_events_decided},
    fog::{Facing, squad_view},
    grid::{
        Device, Embedded, EmbeddedSystem, FactionId, Flow, GridPos, KEYSTONE_RADIUS, Latch,
        MapPart, Material, PartKind, Storey, Surface, TileGrid, TileGridBuilder,
    },
    ranged::{
        AimError, CARBINE, Cover, GARRISON_RIFLE, GARRISON_SHOTS, ShotMode, Stray, aim_at, misses,
        shot_details,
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
    let charge = &battle(&s).charges()[0];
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
    let billed: u32 = report.collateral.values().sum();
    // The pillar and twelve cells of floor, and whatever they broke below.
    assert!(billed >= 13 * VALUE, "{billed}");
}

const DOOR: GridPos = GridPos { x: 6, y: 3, z: 0 };
const SEAL: Command = Command::Seal {
    unit: AGENT,
    at: DOOR,
};

/// A wall across column 6 with a door in it. The exit is east of it.
fn doored(door: Device, open: bool) -> TileGrid {
    let walls: Vec<_> = (0..7).map(|y| at(6, y, 0)).collect();
    let mut b = map(1, &walls);
    if open {
        b.place(DOOR, part(PartKind::Floor, 20));
    }
    b.device(DOOR, door);
    b.build()
}

#[test]
fn a_master_seal_locks_an_ordinary_door_until_somebody_breaks_it() {
    let foe = || Unit::with_facing(FOE, Side::Enemy, at(7, 3, 0), 10, 5, Facing::West);
    for open in [false, true] {
        let mut s = mission(
            doored(Device::Door, open),
            vec![agent(Belt::MasterSeal, at(1, 3, 0)), foe()],
            vec![],
        );
        assert_eq!(s.grid().latch(DOOR), Some(Latch::Lock));
        let before = state_hash(&s);
        let (cost, events) = spent(&mut s, SEAL);
        assert_eq!(cost, SEAL_AP * UNITS_PER_AP);
        assert!(events.contains(&Event::Sealed {
            unit: AGENT,
            at: DOOR,
            latch: Latch::Lock,
        }));
        assert_ne!(state_hash(&s), before);
        assert!(s.grid().sealed(DOOR));
        assert_eq!(s.grid().get(DOOR).unwrap().kind, PartKind::Wall);
        assert_eq!(s.grid().latch(DOOR), None, "it can't be undone");
        give(&mut s, Command::EndTurn);
        let through = Command::Move {
            unit: FOE,
            to: DOOR,
        };
        assert_eq!(refused(&s, through), BattleError::Blocked);
        // A blow still breaks it.
        let mut grid = s.grid().clone();
        grid.damage(DOOR, 99);
        assert_eq!(battle(&s).check(&grid, through), Ok(()));
    }
}

#[test]
fn a_master_seal_opens_a_locked_door_across_the_room() {
    let mut s = mission(
        doored(Device::Locked, false),
        vec![
            agent(Belt::MasterSeal, at(1, 3, 0)),
            Unit::new(FOE, Side::Enemy, at(11, 0, 0), 10, 5),
        ],
        vec![],
    );
    assert_eq!(s.grid().latch(DOOR), Some(Latch::Unlock));
    let wall = Command::Seal {
        unit: AGENT,
        at: at(6, 2, 0),
    };
    assert_eq!(refused(&s, wall), BattleError::NotTargetable);
    give(&mut s, SEAL);
    assert_eq!(s.grid().get(DOOR).unwrap().kind, PartKind::Floor);
    assert_eq!(
        refused(&s, SEAL),
        BattleError::Unavailable,
        "once a mission"
    );
}

#[test]
fn a_master_seal_never_locks_a_civilian_in() {
    let start = |x| {
        mission(
            doored(Device::Door, false),
            vec![
                agent(Belt::MasterSeal, at(1, 3, 0)),
                Unit::new(FOE, Side::Enemy, at(11, 0, 0), 10, 5),
            ],
            vec![Civilian::new(
                CivilianId(1),
                at(x, 5, 0),
                Affiliation::Public,
            )],
        )
    };
    assert_eq!(refused(&start(2), SEAL), BattleError::LocksIn);
    // On the exit's side of the door they can still leave.
    give(&mut start(8), SEAL);
}

/// What the finished mission adds to the ward's spread.
fn spread(s: &SimState) -> u8 {
    let context = MissionContext {
        district_owner: OWNER,
        stance: Stance::Requested,
    };
    mission_report(s, context).secret_spread
}

#[test]
fn a_daylight_lamp_shows_everything_near_it_through_walls_for_three_rounds() {
    let lamp = at(5, 3, 0);
    let mut s = mission(
        // A room beside the lamp that nobody can see into.
        map(1, &(0..7).map(|y| at(6, y, 0)).collect::<Vec<_>>()).build(),
        vec![
            agent(Belt::DaylightLamp, at(1, 3, 0)),
            Unit::new(FOE, Side::Enemy, at(5 + LAMP_RADIUS, 0, 0), 10, 5),
        ],
        vec![],
    );
    let shown = |s: &SimState, x| squad_view(s.grid(), battle(s)).contains(&at(x, 0, 0));
    assert!(!shown(&s, 8));
    let before = state_hash(&s);
    let (cost, _) = spent(
        &mut s,
        Command::Toss {
            unit: AGENT,
            at: lamp,
            item: Belt::DaylightLamp,
        },
    );
    assert_eq!(cost, THROW_AP * UNITS_PER_AP);
    assert_ne!(state_hash(&s), before);
    let shot = Command::Shoot {
        unit: AGENT,
        target: FOE,
    };
    assert!(battle(&s).check(s.grid(), shot).is_err(), "no line of fire");
    for _ in 0..LAMP_ROUNDS {
        assert!(shown(&s, 8) && !shown(&s, 9));
        next_turn(&mut s);
    }
    assert!(!shown(&s, 8));
    assert_eq!(spread(&s), LAMP_SPREAD, "it still counts once it is out");
}

fn project(x: u16, y: u16) -> Command {
    Command::Project {
        unit: AGENT,
        at: at(x, y, 0),
    }
}

/// An agent behind a wall, and `foe` at the far end of an open lane.
fn hideout(foe: Unit) -> SimState {
    mission(
        map(1, &[at(3, 1, 0), at(4, 1, 0), at(3, 2, 0)]).build(),
        vec![agent(Belt::StandInProjector, at(2, 0, 0)), foe],
        vec![],
    )
}

#[test]
fn people_shoot_at_a_stand_in_and_waste_the_round() {
    let foe =
        Unit::with_facing(FOE, Side::Enemy, at(10, 5, 0), 10, 5, Facing::West).with_weapon(CARBINE);
    let mut s = hideout(foe);
    assert_eq!(
        refused(&s, project(3, 1)),
        BattleError::NotTargetable,
        "a wall"
    );
    assert_eq!(
        refused(&s, project(3 + PROJECT_RANGE, 0)),
        BattleError::OutOfRange
    );
    let before = state_hash(&s);
    let (cost, _) = spent(&mut s, project(5, 0));
    assert_eq!(cost, PROJECT_AP * UNITS_PER_AP);
    assert_ne!(state_hash(&s), before);
    give(&mut s, Command::EndTurn);
    let plan = plan_turn(s.grid(), battle(&s));
    let mut struck = 0;
    for order in plan {
        let events = give(&mut s, order);
        struck += events
            .iter()
            .filter(|e| matches!(e, Event::StruckStandIn { owner: AGENT, .. }))
            .count();
    }
    assert!(struck > 0, "it takes the copy for an agent");
    assert_eq!(unit(&s, AGENT).hp(), 10);
    assert_eq!(battle(&s).active(), Some(AGENT));
    assert_eq!(battle(&s).stand_ins().count(), 0, "one round");
}

#[test]
fn people_walk_up_and_swing_at_a_stand_in_and_horrors_ignore_it() {
    let foe = Unit::with_facing(FOE, Side::Enemy, at(8, 0, 0), 10, 5, Facing::West);
    for (foe, fooled) in [
        (foe.clone(), true),
        (foe.with_kind(UnitKind::Vatborn), false),
    ] {
        let mut s = hideout(foe);
        give(&mut s, project(5, 0));
        give(&mut s, Command::EndTurn);
        let mut struck = false;
        for order in plan_turn(s.grid(), battle(&s)) {
            struck |= give(&mut s, order)
                .iter()
                .any(|e| matches!(e, Event::StruckStandIn { .. }));
        }
        assert_eq!(struck, fooled);
        assert_eq!(unit(&s, AGENT).hp(), 10);
    }
}

const LITANY: Command = Command::PlayLitany { unit: AGENT };

#[test]
fn horrors_near_the_litany_leave_the_squad_alone_for_one_round_unless_attacked() {
    let start = |x, kind| {
        mission(
            map(1, &[]).build(),
            vec![
                agent(Belt::Litany, at(1, 3, 0)),
                Unit::with_facing(FOE, Side::Enemy, at(x, 3, 0), 30, 5, Facing::West)
                    .with_kind(kind),
            ],
            vec![],
        )
    };
    let hunts = |s: &mut SimState| {
        give(s, Command::EndTurn);
        assert_eq!(battle(s).active(), Some(FOE));
        plan_turn(s.grid(), battle(s)) != [Command::EndTurn]
    };
    let far = 1 + LITANY_RADIUS;
    for (x, kind, hunting) in [
        (far, UnitKind::Vatborn, false),
        (far + 1, UnitKind::Vatborn, true),
        (far, UnitKind::Standard, true),
    ] {
        let mut s = start(x, kind);
        let before = state_hash(&s);
        let (cost, _) = spent(&mut s, LITANY);
        assert_eq!(cost, LITANY_AP * UNITS_PER_AP);
        assert_ne!(state_hash(&s), before);
        assert_eq!(hunts(&mut s), hunting, "{x} {kind:?}");
        assert_eq!(spread(&s), LITANY_SPREAD);
        // It ends as the agent's next turn begins.
        next_turn(&mut s);
        assert_eq!(battle(&s).litany(), None);
        assert!(hunts(&mut s));
    }
    // Beside the agent, it does not strike. An attack that misses is still an attack.
    let mut s = start(2, UnitKind::Vatborn);
    give(&mut s, LITANY);
    assert!(!hunts(&mut s));
    let mut s = start(2, UnitKind::Vatborn);
    give(&mut s, LITANY);
    let swing = Command::Attack {
        unit: AGENT,
        target: FOE,
    };
    sim::replay::apply_with_roll(&mut s, &Order(swing), Some(false)).unwrap();
    assert_eq!(unit(&s, FOE).hp(), 30);
    assert!(hunts(&mut s));
}

const SHOOT: Command = Command::Shoot {
    unit: AGENT,
    target: FOE,
};

/// The rifle at x 3 facing someone at x 7 along row 3, and perhaps a friend who can see them.
fn firing(walls: &[GridPos], watched: bool, people: Vec<Civilian>) -> SimState {
    let kit = Loadout {
        main: MainWeapon::GarrisonRifle,
        armour: Armour::None,
        belt: [Belt::SpareCell, Belt::None],
        ..Loadout::default()
    };
    let shooter = Unit::with_facing(AGENT, Side::Squad, at(3, 3, 0), 10, 20, Facing::East);
    let mut units = vec![
        shooter.with_loadout(kit),
        Unit::with_facing(FOE, Side::Enemy, at(7, 3, 0), 40, 1, Facing::East),
    ];
    if watched {
        let friend = Unit::with_facing(FRIEND, Side::Squad, at(7, 1, 0), 10, 10, Facing::All);
        units.push(friend);
    }
    mission(map(1, walls).build(), units, people)
}

/// Fire, with the roll decided.
fn fire(s: &mut SimState, hits: bool) -> Vec<Event> {
    apply_with_events_decided(s, &Order(SHOOT), hits).unwrap()
}

#[test]
fn a_garrison_rifle_shoots_through_one_wall_at_somebody_a_teammate_sees() {
    let one = [at(5, 3, 0)];
    let mut s = firing(&one, true, vec![]);
    fire(&mut s, true);
    assert_eq!(unit(&s, FOE).hp(), 40 - GARRISON_RIFLE.damage);
    assert_eq!(
        s.grid().get(one[0]).unwrap().hp,
        20,
        "the wall still stands"
    );
    assert_eq!(s.event_scrutiny(), sim::scrutiny::EXPLOSION_ROUND);

    // Nobody else sees them, or there is more than one wall.
    let alone = firing(&one, false, vec![]);
    assert!(battle(&alone).check(alone.grid(), SHOOT).is_err());
    let two = firing(&[at(5, 3, 0), at(6, 3, 0)], true, vec![]);
    assert!(battle(&two).check(two.grid(), SHOOT).is_err());
    // An ordinary gun stops at the wall.
    let carbine = agent(Belt::None, at(3, 3, 0));
    let foe = unit(&s, FOE);
    let aim = |shooter| aim_at(s.grid(), battle(&s), shooter, foe, ShotMode::Standard);
    assert!(aim(unit(&s, AGENT)).is_ok());
    assert!(matches!(aim(&carbine), Err(AimError::Blocked(_))));
}

#[test]
fn a_garrison_rifle_has_two_shots_a_mission_and_no_cell_refills_it() {
    let mut s = firing(&[], false, vec![]);
    assert_eq!(unit(&s, AGENT).charge(), Some(GARRISON_SHOTS));
    for _ in 0..GARRISON_SHOTS {
        fire(&mut s, true);
        next_turn(&mut s);
    }
    assert_eq!(unit(&s, AGENT).charge(), Some(0));
    assert!(battle(&s).check(s.grid(), SHOOT).is_err());
    let reload = Command::Reload { unit: AGENT };
    assert_eq!(refused(&s, reload), BattleError::Unavailable);
}

#[test]
fn a_miss_from_a_garrison_rifle_hits_whoever_is_behind() {
    let behind = at(9, 3, 0);
    let person = || vec![Civilian::new(CivilianId(1), behind, Affiliation::Public)];
    // Cover does nothing, so every miss flies on.
    let mut s = firing(&[at(5, 3, 0)], true, person());
    let events = fire(&mut s, false);
    assert!(
        events.contains(&Event::StrayCivilian { at: behind }),
        "{events:?}"
    );
    assert_eq!(unit(&s, FOE).hp(), 40);

    // A wall stops it, and the owner has something to complain about.
    let mut s = firing(&[at(5, 3, 0), at(8, 3, 0)], true, person());
    fire(&mut s, false);
    assert_eq!(
        s.grid().get(at(8, 3, 0)).unwrap().hp,
        20 - GARRISON_RIFLE.damage
    );
    let seen = |s: &SimState, known: &dyn Fn(GridPos) -> bool| {
        let gun = Some(GARRISON_RIFLE);
        misses(s.grid(), battle(s), gun, at(3, 3, 0), at(7, 3, 0), known)
    };
    assert_eq!(seen(&s, &|_| true), [Stray::Part(at(8, 3, 0)); 8]);
    assert_eq!(
        seen(&s, &|p| p.x < 8),
        [Stray::Lost; 8],
        "a forecast stops at the fog"
    );
}

#[test]
fn no_wall_or_prop_is_cover_against_a_garrison_rifle() {
    let s = firing(&[at(6, 3, 0)], true, vec![]);
    let foe = Unit::with_facing(FOE, Side::Enemy, at(7, 3, 0), 40, 1, Facing::East);
    let cover = |kit: Unit| {
        let (_, parts) = shot_details(s.grid(), &kit, &foe, ShotMode::Standard).unwrap();
        parts.cover
    };
    assert_eq!(cover(agent(Belt::None, at(3, 3, 0))), Cover::Full);
    assert_eq!(cover(unit(&s, AGENT).clone()), Cover::None);
}
