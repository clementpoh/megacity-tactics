//! The item that each faction sells to anybody (ADR 0058).
#![allow(clippy::unwrap_used)]

use sim::{
    ap::TURN_AP,
    battle::{
        ATTACK_AP, ATTACK_DAMAGE, Battle, BattleError, Command, DOSE_AP, DOSE_HP, FLASH_AP,
        HAIL_AP, HAIL_RADIUS, RELOAD_AP, SLAM_DAMAGE, Side, Status, Unit, UnitKind,
    },
    city::Campaign,
    civilians::{Affiliation, Civilian, CivilianId, Movement},
    equipment::{
        Armour, Belt, COAT_HIDES, COAT_POINTS, HAMMER_DAMAGE, Item, Loadout, MainWeapon, Pouch,
        Secondary, Slot,
    },
    events::{Event, apply_with_events_decided},
    factions::TEAMS,
    fog::{Facing, SIGHT_RADIUS},
    grid::{GridPos, MapPart, Material, PartKind, Surface, TileGrid, TileGridBuilder},
    makers::{self, maker},
    ranged::{CELL_SHOTS, CLOSE_RANGE, SHOTGUN, SPREAD_DAMAGE, ShotMode, shot_details},
    replay::{Command::Battle as Order, SimState, StepError},
    turn::UnitId,
};

const AGENT: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);
const FRIEND: UnitId = UnitId(3);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind, material: Material, hp: u16) -> MapPart {
    MapPart {
        kind,
        material,
        owner: None,
        value: 0,
        hp,
        embedded: None,
    }
}

/// A 20 x 5 wooden floor with an exit in the far corner.
fn floor(extra: &[(GridPos, MapPart)]) -> TileGrid {
    let mut b = TileGridBuilder::new(20, 5, 1);
    for y in 0..5 {
        for x in 0..20 {
            b.place(at(x, y), part(PartKind::Floor, Material::Wood, 10));
        }
    }
    for (p, part) in extra {
        b.place(*p, part.clone());
    }
    b.exit(at(19, 4));
    b.build()
}

fn kit(item: Item) -> Loadout {
    Loadout {
        armour: Armour::None,
        belt: [Belt::None; 2],
        ..Loadout::default()
    }
    .with(item)
}

fn belt(item: Belt) -> Item {
    Item::Belt(Pouch::First, item)
}

fn agent(item: Item) -> Unit {
    Unit::with_facing(AGENT, Side::Squad, at(2, 2), 10, 9, Facing::East).with_loadout(kit(item))
}

fn enemy(x: u16) -> Unit {
    Unit::with_facing(ENEMY, Side::Enemy, at(x, 2), 30, 5, Facing::West)
}

fn mission(grid: TileGrid, units: Vec<Unit>) -> SimState {
    SimState::mission(grid, 1, Battle::new(units), 0)
}

fn battle(s: &SimState) -> &Battle {
    s.battle().unwrap()
}

fn unit(s: &SimState, id: UnitId) -> &Unit {
    battle(s).unit(id).unwrap()
}

fn give(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), true)
}

fn refused(s: &SimState, command: Command) -> BattleError {
    battle(s).check(s.grid(), command).unwrap_err()
}

fn toss(item: Belt, to: GridPos) -> Command {
    Command::Toss {
        unit: AGENT,
        at: to,
        item,
    }
}

const SHOOT: Command = Command::Shoot {
    unit: AGENT,
    target: ENEMY,
};
const STRIKE: Command = Command::Attack {
    unit: AGENT,
    target: ENEMY,
};
const HAIL: Command = Command::Hail { unit: AGENT };
const RELOAD: Command = Command::Reload { unit: AGENT };
const DOSE: Command = Command::Dose { unit: AGENT };

#[test]
fn every_faction_sells_one_new_item_to_anybody_at_one_price() {
    let first = |item: &Item| !matches!(item, Item::Belt(Pouch::Second, _));
    let range: Vec<_> = Item::all()
        .filter(|i| i.is_open_range() && first(i))
        .collect();
    // Four of them sell a helmet as well.
    let mut sellers: Vec<_> = range
        .iter()
        .filter(|i| i.slot() != Slot::Helmet)
        .map(|&item| maker(item).unwrap().faction().unwrap())
        .collect();
    sellers.sort_unstable_by_key(|f| f.0);
    let mut factions = TEAMS.to_vec();
    factions.sort_unstable_by_key(|f| f.0);
    assert_eq!(sellers, factions);

    for item in range {
        let (mut c, _) = Campaign::prototype();
        assert_eq!(item.stock(), Some(0), "{item:?}");
        assert_eq!(c.price(item).unwrap().1, makers::PRICE, "{item:?}");
        let funds = c.funding();
        c.buy(item).unwrap();
        assert_eq!(c.funding(), funds - makers::PRICE);
        let agent = c.roster().members()[0].soldier.id;
        c.equip(agent, item).unwrap();
    }
}

#[test]
fn a_shotgun_is_strong_up_close_and_weak_beyond() {
    let gun = Item::Main(MainWeapon::Shotgun);
    for (range, damage, pushed) in [
        (1, SHOTGUN.damage, true),
        (CLOSE_RANGE, SHOTGUN.damage, true),
        (CLOSE_RANGE + 1, SPREAD_DAMAGE, false),
        (SHOTGUN.max_range, SPREAD_DAMAGE, false),
    ] {
        let mut s = mission(floor(&[]), vec![agent(gun), enemy(2 + range)]);
        let (me, them) = (unit(&s, AGENT), unit(&s, ENEMY));
        let (preview, _) = shot_details(s.grid(), me, them, ShotMode::Standard).unwrap();
        assert_eq!(preview.damage, damage, "{range}");
        give(&mut s, SHOOT).unwrap();
        let them = unit(&s, ENEMY);
        assert_eq!(them.hp(), 30 - damage, "{range}");
        assert_eq!(
            them.pos(),
            at(2 + range + u16::from(pushed), 2),
            "{range} tiles"
        );
    }
    let far = mission(floor(&[]), vec![agent(gun), enemy(3 + SHOTGUN.max_range)]);
    assert_eq!(refused(&far, SHOOT), BattleError::OutOfRange);
}

#[test]
fn a_shotgun_slams_its_target_into_a_wall_but_does_not_move_plate() {
    let gun = Item::Main(MainWeapon::Shotgun);
    let wall = part(PartKind::Wall, Material::Concrete, 20);
    let mut s = mission(floor(&[(at(5, 2), wall)]), vec![agent(gun), enemy(4)]);
    give(&mut s, SHOOT).unwrap();
    let them = unit(&s, ENEMY);
    assert_eq!(them.pos(), at(4, 2));
    assert_eq!(them.hp(), 30 - SHOTGUN.damage - SLAM_DAMAGE);

    let heavy = enemy(4).with_loadout(kit(Item::Armour(Armour::Plate)));
    let mut s = mission(floor(&[]), vec![agent(gun), heavy]);
    give(&mut s, SHOOT).unwrap();
    assert_eq!(unit(&s, ENEMY).pos(), at(4, 2));
}

#[test]
fn a_hammer_breaks_walls_fast_and_kills_like_a_knife() {
    let hammer = Item::Secondary(Secondary::Hammer);
    let wall = part(PartKind::Wall, Material::Concrete, HAMMER_DAMAGE * 2);
    let strike = Command::AttackPart {
        unit: AGENT,
        at: at(3, 2),
    };
    let mut s = mission(floor(&[(at(3, 2), wall)]), vec![agent(hammer), enemy(12)]);
    let ap = battle(&s).ap(AGENT);
    give(&mut s, strike).unwrap();
    assert_eq!(s.grid().get(at(3, 2)).unwrap().hp, HAMMER_DAMAGE);
    assert_eq!(battle(&s).ap(AGENT), ap - ATTACK_AP);
    give(&mut s, strike).unwrap();
    assert_eq!(s.grid().get(at(3, 2)).unwrap().kind, PartKind::Rubble);
    // Nobody fired a gun.
    assert_eq!(s.event_scrutiny(), 0);

    let mut s = mission(floor(&[]), vec![agent(hammer), enemy(3)]);
    give(&mut s, STRIKE).unwrap();
    assert_eq!(unit(&s, ENEMY).hp(), 30 - ATTACK_DAMAGE);
    assert!(!unit(&s, AGENT).unarmed() && !unit(&s, AGENT).has_blade());
}

#[test]
fn a_loudhailer_calms_everyone_within_six_tiles_and_sends_them_out() {
    let person = |id, x| Civilian::new(CivilianId(id), at(x, 3), Affiliation::Public);
    let crowd = vec![
        person(1, 3),
        person(2, 1 + HAIL_RADIUS),
        person(3, 2 + HAIL_RADIUS),
    ];
    let scene = |item| {
        let b = Battle::with_civilians(vec![agent(item), enemy(7)], crowd.clone());
        SimState::mission(floor(&[]), 1, b, 0)
    };
    let mut s = scene(Item::Secondary(Secondary::Loudhailer));
    let ap = battle(&s).ap(AGENT);
    let events = give(&mut s, HAIL).unwrap();
    assert!(events.contains(&Event::Hailed {
        unit: AGENT,
        people: 2
    }));
    assert_eq!(u16::from(ap - battle(&s).ap(AGENT)), HAIL_AP);
    let going: Vec<_> = battle(&s)
        .crowd()
        .present()
        .iter()
        .map(|c| c.movement() == Movement::Evacuating)
        .collect();
    assert_eq!(going, [true, true, false]);
    // Nobody is left to tell, and nobody shouts without one.
    assert_eq!(refused(&s, HAIL), BattleError::Unavailable);
    let without = scene(Item::Secondary(Secondary::Knife));
    assert_eq!(refused(&without, HAIL), BattleError::Unavailable);
}

#[test]
fn foam_puts_out_fire_on_the_floor_and_on_people() {
    let item = belt(Belt::FoamCanister);
    let mut s = mission(floor(&[]), vec![agent(item), enemy(6)]);
    give(&mut s, Command::Ignite { unit: ENEMY }).unwrap();
    give(&mut s, toss(Belt::FoamCanister, at(5, 2))).unwrap();
    let foam = |p| matches!(s.grid().surface(p), Some(Surface::Foam { .. }));
    for p in [at(5, 2), at(4, 2), at(6, 2), at(5, 1), at(5, 3)] {
        assert!(foam(p), "{p:?}");
    }
    assert!(!foam(at(6, 1)) && !foam(at(7, 2)));
    for _ in 0..2 {
        give(&mut s, Command::EndTurn).unwrap();
    }
    assert_eq!(unit(&s, ENEMY).hp(), 30, "no longer burning");
    assert_eq!(
        refused(&s, toss(Belt::FoamCanister, at(5, 2))),
        BattleError::Unavailable,
        "used up"
    );
}

#[test]
fn a_flash_costs_whoever_sees_it_their_guard_and_two_ap() {
    let item = belt(Belt::FlashCanister);
    let friend = |facing| Unit::with_facing(FRIEND, Side::Squad, at(5, 4), 10, 3, facing);
    for (enemy_faces, dazzled) in [(Facing::West, true), (Facing::East, false)] {
        let foe = Unit::with_facing(ENEMY, Side::Enemy, at(9, 2), 30, 12, enemy_faces)
            .with_weapon(sim::ranged::CARBINE);
        let mut s = mission(floor(&[]), vec![agent(item), foe, friend(Facing::North)]);
        give(&mut s, Command::Watch { unit: ENEMY }).unwrap();
        assert!(unit(&s, ENEMY).watching());
        let order = toss(Belt::FlashCanister, at(6, 2));
        let events = give(&mut s, order).unwrap();
        assert_eq!(unit(&s, ENEMY).watching(), !dazzled);
        assert!(!events.contains(&Event::Dazzled { unit: AGENT }));
        assert!(events.contains(&Event::Dazzled { unit: FRIEND }));
        give(&mut s, Command::EndTurn).unwrap();
        let full = |s: &SimState| u16::from(battle(s).ap(battle(s).active().unwrap()));
        assert_eq!(battle(&s).active(), Some(FRIEND));
        assert_eq!(full(&s), u16::from(TURN_AP) - FLASH_AP);
        // The enemy's leftover AP carries over, then the flash takes its share.
        let left = u16::from(battle(&s).ap(ENEMY));
        give(&mut s, Command::EndTurn).unwrap();
        assert_eq!(battle(&s).active(), Some(ENEMY));
        let lost = if dazzled { FLASH_AP } else { 0 };
        let grant = (left + u16::from(TURN_AP)).min(u16::from(sim::ap::AP_CAP));
        assert_eq!(full(&s), grant - lost);
        // Once.
        assert!(!battle(&s).has_status(ENEMY, Status::Dazzled));
    }
}

#[test]
fn a_spare_cell_fills_a_cell_carbine_that_has_fired() {
    let loadout = kit(belt(Belt::SpareCell)).with(Item::Main(MainWeapon::CellCarbine));
    let me =
        Unit::with_facing(AGENT, Side::Squad, at(2, 2), 10, 9, Facing::East).with_loadout(loadout);
    let mut s = mission(floor(&[]), vec![me, enemy(5)]);
    assert_eq!(refused(&s, RELOAD), BattleError::Unavailable, "full");
    give(&mut s, SHOOT).unwrap();
    assert_eq!(unit(&s, AGENT).charge(), Some(CELL_SHOTS - 1));
    let ap = battle(&s).ap(AGENT);
    give(&mut s, RELOAD).unwrap();
    assert_eq!(unit(&s, AGENT).charge(), Some(CELL_SHOTS));
    assert_eq!(u16::from(ap - battle(&s).ap(AGENT)), RELOAD_AP);
    assert!(!unit(&s, AGENT).holds(Belt::SpareCell));

    let other = mission(floor(&[]), vec![agent(belt(Belt::SpareCell)), enemy(5)]);
    assert_eq!(refused(&other, RELOAD), BattleError::Unavailable, "no cell");
}

#[test]
fn a_tonic_gives_ap_now_and_takes_hit_points_at_the_end_of_the_turn() {
    let loadout = Loadout {
        belt: [Belt::Tonic; 2],
        ..Loadout::default()
    };
    let me = |hp| {
        Unit::with_facing(AGENT, Side::Squad, at(2, 2), hp, 9, Facing::East).with_loadout(loadout)
    };
    let mut s = mission(floor(&[]), vec![me(10), enemy(12)]);
    let ap = u16::from(battle(&s).ap(AGENT));
    give(&mut s, DOSE).unwrap();
    assert_eq!(u16::from(battle(&s).ap(AGENT)), ap + DOSE_AP);
    let step = Command::Move {
        unit: AGENT,
        to: at(3, 2),
    };
    give(&mut s, step).unwrap();
    assert_eq!(refused(&s, DOSE), BattleError::Unavailable, "one at a time");
    assert_eq!(unit(&s, AGENT).hp(), 10);
    let events = give(&mut s, Command::EndTurn).unwrap();
    assert!(events.contains(&Event::WoreOff {
        unit: AGENT,
        hp: DOSE_HP
    }));
    let after = unit(&s, AGENT);
    // A vest does not help.
    assert_eq!(after.hp(), 10 - DOSE_HP);
    assert_eq!(after.armour(), Armour::Vest.points());
    // Five AP were carried over, so there is no room for another.
    give(&mut s, Command::EndTurn).unwrap();
    assert_eq!(refused(&s, DOSE), BattleError::Unavailable, "no room");

    let mut s = mission(floor(&[]), vec![me(DOSE_HP), enemy(12)]);
    give(&mut s, DOSE).unwrap();
    give(&mut s, Command::EndTurn).unwrap();
    assert!(battle(&s).unit(AGENT).is_none_or(|u| u.down().is_some()));
}

#[test]
fn a_watchers_coat_hides_its_wearer_from_distant_horrors_only() {
    assert_eq!(Armour::WatchersCoat.points(), COAT_POINTS);
    let coat = Item::Armour(Armour::WatchersCoat);
    let near = SIGHT_RADIUS - COAT_HIDES;
    let plain = Item::Armour(Armour::None);
    for (kind, item, range, seen) in [
        (UnitKind::Vatborn, coat, near, true),
        (UnitKind::Vatborn, coat, near + 1, false),
        (UnitKind::Vatborn, plain, near + 1, true),
        (UnitKind::Window, coat, near + 1, false),
        (UnitKind::Window, coat, near, true),
        (UnitKind::Standard, coat, SIGHT_RADIUS, true),
    ] {
        let foe = enemy(2 + range).with_kind(kind);
        let mut s = mission(floor(&[]), vec![agent(item), foe]);
        give(&mut s, Command::EndTurn).unwrap();
        let plan = sim::enemy_ai::plan_turn(s.grid(), battle(&s));
        let comes = plan.iter().any(|c| matches!(c, Command::Move { .. }));
        assert_eq!(comes, seen, "{kind:?} at {range} from {item:?}: {plan:?}");
        // It does not hide them the other way.
        assert!(unit(&s, AGENT).sees_unit(s.grid(), unit(&s, ENEMY)));
    }
}
