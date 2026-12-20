//! ADR 0023, section 6: a round in which any shot is fired adds `GUNFIRE_ROUND` to the
//! mission's scrutiny, once per round however many shots. Melee is quiet and adds nothing,
//! and a refused shot was never fired.

use sim::battle::{Battle, Command, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::ranged::CARBINE;
use sim::replay::{Command as ReplayCommand, SimState, apply_with_roll};
use sim::scrutiny::GUNFIRE_ROUND;
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn open(w: u16, h: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(
                at(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 1,
                    embedded: None,
                },
            );
        }
    }
    b.build()
}

/// A squad shooter (acts first) and an enemy, both armed.
fn duel(from: GridPos, to: GridPos) -> SimState {
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, from, 10, 9).with_weapon(CARBINE),
        Unit::new(UnitId(2), Side::Enemy, to, 30, 1).with_weapon(CARBINE),
    ]);
    SimState::mission(open(20, 20), 7, battle, 0)
}

fn send(state: &mut SimState, command: Command, roll: Option<bool>) -> bool {
    apply_with_roll(state, &ReplayCommand::Battle(command), roll).is_ok()
}

fn shot(unit: u16, target: u16) -> Command {
    Command::Shoot {
        unit: UnitId(unit),
        target: UnitId(target),
    }
}

#[test]
fn many_shots_in_one_round_count_once() {
    let mut s = duel(at(5, 5), at(10, 5));
    assert_eq!(s.event_scrutiny(), 0);
    assert_eq!(s.shot_scrutiny(), GUNFIRE_ROUND);
    assert!(send(&mut s, shot(1, 2), Some(false)));
    assert_eq!(s.shot_scrutiny(), 0);
    assert_eq!(
        s.event_scrutiny(),
        GUNFIRE_ROUND,
        "the first shot counts at once"
    );
    assert!(send(&mut s, shot(1, 2), Some(false)));
    assert!(send(&mut s, Command::EndTurn, None));
    // The enemy fires back in the same round: still the same round of gunfire.
    assert!(send(&mut s, shot(2, 1), Some(false)));
    assert_eq!(s.event_scrutiny(), GUNFIRE_ROUND);
}

#[test]
fn each_round_with_gunfire_counts_again() {
    let mut s = duel(at(5, 5), at(10, 5));
    assert!(send(&mut s, shot(1, 2), Some(false)));
    assert!(send(&mut s, Command::EndTurn, None));
    assert!(send(&mut s, Command::EndTurn, None));
    assert_eq!(s.battle().unwrap().round_number(), 2);
    assert_eq!(s.shot_scrutiny(), GUNFIRE_ROUND);
    assert_eq!(
        s.event_scrutiny(),
        GUNFIRE_ROUND,
        "a quiet round adds nothing"
    );
    assert!(send(&mut s, shot(1, 2), Some(false)));
    assert_eq!(s.event_scrutiny(), 2 * GUNFIRE_ROUND);
}

#[test]
fn melee_and_refused_shots_are_quiet() {
    let mut s = duel(at(5, 5), at(6, 5));
    assert!(send(
        &mut s,
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
        Some(false),
    ));
    assert_eq!(s.event_scrutiny(), 0, "melee is quiet");
    let mut far = duel(at(0, 0), at(19, 19));
    assert!(!send(&mut far, shot(1, 2), None), "out of range");
    assert_eq!(far.event_scrutiny(), 0, "a refused shot was never fired");
}
