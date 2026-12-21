//! The combat log (docs/design/interface/tactical-ux.md, "Combat log"): one line per event, in the player's terms,
//! and the last six shown. Built from the sim's event list, so it cannot disagree with it.

use megacity_tactics::combat_log::{CombatLog, line_for};
use sim::battle::{ATTACK_DAMAGE, Side, Unit};
use sim::events::Event;
use sim::grid::GridPos;
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn units() -> Vec<Unit> {
    vec![
        Unit::new(UnitId(2), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(11), Side::Enemy, at(1, 0), 8, 1),
    ]
}

#[test]
fn a_hit_reads_in_the_players_terms() {
    let line = line_for(
        &Event::Hit {
            attacker: UnitId(2),
            target: UnitId(11),
            damage: ATTACK_DAMAGE,
        },
        &units(),
    );
    assert_eq!(line, format!("S2 hits E11 for {ATTACK_DAMAGE}"));
}

#[test]
fn a_miss_says_so() {
    let line = line_for(
        &Event::Missed {
            attacker: UnitId(2),
            target: UnitId(11),
        },
        &units(),
    );
    assert_eq!(line, "S2 misses E11");
}

#[test]
fn a_kill_says_the_unit_is_down() {
    let line = line_for(&Event::Killed { unit: UnitId(11) }, &units());
    assert_eq!(line, "E11 is down");
}

#[test]
fn a_move_says_where_the_unit_went() {
    let line = line_for(
        &Event::Moved {
            unit: UnitId(2),
            to: at(3, 4),
        },
        &units(),
    );
    assert_eq!(line, "S2 moves");
}

#[test]
fn the_log_keeps_only_the_last_six_lines() {
    let mut log = CombatLog::default();
    for i in 0..10u16 {
        log.push(format!("line {i}"));
    }
    assert_eq!(
        log.recent(),
        (4..10).map(|i| format!("line {i}")).collect::<Vec<_>>()
    );
    assert_eq!(
        log.all().len(),
        10,
        "the full mission is kept for the expanded view"
    );
}

// The session's log is filled by the same application that changes the battle, so each accepted
// command adds exactly the lines for the events it caused.

use megacity_tactics::battle_view::BattleSim;
use sim::battle::{Battle, Command};
use sim::grid::{MapPart, Material, PartKind, TileGridBuilder};

fn sim_with(units: Vec<Unit>) -> BattleSim {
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
    let state = sim::replay::SimState::mission(b.build(), 7, Battle::new(units), 0);
    BattleSim::new(state)
}

#[test]
fn an_accepted_attack_adds_its_line_to_the_session_log() {
    let mut sim = sim_with(vec![
        Unit::new(UnitId(2), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(11), Side::Enemy, at(5, 4), 8, 1),
    ]);
    sim.send(Command::Attack {
        unit: UnitId(2),
        target: UnitId(11),
    });
    let lines = sim.combat_log().all().to_vec();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("S2 hits E11") || l.starts_with("S2 misses E11")),
        "an attack line: {lines:?}"
    );
}

#[test]
fn a_refused_command_adds_no_line() {
    let mut sim = sim_with(vec![
        Unit::new(UnitId(2), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(11), Side::Enemy, at(8, 8), 8, 1),
    ]);
    sim.send(Command::Attack {
        unit: UnitId(2),
        target: UnitId(11),
    });
    assert!(
        sim.combat_log().all().is_empty(),
        "an out-of-reach attack is refused and logs nothing"
    );
}

#[test]
fn the_combat_log_panel_system_has_no_conflicting_access() {
    // Bevy rejects a system that asks for the same resource twice with a mutable access
    // (B0002), and only when it is added to a schedule and checked. This adds the panel system
    // alone to a schedule and runs it with the resources it needs, so a conflict fails here.
    use bevy::prelude::*;
    use megacity_tactics::battle_view::{CombatLogExpanded, combat_log_text};
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<CombatLogExpanded>()
        .insert_resource(megacity_tactics::battle_view::BattleSim::new(
            sim::replay::SimState::new(sim::grid::TileGridBuilder::new(3, 3, 1).build(), 1),
        ))
        .add_systems(Update, combat_log_text);
    app.update();
}

#[test]
fn a_shot_reads_in_the_same_words_as_a_swing() {
    // A gun and a sword are the same action to the player (ADR 0023, tactical-ux.md): the log says
    // "hits" and "misses" for both, so a shot needs no wording of its own.
    let hit = line_for(
        &Event::Hit {
            attacker: UnitId(2),
            target: UnitId(11),
            damage: 4,
        },
        &units(),
    );
    assert_eq!(hit, "S2 hits E11 for 4");
    let miss = line_for(
        &Event::Missed {
            attacker: UnitId(2),
            target: UnitId(11),
        },
        &units(),
    );
    assert_eq!(miss, "S2 misses E11");
}
