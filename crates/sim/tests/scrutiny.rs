//! Mission scrutiny (ADR 0012, prototype scope): bursts and rounds of fire raise it
//! through the replay layer, and the report adds the mission's length and the band.

use sim::battle::{Battle, Command as BattleCommand, Side, Unit};
use sim::grid::{
    Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, TileGridBuilder,
};
use sim::replay::{Command, SimState, replay};
use sim::results::{MissionContext, Stance, mission_report};
use sim::scrutiny::{BURST, Band, FIRE_ROUND, GRACE_ROUNDS};
use sim::turn::UnitId;

const SQUAD: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// A 3-row strip of `material` floor with a one-hit gas wall at (2, 1), the squad next
/// to it and an enemy far off.
fn state(material: Material) -> SimState {
    let mut b = TileGridBuilder::new(8, 3, 1);
    for y in 0..3 {
        for x in 0..8 {
            b.place(
                at(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material,
                    owner: None,
                    value: 0,
                    hp: 50,
                    embedded: None,
                },
            );
        }
    }
    b.place(
        at(2, 1),
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: None,
            value: 0,
            hp: 1,
            embedded: Some(Embedded {
                system: EmbeddedSystem::GasLine,
                owner: Some(FactionId(3)),
                value: 10,
            }),
        },
    );

    SimState::mission(
        b.build(),
        7,
        Battle::new(vec![
            Unit::new(SQUAD, Side::Squad, at(1, 1), 10, 9),
            Unit::new(ENEMY, Side::Enemy, at(7, 0), 10, 1),
        ]),
        0,
    )
}

fn cut_gas() -> Command {
    Command::Battle(BattleCommand::AttackPart {
        unit: SQUAD,
        at: at(2, 1),
    })
}

fn round() -> [Command; 2] {
    [
        Command::Battle(BattleCommand::EndTurn),
        Command::Battle(BattleCommand::EndTurn),
    ]
}

#[test]
fn a_burst_system_draws_scrutiny() {
    let s = replay(state(Material::Concrete), &[cut_gas()]);
    assert_eq!(s.event_scrutiny(), BURST);
}

#[test]
fn each_round_ending_with_fire_adds_one_however_many_cells_burn() {
    let mut log = vec![cut_gas()];
    log.extend(round());
    let s = replay(state(Material::Wood), &log);
    assert_eq!(s.event_scrutiny(), BURST + FIRE_ROUND);
    log.extend(round());
    let s = replay(state(Material::Wood), &log);
    assert_eq!(s.event_scrutiny(), BURST + 2 * FIRE_ROUND);
}

#[test]
fn rounds_without_fire_or_bursts_draw_nothing() {
    let mut log = Vec::new();
    for _ in 0..3 {
        log.extend(round());
    }
    let s = replay(state(Material::Wood), &log);
    assert_eq!(s.event_scrutiny(), 0);
}

/// The report adds a point for each round past the grace period, and the band follows.
#[test]
fn a_long_mission_raises_the_band() {
    let mut log = Vec::new();
    for _ in 0..(GRACE_ROUNDS + 2) {
        log.extend(round());
    }
    let s = replay(state(Material::Concrete), &log);
    let mission = MissionContext {
        district_owner: FactionId(1),
        stance: Stance::Uninvited,
    };
    let report = mission_report(&s, mission);
    let rounds = s.battle().map_or(0, Battle::round_number);
    assert_eq!(report.scrutiny, rounds - GRACE_ROUNDS);
    assert_eq!(report.scrutiny_band, Band::of(report.scrutiny));
    assert_eq!(report.cover_up_cost, 0, "no witnesses, nothing to cover up");
}
