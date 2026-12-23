//! Kneeling (ADR 0052): its price, what it does to shots and blows, and what ends it.

// The helpers below fail the test loudly, like the tests that call them.
#![allow(clippy::unwrap_used)]

use sim::{
    ap::UNITS_PER_AP,
    battle::{
        Battle, BattleError, Command, KNEEL_AP, RISE_UNITS, STRAIGHT_STEP_UNITS, Side, TURN_UNITS,
        Unit, UnitKind,
    },
    enemy_ai::plan_turn,
    events::{Event, apply_with_events_decided},
    fog::Facing,
    grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder},
    ranged::{CARBINE, PISTOL, ShotMode, reaction, shot_details, terrain_chance},
    replay::{Command::Battle as Order, SimState, StepError, state_hash},
    turn::UnitId,
};

const AGENT: UnitId = UnitId(1);
const FOE: UnitId = UnitId(2);
const KNEEL: Command = Command::Kneel { unit: AGENT };
const STAND: Command = Command::Stand { unit: AGENT };

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// Open floor, with one part beside the agent's cell at (1, 1) to hide behind.
fn floor(cover: Option<PartKind>) -> TileGrid {
    let mut b = TileGridBuilder::new(12, 3, 1);
    for y in 0..3 {
        for x in 0..12 {
            let kind = cover
                .filter(|_| (x, y) == (2, 1))
                .unwrap_or(PartKind::Floor);
            b.place(
                at(x, y),
                MapPart {
                    kind,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 50,
                    embedded: None,
                },
            );
        }
    }
    b.build()
}

fn agent() -> Unit {
    Unit::with_facing(AGENT, Side::Squad, at(1, 1), 40, 9, Facing::East).with_weapon(CARBINE)
}

fn foe(x: u16) -> Unit {
    Unit::with_facing(FOE, Side::Enemy, at(x, 1), 40, 5, Facing::West).with_weapon(PISTOL)
}

fn scene(cover: Option<PartKind>, foe: Unit) -> SimState {
    SimState::mission(floor(cover), 7, Battle::new(vec![agent(), foe]), 0)
}

fn give(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &Order(command), true)
}

fn unit(s: &SimState, id: UnitId) -> &Unit {
    s.battle().unwrap().unit(id).unwrap()
}

fn ap(s: &SimState) -> u16 {
    s.battle().unwrap().ap_units(AGENT)
}

fn chance(s: &SimState, from: UnitId, to: UnitId) -> u8 {
    shot_details(s.grid(), unit(s, from), unit(s, to), ShotMode::Standard)
        .unwrap()
        .0
        .chance
}

#[test]
fn kneeling_and_standing_cost_ap_and_last_between_turns() {
    let mut s = scene(None, foe(9));
    let start = ap(&s);
    assert_eq!(
        give(&mut s, STAND),
        Err(StepError::Battle(BattleError::Unavailable))
    );
    assert_eq!(give(&mut s, KNEEL), Ok(vec![Event::Knelt { unit: AGENT }]));
    assert_eq!(ap(&s), start - KNEEL_AP * UNITS_PER_AP);
    assert_eq!(
        give(&mut s, KNEEL),
        Err(StepError::Battle(BattleError::Unavailable))
    );
    // Turning on one knee costs what it always does.
    let facing = Facing::North;
    give(
        &mut s,
        Command::Turn {
            unit: AGENT,
            facing,
        },
    )
    .unwrap();
    assert_eq!(ap(&s), start - KNEEL_AP * UNITS_PER_AP - TURN_UNITS);

    give(&mut s, Command::EndTurn).unwrap();
    assert_eq!(
        give(&mut s, Command::Kneel { unit: FOE }),
        Err(StepError::Battle(BattleError::NotSquad))
    );
    give(&mut s, Command::EndTurn).unwrap();
    assert!(unit(&s, AGENT).kneeling());
    let before = ap(&s);
    assert_eq!(give(&mut s, STAND), Ok(vec![Event::Rose { unit: AGENT }]));
    assert_eq!(ap(&s), before - RISE_UNITS);
    assert!(!unit(&s, AGENT).kneeling());
}

/// The table in ADR 0052, less the soldier's own aim.
#[test]
fn kneeling_steadies_the_shooter_and_makes_a_smaller_target() {
    let mut s = scene(None, foe(4));
    assert_eq!((chance(&s, AGENT, FOE), chance(&s, FOE, AGENT)), (75, 70));
    let part = at(5, 1);
    assert_eq!(terrain_chance(unit(&s, AGENT), part), Some(75));
    give(&mut s, KNEEL).unwrap();
    assert_eq!((chance(&s, AGENT, FOE), chance(&s, FOE, AGENT)), (85, 55));
    assert_eq!(terrain_chance(unit(&s, AGENT), part), Some(85));

    // A gun held against them has no smaller target to miss.
    let mut close = scene(None, foe(2));
    give(&mut close, KNEEL).unwrap();
    assert_eq!(chance(&close, FOE, AGENT), 70);

    // Cover still counts, and by the same amount.
    let mut half = scene(Some(PartKind::Prop), foe(4));
    assert_eq!(chance(&half, FOE, AGENT), 50);
    give(&mut half, KNEEL).unwrap();
    assert_eq!(chance(&half, FOE, AGENT), 35);
}

#[test]
fn guard_keeps_the_knee_and_its_steadier_aim() {
    let shot = |kneel: bool| {
        let mut s = scene(None, foe(4));
        if kneel {
            give(&mut s, KNEEL).unwrap();
        }
        give(&mut s, Command::Watch { unit: AGENT }).unwrap();
        assert_eq!(unit(&s, AGENT).kneeling(), kneel);
        reaction(s.grid(), unit(&s, AGENT), unit(&s, FOE))
            .unwrap()
            .chance
    };
    assert_eq!((shot(false), shot(true)), (60, 70));
}

#[test]
fn a_blow_always_lands_on_someone_kneeling() {
    let mut s = scene(None, foe(2));
    let blow = |s: &SimState| unit(s, AGENT).melee_chance(at(2, 1), at(1, 1));
    assert_eq!(blow(&s), 80);
    give(&mut s, KNEEL).unwrap();
    assert_eq!(blow(&s), 100);
}

#[test]
fn a_walk_stands_first_and_every_preview_includes_it() {
    let mut s = scene(None, foe(9));
    give(&mut s, KNEEL).unwrap();
    let battle = s.battle().unwrap();
    let start = ap(&s);
    let reach = battle.reach(s.grid());
    let route = battle.route(s.grid(), at(3, 1)).unwrap();
    for (i, to) in route.iter().copied().enumerate() {
        let events = give(&mut s, Command::Move { unit: AGENT, to }).unwrap();
        assert_eq!(events.contains(&Event::Rose { unit: AGENT }), i == 0);
    }
    let spent = RISE_UNITS + 2 * STRAIGHT_STEP_UNITS;
    assert_eq!(ap(&s), start - spent);
    assert_eq!(u16::from(reach[&at(3, 1)]), ap(&s) / UNITS_PER_AP);

    // Someone who cannot pay for both stays down and keeps their AP.
    for _ in 0..2 {
        give(&mut s, Command::EndTurn).unwrap();
    }
    give(&mut s, KNEEL).unwrap();
    while ap(&s) >= RISE_UNITS + STRAIGHT_STEP_UNITS {
        let facing = unit(&s, AGENT).facing().turned_left();
        give(
            &mut s,
            Command::Turn {
                unit: AGENT,
                facing,
            },
        )
        .unwrap();
    }
    let left = ap(&s);
    assert!(s.battle().unwrap().reach(s.grid()).is_empty());
    assert_eq!(
        give(
            &mut s,
            Command::Move {
                unit: AGENT,
                to: at(4, 1)
            }
        ),
        Err(StepError::Battle(BattleError::NotEnoughAp))
    );
    assert_eq!((ap(&s), unit(&s, AGENT).kneeling()), (left, true));
}

#[test]
fn a_shove_needs_both_feet() {
    let mut s = scene(None, foe(2));
    let shove = Command::Shove {
        unit: AGENT,
        at: at(2, 1),
    };
    give(&mut s, KNEEL).unwrap();
    assert_eq!(
        give(&mut s, shove),
        Err(StepError::Battle(BattleError::Kneeling))
    );
    give(&mut s, STAND).unwrap();
    assert!(give(&mut s, shove).is_ok());
}

#[test]
fn a_knockdown_or_a_throw_ends_it() {
    let mut s = scene(None, foe(9));
    give(&mut s, KNEEL).unwrap();
    give(&mut s, Command::KnockDown { unit: AGENT }).unwrap();
    assert!(!unit(&s, AGENT).kneeling());

    let mut s = scene(None, foe(2).with_kind(UnitKind::Vatborn));
    give(&mut s, KNEEL).unwrap();
    give(&mut s, Command::EndTurn).unwrap();
    let events = give(
        &mut s,
        Command::Attack {
            unit: FOE,
            target: AGENT,
        },
    )
    .unwrap();
    assert!(events.contains(&Event::Prone { unit: AGENT }));
    assert!(!unit(&s, AGENT).kneeling());
}

#[test]
fn a_knee_is_part_of_the_state() {
    let standing = scene(None, foe(9));
    let mut knelt = standing.clone();
    give(&mut knelt, KNEEL).unwrap();
    let mut paid = standing;
    // The same AP spent on two half-turns leaves everything but the posture equal.
    for facing in [Facing::North, Facing::East] {
        give(
            &mut paid,
            Command::Turn {
                unit: AGENT,
                facing,
            },
        )
        .unwrap();
    }
    assert_eq!(ap(&knelt), ap(&paid));
    assert_ne!(state_hash(&knelt), state_hash(&paid));
}

#[test]
fn a_gunman_prefers_the_agent_still_standing() {
    let aims_at = |kneel: bool| {
        let other = UnitId(3);
        let units = vec![
            agent(),
            Unit::with_facing(other, Side::Squad, at(1, 2), 40, 8, Facing::East),
            foe(4),
        ];
        let mut s = SimState::mission(floor(None), 7, Battle::new(units), 0);
        if kneel {
            give(&mut s, KNEEL).unwrap();
        }
        give(&mut s, Command::EndTurn).unwrap();
        give(&mut s, Command::EndTurn).unwrap();
        plan_turn(s.grid(), s.battle().unwrap())
            .iter()
            .find_map(|c| match c {
                Command::Shoot { target, .. } => Some(*target),
                _ => None,
            })
    };
    assert_eq!(aims_at(false), Some(AGENT));
    assert_eq!(aims_at(true), Some(UnitId(3)));
}
