//! The Husk: what is left when it dies, what stops that, and when it counts (ADR 0060).
use super::*;
use crate::{
    enemy_ai::plan_turn,
    events::apply_with_events_decided,
    grid::Element,
    ranged::CARBINE,
    replay::{self, Command::Battle as Order, SimState, apply, state_hash},
};

const AGENT: UnitId = UnitId(1);
const HUSK: UnitId = UnitId(10);
const OTHER: UnitId = UnitId(11);
const LIVING: UnitKind = UnitKind::Husk(HuskState::Living);
const SHELL: UnitKind = UnitKind::Husk(HuskState::Shell);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// An open floor, `depth` cells wide.
fn floor(depth: u16) -> TileGrid {
    let mut map = TileGridBuilder::new(12, depth, 1);
    for x in 0..12 {
        for y in 0..depth {
            map.place(
                at(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Wood,
                    hp: 9,
                    embedded: None,
                    owner: None,
                    value: 0,
                },
            );
        }
    }
    map.build()
}

fn agent(pos: GridPos, initiative: u8) -> Unit {
    Unit::new(AGENT, Side::Squad, pos, 10, initiative).with_weapon(CARBINE)
}

/// One hit from death.
fn husk(pos: GridPos, initiative: u8) -> Unit {
    Unit::with_facing(HUSK, Side::Enemy, pos, 1, initiative, Facing::All).with_kind(LIVING)
}

/// Somebody else to fight, so that killing the Husk does not end the mission.
fn bystander(y: u16) -> Unit {
    Unit::new(OTHER, Side::Enemy, at(11, y), 10, 0)
}

fn unit(state: &SimState, id: UnitId) -> Option<&Unit> {
    state.battle().unwrap().unit(id)
}

fn hit(state: &mut SimState, command: Command) -> Vec<Event> {
    apply_with_events_decided(state, &Order(command), true).unwrap()
}

const SHOT: Command = Command::Shoot {
    unit: AGENT,
    target: HUSK,
};

/// A room where the agent has just killed the Husk at `pos`.
fn killed(grid: TileGrid, pos: GridPos) -> SimState {
    let battle = Battle::new(vec![agent(at(1, 1), 9), husk(pos, 5), bystander(2)]);
    let mut state = SimState::mission(grid, 1, battle, 0);
    let events = hit(&mut state, SHOT);
    assert!(
        events.contains(&Event::WalksOn { unit: HUSK }),
        "{events:?}"
    );
    assert!(!events.contains(&Event::Killed { unit: HUSK }));
    state
}

#[test]
fn a_killed_husk_walks_on_and_no_hit_stops_it() {
    let mut state = killed(floor(3), at(6, 1));
    let shell = unit(&state, HUSK).unwrap();
    assert_eq!((shell.kind(), shell.hp()), (SHELL, 0));
    let events = hit(&mut state, SHOT);
    assert!(events.contains(&Event::Hit {
        attacker: AGENT,
        target: HUSK,
        damage: 0
    }));
    assert!(unit(&state, HUSK).is_some());
    // Falls, blasts and falling floors come through here.
    let mut battle = state.battle().unwrap().clone();
    battle.hurt_unit(&mut ActionEffects::default(), HUSK, 50);
    battle.knock_out(HUSK, &mut ActionEffects::default());
    let shell = battle.unit(HUSK).unwrap();
    assert_eq!((shell.kind(), shell.down()), (SHELL, None));
}

#[test]
fn a_shell_walks_at_half_pace_and_still_strikes() {
    let mut state = killed(floor(3), at(6, 1));
    let b = state.battle().unwrap();
    let step = |id, from, to| b.movement_cost(state.grid(), id, from, to).unwrap();
    assert_eq!(
        step(HUSK, at(6, 1), at(5, 1)),
        SHELL_FACTOR * step(OTHER, at(6, 1), at(5, 1))
    );
    let mut struck = false;
    for _ in 0..16 {
        let b = state.battle().unwrap();
        let orders = match b.active() {
            Some(HUSK) => plan_turn(state.grid(), b),
            _ => vec![Command::EndTurn],
        };
        for order in orders {
            struck |= matches!(order, Command::Attack { unit: HUSK, .. });
            apply(&mut state, &Order(order)).unwrap();
        }
    }
    assert!(struck);
}

#[test]
fn fire_and_live_water_stop_a_shell() {
    for element in [Element::Fire, Element::Electricity] {
        let mut grid = floor(3);
        if element == Element::Electricity {
            grid.hit(at(4, 1), Element::Water);
        }
        grid.hit(at(4, 1), element);
        let mut state = killed(grid, at(6, 1));
        hit(&mut state, Command::EndTurn);
        // It does not steer round what lies in the shortest way.
        let orders = plan_turn(state.grid(), state.battle().unwrap());
        assert!(orders.contains(&Command::Move {
            unit: HUSK,
            to: at(5, 1)
        }));
        let mut gone = false;
        for _ in 0..12 {
            let b = state.battle().unwrap();
            let orders = match b.active() {
                Some(HUSK) => plan_turn(state.grid(), b),
                _ => vec![Command::EndTurn],
            };
            for order in orders {
                gone |= hit(&mut state, order).contains(&Event::Killed { unit: HUSK });
            }
        }
        assert!(gone && unit(&state, HUSK).is_none(), "{element:?}");
    }
}

#[test]
fn a_living_husk_goes_round_the_fire_its_shell_walks_into() {
    let mut grid = floor(5);
    grid.hit(at(5, 2), Element::Fire);
    let me = husk(at(6, 2), 9);
    for (kind, shuns) in [(me.kind(), true), (SHELL, false)] {
        let battle = Battle::new(vec![
            me.clone().with_kind(kind),
            agent(at(1, 2), 1),
            bystander(0),
        ]);
        let orders = plan_turn(&grid, &battle);
        let into = orders.contains(&Command::Move {
            unit: HUSK,
            to: at(5, 2),
        });
        assert_eq!(into, !shuns, "{kind:?}: {orders:?}");
    }
}

#[test]
fn a_husk_killed_by_fire_does_not_get_up() {
    let battle = Battle::new(vec![agent(at(1, 1), 1), husk(at(6, 1), 9), bystander(2)]);
    let mut burning = battle.clone();
    burning.add_condition(HUSK, Status::Burning, 1).unwrap();
    // Shot while it burns.
    let mut shot = burning.clone();
    shot.hurt_unit(&mut ActionEffects::default(), HUSK, 5);
    assert!(shot.unit(HUSK).is_none());
    // Or left to burn.
    let mut effects = ActionEffects::default();
    burning.tick_burn(HUSK, &mut effects);
    assert!(burning.unit(HUSK).is_none());
    assert_eq!(effects.events, [Event::Killed { unit: HUSK }]);
}

#[test]
fn the_mission_does_not_wait_for_a_shell() {
    let mut state = killed(floor(3), at(6, 1));
    let b = state.battle().unwrap();
    assert_eq!(b.living(Side::Enemy), 1);
    assert_eq!(b.outcome(), None);
    // Kill the Husk last and its shell never takes a step.
    let last = Battle::new(vec![agent(at(1, 1), 9), husk(at(6, 1), 5)]);
    state = SimState::mission(floor(3), 1, last, 0);
    hit(&mut state, SHOT);
    let b = state.battle().unwrap();
    assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    // Counted once, and nothing to bring home alive.
    assert_eq!(b.reported_encounters().defeated(LIVING), 1);
    assert!(b.captives().is_empty());
}

#[test]
fn breaking_a_shell_does_not_count_twice() {
    let mut grid = floor(3);
    grid.hit(at(6, 1), Element::Fire);
    let battle = Battle::new(vec![agent(at(1, 1), 9), husk(at(6, 1), 5), bystander(2)]);
    let mut state = SimState::mission(grid, 1, battle, 0);
    // It gets up in the fire and breaks at once.
    let events = hit(&mut state, SHOT);
    assert!(events.contains(&Event::Killed { unit: HUSK }));
    let encounters = state.battle().unwrap().reported_encounters();
    assert_eq!(encounters.defeated(LIVING), 1);
}

#[test]
fn guard_and_the_baton_are_not_wasted_on_a_shell() {
    let state = killed(floor(3), at(2, 1));
    let b = state.battle().unwrap().clone();
    let guard = |kind| {
        let mut b = b.clone();
        for (u, _) in &mut b.units {
            if u.id == HUSK {
                u.kind = kind;
                u.hp = 1;
            }
        }
        b.set_watch(AGENT, 1);
        let mut state = SimState::mission(floor(3), 1, b, 0);
        hit(&mut state, Command::EndTurn);
        let events = hit(
            &mut state,
            Command::Move {
                unit: HUSK,
                to: at(2, 0),
            },
        );
        events.iter().any(|e| matches!(e, Event::Reaction { .. }))
    };
    assert!(guard(LIVING));
    assert!(!guard(SHELL));

    let mut b = state.battle().unwrap().clone();
    b.set_ap(AGENT, Ap::empty().begin_turn());
    let baton = Command::Subdue {
        unit: AGENT,
        target: HUSK,
    };
    assert_eq!(b.check(state.grid(), baton), Err(BattleError::Unavailable));
}

#[test]
fn a_husk_can_be_taken_alive_until_somebody_finishes_it() {
    let mut battle = Battle::new(vec![agent(at(1, 1), 9), husk(at(2, 1), 5)]);
    let mut effects = ActionEffects::default();
    battle.knock_out(HUSK, &mut effects);
    assert_eq!(battle.captives().len(), 1);
    battle.lethal(HUSK, &mut effects);
    let shell = battle.unit(HUSK).unwrap();
    assert_eq!((shell.kind(), shell.down()), (SHELL, None));
}

#[test]
fn the_study_replays_with_a_shell_in_play() {
    let mut state = husk_study();
    let mut log = Vec::new();
    let mut run = |state: &mut SimState, order| {
        let applied = apply(state, &Order(order)).is_ok();
        if applied {
            log.push(Order(order));
        }
        applied
    };
    let mut shells = 0;
    for _ in 0..60 {
        let b = state.battle().unwrap();
        shells = shells.max(b.units().filter(|u| u.is_shell()).count());
        let Some(id) = b.active().filter(|_| b.outcome().is_none()) else {
            break;
        };
        if b.unit(id).unwrap().side() == Side::Enemy {
            for order in plan_turn(state.grid(), b) {
                assert!(run(&mut state, order));
            }
            continue;
        }
        let shot = [HUSK, OTHER]
            .into_iter()
            .filter(|&t| b.unit(t).is_some_and(|u| !u.is_shell()))
            .map(|target| Command::Shoot { unit: id, target })
            .find(|&shot| b.check(state.grid(), shot).is_ok());
        assert!(run(&mut state, shot.unwrap_or(Command::EndTurn)));
    }
    assert!(shells > 0);
    assert_eq!(
        state_hash(&state),
        state_hash(&replay::replay(husk_study(), &log))
    );
}
