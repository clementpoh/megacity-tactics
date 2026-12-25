//! What each helmet lets its wearer sense, and what it costs (ADR 0024, docs/design/helmets.md).
#![allow(clippy::unwrap_used)]

use sim::{
    ap::UNITS_PER_AP,
    battle::{
        BASE_HIT_CHANCE, Battle, BattleError, Command, FLANK_HIT_BONUS, FLASH_AP, Side, Unit,
        helmet::{DROWN_RADIUS, FOOTSTEP_RADIUS, HEAT_RADIUS, RINGING_AP},
    },
    civilians::{Affiliation, Civilian, CivilianId},
    crews::Crew,
    equipment::{Armour, Belt, Helmet, Item, Loadout, MainWeapon, Pouch, Secondary},
    events::{Event, apply_with_events_decided},
    fog::{Arc, Facing, SIGHT_RADIUS, in_arc, overlooked, squad_view},
    grid::{Cloud, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder},
    los::Obstruction,
    projects::{Briefing, Project},
    ranged::{AimError, CARBINE, ShotMode, aim_at, guards, reaction, sight},
    replay::{Command::Battle as Order, SimState, StepError, state_hash},
    silt::silt,
    turn::UnitId,
};

const AGENT: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);
const FRIEND: UnitId = UnitId(3);
const PERSON: CivilianId = CivilianId(1);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    }
}

/// A 24 x 9 floor with walls at `walls` and an exit in the far corner.
fn floor(walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(24, 9, 1);
    for y in 0..9 {
        for x in 0..24 {
            b.place(at(x, y), part(PartKind::Floor));
        }
    }
    for &p in walls {
        b.place(p, part(PartKind::Wall));
    }
    b.exit(at(23, 8));
    b.build()
}

/// A wall across column `x`, from edge to edge.
fn wall(x: u16) -> Vec<GridPos> {
    (0..9).map(|y| at(x, y)).collect()
}

fn kit(helmet: Helmet) -> Loadout {
    Loadout {
        armour: Armour::None,
        belt: [Belt::None; 2],
        helmet,
        ..Loadout::default()
    }
}

fn carrying(helmet: Helmet, item: Belt) -> Loadout {
    kit(helmet).with(Item::Belt(Pouch::First, item))
}

fn agent(loadout: Loadout) -> Unit {
    Unit::with_facing(AGENT, Side::Squad, at(8, 4), 10, 9, Facing::East).with_loadout(loadout)
}

fn friend(x: u16, y: u16, facing: Facing) -> Unit {
    Unit::with_facing(FRIEND, Side::Squad, at(x, y), 10, 3, facing)
}

fn enemy(x: u16, y: u16) -> Unit {
    Unit::with_facing(ENEMY, Side::Enemy, at(x, y), 30, 5, Facing::West).with_weapon(CARBINE)
}

fn person(x: u16, y: u16) -> Civilian {
    Civilian::new(PERSON, at(x, y), Affiliation::Public)
}

fn mission(walls: &[GridPos], units: Vec<Unit>, people: Vec<Civilian>) -> SimState {
    SimState::mission(floor(walls), 1, Battle::with_civilians(units, people), 0)
}

fn battle(s: &SimState) -> &Battle {
    s.battle().unwrap()
}

fn unit(s: &SimState, id: UnitId) -> &Unit {
    battle(s).unit(id).unwrap()
}

fn order(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), true)
}

fn give(s: &mut SimState, command: Command) -> Vec<Event> {
    order(s, command).unwrap()
}

/// End turns until `id` acts, and at least once.
fn until(s: &mut SimState, id: UnitId) {
    loop {
        give(s, Command::EndTurn);
        if battle(s).active() == Some(id) {
            return;
        }
    }
}

fn aim(s: &SimState, id: UnitId) -> Result<(), AimError> {
    let target = unit(s, ENEMY);
    aim_at(s.grid(), battle(s), unit(s, id), target, ShotMode::Standard).map(|_| ())
}

#[test]
fn the_standard_helmet_changes_nothing() {
    let plain = kit(Helmet::Standard);
    let s = mission(&[], vec![agent(plain), enemy(14, 4)], vec![]);
    let bare = Unit::with_facing(AGENT, Side::Squad, at(8, 4), 10, 9, Facing::East);
    for (cell, _) in s.grid().iter() {
        let before = sim::fog::sees_from_facing(s.grid(), at(8, 4), cell, Facing::East);
        assert_eq!(unit(&s, AGENT).sees_cell(s.grid(), cell), before);
        assert_eq!(bare.sees_cell(s.grid(), cell), before);
    }
    assert_eq!(Loadout::from_items(&plain.items()[..6]), Some(plain));
}

#[test]
fn no_helmet_adds_armour() {
    let bare = agent(kit(Helmet::Standard)).armour();
    for helmet in Helmet::ALL {
        assert_eq!(agent(kit(helmet)).armour(), bare, "{helmet:?}");
    }
}

#[test]
fn each_helmet_sees_its_own_distance() {
    let s = mission(&[], vec![agent(kit(Helmet::Standard))], vec![]);
    for (helmet, radius) in [
        (Helmet::Standard, SIGHT_RADIUS),
        (Helmet::RangeVisor, 10),
        (Helmet::TunnelHelmet, 5),
        (Helmet::FlashVisor, 6),
        (Helmet::ListeningHeadset, SIGHT_RADIUS),
        (Helmet::ThermalVisor, 6),
    ] {
        let me = agent(kit(helmet));
        assert!(me.sees_cell(s.grid(), at(8 + radius, 4)), "{helmet:?}");
        assert!(!me.sees_cell(s.grid(), at(9 + radius, 4)), "{helmet:?}");
    }
}

#[test]
fn an_arc_covers_three_five_or_all_eight_directions() {
    let ring = |facing, arc| {
        let from = at(5, 5);
        let steps = [4u16, 5, 6];
        let around = steps.iter().flat_map(|&x| steps.map(|y| at(x, y)));
        around
            .filter(|&p| p != from && in_arc(from, p, facing, arc))
            .count()
    };
    for facing in [Facing::North, Facing::SouthEast, Facing::West] {
        assert_eq!(ring(facing, Arc::Ahead), 3);
        assert_eq!(ring(facing, Arc::Front), 5);
        assert_eq!(ring(facing, Arc::All), 8);
    }
}

#[test]
fn a_narrow_view_is_easier_to_flank_and_mirrors_cannot_be_flanked() {
    let flank = BASE_HIT_CHANCE + FLANK_HIT_BONUS;
    let side = at(8, 3);
    let behind = at(7, 4);
    for (helmet, from_side, from_behind) in [
        (Helmet::Standard, BASE_HIT_CHANCE, flank),
        (Helmet::RangeVisor, flank, flank),
        (Helmet::TunnelHelmet, BASE_HIT_CHANCE, BASE_HIT_CHANCE),
    ] {
        let me = agent(kit(helmet));
        assert_eq!(me.melee_chance(side, me.pos()), from_side, "{helmet:?}");
        assert_eq!(me.melee_chance(behind, me.pos()), from_behind, "{helmet:?}");
    }
}

#[test]
fn a_riot_shield_covers_its_usual_half_under_any_helmet() {
    for helmet in Helmet::ALL {
        let me = agent(kit(helmet).with(Item::Secondary(Secondary::RiotShield)));
        assert!(me.shielded_from(at(8, 0)), "{helmet:?}");
        assert!(!me.shielded_from(at(4, 4)), "{helmet:?}");
    }
}

#[test]
fn a_short_view_limits_shots_and_throws() {
    let canister = carrying(Helmet::TunnelHelmet, Belt::SteamCanister);
    let s = mission(&[], vec![agent(canister), enemy(14, 4)], vec![]);
    let limit = Helmet::TunnelHelmet.sight();
    let far = AimError::Range { distance: 6, limit };
    assert_eq!(aim(&s, AGENT), Err(far));
    assert_eq!(sight(s.grid(), unit(&s, AGENT), at(13, 4)), Ok(CARBINE));
    // Behind its back, where only the mirrors reach.
    assert_eq!(sight(s.grid(), unit(&s, AGENT), at(4, 4)), Ok(CARBINE));
    let throw = |x| {
        let mut s = s.clone();
        order(
            &mut s,
            Command::Throw {
                unit: AGENT,
                at: at(x, 4),
            },
        )
        .map(|_| ())
    };
    assert_eq!(throw(12), Ok(()));
    let blind = carrying(Helmet::RangeVisor, Belt::SteamCanister);
    let mut s = mission(&[], vec![agent(blind), enemy(14, 4)], vec![]);
    // Beside the wearer, which a standard helmet would show.
    let refused = order(
        &mut s,
        Command::Throw {
            unit: AGENT,
            at: at(8, 1),
        },
    );
    assert_eq!(refused, Err(StepError::Battle(BattleError::Blocked)));
}

#[test]
fn a_range_visor_finds_enemies_past_every_gun() {
    let s = mission(
        &[],
        vec![agent(kit(Helmet::RangeVisor)), enemy(18, 4)],
        vec![],
    );
    assert!(squad_view(s.grid(), battle(&s)).contains(&at(18, 4)));
    assert!(!unit(&s, ENEMY).sees_unit(s.grid(), unit(&s, AGENT)));
    assert!(matches!(aim(&s, AGENT), Err(AimError::Range { .. })));
}

#[test]
fn mirrors_do_not_widen_guard() {
    let me = agent(kit(Helmet::TunnelHelmet));
    let mut s = mission(&[], vec![me, enemy(11, 4)], vec![]);
    give(&mut s, Command::Watch { unit: AGENT });
    let me = unit(&s, AGENT);
    assert!(reaction(s.grid(), me, &enemy(11, 4)).is_some());
    assert!(me.sees_unit(s.grid(), &enemy(5, 4)));
    assert!(reaction(s.grid(), me, &enemy(5, 4)).is_none());
    assert!(guards(s.grid(), me, at(11, 4)));
    assert!(!guards(s.grid(), me, at(5, 4)));
}

fn flash(s: &mut SimState, x: u16) -> Vec<Event> {
    give(
        s,
        Command::Toss {
            unit: AGENT,
            at: at(x, 4),
            item: Belt::FlashCanister,
        },
    )
}

#[test]
fn a_flash_visor_stops_the_flash_and_mirrors_catch_one_from_behind() {
    // The friend looks away from the flash.
    for (helmet, facing, dazzled) in [
        (Helmet::Standard, Facing::West, true),
        (Helmet::FlashVisor, Facing::West, false),
        (Helmet::Standard, Facing::East, false),
        (Helmet::TunnelHelmet, Facing::East, true),
    ] {
        let thrower = agent(carrying(Helmet::Standard, Belt::FlashCanister));
        let other = friend(14, 4, facing).with_loadout(kit(helmet));
        let mut s = mission(&[], vec![thrower, other, enemy(20, 8)], vec![]);
        let events = flash(&mut s, 11);
        let hit = events.contains(&Event::Dazzled { unit: FRIEND });
        assert_eq!(hit, dazzled, "{helmet:?} {facing:?}");
    }
}

/// A wearer behind a wall, with an enemy and a civilian on the other side.
fn beyond_the_wall(helmet: Helmet, crew: Option<Crew>) -> SimState {
    let units = vec![agent(kit(helmet)), enemy(12, 4), friend(2, 8, Facing::West)];
    let mut b = Battle::with_civilians(units, vec![person(12, 1)]);
    if let Some(crew) = crew {
        b = b.with_crew(crew);
    }
    SimState::mission(floor(&wall(10)), 1, b, 0)
}

fn walk(s: &mut SimState, to: GridPos) {
    until(s, ENEMY);
    give(s, Command::Move { unit: ENEMY, to });
}

#[test]
fn a_headset_marks_whoever_moved_out_of_sight() {
    for (helmet, crew, heard) in [
        (Helmet::ListeningHeadset, None, true),
        (Helmet::Standard, None, false),
        (Helmet::ListeningHeadset, Some(Crew::Tallymen), true),
        (Helmet::ListeningHeadset, Some(Crew::QuietHours), false),
    ] {
        let mut s = beyond_the_wall(helmet, crew);
        assert!(battle(&s).footsteps().is_empty(), "nothing before a turn");
        until(&mut s, AGENT);
        assert!(
            battle(&s).footsteps().is_empty(),
            "standing still is silent"
        );
        walk(&mut s, at(12, 5));
        until(&mut s, AGENT);
        let marks = battle(&s).footsteps();
        assert_eq!(marks == [at(12, 5)], heard, "{helmet:?} {crew:?} {marks:?}");
        assert_eq!(marks.is_empty(), !heard);
        // A mark is not sight.
        assert!(!squad_view(s.grid(), battle(&s)).contains(&at(12, 5)));
        assert!(aim(&s, AGENT).is_err());
        // It lasts for one turn.
        until(&mut s, AGENT);
        assert!(battle(&s).footsteps().is_empty());
    }
}

#[test]
fn a_headset_works_from_the_start_of_the_mission() {
    let mut s = beyond_the_wall(Helmet::ListeningHeadset, None);
    assert_eq!(
        battle(&s).active(),
        Some(AGENT),
        "the wearer opens the round"
    );
    give(&mut s, Command::EndTurn);
    walk(&mut s, at(12, 5));
    until(&mut s, AGENT);
    assert_eq!(battle(&s).footsteps(), [at(12, 5)]);
}

#[test]
fn nobody_in_view_or_out_of_earshot_is_marked() {
    let far = 8 + FOOTSTEP_RADIUS;
    for (walls, x, heard) in [
        (wall(10), far, true),
        (wall(10), far + 1, false),
        (vec![], far, false),
    ] {
        let units = vec![agent(kit(Helmet::ListeningHeadset)), enemy(x, 3)];
        let mut s = mission(&walls, units, vec![]);
        until(&mut s, AGENT);
        walk(&mut s, at(x, 4));
        until(&mut s, AGENT);
        assert_eq!(!battle(&s).footsteps().is_empty(), heard, "{x}");
    }
}

#[test]
fn gunfire_drowns_footsteps_out_and_a_suppressed_shot_does_not() {
    for (gun, near, heard) in [
        (Secondary::Pistol, true, false),
        (Secondary::SuppressedPistol, true, true),
        (Secondary::Pistol, false, true),
    ] {
        // A teammate shoots somebody beside them, three tiles from the wearer or just too far.
        let (wearer, x, y) = if near { (8, 6, 1) } else { (9, 0, 8) };
        assert!(near || wearer - x > DROWN_RADIUS);
        let wearer = Unit::with_facing(AGENT, Side::Squad, at(wearer, 4), 10, 9, Facing::East)
            .with_loadout(kit(Helmet::ListeningHeadset));
        let shooter = friend(x, y, Facing::North)
            .with_loadout(kit(Helmet::Standard).with(Item::Secondary(gun)));
        let prey = Unit::with_facing(UnitId(4), Side::Enemy, at(x, y - 1), 90, 1, Facing::North);
        let mut s = mission(&wall(10), vec![wearer, enemy(12, 4), shooter, prey], vec![]);
        until(&mut s, AGENT);
        walk(&mut s, at(12, 5));
        until(&mut s, FRIEND);
        give(
            &mut s,
            Command::SidearmShot {
                unit: FRIEND,
                target: UnitId(4),
            },
        );
        assert_eq!(battle(&s).is_drowned_out(AGENT), !heard, "{gun:?} {near}");
        until(&mut s, AGENT);
        assert_eq!(!battle(&s).footsteps().is_empty(), heard, "{gun:?} {near}");
        assert!(!battle(&s).has_ringing_ears(AGENT));
    }
}

#[test]
fn a_flash_nearby_rings_in_the_ears_on_top_of_the_dazzle() {
    for (x, dazzled, rung) in [(12, true, true), (16, false, true), (17, false, false)] {
        let thrower = agent(carrying(Helmet::Standard, Belt::FlashCanister));
        let facing = if dazzled { Facing::West } else { Facing::East };
        let wearer = friend(x, 4, facing).with_loadout(kit(Helmet::ListeningHeadset));
        let mut s = mission(&[], vec![thrower, wearer, enemy(20, 8)], vec![]);
        let events = flash(&mut s, 16 - DROWN_RADIUS);
        assert_eq!(events.contains(&Event::EarsRung { unit: FRIEND }), rung);
        assert_eq!(battle(&s).has_ringing_ears(FRIEND), rung);
        until(&mut s, FRIEND);
        let cost = |hit, ap| if hit { ap * UNITS_PER_AP } else { 0 };
        let lost = cost(dazzled, FLASH_AP) + cost(rung, RINGING_AP);
        let full = u16::from(sim::ap::TURN_AP) * UNITS_PER_AP;
        assert_eq!(battle(&s).ap_units(FRIEND), full - lost, "{x}");
        assert!(!battle(&s).has_ringing_ears(FRIEND), "once");
    }
}

/// The agent throws steam onto their own cell, with an enemy `gap` tiles ahead.
fn in_a_cloud(helmet: Helmet, gap: u16, extra: Vec<Unit>) -> SimState {
    let me = agent(carrying(helmet, Belt::SteamCanister));
    let mut units = vec![me, enemy(8 + gap, 4)];
    units.extend(extra);
    let mut s = mission(&[], units, vec![person(8, 7)]);
    give(
        &mut s,
        Command::Throw {
            unit: AGENT,
            at: at(8, 4),
        },
    );
    assert!(matches!(
        s.grid().cloud(at(8, 4)),
        Some(Cloud::Steam { .. })
    ));
    s
}

#[test]
fn a_thermal_visor_finds_people_through_steam_up_to_four_tiles() {
    for (helmet, gap, seen) in [
        (Helmet::ThermalVisor, HEAT_RADIUS, true),
        (Helmet::ThermalVisor, HEAT_RADIUS + 1, false),
        (Helmet::Standard, HEAT_RADIUS, false),
    ] {
        let s = in_a_cloud(helmet, gap, vec![]);
        let me = unit(&s, AGENT);
        let them = at(8 + gap, 4);
        assert_eq!(me.sees_unit(s.grid(), unit(&s, ENEMY)), seen);
        assert_eq!(aim(&s, AGENT).is_ok(), seen, "{helmet:?} {gap}");
        assert_eq!(battle(&s).heat_marks(s.grid()).contains(&them), seen);
        let view = squad_view(s.grid(), battle(&s));
        assert_eq!(view.contains(&them), seen);
        // Only the person, not the floor round them.
        assert!(!view.contains(&at(8 + gap, 5)));
        assert!(!unit(&s, ENEMY).sees_unit(s.grid(), me), "one way only");
    }
}

#[test]
fn heat_shows_any_civilian_and_never_goes_through_a_wall() {
    let s = in_a_cloud(Helmet::ThermalVisor, 4, vec![]);
    // Three tiles to the side, still in the front arc.
    assert!(battle(&s).heat_marks(s.grid()).contains(&at(8, 7)));

    let me = agent(carrying(Helmet::ThermalVisor, Belt::SteamCanister));
    let mut s = mission(&wall(10), vec![me, enemy(11, 4)], vec![]);
    let steam = Command::Throw {
        unit: AGENT,
        at: at(8, 4),
    };
    give(&mut s, steam);
    let wall = Obstruction::Wall(at(10, 4));
    let trace = sim::los::trace_shot(s.grid(), at(8, 4), at(11, 4));
    assert_eq!(trace, Err(wall));
    assert!(battle(&s).heat_marks(s.grid()).is_empty());
    assert!(aim(&s, AGENT).is_err());
}

#[test]
fn linked_sights_do_not_pass_on_heat() {
    let linked = Briefing::of([Project::LinkedSights]);
    // Beyond the cloud from the enemy, so only the wearer finds it.
    let other = friend(5, 4, Facing::East)
        .with_loadout(kit(Helmet::Standard))
        .with_briefing(linked);
    let s = in_a_cloud(Helmet::ThermalVisor, 4, vec![other]);
    assert_eq!(aim(&s, AGENT), Ok(()));
    let blocked = aim(&s, FRIEND);
    assert!(matches!(
        blocked,
        Err(AimError::Blocked(Obstruction::Steam(_)))
    ));
}

#[test]
fn a_thermal_visor_never_shows_silt() {
    let units = |helmet| vec![agent(kit(helmet)), silt(ENEMY, at(11, 4), 1)];
    for helmet in Helmet::ALL {
        let s = mission(&[], units(helmet), vec![]);
        let blind = helmet == Helmet::ThermalVisor;
        assert_eq!(aim(&s, AGENT).err(), blind.then_some(AimError::Cold));
        let missed = overlooked(s.grid(), battle(&s));
        assert_eq!(missed.contains(&at(11, 4)), blind, "{helmet:?}");
        let view = squad_view(s.grid(), battle(&s));
        assert_eq!(view.contains(&at(11, 4)), !blind, "{helmet:?}");
        assert!(view.contains(&at(11, 3)));
    }
    // A teammate who sees it shows it to the player.
    let mut team = units(Helmet::ThermalVisor);
    team.push(friend(8, 6, Facing::East).with_loadout(kit(Helmet::Standard)));
    let s = mission(&[], team, vec![]);
    assert!(overlooked(s.grid(), battle(&s)).is_empty());
    assert_eq!(aim(&s, AGENT), Err(AimError::Cold));
    assert_eq!(aim(&s, FRIEND), Ok(()));
}

#[test]
fn a_helmet_is_dropped_and_taken_and_nobody_leaves_a_standard_one() {
    for helmet in Helmet::ALL {
        let mut other = friend(9, 4, Facing::West).with_loadout(kit(helmet));
        other = Unit::with_facing(FRIEND, Side::Squad, other.pos(), 1, 3, Facing::West)
            .with_loadout(kit(helmet));
        let killer = Unit::with_facing(ENEMY, Side::Enemy, at(10, 4), 30, 12, Facing::West);
        let units = vec![agent(kit(Helmet::Standard)), other, killer];
        let b = Battle::with_civilians(units, vec![]).with_salvage();
        let mut s = SimState::mission(floor(&[]), 1, b, 0);
        give(
            &mut s,
            Command::Attack {
                unit: ENEMY,
                target: FRIEND,
            },
        );
        let item = Item::Helmet(helmet);
        let left = battle(&s).dropped().iter().any(|d| d.item == item);
        assert_eq!(left, helmet != Helmet::Standard, "{helmet:?}");
        if !left {
            continue;
        }
        until(&mut s, AGENT);
        let before = state_hash(&s);
        give(
            &mut s,
            Command::Take {
                unit: AGENT,
                at: at(9, 4),
                item,
            },
        );
        assert_eq!(unit(&s, AGENT).helmet(), helmet);
        assert_ne!(state_hash(&s), before);
        let floor = battle(&s).dropped();
        assert!(!floor.iter().any(|d| matches!(d.item, Item::Helmet(_))));
    }
}

#[test]
fn a_heavy_gun_still_fits_under_every_helmet() {
    for helmet in Helmet::ALL {
        let heavy = kit(helmet).with(Item::Main(MainWeapon::HeavyGun));
        assert_eq!(heavy.helmet, helmet);
        assert_eq!(Loadout::from_items(&heavy.items()), Some(heavy));
        assert_eq!(
            Item::from_key(Item::Helmet(helmet).key()),
            Some(Item::Helmet(helmet))
        );
    }
}
