//! The second set of knacks: each deed, what it earns and what an older attempt ignores.
use super::*;
use crate::battle::ATTACK_DAMAGE;
use crate::battle::{Battle, KNEEL_AP, RISE_UNITS, Status};
use crate::equipment::{Armour, Belt, Secondary};
use crate::events::{Event, apply_with_events_decided};
use crate::fog::Facing;
use crate::grid::{CHARGE_BLAST, TileGrid};
use crate::replay::Command::Battle as Order;
use crate::soldiers::Knack::*;

pub(super) const FRIEND: UnitId = UnitId(2);
const WALL: GridPos = GridPos { x: 2, y: 3, z: 0 };

pub(super) fn part(kind: PartKind, hp: u16) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp,
        embedded: None,
    }
}

/// A 12 x 6 floor with an exit in the west and one wall.
pub(super) fn hall() -> TileGridBuilder {
    let mut grid = TileGridBuilder::new(12, 6, 1);
    for (x, y) in (0..12).flat_map(|x| (0..6).map(move |y| (x, y))) {
        grid.place(at(x, y), part(PartKind::Floor, 1));
    }
    grid.place(WALL, part(PartKind::Wall, 20));
    grid.exit(at(0, 2));
    grid
}

pub(super) fn kit(secondary: Secondary) -> Loadout {
    Loadout {
        armour: Armour::None,
        secondary,
        belt: [Belt::BreachingCharge, Belt::None],
        ..Loadout::default()
    }
}

pub(super) fn progress(k: Knack, count: u8) -> Knacks {
    Knacks::checked(Knack::ALL.map(|other| if other == k { count } else { 0 })).unwrap()
}

/// S1 at (2, 2) with `count` towards `knack`, S2 behind them, and `enemy`. S1 acts first.
pub(super) fn scene(
    knack: Knack,
    count: u8,
    kit: Loadout,
    enemy: Unit,
    legacy: bool,
) -> (Battle, TileGrid) {
    let grid = hall().build();
    let mut agent = Soldier::green(1);
    agent.knacks = progress(knack, count);
    let lineup = Lineup::checked([Some(agent), Some(Soldier::green(2))]).unwrap();
    let lineup = lineup.with_loadouts([kit; FIELD_SIZE]);
    let mut battle = Battle::new(vec![
        Unit::with_facing(LEAD, Side::Squad, at(2, 2), 10, 9, Facing::East),
        Unit::with_facing(FRIEND, Side::Squad, at(0, 5), 10, 2, Facing::West),
        enemy,
    ]);
    battle.deploy(if legacy {
        lineup.pre_fieldcraft().unwrap()
    } else {
        lineup
    });
    // With an exit to leave by, the mission goes on after the last enemy is down.
    battle.enable_extraction(&grid, None);
    (battle, grid)
}

pub(super) fn start(knack: Knack, count: u8, kit: Loadout, enemy: Unit) -> SimState {
    let (battle, grid) = scene(knack, count, kit, enemy, false);
    SimState::mission(grid, 7, battle, 0)
}

/// An enemy beside S1 that looks away from them, unless told otherwise.
pub(super) fn guard(hp: u16, facing: Facing) -> Unit {
    Unit::with_facing(ENEMY, Side::Enemy, at(3, 2), hp, 5, facing)
}

pub(super) fn give(s: &mut SimState, command: Command) -> Vec<Event> {
    apply_with_events_decided(s, &Order(command), true).unwrap()
}

pub(super) fn unit(s: &SimState, id: UnitId) -> &Unit {
    s.battle().unwrap().unit(id).unwrap()
}

pub(super) fn deeds(s: &SimState, k: Knack) -> u8 {
    unit(s, LEAD).pending_knacks().count(k)
}

#[test]
fn every_knack_has_its_own_slot_and_older_counts_still_load() {
    assert_eq!(Knack::ALL.len(), 55);
    for (i, k) in Knack::ALL.into_iter().enumerate() {
        assert_eq!(k as usize, i);
        if k.shared() {
            let mut individual = [0; Knack::ALL.len()];
            individual[i] = 1;
            assert!(Knacks::checked(individual).is_none());
        } else {
            assert!(progress(k, k.threshold()).has(k));
        }
    }
    let old = Knacks::checked([5, 0, 2, 0, 0, 0, 1]).unwrap();
    assert_eq!(old.count(Medic), 2);
    assert!(Knack::FIELDCRAFT.iter().all(|&k| old.count(k) == 0));
}

#[test]
fn a_breachers_charge_breaks_its_wall_and_spares_everyone_beside_it() {
    for trained in [false, true] {
        let count = if trained { Breacher.threshold() } else { 1 };
        let beside = Unit::with_facing(ENEMY, Side::Enemy, at(3, 3), 10, 5, Facing::South);
        let mut s = start(Breacher, count, kit(Secondary::Knife), beside);
        give(
            &mut s,
            Command::PlaceCharge {
                unit: LEAD,
                at: WALL,
            },
        );
        assert_eq!(s.battle().unwrap().charges()[0].shaped, trained);
        assert_eq!(deeds(&s, Breacher), count);
        let quiet = s.event_scrutiny();
        while s.battle().unwrap().round_number() == 1 {
            give(&mut s, Command::EndTurn);
        }
        assert_eq!(s.grid().get(WALL).unwrap().kind, PartKind::Rubble);
        let hurt = if trained { 0 } else { CHARGE_BLAST.unit_damage };
        assert_eq!(unit(&s, LEAD).hp(), 10 - hurt);
        assert_eq!(unit(&s, ENEMY).hp(), 10 - hurt);
        // It is as loud either way.
        assert_eq!(s.event_scrutiny() - quiet, crate::scrutiny::EXPLOSION_ROUND);
        assert_eq!(deeds(&s, Breacher), if trained { count } else { 2 });
    }
}

#[test]
fn quiet_hands_need_an_enemy_who_has_not_noticed() {
    let baton = kit(Secondary::Baton);
    let subdue = Command::Subdue {
        unit: LEAD,
        target: ENEMY,
    };
    // Untrained, watched, and unaware.
    for (count, facing, out) in [
        (2, Facing::East, false),
        (3, Facing::West, false),
        (3, Facing::East, true),
    ] {
        let mut s = start(QuietHands, count, baton, guard(20, facing));
        let b = s.battle().unwrap();
        assert_eq!(b.takedown(s.grid(), LEAD, ENEMY), out);
        let events = give(&mut s, subdue);
        assert_eq!(events.contains(&Event::KnockedOut { unit: ENEMY }), out);
        assert_eq!(unit(&s, ENEMY).down().is_some(), out);
    }
    // One who heard a shot is on their guard, whichever way they look.
    let (mut b, mut grid) = scene(QuietHands, 3, baton, guard(20, Facing::East), false);
    let calm = crate::pressure::Conditions {
        secrecy: 100,
        spread: 0,
    };
    b.prepare(&mut grid, calm);
    assert!(b.takedown(&grid, LEAD, ENEMY));
    let shot = Command::ShootPart {
        unit: LEAD,
        at: at(6, 2),
    };
    let shot = if b.check(&grid, shot).is_ok() {
        shot
    } else {
        Command::TerrainShot {
            unit: LEAD,
            at: WALL,
        }
    };
    b.apply(
        &mut grid,
        Command::Turn {
            unit: LEAD,
            facing: Facing::South,
        },
    )
    .unwrap();
    b.apply(&mut grid, shot).unwrap();
    assert!(!b.takedown(&grid, LEAD, ENEMY));
    // Restraining is the deed.
    let mut s = start(QuietHands, 2, baton, guard(3, Facing::East));
    give(&mut s, subdue);
    assert_eq!(deeds(&s, QuietHands), 2);
    give(
        &mut s,
        Command::Restrain {
            unit: LEAD,
            target: ENEMY,
        },
    );
    assert_eq!(deeds(&s, QuietHands), 3);
    assert!(!unit(&s, LEAD).has_knack(QuietHands));
}

#[test]
fn knifework_goes_past_armour_and_only_a_knife_teaches_it() {
    let strike = Command::Attack {
        unit: LEAD,
        target: ENEMY,
    };
    let armoured = || {
        guard(20, Facing::East).with_loadout(Loadout {
            armour: Armour::Plate,
            ..Loadout::default()
        })
    };
    let plate = Armour::Plate.points();
    assert!(plate >= ATTACK_DAMAGE);
    for (secondary, count, hp, armour, after) in [
        (Secondary::Knife, 5, 20, plate - ATTACK_DAMAGE, 6),
        (Secondary::Knife, 6, 20 - ATTACK_DAMAGE, plate, 6),
        (
            Secondary::Baton,
            5,
            20,
            plate - crate::equipment::UNARMED_DAMAGE,
            5,
        ),
        (
            Secondary::Baton,
            6,
            20,
            plate - crate::equipment::UNARMED_DAMAGE,
            6,
        ),
    ] {
        let mut s = start(Knifework, count, kit(secondary), armoured());
        give(&mut s, strike);
        assert_eq!(unit(&s, ENEMY).hp(), hp);
        assert_eq!(unit(&s, ENEMY).armour(), armour);
        assert_eq!(deeds(&s, Knifework), after);
    }
}

#[test]
fn a_bouncers_shove_leaves_the_enemy_on_the_floor() {
    for trained in [false, true] {
        let count = if trained { 4 } else { 3 };
        let mut s = start(
            Bouncer,
            count,
            kit(Secondary::Knife),
            guard(8, Facing::East),
        );
        let shove = Command::Shove {
            unit: LEAD,
            at: at(3, 2),
        };
        give(&mut s, shove);
        assert_eq!(unit(&s, ENEMY).pos(), at(4, 2));
        let b = s.battle().unwrap();
        assert_eq!(b.has_status(ENEMY, Status::Prone), trained);
        assert_eq!(deeds(&s, Bouncer), 4);
        assert!(trained || !unit(&s, LEAD).has_knack(Bouncer));
    }
}

#[test]
fn a_steady_agent_kneels_and_stands_for_nothing() {
    for trained in [false, true] {
        let count = if trained { 5 } else { 3 };
        let far = Unit::with_facing(ENEMY, Side::Enemy, at(7, 2), 20, 5, Facing::East);
        let mut s = start(Steady, count, kit(Secondary::Knife), far);
        let ap = |s: &SimState| s.battle().unwrap().ap_units(LEAD);
        let full = ap(&s);
        give(&mut s, Command::Kneel { unit: LEAD });
        let knelt = if trained { 0 } else { KNEEL_AP * 4 };
        assert_eq!(full - ap(&s), knelt);
        let shoot = Command::Shoot {
            unit: LEAD,
            target: ENEMY,
        };
        let before = ap(&s);
        give(&mut s, shoot);
        assert_eq!(deeds(&s, Steady), if trained { 5 } else { 4 });
        let shot = before - ap(&s);
        give(&mut s, Command::Stand { unit: LEAD });
        let rose = if trained { 0 } else { RISE_UNITS };
        assert_eq!(full - ap(&s), knelt + shot + rose);
        // A hit from their feet is no practice.
        give(&mut s, Command::EndTurn);
        while s.battle().unwrap().active() != Some(LEAD) {
            give(&mut s, Command::EndTurn);
        }
        give(&mut s, shoot);
        assert_eq!(deeds(&s, Steady), if trained { 5 } else { 4 });
    }
}

#[test]
fn a_bearer_keeps_their_secondary_and_learns_by_carrying_people_out() {
    let friend = Command::CarryAgent {
        unit: LEAD,
        target: FRIEND,
    };
    for trained in [false, true] {
        let count = if trained { 3 } else { 2 };
        let mut agent = Soldier::green(1);
        agent.knacks = progress(Bearer, count);
        let lineup = Lineup::checked([Some(agent), Some(Soldier::green(2))]).unwrap();
        let lineup = lineup.with_loadouts([kit(Secondary::Pistol); FIELD_SIZE]);
        let grid = hall().build();
        let mut b = Battle::new(vec![
            Unit::with_facing(LEAD, Side::Squad, at(2, 2), 10, 9, Facing::East),
            Unit::new(FRIEND, Side::Squad, at(3, 3), 1, 2),
            Unit::new(ENEMY, Side::Enemy, at(4, 2), 20, 20),
        ]);
        b.deploy(lineup);
        b.enable_extraction(&grid, None);
        let mut s = SimState::mission(grid, 7, b, 0);
        let blow = Command::Attack {
            unit: ENEMY,
            target: FRIEND,
        };
        give(&mut s, blow);
        give(&mut s, Command::EndTurn);
        give(&mut s, friend);
        let check = |s: &SimState, c| s.battle().unwrap().check(s.grid(), c);
        let sidearm = Command::SidearmShot {
            unit: LEAD,
            target: ENEMY,
        };
        let long = Command::QuickShot {
            unit: LEAD,
            target: ENEMY,
        };
        assert_eq!(check(&s, sidearm).is_ok(), trained);
        assert_eq!(check(&s, long), Err(crate::battle::BattleError::HandsFull));
        while unit(&s, LEAD).pos() != at(0, 2) {
            let x = unit(&s, LEAD).pos().x - 1;
            let step = Command::Move {
                unit: LEAD,
                to: at(x, 2),
            };
            if check(&s, step).is_ok() {
                give(&mut s, step);
            } else {
                give(&mut s, Command::EndTurn);
            }
        }
        assert_eq!(deeds(&s, Bearer), count);
        give(&mut s, Command::Extract { unit: LEAD });
        let home = s.battle().unwrap().safe_agent(LEAD).unwrap();
        assert_eq!(home.pending_knacks().count(Bearer), 3);
    }
}

#[test]
fn breakfall_lands_as_if_from_one_storey_fewer() {
    // From the top of a shaft, onto the ground floor. A deliberate drop counts one less.
    for (levels, plain, trained) in [
        (2, (Some(Status::Prone), 18), (None, 20)),
        (
            3,
            (Some(Status::KnockedDown), 14),
            (Some(Status::Prone), 18),
        ),
        (
            4,
            (Some(Status::KnockedDown), 8),
            (Some(Status::KnockedDown), 14),
        ),
    ] {
        for (count, (expected, hp)) in [(2, plain), (3, trained)] {
            let mut grid = TileGridBuilder::new(3, 1, levels + 1);
            for z in 0..=levels {
                grid.place(GridPos { x: 0, y: 0, z }, part(PartKind::Floor, 5));
            }
            grid.place(at(1, 0), part(PartKind::Floor, 5));
            grid.place(at(2, 0), part(PartKind::Floor, 5));
            let mut agent = Soldier::green(1);
            agent.knacks = progress(Breakfall, count);
            let top = GridPos {
                x: 0,
                y: 0,
                z: levels,
            };
            let mut b = Battle::new(vec![
                Unit::new(LEAD, Side::Squad, top, 20, 9),
                Unit::new(ENEMY, Side::Enemy, at(2, 0), 8, 1),
            ]);
            b.deploy(Lineup::checked([Some(agent)]).unwrap());
            let mut s = SimState::mission(grid.build(), 7, b, 0);
            let to = GridPos { x: 1, ..top };
            let events = give(&mut s, Command::Drop { unit: LEAD, to });
            let fell = events.iter().find_map(|e| match e {
                Event::Prone { unit: LEAD } => Some(Status::Prone),
                Event::KnockedDown { unit: LEAD } => Some(Status::KnockedDown),
                _ => None,
            });
            assert_eq!(fell, expected, "{levels} levels with {count} deeds");
            assert_eq!(unit(&s, LEAD).hp(), hp);
            assert_eq!(deeds(&s, Breakfall), 3);
        }
    }
}

/// The same shove that floors anyone else leaves a Breakfall agent standing.
#[test]
fn breakfall_keeps_its_feet_when_pushed() {
    for (count, prone) in [(2, true), (3, false)] {
        // A Vatborn's jab flings them west, away from the wall.
        let brute = guard(8, Facing::West).with_kind(crate::battle::UnitKind::Vatborn);
        let mut s = start(Breakfall, count, kit(Secondary::Knife), brute);
        while s.battle().unwrap().active() != Some(ENEMY) {
            give(&mut s, Command::EndTurn);
        }
        let punch = Command::Attack {
            unit: ENEMY,
            target: LEAD,
        };
        give(&mut s, punch);
        assert_eq!(s.battle().unwrap().has_status(LEAD, Status::Prone), prone);
        assert_ne!(unit(&s, LEAD).pos(), at(2, 2));
    }
}

#[test]
fn attempts_from_before_these_knacks_never_credit_them() {
    let shove = Command::Shove {
        unit: LEAD,
        at: at(3, 2),
    };
    let run = |legacy| {
        let enemy = guard(8, Facing::East);
        let (b, grid) = scene(Bouncer, 0, kit(Secondary::Knife), enemy, legacy);
        let mut s = SimState::mission(grid, 7, b, 0);
        give(&mut s, shove);
        s
    };
    let (old, new) = (run(true), run(false));
    assert_eq!((deeds(&old, Bouncer), deeds(&new, Bouncer)), (0, 1));
    assert_ne!(state_hash(&old), state_hash(&new));

    // A campaign can put its current mission back to the older rule before it starts.
    let (mut c, _) = Campaign::prototype();
    assert!(launch(&mut c).lineup.unwrap().tracks_fieldcraft());
    let plan = c.play_without(crate::city::Rule::Fieldcraft).unwrap();
    assert!(!plan.lineup.unwrap().tracks_fieldcraft());
    assert!(plan.lineup.unwrap().tracks_specialists());
}
