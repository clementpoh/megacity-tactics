//! Phase three. All rolls and interrupts run through the recorded command path.
use sim::{
    battle::{Battle, Command, Side, Unit},
    events::{Event, apply_with_events, apply_with_events_decided},
    fog::Facing,
    grid::GridPos,
    prototype_map::prototype_map,
    ranged::{CARBINE, ShotMode, shot_details},
    replay::{Command as Order, Rng, SimState, replay, state_hash},
    scrutiny::GUNFIRE_ROUND,
    turn::UnitId,
};

const A: UnitId = UnitId(1);
const B: UnitId = UnitId(2);
const E: UnitId = UnitId(9);
const WATCH: Order = Order::Battle(Command::Watch { unit: A });
const END: Order = Order::Battle(Command::EndTurn);
fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
fn step(x: u16, y: u16) -> Order {
    Order::Battle(Command::Move {
        unit: E,
        to: at(x, y),
    })
}

fn scene(facing: Facing, extra: bool, hp: u16, seed: u64) -> SimState {
    let mut units = vec![
        Unit::with_facing(A, Side::Squad, at(1, 5), 10, 10, facing).with_weapon(CARBINE),
        Unit::new(E, Side::Enemy, at(6, 5), hp, 5),
        Unit::new(UnitId(10), Side::Enemy, at(8, 8), 8, 4),
    ];
    if extra {
        units.push(
            Unit::with_facing(B, Side::Squad, at(1, 4), 10, 9, Facing::East).with_weapon(CARBINE),
        );
    }
    SimState::mission(prototype_map(), seed, Battle::new(units), 0)
}

#[test]
fn mode_previews_match_exact_spend_roll_and_replay() {
    for (mode, chance, cost) in [
        (ShotMode::Quick, 55, 6),
        (ShotMode::Standard, 75, 8),
        (ShotMode::Aimed, 90, 12),
    ] {
        for (seed, roll) in [(3, 53), (4, 78)] {
            let start = scene(Facing::East, false, 12, seed);
            let b = start.battle().unwrap();
            let (preview, parts) =
                shot_details(start.grid(), b.unit(A).unwrap(), b.unit(E).unwrap(), mode).unwrap();
            assert_eq!(
                (preview.chance, parts.accuracy, preview.ap_units),
                (chance, chance, cost)
            );
            let mut s = start.clone();
            let order = Order::Battle(mode.command(A, E));
            let events = apply_with_events(&mut s, &order).unwrap();
            assert_eq!(matches!(events[0], Event::Hit { .. }), roll < chance);
            assert_eq!(s.battle().unwrap().ap_units(A), 16 - cost);
            assert_eq!(s.event_scrutiny(), GUNFIRE_ROUND);
            let mut rng = Rng::new(seed);
            assert_eq!(rng.next_u64() % 100, u64::from(roll));
            if roll >= chance {
                rng.next_u64();
            }
            assert_eq!(s.rng_position(), rng.position());
            assert_eq!(state_hash(&s), state_hash(&replay(start, &[order])));
        }
    }
}

#[test]
fn watch_prepays_once_and_fires_on_the_first_enemy_step_only() {
    let start = scene(Facing::East, true, 12, 3);
    let mut s = start.clone();
    let ally = Order::Battle(Command::Move {
        unit: B,
        to: at(2, 4),
    });
    let log = [WATCH, ally, END, step(5, 5), step(4, 5)];
    for c in &log[..3] {
        apply_with_events(&mut s, c).unwrap();
    }
    let b = s.battle().unwrap();
    assert_eq!(b.active(), Some(E));
    assert!(b.unit(A).unwrap().watching());
    assert_eq!(b.ap_units(A), 8);
    assert_eq!(s.event_scrutiny(), 0);
    assert_eq!(s.rng_position(), 3);
    assert!(apply_with_events(&mut s.clone(), &step(1, 1)).is_err());
    let events = apply_with_events(&mut s, &log[3]).unwrap();
    assert_eq!(
        events,
        vec![
            Event::Moved {
                unit: E,
                to: at(5, 5)
            },
            Event::Reaction {
                unit: A,
                target: E,
                at: at(5, 5),
                chance: 60
            },
            Event::Hit {
                attacker: A,
                target: E,
                damage: 4
            }
        ]
    );
    let b = s.battle().unwrap();
    assert!(!b.unit(A).unwrap().watching());
    assert_eq!(b.ap_units(A), 8);
    assert_eq!(b.ap_units(E), 12);
    assert_eq!(s.event_scrutiny(), GUNFIRE_ROUND);
    let mut rng = Rng::new(3);
    rng.next_u64();
    assert_eq!(apply_with_events(&mut s, &log[4]).unwrap().len(), 1);
    assert_eq!(s.rng_position(), rng.position());
    assert_eq!(state_hash(&s), state_hash(&replay(start, &log)));
}

#[test]
fn multiple_watchers_resolve_in_initiative_order_and_stop_on_death() {
    for hp in [4, 8, 12] {
        let mut s = scene(Facing::East, true, hp, 3);
        apply_with_events(&mut s, &WATCH).unwrap();
        apply_with_events(&mut s, &Order::Battle(Command::Watch { unit: B })).unwrap();
        let events = apply_with_events_decided(&mut s, &step(5, 5), true).unwrap();
        let watchers: Vec<_> = events
            .iter()
            .filter_map(|e| {
                if let Event::Reaction { unit, .. } = e {
                    Some(*unit)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(watchers, if hp == 4 { vec![A] } else { vec![A, B] });
        let b = s.battle().unwrap();
        assert_eq!(b.unit(B).unwrap().watching(), hp == 4);
        assert_eq!(s.event_scrutiny(), GUNFIRE_ROUND);
        if hp <= 8 {
            assert!(b.unit(E).is_none());
            assert_eq!(b.active(), Some(UnitId(10)));
            assert_eq!(b.ap(UnitId(10)), 4);
        } else {
            assert_eq!(b.active(), Some(E));
            assert_eq!(b.unit(E).unwrap().hp(), 4);
        }
    }
}

#[test]
fn unused_watch_expires_without_refund_and_a_knockdown_cancels_it() {
    let mut s = scene(Facing::West, false, 8, 3);
    // Spend half a point first so the AP cap cannot hide a refund.
    apply_with_events(
        &mut s,
        &Order::Battle(Command::Turn {
            unit: A,
            facing: Facing::West,
        }),
    )
    .unwrap();
    apply_with_events(&mut s, &WATCH).unwrap();
    assert_eq!(apply_with_events(&mut s, &step(5, 5)).unwrap().len(), 1);
    assert!(s.battle().unwrap().unit(A).unwrap().watching());
    for _ in 0..2 {
        apply_with_events(&mut s, &END).unwrap();
    }
    let b = s.battle().unwrap();
    assert_eq!(b.active(), Some(A));
    assert_eq!(b.ap_units(A), 16 - 2 - 8 + 16);
    assert!(!b.unit(A).unwrap().watching());
    assert_eq!(s.rng_position(), 3);
    let mut s = scene(Facing::East, false, 8, 3);
    apply_with_events(&mut s, &WATCH).unwrap();
    apply_with_events(&mut s, &Order::Battle(Command::KnockDown { unit: A })).unwrap();
    assert!(!s.battle().unwrap().unit(A).unwrap().watching());
    assert_eq!(apply_with_events(&mut s, &step(5, 5)).unwrap().len(), 1);
}

#[test]
fn refused_modes_and_watch_preserve_budget_turn_and_rolls() {
    let mut s = scene(Facing::East, false, 12, 3);
    let quick = Order::Battle(ShotMode::Quick.command(A, E));
    apply_with_events(&mut s, &quick).unwrap();
    apply_with_events(&mut s, &quick).unwrap();
    let rng = s.rng_position();
    for order in [
        WATCH,
        quick,
        Order::Battle(ShotMode::Standard.command(A, E)),
        Order::Battle(ShotMode::Aimed.command(A, E)),
    ] {
        assert!(apply_with_events(&mut s, &order).is_err());
        assert_eq!(s.battle().unwrap().active(), Some(A));
        assert_eq!(s.battle().unwrap().ap_units(A), 4);
        assert_eq!(s.rng_position(), rng);
    }
}

#[test]
fn blocked_or_distant_steps_keep_watch_and_draw_nothing() {
    for (origin, destination) in [(at(11, 12), at(10, 12)), (at(16, 5), at(15, 5))] {
        let mut s = SimState::mission(
            prototype_map(),
            3,
            Battle::new(vec![
                Unit::new(A, Side::Squad, at(6, 7), 10, 10).with_weapon(CARBINE),
                Unit::new(E, Side::Enemy, origin, 12, 5),
            ]),
            0,
        );
        apply_with_events(&mut s, &WATCH).unwrap();
        let events = apply_with_events(
            &mut s,
            &Order::Battle(Command::Move {
                unit: E,
                to: destination,
            }),
        )
        .unwrap();
        assert_eq!(
            events,
            [Event::Moved {
                unit: E,
                to: destination
            }]
        );
        assert!(s.battle().unwrap().unit(A).unwrap().watching());
        assert_eq!(s.rng_position(), 3);
    }
}

#[test]
fn watch_miss_uses_the_post_step_stray_path_and_replays() {
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    // Seed 4 draws 78, then direction zero (east). The bystander is just beyond
    // the destination. The original position is on another row.
    let start = SimState::mission(
        prototype_map(),
        4,
        Battle::with_civilians(
            vec![
                Unit::new(A, Side::Squad, at(1, 5), 10, 10).with_weapon(CARBINE),
                Unit::new(E, Side::Enemy, at(5, 4), 12, 5),
            ],
            vec![Civilian::new(CivilianId(1), at(6, 5), Affiliation::Public)],
        ),
        0,
    );
    let mut s = start.clone();
    apply_with_events(&mut s, &WATCH).unwrap();
    let events = apply_with_events(&mut s, &step(5, 5)).unwrap();
    assert_eq!(events.last(), Some(&Event::StrayCivilian { at: at(6, 5) }));
    assert_eq!(s.event_scrutiny(), GUNFIRE_ROUND + sim::scrutiny::INJURY);
    assert_eq!(s.battle().unwrap().unit(E).unwrap().hp(), 12);
    assert_eq!(
        state_hash(&s),
        state_hash(&replay(start, &[WATCH, step(5, 5)]))
    );
}
