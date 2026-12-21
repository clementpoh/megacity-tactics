//! Pump Street duels, using the real utility spine and its two property owners.
use sim::battle::{Battle, Command, CoverImpact, Outcome, Side, Unit};
use sim::events::{Event, apply_with_events, apply_with_events_decided};
use sim::grid::{EmbeddedSystem, GridPos, PartKind, Surface};
use sim::prototype_map::{
    CONDUIT_AT, DISTRICT_OWNER, WATER_MAIN_AT, WATER_MONOPOLY, prototype_map, pump_street_gap,
};
use sim::ranged::{CARBINE, ShotPreview, shot_preview};
use sim::replay::{Command as ReplayCommand, Rng, SimState, replay, state_hash};
use sim::results::{MissionContext, Stance, mission_report};
use sim::turn::UnitId;

const SHOOTER: UnitId = UnitId(1);
const SILT: UnitId = UnitId(13);
const SHOT: ReplayCommand = ReplayCommand::Battle(Command::Shoot {
    unit: SHOOTER,
    target: SILT,
});

fn duel(from_x: u16, target_x: u16) -> SimState {
    let street = |x: u16| GridPos {
        x,
        y: (11 + x) - target_x,
        z: 0,
    };
    let battle = Battle::new(vec![
        Unit::new(SHOOTER, Side::Squad, street(from_x), 10, 9).with_weapon(CARBINE),
        sim::silt::silt(SILT, street(target_x), 1),
    ]);
    SimState::mission(pump_street_gap(target_x), 3, battle, 0)
}

fn preview(state: &SimState) -> Option<ShotPreview> {
    let b = state.battle()?;
    shot_preview(state.grid(), b.unit(SHOOTER)?, b.unit(SILT)?)
}

#[test]
fn seeded_misses_burst_the_main_and_replay_both_owners_in_the_debrief() {
    // The main is just off the sight line. Seed 3 rolls 53, 61, then 29.
    let start = duel(7, 12);
    let mut s = start.clone();
    let street = GridPos {
        y: 12,
        ..WATER_MAIN_AT
    };
    let mut rng = Rng::new(3);
    for remaining in [4, 0] {
        assert_eq!(
            preview(&s),
            Some(ShotPreview {
                damage: CARBINE.damage,
                chance: 35,
                ap_units: 8,
                cover: Some(WATER_MAIN_AT)
            })
        );
        assert_eq!(s.grid().surface(street), None);
        assert!(s.collateral().is_empty());
        let events = apply_with_events(&mut s, &SHOT).unwrap();
        rng.next_u64();
        assert_eq!(s.rng_position(), rng.position());
        assert_eq!(
            events,
            [
                Event::Missed {
                    attacker: SHOOTER,
                    target: SILT
                },
                Event::HitCover(CoverImpact {
                    at: WATER_MAIN_AT,
                    kind: PartKind::Wall,
                    damage: 4,
                    destroyed: remaining == 0,
                    released: (remaining == 0).then_some(EmbeddedSystem::WaterMain),
                }),
            ]
        );
        assert_eq!(s.grid().get(WATER_MAIN_AT).unwrap().hp, remaining);
        assert_eq!(
            s.battle().unwrap().unit(SILT).unwrap().hp(),
            sim::silt::SILT_HP
        );
    }
    assert_eq!(s.grid().surface(street), Some(Surface::Water));
    // The burst, plus one round of gunfire (ADR 0023, section 6).
    assert_eq!(
        s.event_scrutiny(),
        sim::scrutiny::BURST + sim::scrutiny::GUNFIRE_ROUND
    );
    assert_eq!(s.grid().get(WATER_MAIN_AT).unwrap().kind, PartKind::Rubble);
    assert_eq!(preview(&s).unwrap().chance, 55);

    let end = ReplayCommand::Battle(Command::EndTurn);
    let log = [SHOT, SHOT, end.clone(), end, SHOT];
    for command in &log[2..] {
        apply_with_events(&mut s, command).unwrap();
    }
    let context = MissionContext {
        district_owner: DISTRICT_OWNER,
        stance: Stance::Uninvited,
    };
    let report = mission_report(&s, context);
    assert_eq!(report.outcome, Some(Outcome::SquadWon));
    assert_eq!(
        report.collateral,
        [(DISTRICT_OWNER, 50), (WATER_MONOPOLY, 200)].into()
    );
    let replayed = replay(start, &log);
    assert_eq!(state_hash(&replayed), state_hash(&s));
    assert_eq!(mission_report(&replayed, context), report);
}

#[test]
fn rubble_absorbs_a_miss_without_releasing_or_charging_again() {
    let end = ReplayCommand::Battle(Command::EndTurn);
    let mut s = replay(duel(7, 12), &[SHOT, SHOT, end.clone(), end]);
    assert_eq!(preview(&s).unwrap().cover, Some(WATER_MAIN_AT));
    let before = s.clone();
    let events = apply_with_events_decided(&mut s, &SHOT, false).unwrap();
    assert!(matches!(
        events.as_slice(),
        [
            Event::Missed { .. },
            Event::HitCover(CoverImpact {
                at: WATER_MAIN_AT,
                kind: PartKind::Rubble,
                damage: 0,
                destroyed: false,
                released: None,
            })
        ]
    ));
    assert_eq!(s.collateral(), before.collateral());
    // The rubble adds no burst; only the new round's gunfire counts.
    assert_eq!(
        s.event_scrutiny(),
        before.event_scrutiny() + sim::scrutiny::GUNFIRE_ROUND
    );
    assert_eq!(
        s.grid().get(WATER_MAIN_AT),
        before.grid().get(WATER_MAIN_AT)
    );
}

#[test]
fn a_miss_that_breaks_the_conduit_reports_the_secondary_death() {
    let mut s = duel(16, 11);
    assert_eq!(preview(&s).unwrap().cover, Some(CONDUIT_AT));
    apply_with_events(&mut s, &SHOT).unwrap();
    let events = apply_with_events(&mut s, &SHOT).unwrap();
    assert!(
        matches!(
            events.as_slice(),
            [
                Event::Missed { target: SILT, .. },
                Event::HitCover(CoverImpact {
                    released: Some(EmbeddedSystem::PowerConduit),
                    ..
                }),
                Event::Killed { unit: SILT }
            ]
        ),
        "{events:?}"
    );
}

#[test]
fn a_direct_hit_leaves_cover_intact() {
    let mut s = duel(7, 12);
    let events = apply_with_events_decided(&mut s, &SHOT, true).unwrap();
    assert!(matches!(
        events.as_slice(),
        [Event::Hit { .. }, Event::Killed { .. }]
    ));
    assert_eq!(
        s.grid().get(WATER_MAIN_AT),
        prototype_map().get(WATER_MAIN_AT)
    );
}
