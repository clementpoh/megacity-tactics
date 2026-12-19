#![allow(clippy::expect_used)]
use sim::{
    battle::{Battle, BattleError, Command, Side, Unit},
    grid::{Cloud, FactionId, Fixture, GridPos, STEAM_ROUNDS},
    replay::{Command as Order, SimState, StepError, apply},
    sites::Building,
    turn::UnitId,
};
fn cell(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
const LEAD: UnitId = UnitId(1);
fn scenario(pos: GridPos, other: GridPos) -> SimState {
    let site = Building::Senate.locations().next().expect("senate");
    let grid = site.mission(FactionId(1), 0, 42).grid().clone();
    let battle = Battle::new(vec![
        Unit::new(LEAD, Side::Squad, pos, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, other, 8, 1),
    ]);
    SimState::mission(grid, 42, battle, 0)
}
fn use_at(s: &mut SimState, at: GridPos) -> Result<(), StepError> {
    apply(s, &Order::Battle(Command::Interact { unit: LEAD, at }))
}
fn ap(s: &SimState) -> u16 {
    s.battle().expect("battle").ap_units(LEAD)
}
#[test]
fn shutter_or_console_opens_same_passage_without_collateral() {
    let door = cell(17, 4);
    for (start, at) in [(cell(17, 3), door), (cell(4, 3), cell(4, 2))] {
        let mut state = scenario(start, cell(21, 10));
        let before = ap(&state);
        assert!(!sim::path::is_standable(state.grid(), door));
        assert_eq!(use_at(&mut state, at), Ok(()));
        assert!(sim::path::is_standable(state.grid(), door));
        assert!(state.collateral().is_empty());
        assert_eq!(
            use_at(&mut state, at),
            Err(StepError::Battle(BattleError::Unavailable))
        );
        assert_eq!(ap(&state), before - sim::ap::UNITS_PER_AP);
    }
}
#[test]
fn lift_checks_both_ends_and_charges_only_for_success() {
    let low = cell(13, 4);
    let high = GridPos { z: 1, ..low };
    for blocker in [low, high] {
        let mut s = scenario(cell(13, 3), blocker);
        let before = ap(&s);
        assert_eq!(
            use_at(&mut s, low),
            Err(StepError::Battle(BattleError::Occupied))
        );
        assert_eq!(ap(&s), before);
    }
    let mut s = scenario(low, cell(21, 10));
    for p in [low, high, low, high] {
        assert_eq!(use_at(&mut s, p), Ok(()));
        assert_ne!(
            s.battle()
                .expect("mission")
                .unit(LEAD)
                .expect("lead")
                .pos()
                .z,
            p.z
        );
    }
    assert_eq!(
        use_at(&mut s, low),
        Err(StepError::Battle(BattleError::NotEnoughAp))
    );
}
#[test]
fn vent_uses_normal_steam_sight_and_expiry_and_breaks_with_its_prop() {
    let mut s = scenario(cell(9, 3), cell(21, 10));
    let vent = cell(9, 4);
    assert_eq!(
        use_at(&mut s, cell(4, 2)),
        Err(StepError::Battle(BattleError::OutOfRange))
    );
    assert_eq!(s.grid().fixture(vent), Some(Fixture::Vent));
    assert_eq!(use_at(&mut s, vent), Ok(()));
    for x in 8..=10 {
        assert_eq!(
            s.grid().cloud(cell(x, 3)),
            Some(Cloud::Steam {
                rounds: STEAM_ROUNDS
            })
        );
    }
    assert!(!sim::los::has_line_of_sight(
        s.grid(),
        cell(7, 3),
        cell(11, 3)
    ));
    for _ in 0..2 * STEAM_ROUNDS {
        assert_eq!(apply(&mut s, &Order::Battle(Command::EndTurn)), Ok(()));
    }
    assert!(sim::los::has_line_of_sight(
        s.grid(),
        cell(7, 3),
        cell(11, 3)
    ));
    assert_eq!(
        apply(
            &mut s,
            &Order::Damage {
                at: vent,
                amount: u16::MAX
            }
        ),
        Ok(())
    );
    assert_eq!(
        use_at(&mut s, vent),
        Err(StepError::Battle(BattleError::Unavailable))
    );
}
