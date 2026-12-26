//! The Borer: the way it goes, its hide, fire, and the floor under it (ADR 0059).
use super::*;
use crate::{
    enemy_ai::plan_turn,
    events::apply_with_events_decided,
    grid::Element,
    ranged::CARBINE,
    replay::{self, Command::Battle as Order, SimState, apply, state_hash},
};

const AGENT: UnitId = UnitId(1);
const BORER: UnitId = UnitId(10);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind, material: Material, hp: u16) -> MapPart {
    MapPart {
        kind,
        material,
        hp,
        embedded: None,
        owner: None,
        value: 0,
    }
}

fn borer(pos: GridPos, initiative: u8) -> Unit {
    Unit::with_facing(BORER, Side::Enemy, pos, BORER_HP, initiative, Facing::All)
        .with_kind(UnitKind::Borer)
}

fn agent(pos: GridPos, initiative: u8) -> Unit {
    Unit::new(AGENT, Side::Squad, pos, 10, initiative).with_weapon(CARBINE)
}

/// A concrete wall across the room but for a gap at `gap`, and a Borer that has heard the
/// agent on the far side.
fn room(gap: u16) -> SimState {
    let mut map = TileGridBuilder::new(9, 16, 1);
    for x in 0..9 {
        for y in 0..16 {
            let kind = if x == 4 && y != gap {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            map.place(at(x, y), part(kind, Material::Concrete, 20));
        }
    }
    let mut battle = Battle::new(vec![borer(at(5, 2), 9), agent(at(1, 2), 1)]);
    battle.pressure = Some(crate::pressure::Conditions::default());
    battle.hear(&[Act {
        at: at(1, 2),
        noise: Noise::Gunfire,
        seen: Vec::new(),
    }]);
    SimState::mission(map.build(), 1, battle, 0)
}

fn turn(state: &mut SimState) -> Vec<Command> {
    let orders = plan_turn(state.grid(), state.battle().unwrap());
    for order in &orders {
        apply(state, &Order(*order)).unwrap();
    }
    orders
}

fn unit(state: &SimState, id: UnitId) -> &Unit {
    state.battle().unwrap().unit(id).unwrap()
}

#[test]
fn a_borer_bites_through_a_wall_when_the_door_is_far_and_uses_a_near_one() {
    let mut state = room(15);
    let wall = Command::AttackPart {
        unit: BORER,
        at: at(4, 2),
    };
    assert_eq!(turn(&mut state), [wall, wall, Command::EndTurn]);
    assert_eq!(
        state.grid().get(at(4, 2)).unwrap().kind,
        PartKind::Rubble,
        "a concrete wall costs it one turn"
    );
    assert_eq!(unit(&state, AGENT).hp(), 10);

    let mut state = room(3);
    let orders = turn(&mut state);
    assert!(matches!(orders[0], Command::Move { .. }), "{orders:?}");
    let bites = |c: &Command| matches!(c, Command::AttackPart { .. });
    assert!(!orders.iter().any(bites), "{orders:?}");
}

#[test]
fn every_bite_can_be_heard() {
    let mut state = room(15);
    for through in [false, true] {
        let bite = Order(Command::AttackPart {
            unit: BORER,
            at: at(4, 2),
        });
        let events = apply_with_events_decided(&mut state, &bite, true).unwrap();
        assert!(events.contains(&Event::Dug {
            at: at(4, 2),
            through
        }));
    }
}

#[test]
fn the_hide_turns_part_of_a_hit_until_the_borer_is_off_its_feet() {
    let mut map = TileGridBuilder::new(9, 5, 1);
    for x in 0..9 {
        for y in 0..5 {
            map.place(at(x, y), part(PartKind::Floor, Material::Metal, 9));
        }
    }
    let grid = map.build();
    let shoot = Order(Command::Shoot {
        unit: AGENT,
        target: BORER,
    });
    let cases = [
        (None, CARBINE.damage - HIDE),
        (Some(Status::KnockedDown), CARBINE.damage),
        (Some(Status::Prone), CARBINE.damage),
    ];
    for (fallen, damage) in cases {
        let mut battle = Battle::new(vec![borer(at(5, 2), 1), agent(at(1, 2), 9)]);
        if let Some(status) = fallen {
            battle.add_condition(BORER, status, 1).unwrap();
        }
        let mut state = SimState::mission(grid.clone(), 1, battle, 0);
        apply_with_events_decided(&mut state, &shoot, true).unwrap();
        assert_eq!(unit(&state, BORER).hp(), BORER_HP - damage, "{fallen:?}");
    }
    // A weak hit still counts for something.
    assert_eq!(borer(at(5, 2), 1).impact_damage(at(1, 2), 1), 1);
    assert_eq!(borer(at(5, 2), 1).impact_damage(at(1, 2), 0), 0);
}

#[test]
fn a_borer_walks_through_fire_unhurt() {
    let mut map = TileGridBuilder::new(7, 3, 1);
    for x in 0..7 {
        for y in 0..3 {
            let kind = if y == 1 {
                PartKind::Floor
            } else {
                PartKind::Wall
            };
            map.place(at(x, y), part(kind, Material::Metal, 20));
        }
    }
    let mut grid = map.build();
    grid.hit(at(3, 1), Element::Fire);
    let battle = Battle::new(vec![borer(at(5, 1), 9), agent(at(0, 1), 1)]);
    let mut state = SimState::mission(grid, 1, battle, 0);
    turn(&mut state);
    assert!(unit(&state, BORER).pos().x < 3, "it went through the fire");
    let b = state.battle().unwrap();
    assert!(!b.has_status(BORER, Status::Burning));
    assert_eq!(unit(&state, BORER).hp(), BORER_HP);
}

#[test]
fn a_borer_comes_down_through_the_floor_and_lands_on_its_back() {
    let up = |x, y| GridPos { x, y, z: 1 };
    let mut map = TileGridBuilder::new(9, 9, 2);
    for x in 0..9 {
        for y in 0..9 {
            let post = (x, y) == (0, 0);
            let kind = if post {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            map.place(at(x, y), part(kind, Material::Concrete, 20));
            map.place(up(x, y), part(PartKind::Floor, Material::Metal, 10));
        }
    }
    let here = up(4, 4);
    let battle = Battle::new(vec![borer(here, 9), agent(at(4, 6), 1)]);
    let mut state = SimState::mission(map.build(), 1, battle, 0);
    // Only a Borer can bite the floor it stands on.
    let bite = |unit, at| Order(Command::AttackPart { unit, at });
    let events = apply_with_events_decided(&mut state, &bite(BORER, here), true).unwrap();
    assert!(events.contains(&Event::Dug {
        at: here,
        through: true
    }));
    assert!(state.grid().get(here).is_none());
    let fallen = unit(&state, BORER);
    assert_eq!(fallen.pos(), at(4, 4));
    let b = state.battle().unwrap();
    assert!(b.has_status(BORER, Status::Prone));
    apply(&mut state, &Order(Command::EndTurn)).unwrap();
    let b = state.battle().unwrap();
    assert_eq!(b.active(), Some(AGENT));
    assert!(b.has_status(BORER, Status::Prone), "the squad can shoot it");
    assert!(apply(&mut state, &bite(AGENT, at(4, 6))).is_err());
}

#[test]
fn the_study_borer_comes_through_the_wall_and_replays() {
    let mut state = borer_study();
    let mut log = Vec::new();
    let mut bites = 0;
    let mut struck = false;
    for _ in 0..24 {
        let active = state.battle().unwrap().active();
        let orders = if active == Some(BORER) {
            plan_turn(state.grid(), state.battle().unwrap())
        } else {
            vec![Command::EndTurn]
        };
        for order in orders {
            bites += u32::from(matches!(order, Command::AttackPart { .. }));
            struck |= matches!(order, Command::Attack { .. });
            apply(&mut state, &Order(order)).unwrap();
            log.push(Order(order));
        }
        if struck {
            break;
        }
    }
    assert!(bites >= 2 && struck, "{bites} bites, struck: {struck}");
    assert_eq!(
        state_hash(&state),
        state_hash(&replay::replay(borer_study(), &log))
    );
}
