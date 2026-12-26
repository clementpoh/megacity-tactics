//! The Murmuration: how it flies, what a hit takes, and what fire does to it (ADR 0061).
use super::*;
use crate::{
    enemy_ai::plan_turn,
    events::apply_with_events_decided,
    grid::Element,
    ranged::{CARBINE, SHOTGUN},
    replay::{self, Command::Battle as Order, SimState, apply, state_hash},
};

const AGENT: UnitId = UnitId(1);
const FLOCK: UnitId = UnitId(10);
const OTHER: UnitId = UnitId(11);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn up(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

fn part(kind: PartKind, material: Material) -> MapPart {
    MapPart {
        kind,
        material,
        hp: 20,
        embedded: None,
        owner: None,
        value: 0,
    }
}

/// Bare floors, `levels` of them, with `walls` on the ground.
fn map(levels: u8, walls: &[GridPos]) -> TileGrid {
    let mut map = TileGridBuilder::new(14, 7, levels);
    for z in 0..levels {
        for x in 0..14 {
            for y in 0..7 {
                let p = GridPos { x, y, z };
                let kind = if walls.contains(&p) {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                map.place(p, part(kind, Material::Wood));
            }
        }
    }
    map.build()
}

fn agent(pos: GridPos, initiative: u8) -> Unit {
    Unit::new(AGENT, Side::Squad, pos, 10, initiative).with_weapon(CARBINE)
}

fn flock(pos: GridPos, birds: u16, initiative: u8) -> Unit {
    Unit::with_facing(FLOCK, Side::Enemy, pos, birds, initiative, Facing::All)
        .with_kind(UnitKind::Murmuration)
}

/// Somebody else to fight, so that losing the flock does not end the mission.
fn bystander() -> Unit {
    Unit::new(OTHER, Side::Enemy, at(13, 6), 10, 0)
}

fn mission(grid: TileGrid, units: Vec<Unit>) -> SimState {
    SimState::mission(grid, 1, Battle::new(units), 0)
}

fn unit(state: &SimState, id: UnitId) -> Option<&Unit> {
    state.battle().unwrap().unit(id)
}

fn hit(state: &mut SimState, command: Command) -> Vec<Event> {
    apply_with_events_decided(state, &Order(command), true).unwrap()
}

fn swoop(to: GridPos) -> Command {
    Command::Swoop { unit: FLOCK, to }
}

fn refusal(state: &SimState, to: GridPos) -> Result<(), BattleError> {
    state.battle().unwrap().check(state.grid(), swoop(to))
}

const SHOT: Command = Command::Shoot {
    unit: AGENT,
    target: FLOCK,
};

#[test]
fn it_flies_over_walls_and_floors_as_far_as_its_range() {
    let wall: Vec<_> = (0..7).map(|y| at(5, y)).collect();
    let mut state = mission(
        map(3, &wall),
        vec![flock(at(7, 3), 5, 9), agent(at(1, 1), 1)],
    );
    assert_eq!(refusal(&state, at(2, 3)), Ok(()));
    assert_eq!(refusal(&state, at(1, 3)), Ok(()));
    assert_eq!(refusal(&state, at(0, 3)), Err(BattleError::OutOfRange));
    assert_eq!(refusal(&state, at(5, 3)), Err(BattleError::Blocked));
    assert_eq!(refusal(&state, at(1, 1)), Err(BattleError::Occupied));
    // Two levels take four of the six tiles.
    assert_eq!(refusal(&state, up(5, 3, 2)), Ok(()));
    assert_eq!(refusal(&state, up(4, 3, 2)), Err(BattleError::OutOfRange));
    let before = state.battle().unwrap().ap_units(FLOCK);
    let events = hit(&mut state, swoop(up(5, 3, 2)));
    assert!(events.contains(&Event::Swooped {
        unit: FLOCK,
        to: up(5, 3, 2)
    }));
    assert_eq!(unit(&state, FLOCK).unwrap().pos(), up(5, 3, 2));
    assert_eq!(
        before - state.battle().unwrap().ap_units(FLOCK),
        u16::from(SWOOP_AP) * UNITS_PER_AP
    );
    // It never walks, and nobody else can fly.
    let walk = Command::Move {
        unit: FLOCK,
        to: up(6, 3, 2),
    };
    let b = state.battle().unwrap();
    assert_eq!(b.check(state.grid(), walk), Err(BattleError::Unavailable));
    let state = mission(map(1, &[]), vec![agent(at(1, 1), 9), flock(at(7, 3), 5, 1)]);
    let fly = Command::Swoop {
        unit: AGENT,
        to: at(3, 1),
    };
    let b = state.battle().unwrap();
    assert_eq!(b.check(state.grid(), fly), Err(BattleError::Unavailable));
}

#[test]
fn a_hit_takes_one_bird_and_a_smaller_flock_does_less() {
    let mut state = mission(
        map(1, &[]),
        vec![agent(at(1, 3), 9), flock(at(6, 3), 5, 5), bystander()],
    );
    for left in [4, 3] {
        let events = hit(&mut state, SHOT);
        assert!(events.contains(&Event::Hit {
            attacker: AGENT,
            target: FLOCK,
            damage: 1
        }));
        assert_eq!(unit(&state, FLOCK).unwrap().hp(), left);
    }
    for (birds, damage) in [(5, 3), (4, 2), (3, 2), (2, 1), (1, 1)] {
        assert_eq!(flock(at(6, 3), birds, 5).melee_damage(), damage);
    }
    // A knife and a baton take one as well.
    let bitten = flock(at(6, 3), 5, 5);
    assert_eq!(bitten.impact_damage(at(5, 3), ATTACK_DAMAGE), 1);
    // The spread of a shotgun takes several, and a blast is not a hit.
    let shotgun = agent(at(1, 3), 9).with_weapon(SHOTGUN);
    assert_eq!(bitten.shot_damage(&shotgun, ShotMode::Standard, 3), 3);
    let mut battle = state.battle().unwrap().clone();
    battle.hurt_unit(&mut ActionEffects::default(), FLOCK, 3);
    assert!(battle.unit(FLOCK).is_none());
}

#[test]
fn fire_scatters_it_and_keeps_it_away() {
    // Fire on its own tile.
    let mut state = mission(
        map(1, &[]),
        vec![agent(at(1, 3), 9), flock(at(6, 3), 5, 5), bystander()],
    );
    let events = hit(&mut state, Command::Ignite { unit: FLOCK });
    assert!(
        events.contains(&Event::Scattered {
            unit: FLOCK,
            cause: crate::events::Scatter::Fire
        }),
        "{events:?}"
    );
    assert!(unit(&state, FLOCK).is_none());
    // Fire that somebody else is standing beside.
    let mut grid = map(1, &[]);
    grid.hit(at(3, 3), Element::Fire);
    let state = mission(
        grid,
        vec![flock(at(8, 3), 5, 9), agent(at(4, 3), 5), bystander()],
    );
    for to in [at(5, 3), at(5, 4), at(4, 4)] {
        assert_eq!(refusal(&state, to), Err(BattleError::Blocked), "{to:?}");
    }
    assert_eq!(refusal(&state, at(6, 3)), Ok(()));
    let plan = plan_turn(state.grid(), state.battle().unwrap());
    assert!(!plan.iter().any(|c| matches!(c, Command::Attack { .. })));
}

#[test]
fn it_leaves_a_fire_before_it_attacks() {
    let mut grid = map(1, &[]);
    grid.hit(at(8, 3), Element::Fire);
    let state = mission(grid, vec![flock(at(6, 3), 5, 9), agent(at(5, 3), 5)]);
    let plan = plan_turn(state.grid(), state.battle().unwrap());
    let Some(Command::Swoop { to, .. }) = plan.first() else {
        panic!("{plan:?}");
    };
    assert!(!near_fire(state.grid(), *to));
    // The far side of the same agent is clear of the fire.
    assert!(matches!(plan.get(1), Some(Command::Attack { .. })));
}

#[test]
fn nothing_on_the_ground_or_a_shove_moves_it() {
    let mut grid = map(1, &[]);
    grid.hit(at(6, 3), Element::Water);
    grid.hit(at(6, 3), Element::Electricity);
    let mut state = mission(
        grid,
        vec![agent(at(5, 3), 9), flock(at(6, 3), 5, 5), bystander()],
    );
    let shove = Command::Shove {
        unit: AGENT,
        at: at(6, 3),
    };
    assert!(state.battle().unwrap().check(state.grid(), shove).is_err());
    hit(&mut state, Command::KnockDown { unit: FLOCK });
    hit(&mut state, Command::EndTurn);
    let b = state.battle().unwrap();
    assert_eq!((b.active(), b.is_knocked_down(FLOCK)), (Some(FLOCK), false));
    assert_eq!(unit(&state, FLOCK).unwrap().hp(), 5);
}

#[test]
fn it_follows_a_falling_floor_down_unhurt() {
    let mut grid = map(2, &[]);
    grid.open_hole(up(6, 3, 1));
    let mut battle = Battle::new(vec![
        agent(at(1, 1), 9),
        flock(up(6, 3, 1), 5, 5),
        bystander(),
    ]);
    let mut effects = ActionEffects::default();
    battle.bring_down(&mut grid, &mut effects);
    let flock = battle.unit(FLOCK).unwrap();
    assert_eq!((flock.pos(), flock.hp()), (at(6, 3), 5));
    assert!(flock.conditions.is_empty());
}

#[test]
fn a_flock_on_another_floor_reaches_an_agent_it_heard_and_strikes() {
    let mut battle = Battle::new(vec![flock(up(7, 3, 1), 5, 9), agent(at(2, 3), 1)]);
    battle.pressure = Some(crate::pressure::Conditions::default());
    battle.hear(&[Act {
        at: at(2, 3),
        noise: Noise::Explosion,
        seen: Vec::new(),
    }]);
    let mut state = SimState::mission(map(2, &[]), 1, battle, 0);
    let mut struck = false;
    for _ in 0..8 {
        let b = state.battle().unwrap();
        let orders = match b.active() {
            Some(FLOCK) => plan_turn(state.grid(), b),
            _ => vec![Command::EndTurn],
        };
        for order in orders {
            struck |= matches!(order, Command::Attack { unit: FLOCK, .. });
            apply(&mut state, &Order(order)).unwrap();
        }
    }
    assert!(struck);
    // It never has a back to creep up on.
    assert_eq!(unit(&state, FLOCK).unwrap().facing(), Facing::All);
}

#[test]
fn a_guard_fires_where_it_lands() {
    let mut battle = Battle::new(vec![flock(at(12, 3), 5, 9), agent(at(1, 3), 5)]);
    battle.set_watch(AGENT, 1);
    if let Some((u, _)) = battle.units.iter_mut().find(|(u, _)| u.id == AGENT) {
        u.facing = Facing::East;
    }
    let mut state = SimState::mission(map(1, &[]), 1, battle, 0);
    let events = hit(&mut state, swoop(at(6, 3)));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Reaction { unit: AGENT, .. })),
        "{events:?}"
    );
}

#[test]
fn the_last_bird_can_be_caught() {
    let mut state = mission(
        map(1, &[]),
        vec![agent(at(5, 3), 9), flock(at(6, 3), 1, 5), bystander()],
    );
    hit(
        &mut state,
        Command::Subdue {
            unit: AGENT,
            target: FLOCK,
        },
    );
    let flock = unit(&state, FLOCK).unwrap();
    assert!(flock.down().is_some() && !flock.flies());
}

#[test]
fn the_study_replays_and_its_kind_is_hashed() {
    let mut state = murmuration_study();
    let mut log = vec![];
    for _ in 0..12 {
        let b = state.battle().unwrap();
        if b.outcome().is_some() {
            break;
        }
        let orders = match b.active().and_then(|id| b.unit(id)).map(Unit::side) {
            Some(Side::Enemy) => plan_turn(state.grid(), b),
            _ => vec![Command::EndTurn],
        };
        for order in orders {
            log.push(Order(order));
            apply(&mut state, &Order(order)).unwrap();
        }
    }
    assert!(
        log.iter()
            .any(|c| matches!(c, Order(Command::Attack { .. })))
    );
    assert_eq!(
        state_hash(&state),
        state_hash(&replay::replay(murmuration_study(), &log))
    );
    let hash = |kind| {
        let bird = flock(at(6, 3), 5, 5).with_kind(kind);
        state_hash(&mission(map(1, &[]), vec![agent(at(1, 1), 9), bird]))
    };
    assert_ne!(hash(UnitKind::Murmuration), hash(UnitKind::Borer));
}
