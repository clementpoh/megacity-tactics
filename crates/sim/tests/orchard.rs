//! Orchard Row uses the ordinary movement, fog and interaction rules.
use sim::{
    battle::{Command, Side},
    civilians::CivilianId,
    fog::{sees, squad_view},
    grid::{Fixture, GridPos},
    orchard::{EXITS, LIFT, STAIRS, VENT, mission},
    path::{find_path, stairs_link},
    replay::{self, SimState},
    turn::UnitId,
};

fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

#[test]
fn both_stairs_reach_the_service_exit_on_dry_ground_without_the_lift() {
    let state = mission();
    let grid = state.grid();
    let b = state.battle().unwrap();
    assert_eq!(b.living(Side::Squad), 6);
    assert_eq!(b.crowd().present().len(), 9);
    assert_eq!(b.objective().markers(b), grid.exits());
    assert_eq!(grid.exits(), EXITS);
    assert_eq!(grid.fixture(VENT), Some(Fixture::Vent));
    assert_eq!(grid.fixture(LIFT), Some(Fixture::Lift));
    let mut links = Vec::new();
    for (p, _) in grid.iter().filter(|(p, _)| p.z == 0) {
        if stairs_link(grid, p, GridPos { z: 1, ..p }) {
            links.push(p);
        }
    }
    assert_eq!(links, STAIRS);
    for stair in STAIRS {
        let closed = |p: GridPos| {
            grid.permanent_pool(p)
                || GridPos { z: 1, ..p } == LIFT
                || (STAIRS.contains(&p) && p != stair)
        };
        for exit in &EXITS[..2] {
            let path = find_path(grid, *exit, EXITS[2], closed).unwrap();
            assert!(path.steps.contains(&stair));
        }
    }
    for c in b.crowd().present() {
        assert!(
            EXITS[..2]
                .iter()
                .all(|exit| find_path(grid, c.pos(), *exit, |p| p.z != 1).is_some())
        );
    }
}

fn send(s: &mut SimState, c: Command) {
    let result = replay::apply(s, &replay::Command::Battle(c));
    assert!(result.is_ok(), "{c:?} failed with {result:?}");
}

fn next_round(s: &mut SimState) {
    let round = s.battle().map(sim::battle::Battle::round_number);
    for _ in 0..12 {
        send(s, Command::EndTurn);
        if s.battle().map(sim::battle::Battle::round_number) != round {
            return;
        }
    }
    assert_ne!(s.battle().map(sim::battle::Battle::round_number), round);
}

#[test]
fn steam_delays_the_sighting_and_can_be_renewed_after_riding_the_lift() {
    let mut s = mission();
    let b = s.battle().unwrap();
    let queue = b.crowd().get(CivilianId(1)).unwrap().pos();
    let silt = b.unit(UnitId(13)).unwrap().pos();
    assert_eq!(b.crowd().witnesses().count(), 0);
    assert!(!squad_view(s.grid(), b).contains(&silt));
    assert!(!sees(s.grid(), queue, silt));
    let unit = UnitId(1);
    for to in [at(5, 3, 1), at(6, 4, 1), at(7, 5, 1)] {
        send(&mut s, Command::Move { unit, to });
    }
    next_round(&mut s);
    send(&mut s, Command::Interact { unit, at: LIFT });
    assert_eq!(
        s.battle().unwrap().unit(unit).unwrap().pos(),
        GridPos { z: 0, ..LIFT }
    );
    send(
        &mut s,
        Command::Move {
            unit,
            to: at(9, 6, 0),
        },
    );
    next_round(&mut s);
    assert!(sees(s.grid(), queue, silt));
    assert!(
        s.battle()
            .unwrap()
            .crowd()
            .witnesses()
            .any(|c| c.id() == CivilianId(1))
    );
    for to in [at(10, 7, 0), at(11, 8, 0), at(11, 9, 0)] {
        send(&mut s, Command::Move { unit, to });
    }
    send(&mut s, Command::Interact { unit, at: VENT });
    assert!(!sees(s.grid(), queue, silt));
}

#[test]
fn clearing_the_queue_before_the_steam_lifts_prevents_a_turn() {
    let mut s = mission();
    let unit = UnitId(1);
    let civilian = CivilianId(1);
    for x in 5..=7 {
        send(
            &mut s,
            Command::Move {
                unit,
                to: at(x, 3, 1),
            },
        );
    }
    send(&mut s, Command::Evacuate { unit, civilian });
    for _ in 0..3 {
        next_round(&mut s);
    }
    let b = s.battle().unwrap();
    assert!(
        !b.crowd().witnesses().any(|c| c.id() == civilian),
        "{:?}",
        b.crowd().get(civilian)
    );
    assert_eq!(b.living(Side::Enemy), 1);
}
