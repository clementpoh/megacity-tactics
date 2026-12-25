//! The better item that each faction sells to its friends alone (ADR 0058).
#![allow(clippy::unwrap_used)]

use sim::{
    ap::UNITS_PER_AP,
    battle::{
        Battle, BattleError, CHALK_AP, CHALK_ROUNDS, Command, DRONE_RANGE, FLY_AP, GAG_AP,
        PLACE_AP, STRAIGHT_STEP_UNITS, Side, Status, THROW_AP, Unit, UnitKind,
    },
    civilians::{Affiliation, Awareness, Civilian, CivilianId, Noise},
    enemy_ai::plan_turn,
    equipment::{Armour, BULK_STEP, Backpack, Belt, Item, Loadout, MainWeapon, Pouch, Secondary},
    events::{Event, apply_with_events_decided},
    fog::{Facing, squad_view},
    grid::{
        CHARGE_BLAST, Cloud, FactionId, GridPos, MapPart, Material, PartKind, Surface, TileGrid,
        TileGridBuilder,
    },
    ranged::{
        AimError, Cover, FULL_COVER, HEAVY_GUN, PISTOL, SEDATIVE_PISTOL, ShotMode, reaction,
        shot_details, sight,
    },
    replay::{Command::Battle as Order, SimState, StepError, state_hash},
    results::{MissionContext, Stance, mission_report},
    soldiers::Down,
    turn::UnitId,
};

const AGENT: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);
const FRIEND: UnitId = UnitId(3);
const PERSON: CivilianId = CivilianId(1);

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

fn wall() -> MapPart {
    part(PartKind::Wall, Material::Concrete, 20)
}

/// A 20 x 5 concrete floor with an exit in the far corner.
fn floor(extra: &[(GridPos, MapPart)]) -> TileGrid {
    let mut b = TileGridBuilder::new(20, 5, 1);
    for y in 0..5 {
        for x in 0..20 {
            b.place(at(x, y), part(PartKind::Floor, Material::Concrete, 10));
        }
    }
    for (p, part) in extra {
        b.place(*p, part.clone());
    }
    b.exit(at(19, 4));
    b.build()
}

/// The same floor with a wall across column 5 and one gap at (5, 2).
fn two_rooms() -> TileGrid {
    floor(&[0, 1, 3, 4].map(|y| (at(5, y), wall())))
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

fn person(x: u16, y: u16) -> Civilian {
    Civilian::new(PERSON, at(x, y), Affiliation::Public)
}

fn mission(grid: TileGrid, units: Vec<Unit>, people: Vec<Civilian>) -> SimState {
    SimState::mission(
        grid,
        1,
        Battle::with_civilians(units, people).with_salvage(),
        0,
    )
}

fn battle(s: &SimState) -> &Battle {
    s.battle().unwrap()
}

fn unit(s: &SimState, id: UnitId) -> &Unit {
    battle(s).unit(id).unwrap()
}

fn ap(s: &SimState) -> u16 {
    battle(s).ap_units(AGENT)
}

fn roll(s: &mut SimState, command: Command, hits: bool) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), hits)
}

fn give(s: &mut SimState, command: Command) -> Vec<Event> {
    roll(s, command, true).unwrap()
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

/// End turns until the agent acts again.
fn next_turn(s: &mut SimState) {
    let round = battle(s).round_number();
    while battle(s).round_number() == round || battle(s).active() != Some(AGENT) {
        give(s, Command::EndTurn);
    }
}

const SHOOT: Command = Command::Shoot {
    unit: AGENT,
    target: ENEMY,
};
const DART: Command = Command::SidearmShot {
    unit: AGENT,
    target: ENEMY,
};
const GAG: Command = Command::Gag {
    unit: AGENT,
    civilian: PERSON,
};

#[test]
fn a_gagged_witness_saw_it_and_is_left_out_of_the_debrief() {
    let orders = agent(belt(Belt::GagOrder));
    let horror = enemy(8).with_kind(UnitKind::Vatborn);
    let far = Civilian::new(CivilianId(2), at(2, 4), Affiliation::Faction(FactionId(1)));
    let mut s = mission(
        floor(&[]),
        vec![orders.clone(), horror],
        vec![person(3, 2), far],
    );
    let context = MissionContext {
        district_owner: FactionId(1),
        stance: Stance::Requested,
    };
    let before = mission_report(&s, context);
    assert_eq!(before.public_witnesses, 1);
    let left = ap(&s);
    let events = give(&mut s, GAG);
    assert!(events.contains(&Event::Gagged {
        unit: AGENT,
        at: at(3, 2)
    }));
    assert_eq!(left - ap(&s), GAG_AP * UNITS_PER_AP);
    assert!(!unit(&s, AGENT).holds(Belt::GagOrder));
    let after = mission_report(&s, context);
    assert_eq!(after.public_witnesses, 0);
    assert_eq!(after.faction_witnesses, before.faction_witnesses);
    assert!(after.cover_up_cost < before.cover_up_cost);
    let silenced = battle(&s).crowd().get(PERSON).unwrap();
    assert_eq!(silenced.awareness(), Awareness::Witness);
    assert_eq!(silenced.witness_weight(), 0);

    // Nobody to serve: they saw nothing, or they are out of reach.
    let calm = mission(
        floor(&[]),
        vec![orders.clone(), enemy(8)],
        vec![person(3, 2)],
    );
    assert_eq!(refused(&calm, GAG), BattleError::Unavailable);
    let horror = enemy(8).with_kind(UnitKind::Vatborn);
    let away = mission(floor(&[]), vec![orders, horror], vec![person(4, 2)]);
    assert_eq!(refused(&away, GAG), BattleError::NotAdjacent);
}

#[test]
fn a_riot_shield_is_full_cover_from_the_front_and_spoils_its_bearers_aim() {
    let shield = Item::Secondary(Secondary::RiotShield);
    let grid = floor(&[]);
    let mut shooter = enemy(6).with_weapon(PISTOL);
    let cover = |shooter: &Unit, target: &Unit| {
        let (_, parts) = shot_details(&grid, shooter, target, ShotMode::Standard).unwrap();
        parts.cover
    };
    assert_eq!(cover(&shooter, &agent(shield)), Cover::Full);
    let (plain, _) = shot_details(
        &grid,
        &shooter,
        &agent(belt(Belt::None)),
        ShotMode::Standard,
    )
    .unwrap();
    let (behind, _) = shot_details(&grid, &shooter, &agent(shield), ShotMode::Standard).unwrap();
    assert_eq!(plain.chance - behind.chance, FULL_COVER);
    // It works at arm's length, where a wall does not.
    shooter = enemy(3).with_weapon(PISTOL);
    assert_eq!(cover(&shooter, &agent(shield)), Cover::Full);
    // Not from behind.
    let back = Unit::with_facing(AGENT, Side::Squad, at(2, 2), 10, 9, Facing::West)
        .with_loadout(kit(shield));
    assert_eq!(cover(&shooter, &back), Cover::None);
    // Not while its bearer is on the ground.
    let mut s = mission(grid.clone(), vec![agent(shield), enemy(6)], vec![]);
    give(&mut s, Command::EndTurn);
    assert!(unit(&s, AGENT).shielded_from(at(6, 2)));
    give(&mut s, Command::KnockDown { unit: AGENT });
    assert!(!unit(&s, AGENT).shielded_from(at(6, 2)));

    let aim = |item| {
        let (preview, _) =
            shot_details(&grid, &agent(item), &enemy(6), ShotMode::Standard).unwrap();
        preview.chance
    };
    assert_eq!(
        aim(belt(Belt::None)) - aim(shield),
        sim::equipment::SHIELD_AIM
    );
    assert!(agent(shield).unarmed() && !agent(shield).has_baton());
}

#[test]
fn an_enemy_would_rather_shoot_round_a_shield() {
    let shield = agent(Item::Secondary(Secondary::RiotShield));
    let bare = Unit::with_facing(FRIEND, Side::Squad, at(2, 3), 10, 8, Facing::East)
        .with_loadout(kit(belt(Belt::None)));
    let gunman =
        Unit::with_facing(ENEMY, Side::Enemy, at(5, 2), 30, 20, Facing::West).with_weapon(PISTOL);
    let s = mission(floor(&[]), vec![shield, bare, gunman], vec![]);
    let plan = sim::enemy_ai::plan_turn(s.grid(), battle(&s));
    let shots: Vec<_> = plan
        .iter()
        .filter_map(|c| match c {
            Command::Shoot { target, .. } => Some(*target),
            _ => None,
        })
        .collect();
    assert!(
        !shots.is_empty() && shots.iter().all(|&t| t == FRIEND),
        "{plan:?}"
    );
}

#[test]
fn a_gas_canister_fills_the_cells_around_it_and_drives_people_out() {
    let gas = agent(belt(Belt::GasCanister));
    let mut s = mission(floor(&[]), vec![gas, enemy(12)], vec![person(6, 3)]);
    let left = ap(&s);
    let events = give(&mut s, toss(Belt::GasCanister, at(6, 2)));
    assert_eq!(left - ap(&s), THROW_AP * UNITS_PER_AP);
    assert!(events.iter().any(|e| matches!(e, Event::Tossed { .. })));
    for p in [at(6, 2), at(6, 3), at(5, 2)] {
        assert!(
            matches!(s.grid().cloud(p), Some(Cloud::Gas { .. })),
            "{p:?}"
        );
    }
    assert_eq!(s.grid().cloud(at(5, 3)), None, "one step, not a square");
    assert_eq!(unit(&s, ENEMY).hp(), 30);
    next_turn(&mut s);
    assert_ne!(battle(&s).crowd().get(PERSON).unwrap().pos(), at(6, 3));
}

#[test]
fn a_water_canister_floods_the_floor_and_puts_people_out() {
    let water = agent(belt(Belt::WaterCanister));
    let mut s = mission(floor(&[]), vec![water, enemy(5)], vec![]);
    give(&mut s, Command::Ignite { unit: ENEMY });
    assert!(battle(&s).has_status(ENEMY, Status::Burning));
    give(&mut s, toss(Belt::WaterCanister, at(4, 2)));
    for p in [at(4, 2), at(5, 2), at(4, 1)] {
        assert_eq!(s.grid().surface(p), Some(Surface::Water), "{p:?}");
    }
    assert_eq!(s.grid().surface(at(6, 2)), None);
    assert!(!battle(&s).has_status(ENEMY, Status::Burning));
}

#[test]
fn a_shaped_charge_breaks_its_wall_and_spares_whoever_is_beside_it() {
    let place = Command::PlaceShaped {
        unit: AGENT,
        at: at(3, 2),
    };
    let grid = floor(&[(at(3, 2), wall())]);
    let mut s = mission(
        grid,
        vec![agent(belt(Belt::ShapedCharge)), enemy(4)],
        vec![],
    );
    let left = ap(&s);
    give(&mut s, place);
    assert_eq!(left - ap(&s), PLACE_AP * UNITS_PER_AP);
    assert!(battle(&s).charges()[0].shaped);
    next_turn(&mut s);
    assert_eq!(s.grid().get(at(3, 2)).unwrap().kind, PartKind::Rubble);
    assert_eq!(unit(&s, ENEMY).hp(), 30);
    assert_eq!(unit(&s, AGENT).hp(), 10);
    const { assert!(CHARGE_BLAST.unit_damage > 0) };
    // One kind of charge is not the other.
    let ordinary = Command::PlaceCharge {
        unit: AGENT,
        at: at(3, 2),
    };
    let grid = floor(&[(at(3, 2), wall())]);
    let s = mission(
        grid,
        vec![agent(belt(Belt::ShapedCharge)), enemy(4)],
        vec![],
    );
    assert_eq!(refused(&s, ordinary), BattleError::Unavailable);
}

#[test]
fn a_dart_puts_people_and_vatborn_to_sleep_and_nothing_else() {
    let gun = agent(Item::Secondary(Secondary::SedativePistol));
    let target = |kind| match kind {
        UnitKind::Vatborn => enemy(4).with_kind(UnitKind::Vatborn),
        kind => Unit::new(ENEMY, Side::Enemy, at(4, 2), 30, 5).with_kind(kind),
    };
    for (kind, sleeps) in [
        (UnitKind::Standard, true),
        (UnitKind::Vatborn, true),
        (UnitKind::Silt, false),
        (UnitKind::Window, false),
        (UnitKind::Bulwark, false),
    ] {
        let mut s = mission(floor(&[]), vec![gun.clone(), target(kind)], vec![]);
        let events = give(&mut s, DART);
        assert!(events.contains(&Event::Darted {
            attacker: AGENT,
            target: ENEMY,
            asleep: sleeps
        }));
        let down = unit(&s, ENEMY).down();
        assert_eq!(
            matches!(down, Some(Down::Unconscious(_))),
            sleeps,
            "{kind:?}"
        );
        assert_eq!(unit(&s, ENEMY).hp(), if sleeps { 0 } else { 30 });
        assert_eq!(sim::scrutiny::drawn(&s), 0);
    }
}

#[test]
fn armour_stops_a_dart_and_a_miss_breaks_nothing() {
    let gun = agent(Item::Secondary(Secondary::SedativePistol));
    let armoured = enemy(4).with_loadout(Loadout {
        armour: Armour::Vest,
        ..kit(belt(Belt::None))
    });
    let mut s = mission(floor(&[]), vec![gun.clone(), armoured], vec![]);
    let vest = unit(&s, ENEMY).armour();
    give(&mut s, DART);
    assert_eq!(unit(&s, ENEMY).down(), None);
    assert_eq!(
        unit(&s, ENEMY).armour(),
        vest,
        "a dart does not wear it down"
    );

    // Behind glass that would take the miss, and beside somebody a stray could reach.
    let glass = part(PartKind::Prop, Material::Glass, 1);
    let grid = floor(&[(at(4, 1), glass.clone())]);
    let mut s = mission(grid, vec![gun, enemy(5)], vec![person(6, 2)]);
    let events = roll(&mut s, DART, false).unwrap();
    assert!(events.contains(&Event::Missed {
        attacker: AGENT,
        target: ENEMY
    }));
    assert_eq!(s.grid().get(at(4, 1)), Some(&glass));
    assert!(!battle(&s).crowd().present()[0].is_hurt());
    assert_eq!(unit(&s, ENEMY).hp(), 30);
    assert_eq!(SEDATIVE_PISTOL.noise(), Noise::Muffled);
}

#[test]
fn a_drone_shows_the_next_room_until_its_owners_next_turn() {
    let pack = agent(Item::Backpack(Backpack::SpotterDrone));
    let mut s = mission(two_rooms(), vec![pack, enemy(12)], vec![]);
    let hidden = at(8, 4);
    assert!(!squad_view(s.grid(), battle(&s)).contains(&hidden));
    let fly = |x, y| Command::Fly {
        unit: AGENT,
        to: at(x, y),
    };
    let left = ap(&s);
    let plain = state_hash(&s);
    let events = give(&mut s, fly(8, 2));
    assert_eq!(left - ap(&s), FLY_AP * UNITS_PER_AP);
    assert!(events.contains(&Event::Flew {
        unit: AGENT,
        to: at(8, 2)
    }));
    assert_ne!(state_hash(&s), plain);
    assert!(squad_view(s.grid(), battle(&s)).contains(&hidden));
    assert_eq!(battle(&s).drones().collect::<Vec<_>>(), [(AGENT, at(8, 2))]);
    // It stays up while the enemy moves, and comes down when its owner acts again.
    give(&mut s, Command::EndTurn);
    assert!(squad_view(s.grid(), battle(&s)).contains(&hidden));
    next_turn(&mut s);
    assert!(!squad_view(s.grid(), battle(&s)).contains(&hidden));

    assert_eq!(
        refused(&s, fly(3 + DRONE_RANGE, 2)),
        BattleError::OutOfRange
    );
    assert_eq!(refused(&s, fly(5, 1)), BattleError::Blocked);
    let bare = mission(
        two_rooms(),
        vec![agent(belt(Belt::None)), enemy(12)],
        vec![],
    );
    assert_eq!(refused(&bare, fly(8, 2)), BattleError::Unavailable);
}

#[test]
fn a_drone_comes_down_with_its_owner() {
    let pack = agent(Item::Backpack(Backpack::SpotterDrone));
    let killer =
        Unit::with_facing(ENEMY, Side::Enemy, at(3, 2), 30, 5, Facing::West).with_weapon(HEAVY_GUN);
    let other = Unit::new(FRIEND, Side::Squad, at(0, 0), 10, 1);
    let mut s = mission(two_rooms(), vec![pack, killer, other], vec![]);
    give(
        &mut s,
        Command::Fly {
            unit: AGENT,
            to: at(8, 2),
        },
    );
    give(&mut s, Command::EndTurn);
    let strike = Command::Attack {
        unit: ENEMY,
        target: AGENT,
    };
    while battle(&s).unit(AGENT).is_some_and(|u| u.down().is_none()) {
        if roll(&mut s, strike, true).is_err() {
            give(&mut s, Command::EndTurn);
        }
    }
    assert_eq!(battle(&s).drones().count(), 0);
}

fn fly_to(x: u16) -> Command {
    Command::Fly {
        unit: AGENT,
        to: at(x, 2),
    }
}

/// The agent has sent the drone to (8, 2), and it is `enemy`'s turn.
fn drone_over(enemy: Unit) -> SimState {
    let pack = agent(Item::Backpack(Backpack::SpotterDrone));
    let mut s = mission(two_rooms(), vec![pack, enemy], vec![]);
    give(&mut s, fly_to(8));
    give(&mut s, Command::EndTurn);
    assert_eq!(battle(&s).active(), Some(ENEMY));
    s
}

const SHOOT_DRONE: Command = Command::ShootDrone {
    unit: ENEMY,
    owner: AGENT,
};

#[test]
fn a_drone_that_is_shot_down_stays_down_for_the_mission() {
    let mut s = drone_over(enemy(12).with_weapon(PISTOL));
    let shot = |down| Event::ShotDrone {
        attacker: ENEMY,
        owner: AGENT,
        at: at(8, 2),
        down,
    };
    let left = battle(&s).ap_units(ENEMY);
    assert!(
        roll(&mut s, SHOOT_DRONE, false)
            .unwrap()
            .contains(&shot(false))
    );
    assert_eq!(
        left - battle(&s).ap_units(ENEMY),
        ShotMode::Standard.ap_units(PISTOL)
    );
    assert_eq!(battle(&s).drones().count(), 1);
    give(&mut s, Command::EndTurn);
    give(&mut s, fly_to(8));
    give(&mut s, Command::EndTurn);
    assert!(give(&mut s, SHOOT_DRONE).contains(&shot(true)));
    assert_eq!(battle(&s).drones().count(), 0);
    assert!(!squad_view(s.grid(), battle(&s)).contains(&at(8, 4)));
    assert_eq!(refused(&s, SHOOT_DRONE), BattleError::Unavailable);
    next_turn(&mut s);
    assert_eq!(refused(&s, fly_to(8)), BattleError::Unavailable);
    // The broken pack stays the agent's, so it goes home to be repaired.
    let pack = unit(&s, AGENT).loadout().unwrap().backpack;
    assert_eq!(pack, Backpack::SpotterDrone);
}

#[test]
fn a_gunman_shoots_at_a_drone_only_with_no_agent_in_sight() {
    let orders = |unit| {
        let s = drone_over(unit);
        plan_turn(s.grid(), battle(&s))
    };
    let armed = |x| enemy(x).with_weapon(PISTOL);
    assert_eq!(orders(armed(12)).first(), Some(&SHOOT_DRONE));
    // Nobody without a gun can reach it, and no creature cares.
    assert!(!orders(enemy(12)).contains(&SHOOT_DRONE));
    let window = armed(12).with_kind(UnitKind::Window);
    assert!(!orders(window).contains(&SHOOT_DRONE));
    // It looks the other way.
    let turned = Unit::with_facing(ENEMY, Side::Enemy, at(12, 2), 30, 5, Facing::East);
    assert_ne!(
        orders(turned.with_weapon(PISTOL)).first(),
        Some(&SHOOT_DRONE)
    );
    // An agent in the open is the better target.
    let near = orders(armed(9));
    assert!(!near.contains(&SHOOT_DRONE));
    assert!(near.iter().any(|c| matches!(c, Command::Shoot { .. })));
    // The order belongs to the other side.
    let pack = agent(Item::Backpack(Backpack::SpotterDrone));
    let mut s = mission(two_rooms(), vec![pack, enemy(12)], vec![]);
    give(&mut s, fly_to(8));
    let own = Command::ShootDrone {
        unit: AGENT,
        owner: AGENT,
    };
    assert_eq!(refused(&s, own), BattleError::FriendlyFire);
}

#[test]
fn no_horror_crosses_a_chalked_doorway_until_the_mark_fades() {
    let chalk = Command::Chalk {
        unit: AGENT,
        at: at(5, 2),
    };
    let holder = Unit::with_facing(AGENT, Side::Squad, at(4, 2), 10, 9, Facing::East)
        .with_loadout(kit(belt(Belt::WardingChalk)));
    for (kind, barred) in [
        (UnitKind::Vatborn, true),
        (UnitKind::Window, true),
        (UnitKind::Standard, false),
    ] {
        let beast =
            Unit::with_facing(ENEMY, Side::Enemy, at(6, 2), 30, 5, Facing::West).with_kind(kind);
        let mut s = mission(two_rooms(), vec![holder.clone(), beast], vec![]);
        let left = ap(&s);
        give(&mut s, chalk);
        assert_eq!(left - ap(&s), CHALK_AP * UNITS_PER_AP);
        let step = Command::Move {
            unit: ENEMY,
            to: at(5, 2),
        };
        for _ in 0..CHALK_ROUNDS {
            give(&mut s, Command::EndTurn);
            let crossing = battle(&s).check(s.grid(), step);
            assert_eq!(crossing.is_err(), barred, "{kind:?}");
            // The plan agrees with the rule and never stalls on it.
            let plan = sim::enemy_ai::plan_turn(s.grid(), battle(&s));
            assert!(!barred || !plan.contains(&step), "{kind:?} {plan:?}");
            assert_eq!(plan.last(), Some(&Command::EndTurn));
            give(&mut s, Command::EndTurn);
        }
        give(&mut s, Command::EndTurn);
        assert_eq!(battle(&s).chalked().count(), 0);
        assert!(battle(&s).check(s.grid(), step).is_ok(), "{kind:?}");
        let report = mission_report(
            &s,
            MissionContext {
                district_owner: FactionId(1),
                stance: Stance::Requested,
            },
        );
        assert_eq!(report.chalk, 1, "it still counts once it has faded");
    }
}

#[test]
fn chalk_needs_a_doorway_and_stops_a_large_body_too() {
    let chalk = |x, y| Command::Chalk {
        unit: AGENT,
        at: at(x, y),
    };
    let holder = Unit::with_facing(AGENT, Side::Squad, at(4, 2), 10, 9, Facing::East)
        .with_loadout(kit(belt(Belt::WardingChalk)));
    let s = mission(two_rooms(), vec![holder.clone(), enemy(12)], vec![]);
    assert_eq!(refused(&s, chalk(4, 2)), BattleError::NotTargetable);
    assert_eq!(refused(&s, chalk(5, 1)), BattleError::NotTargetable);
    assert_eq!(refused(&s, chalk(8, 2)), BattleError::NotAdjacent);

    // A gap two cells wide has no frame on both sides, so a Bulwark meets chalk only where
    // its body would cover the marked cell.
    let grid = two_rooms();
    assert!(grid.is_doorway(at(5, 2)) && !grid.is_doorway(at(6, 2)));
    let beast = Unit::new(ENEMY, Side::Enemy, at(6, 1), 30, 5).with_kind(UnitKind::Bulwark);
    let mut s = mission(
        floor(&[(at(5, 1), wall()), (at(5, 3), wall())]),
        vec![holder, beast],
        vec![],
    );
    give(&mut s, chalk(5, 2));
    let beast = unit(&s, ENEMY).clone();
    assert!(battle(&s).bars(&beast, at(5, 2)));
}

#[test]
fn a_heavy_gun_is_loud_bulky_and_useless_up_close() {
    let gun = Item::Main(MainWeapon::HeavyGun);
    let mut s = mission(floor(&[]), vec![agent(gun), enemy(6)], vec![]);
    give(&mut s, SHOOT);
    assert_eq!(unit(&s, ENEMY).hp(), 30 - HEAVY_GUN.damage);
    assert_eq!(sim::scrutiny::drawn(&s), sim::scrutiny::EXPLOSION_ROUND);
    assert_eq!(HEAVY_GUN.noise(), Noise::Explosion);

    let near = mission(floor(&[]), vec![agent(gun), enemy(3)], vec![]);
    assert_eq!(refused(&near, SHOOT), BattleError::OutOfRange);
    let (me, them) = (unit(&near, AGENT), unit(&near, ENEMY));
    assert_eq!(sight(near.grid(), me, them.pos()), Err(AimError::TooClose));
    assert!(reaction(near.grid(), me, them).is_none());
    let grid = floor(&[(at(3, 2), wall())]);
    let s = mission(grid, vec![agent(gun), enemy(9)], vec![]);
    let wall_shot = Command::TerrainShot {
        unit: AGENT,
        at: at(3, 2),
    };
    assert_eq!(refused(&s, wall_shot), BattleError::OutOfRange);

    let step = |loadout| {
        let agent = Unit::new(AGENT, Side::Squad, at(2, 2), 10, 9).with_loadout(loadout);
        let mut s = mission(floor(&[]), vec![agent, enemy(9)], vec![]);
        let left = ap(&s);
        give(
            &mut s,
            Command::Move {
                unit: AGENT,
                to: at(3, 2),
            },
        );
        left - ap(&s)
    };
    assert_eq!(step(kit(gun)), STRAIGHT_STEP_UNITS + BULK_STEP);
    let plated = kit(gun).with(Item::Armour(Armour::Plate));
    assert_eq!(step(plated), STRAIGHT_STEP_UNITS + 2 * BULK_STEP);
}

#[test]
fn a_heavy_gun_leaves_no_room_in_the_second_belt_slot() {
    let gun = Item::Main(MainWeapon::HeavyGun);
    let full = Loadout {
        belt: [Belt::FoamCanister, Belt::Tonic],
        ..Loadout::default()
    };
    let heavy = full.with(gun);
    assert_eq!(heavy.belt, [Belt::FoamCanister, Belt::None]);
    let second = Item::Belt(Pouch::Second, Belt::Tonic);
    assert!(!heavy.has_room(second));
    assert_eq!(heavy.with(second), heavy);
    assert!(heavy.has_room(Item::Belt(Pouch::First, Belt::Tonic)));
    // Somebody who takes one from the floor leaves the second belt item there.
    let taker = Unit::new(AGENT, Side::Squad, at(2, 2), 10, 9).with_loadout(full);
    let gunner = Unit::new(FRIEND, Side::Squad, at(3, 2), 1, 1).with_loadout(kit(gun));
    let striker = Unit::new(ENEMY, Side::Enemy, at(4, 2), 30, 20);
    let mut s = mission(floor(&[]), vec![taker, gunner, striker], vec![]);
    give(
        &mut s,
        Command::Attack {
            unit: ENEMY,
            target: FRIEND,
        },
    );
    while battle(&s).active() != Some(AGENT) || battle(&s).unit(FRIEND).is_some() {
        if battle(&s).active() == Some(ENEMY) && battle(&s).unit(FRIEND).is_some() {
            let again = Command::Attack {
                unit: ENEMY,
                target: FRIEND,
            };
            if roll(&mut s, again, true).is_ok() {
                continue;
            }
        }
        give(&mut s, Command::EndTurn);
    }
    give(
        &mut s,
        Command::Take {
            unit: AGENT,
            at: at(3, 2),
            item: gun,
        },
    );
    assert_eq!(
        unit(&s, AGENT).belt().collect::<Vec<_>>(),
        [Belt::FoamCanister]
    );
    let lying: Vec<_> = battle(&s).dropped().iter().map(|d| d.item).collect();
    assert!(lying.contains(&belt(Belt::Tonic)), "{lying:?}");
    assert!(lying.contains(&Item::Main(MainWeapon::Carbine)));
    // It only offers the first slot now.
    let offers = battle(&s).takings(AGENT, at(3, 2));
    assert!(offers.contains(&Command::Take {
        unit: AGENT,
        at: at(3, 2),
        item: belt(Belt::Tonic)
    }));
    assert!(!offers.iter().any(|c| matches!(
        c,
        Command::Take {
            item: Item::Belt(Pouch::Second, _),
            ..
        }
    )));
}
