//! Destruction scenarios (milestone item 3): units target walls and props, a burst
//! water main floods the cells around it, and collateral feeds the per-faction tally.

use sim::battle::{
    ATTACK_AP, ATTACK_DAMAGE, Battle, BattleError, Command as BattleCommand, Side, Unit,
};
use sim::grid::{
    DamageOutcome, Embedded, EmbeddedSystem, FLOOD_RADIUS, FactionId, GridPos, MapPart, Material,
    PartKind, Surface, TileGrid, TileGridBuilder,
};
use sim::prototype_map::{
    CONDUIT_AT, DISTRICT_OWNER, POWER_UTILITY, WATER_MAIN_AT, WATER_MONOPOLY, prototype_map,
};
use sim::replay::{Command, SimState, replay, state_hash};
use sim::turn::UnitId;

const SQUAD: UnitId = UnitId(1);
const ENEMY: UnitId = UnitId(2);
const OWNER: FactionId = FactionId(3);
const UTILITY: FactionId = FactionId(4);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind, hp: u16, embedded: Option<EmbeddedSystem>) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: (kind != PartKind::Floor).then_some(OWNER),
        value: if kind == PartKind::Floor { 0 } else { 100 },
        hp,
        embedded: embedded.map(|system| Embedded {
            system,
            owner: Some(UTILITY),
            value: 40,
        }),
    }
}

/// A 9 x 9 floor on two levels (the upper one only for checking that water stays on
/// its level), with a wall at (4, 4) on the ground. `main` is embedded in the wall.
/// A second wall at (4, 5) shields (4, 6) from the flood.
fn street(main: Option<EmbeddedSystem>) -> TileGrid {
    let mut g = TileGridBuilder::new(9, 9, 2);
    for z in 0..2 {
        for y in 0..9 {
            for x in 0..9 {
                g.place(GridPos { x, y, z }, part(PartKind::Floor, 1, None));
            }
        }
    }
    g.place(at(4, 4), part(PartKind::Wall, ATTACK_DAMAGE * 2, main));
    g.place(at(4, 5), part(PartKind::Wall, 50, None));
    g.build()
}

/// The squad unit stands south of the wall at (4, 4), the enemy far away.
fn battle_state(main: Option<EmbeddedSystem>) -> SimState {
    SimState::mission(
        street(main),
        1,
        Battle::new(vec![
            Unit::new(SQUAD, Side::Squad, at(4, 3), 10, 9),
            Unit::new(ENEMY, Side::Enemy, at(8, 8), 10, 1),
        ]),
        0,
    )
}

fn shoot(x: u16, y: u16) -> Command {
    Command::Battle(BattleCommand::AttackPart {
        unit: SQUAD,
        at: at(x, y),
    })
}

#[test]
fn a_unit_damages_an_adjacent_wall_for_attack_ap() {
    let s = replay(battle_state(None), &[shoot(4, 4)]);
    let wall = s.grid().get(at(4, 4)).expect("wall still there");
    assert_eq!(wall.kind, PartKind::Wall);
    assert_eq!(wall.hp, ATTACK_DAMAGE);
    assert_eq!(s.battle().unwrap().ap(SQUAD), 4 - ATTACK_AP);
    assert!(
        s.collateral().is_empty(),
        "a damaged wall is not collateral yet"
    );
}

#[test]
fn a_destroyed_wall_becomes_rubble_and_opens_the_way() {
    let s = battle_state(None);
    let mut grid = s.grid().clone();
    let mut b = s.battle().expect("battle").clone();
    let step = BattleCommand::Move {
        unit: SQUAD,
        to: at(4, 4),
    };
    assert_eq!(b.apply(&mut grid, step), Err(BattleError::Blocked));
    let s = replay(battle_state(None), &[shoot(4, 4), shoot(4, 4)]);
    assert_eq!(
        s.grid().get(at(4, 4)).map(|p| p.kind),
        Some(PartKind::Rubble)
    );
    // Out of AP now; next turn the unit walks onto the rubble.
    let s = replay(
        s,
        &[
            Command::Battle(BattleCommand::EndTurn),
            Command::Battle(BattleCommand::EndTurn),
            Command::Battle(step),
        ],
    );
    assert_eq!(
        s.battle().unwrap().unit(SQUAD).map(|u| u.pos()),
        Some(at(4, 4))
    );
}

#[test]
fn only_adjacent_walls_and_props_can_be_targeted_and_refusals_cost_nothing() {
    let cases = [
        (at(4, 2), BattleError::NotTargetable), // a floor
        (at(4, 5), BattleError::OutOfRange),    // a wall two tiles away
        (at(3, 3), BattleError::NotTargetable), // the floor beside the unit
        (GridPos { x: 4, y: 3, z: 5 }, BattleError::OffMap),
    ];
    for (target, expected) in cases {
        let s = battle_state(None);
        let mut grid = s.grid().clone();
        let mut b = s.battle().expect("battle").clone();
        let result = b.apply(
            &mut grid,
            BattleCommand::AttackPart {
                unit: SQUAD,
                at: target,
            },
        );
        assert_eq!(result, Err(expected), "target {target:?}");
        assert_eq!(b.ap(SQUAD), 4, "a refused attack spends no AP");
    }
}

#[test]
fn rubble_cannot_be_targeted_again() {
    let s = replay(battle_state(None), &[shoot(4, 4), shoot(4, 4)]);
    let s = replay(
        s,
        &[
            Command::Battle(BattleCommand::EndTurn),
            Command::Battle(BattleCommand::EndTurn),
        ],
    );
    let mut grid = s.grid().clone();
    let mut b = s.battle().expect("battle").clone();
    assert_eq!(
        b.apply(
            &mut grid,
            BattleCommand::AttackPart {
                unit: SQUAD,
                at: at(4, 4)
            }
        ),
        Err(BattleError::NotTargetable)
    );
}

#[test]
fn only_the_active_unit_can_attack_a_part() {
    let s = battle_state(None);
    let mut grid = s.grid().clone();
    let mut b = s.battle().expect("battle").clone();
    let result = b.apply(
        &mut grid,
        BattleCommand::AttackPart {
            unit: ENEMY,
            at: at(8, 7),
        },
    );
    assert_eq!(result, Err(BattleError::NotActive));
}

#[test]
fn breaking_a_water_main_charges_both_owners_once() {
    let s = replay(
        battle_state(Some(EmbeddedSystem::WaterMain)),
        &[shoot(4, 4), shoot(4, 4)],
    );
    assert_eq!(
        s.collateral()
            .iter()
            .map(|(&faction, &value)| (faction, value))
            .collect::<Vec<_>>(),
        vec![(OWNER, 100), (UTILITY, 40)]
    );
}

#[test]
fn a_burst_water_main_floods_the_cells_around_it() {
    let s = replay(
        battle_state(Some(EmbeddedSystem::WaterMain)),
        &[shoot(4, 4), shoot(4, 4)],
    );
    let wet = |p: GridPos| s.grid().surface(p) == Some(Surface::Water);
    let r = FLOOD_RADIUS;
    // The rubble where the main was, and floor within reach, are wet.
    assert!(wet(at(4, 4)));
    assert!(wet(at(4, 4 - r)));
    assert!(wet(at(4 + r, 4)));
    assert!(wet(at(5, 5)));
    // One step further is dry.
    assert!(!wet(at(4, 4 - r - 1)));
    assert!(!wet(at(4 + r + 1, 4)));
    // The wall at (4, 5) stays dry and shields the cell behind it: (4, 6) is 2 steps
    // away through the wall, 4 steps around it.
    assert!(!wet(at(4, 5)));
    assert!(!wet(at(4, 6)));
    // The level above is dry.
    assert!(!wet(GridPos { x: 4, y: 4, z: 1 }));
    let count = s.grid().iter().filter(|(p, _)| wet(*p)).count();
    // A diamond of radius 2 has 13 cells; the wall and the cell it shields are dry.
    assert_eq!(count, 11);
}

#[test]
fn other_embedded_systems_do_not_flood() {
    let s = replay(
        battle_state(Some(EmbeddedSystem::PowerConduit)),
        &[shoot(4, 4), shoot(4, 4)],
    );
    assert_eq!(
        s.grid().get(at(4, 4)).map(|p| p.kind),
        Some(PartKind::Rubble)
    );
    assert!(s.grid().iter().all(|(p, _)| s.grid().surface(p).is_none()));
    assert_eq!(s.collateral().get(&UTILITY), Some(&40));
}

#[test]
fn the_damage_command_floods_too() {
    let s = replay(
        SimState::new(street(Some(EmbeddedSystem::WaterMain)), 1),
        &[Command::Damage {
            at: at(4, 4),
            amount: 99,
        }],
    );
    assert_eq!(s.grid().surface(at(3, 4)), Some(Surface::Water));
}

#[test]
fn damage_outcome_reports_the_released_system_with_its_owner() {
    let mut g = street(Some(EmbeddedSystem::WaterMain));
    assert_eq!(
        g.damage(at(4, 4), 99),
        DamageOutcome::Destroyed {
            owner: Some(OWNER),
            value: 100,
            released: Some(Embedded {
                system: EmbeddedSystem::WaterMain,
                owner: Some(UTILITY),
                value: 40,
            }),
        }
    );
}

/// The prototype map's utility spine: a squad unit breaks the water main, which floods
/// both sides of the wall, then steps into the water and cuts the power conduit next to
/// it, which electrifies the flood. Golden: the tally and the final hash are
/// snapshotted, so any change in the rules shows up as a reviewed diff.
#[test]
fn golden_prototype_water_main_burst() {
    let start = SimState::mission(
        prototype_map(),
        2026,
        Battle::new(vec![
            Unit::new(SQUAD, Side::Squad, at(11, 10), 10, 9),
            Unit::new(ENEMY, Side::Enemy, at(20, 20), 10, 1),
        ]),
        0,
    )
    // Recorded before ADR 0055. Old recordings must keep reaching this hash.
    .without_collapse();
    let end_turns = || {
        [
            Command::Battle(BattleCommand::EndTurn),
            Command::Battle(BattleCommand::EndTurn),
        ]
    };
    // System walls have SYSTEM_HP 8: two hits at 4 damage, 2 AP each, 4 AP a turn.
    let mut log = vec![shoot(11, 11), shoot(11, 11)];
    log.extend(end_turns());
    log.push(Command::Battle(BattleCommand::Move {
        unit: SQUAD,
        to: at(12, 10),
    }));
    log.push(shoot(12, 11));
    log.extend(end_turns());
    log.push(shoot(12, 11));
    let end = replay(start, &log);
    assert_eq!(
        end.grid().get(WATER_MAIN_AT).map(|p| p.kind),
        Some(PartKind::Rubble)
    );
    assert_eq!(
        end.grid().get(CONDUIT_AT).map(|p| p.kind),
        Some(PartKind::Rubble)
    );
    assert!(matches!(
        end.grid().surface(at(12, 10)),
        Some(Surface::ElectrifiedWater { .. })
    ));
    assert_eq!(end.collateral().get(&DISTRICT_OWNER), Some(&100));
    assert_eq!(end.collateral().get(&WATER_MONOPOLY), Some(&200));
    assert_eq!(end.collateral().get(&POWER_UTILITY), Some(&150));
    assert_eq!(end.event_scrutiny(), 2 * sim::scrutiny::BURST);
    // Two bursts stay under the press clock (ADR 0012, review: 6), so no crew is called.
    assert!(end.event_scrutiny() < sim::scrutiny::PRESS_ARRIVES);
    assert_eq!(end.press_due(), None);
    assert!(end.battle().is_some_and(|b| !b.crowd().has_press()));
    insta::assert_debug_snapshot!("golden_prototype_water_main_collateral", end.collateral());
    // Legacy recordings must still validate against their original encoding.
    assert_eq!(sim::replay::legacy_state_hash(&end), 0x2d424e03ef6444e0);
    insta::assert_snapshot!(
        "golden_prototype_water_main_hash",
        format!("{:016x}", state_hash(&end))
    );
}
