use sim::{
    battle::{Command, Footprint, Outcome, UnitKind, VATBORN_VALUE, vatborn_study},
    enemy_ai::plan_turn,
    prototype_map::BIOTECH_HOUSE,
    replay::{Command::Battle, apply, replay, state_hash},
    turn::UnitId,
};

#[test]
fn vatborn_approaches_strikes_and_costs_amarant_one_body() {
    let start = vatborn_study();
    let mut state = start.clone();
    let id = UnitId(10);
    let first = UnitId(1);
    let b = state.battle().unwrap();
    let graft = b.unit(id).unwrap();
    assert_eq!(graft.kind(), UnitKind::Vatborn);
    assert_eq!(graft.footprint(), Footprint::Single);
    assert!(!graft.plated_from(b.unit(first).unwrap().pos()));
    let mut log = vec![Battle(Command::EndTurn); 2];
    for c in &log {
        apply(&mut state, c).unwrap();
    }
    let orders = plan_turn(state.grid(), state.battle().unwrap());
    assert!(orders.iter().any(|c| matches!(c, Command::Move { .. })));
    assert!(orders.iter().any(|c| matches!(c, Command::Attack { .. })));
    for c in orders {
        apply(&mut state, &Battle(c)).unwrap();
        log.push(Battle(c));
    }
    assert!(state.collateral().is_empty());
    for _ in 0..2 {
        let c = Battle(Command::Shoot {
            unit: first,
            target: id,
        });
        apply(&mut state, &c).unwrap();
        log.push(c);
    }
    assert_eq!(state.battle().unwrap().outcome(), Some(Outcome::SquadWon));
    assert_eq!(state.collateral()[&BIOTECH_HOUSE], VATBORN_VALUE);
    assert_eq!(state_hash(&state), state_hash(&replay(start, &log)));
}

#[test]
fn stepping_back_forces_a_visible_windup_before_a_two_tile_haymaker() {
    let start = vatborn_study();
    let mut s = start.clone();
    let at = |x| sim::grid::GridPos { x, y: 5, z: 0 };
    let first = UnitId(1);
    let brute = UnitId(10);
    let mut log = vec![];
    let mut issue = |state: &mut sim::replay::SimState, c| {
        apply(state, &Battle(c)).unwrap();
        log.push(Battle(c));
    };
    issue(
        &mut s,
        Command::Move {
            unit: first,
            to: at(3),
        },
    );
    for _ in 0..2 {
        issue(&mut s, Command::EndTurn);
    }
    for command in plan_turn(s.grid(), s.battle().unwrap()) {
        issue(&mut s, command);
    }
    let b = s.battle().unwrap();
    assert_eq!(b.active(), Some(first));
    assert_eq!(b.unit(brute).unwrap().haymaker_target(), Some(at(3)));
    assert_eq!(b.unit(first).unwrap().hp(), 10);
    for _ in 0..2 {
        issue(&mut s, Command::EndTurn);
    }
    let orders = plan_turn(s.grid(), s.battle().unwrap());
    assert_eq!(
        orders,
        vec![
            Command::Attack {
                unit: brute,
                target: first
            },
            Command::EndTurn
        ]
    );
    for c in orders {
        issue(&mut s, c);
    }
    let b = s.battle().unwrap();
    assert_eq!(b.unit(first).unwrap().pos(), at(1));
    assert_eq!(b.unit(first).unwrap().hp(), 6);
    assert_eq!(state_hash(&s), state_hash(&replay(start, &log)));
}
