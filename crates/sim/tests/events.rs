//! The event list (ADR 0006, amended 2026-12-15): a command reports what it caused, as a value.
//! Events are not state: they are not stored on SimState and not in the state hash.

use sim::battle::{Battle, Command as BattleCommand, Side, Unit};
use sim::events::{Event, apply_with_events, apply_with_events_decided};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder};
use sim::replay::Command;
use sim::replay::SimState;
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn state(hp: u16) -> SimState {
    let mut b = TileGridBuilder::new(9, 9, 1);
    for y in 0..9 {
        for x in 0..9 {
            b.place(
                at(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 10,
                    hp: 5,
                    embedded: None,
                },
            );
        }
    }
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::with_facing(
            UnitId(2),
            Side::Enemy,
            at(5, 4),
            hp,
            1,
            sim::fog::Facing::East,
        ),
    ]);
    SimState::mission(b.build(), 7, battle, 0)
}

#[test]
fn a_move_reports_a_move_event() {
    let mut s = state(10);
    let events = apply_with_events(
        &mut s,
        &Command::Battle(BattleCommand::Move {
            unit: UnitId(1),
            to: at(4, 5),
        }),
    )
    .expect("the move is legal");
    assert_eq!(
        events,
        vec![Event::Moved {
            unit: UnitId(1),
            to: at(4, 5)
        }]
    );
}

#[test]
fn a_hit_that_does_not_kill_reports_a_hit_with_the_damage() {
    let mut s = state(10);
    let events = apply_with_events(
        &mut s,
        &Command::Battle(BattleCommand::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
    )
    .expect("the attack is legal");
    assert!(events.contains(&Event::Hit {
        attacker: UnitId(1),
        target: UnitId(2),
        damage: sim::battle::ATTACK_DAMAGE
    }));
    assert!(
        !events.iter().any(|e| matches!(e, Event::Killed { .. })),
        "a survivor is not a kill"
    );
}

#[test]
fn a_killing_hit_reports_a_kill() {
    let mut s = state(sim::battle::ATTACK_DAMAGE);
    let events = apply_with_events(
        &mut s,
        &Command::Battle(BattleCommand::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
    )
    .expect("the attack is legal");
    assert!(events.contains(&Event::Killed { unit: UnitId(2) }));
}

#[test]
fn a_refused_command_reports_nothing_and_changes_nothing() {
    // A refused command changes the battle not at all. The tick still advances, as replay
    // documents (so a log stays aligned with the ticks it was recorded at), so only the battle
    // is compared, not the whole state hash.
    let mut s = state(10);
    let view = |s: &SimState| {
        let b = s.battle().expect("a battle");
        b.unit_ids()
            .into_iter()
            .filter_map(|id| b.unit(id).map(|u| (id, u.pos(), u.hp())))
            .collect::<Vec<_>>()
    };
    let units_before = view(&s);
    let tick_before = s.tick();
    let result = apply_with_events(
        &mut s,
        &Command::Battle(BattleCommand::Move {
            unit: UnitId(1),
            to: at(0, 0),
        }),
    );
    assert!(result.is_err(), "a move far away is refused");
    assert_eq!(
        view(&s),
        units_before,
        "every unit is where and as healthy as before"
    );
    assert_eq!(
        s.tick(),
        tick_before + 1,
        "the tick advances, as replay documents"
    );
}

#[test]
fn events_are_not_in_the_state_hash() {
    // Two runs of the same commands, one reading the events and one not, reach the same hash.
    let cmd = Command::Battle(BattleCommand::Attack {
        unit: UnitId(1),
        target: UnitId(2),
    });
    let mut with_events = state(10);
    let _ = apply_with_events(&mut with_events, &cmd).expect("legal");
    let mut plain = state(10);
    sim::replay::apply(&mut plain, &cmd).expect("legal");
    assert_eq!(
        sim::replay::state_hash(&with_events),
        sim::replay::state_hash(&plain)
    );
}

#[test]
fn a_missed_attack_reports_a_miss_and_no_hit() {
    // A miss is reported from the decided roll, not inferred from hit points: a miss and a
    // zero-damage hit look the same on hit points, so the roll is passed in explicitly.
    let mut s = state(10);
    let events = apply_with_events_decided(
        &mut s,
        &Command::Battle(BattleCommand::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
        false,
    )
    .expect("legal");
    assert_eq!(
        events,
        vec![Event::Missed {
            attacker: UnitId(1),
            target: UnitId(2)
        }]
    );
    assert_eq!(
        s.battle().and_then(|b| b.unit(UnitId(2)).map(|u| u.hp())),
        Some(10),
        "a miss leaves the target's hit points alone"
    );
}

#[test]
fn a_landed_attack_reports_a_hit_not_a_miss() {
    let mut s = state(10);
    let events = apply_with_events_decided(
        &mut s,
        &Command::Battle(BattleCommand::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
        true,
    )
    .expect("legal");
    assert!(events.contains(&Event::Hit {
        attacker: UnitId(1),
        target: UnitId(2),
        damage: sim::battle::ATTACK_DAMAGE
    }));
    assert!(!events.iter().any(|e| matches!(e, Event::Missed { .. })));
}

// ADR 0023 phase 3c: a shot reports like an attack. A miss is a Missed event; a hit is a Hit
// with the weapon's damage; a killing shot is a Hit for the target's remaining hit points,
// which is the weapon's damage when the target had more than that.

fn shot_state(target_hp: u16, weapon: sim::ranged::Weapon) -> sim::replay::SimState {
    use sim::battle::{Battle, Side, Unit};
    use sim::grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder};
    use sim::turn::UnitId;
    let mut b = TileGridBuilder::new(12, 12, 1);
    for y in 0..12 {
        for x in 0..12 {
            b.place(
                GridPos { x, y, z: 0 },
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
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, GridPos { x: 2, y: 2, z: 0 }, 10, 9).with_weapon(weapon),
        Unit::new(
            UnitId(2),
            Side::Enemy,
            GridPos { x: 6, y: 2, z: 0 },
            target_hp,
            5,
        ),
    ]);
    sim::replay::SimState::mission(b.build(), 7, battle, 0)
}

fn shoot_cmd() -> sim::replay::Command {
    use sim::turn::UnitId;
    sim::replay::Command::Battle(sim::battle::Command::Shoot {
        unit: UnitId(1),
        target: UnitId(2),
    })
}

#[test]
fn a_missed_shot_reports_a_miss() {
    use sim::ranged::CARBINE;
    let mut s = shot_state(10, CARBINE);
    let events = sim::events::apply_with_events_decided(&mut s, &shoot_cmd(), false).unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, sim::events::Event::Missed { .. })),
        "{events:?}"
    );
}

#[test]
fn a_hit_shot_reports_the_weapons_damage() {
    use sim::ranged::CARBINE;
    let mut s = shot_state(10, CARBINE);
    let events = sim::events::apply_with_events_decided(&mut s, &shoot_cmd(), true).unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, sim::events::Event::Hit { damage: 4, .. })),
        "{events:?}"
    );
}

#[test]
fn a_killing_shot_reports_the_targets_remaining_hp_not_a_melee_constant() {
    // A 2-hp enemy dies to the carbine's 4 damage. The Hit must report the 2 it had left, not
    // the 4 a melee constant would give: the log should say what the target actually lost.
    use sim::ranged::CARBINE;
    let mut s = shot_state(2, CARBINE);
    let events = sim::events::apply_with_events_decided(&mut s, &shoot_cmd(), true).unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, sim::events::Event::Hit { damage: 2, .. })),
        "{events:?}"
    );
}

#[test]
fn a_killing_melee_hit_reports_the_targets_remaining_hp_not_the_melee_constant() {
    // A 2 hp enemy dies to a melee hit of 4. The Hit reports the 2 it had left, as a killing
    // shot does: the log says what the target actually lost.
    let mut s = state(2);
    let events = apply_with_events(
        &mut s,
        &Command::Battle(BattleCommand::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
    )
    .expect("the attack is legal");
    assert!(
        events.contains(&Event::Hit {
            attacker: UnitId(1),
            target: UnitId(2),
            damage: 2
        }),
        "{events:?}"
    );
}
