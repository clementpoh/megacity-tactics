//! Silt scenarios (ADR 0020, provisional): crawls briefly on dry ground, dies in
//! electrified water, and one hit kills it.

use sim::battle::{Battle, BattleError, Command, Side, Unit, UnitKind};
use sim::enemy_ai::plan_turn;
use sim::grid::{
    Embedded, EmbeddedSystem, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder,
};
use sim::replay::{SimState, state_hash};
use sim::silt::{SILT_HP, is_live, is_water, silt};
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn floor() -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 20,
        embedded: None,
    }
}

fn wall_with(system: EmbeddedSystem) -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 1,
        embedded: Some(Embedded {
            system,
            owner: None,
            value: 0,
        }),
    }
}

const MAIN: GridPos = GridPos { x: 4, y: 1, z: 0 };
const CONDUIT: GridPos = GridPos { x: 7, y: 1, z: 0 };

/// A 9 x 2 floor with a water main at (4, 1) and a power conduit at (7, 1). With
/// `flooded`, the main is burst: water covers (2..=6, 1) and (3..=5, 0), and the rest of
/// the floor is dry.
fn street(flooded: bool) -> TileGrid {
    let mut b = TileGridBuilder::new(9, 2, 1);
    for y in 0..2 {
        for x in 0..9 {
            b.place(at(x, y), floor());
        }
    }
    b.place(MAIN, wall_with(EmbeddedSystem::WaterMain));
    b.place(CONDUIT, wall_with(EmbeddedSystem::PowerConduit));
    let mut grid = b.build();
    if flooded {
        grid.damage(MAIN, 99);
    }
    for x in 3..=5 {
        assert_eq!(is_water(&grid, at(x, 0)), flooded, "({x}, 0)");
    }
    for x in [0, 1, 2, 6, 7, 8] {
        assert!(!is_water(&grid, at(x, 0)), "({x}, 0) should be dry");
    }
    grid
}

fn trooper(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

const ID: UnitId = UnitId(1);
fn encounter(start: GridPos, target: GridPos) -> Battle {
    Battle::new(vec![silt(ID, start, 9), trooper(2, Side::Squad, target, 1)])
}
fn step(to: GridPos) -> Command {
    Command::Move { unit: ID, to }
}

#[test]
fn dry_steps_double_the_normal_cost_and_water_restores_speed() {
    let mut grid = street(true);
    let mut b = encounter(at(3, 0), at(8, 0));
    let budget = b.ap_units(ID);
    assert_eq!(b.movement_cost(&grid, ID, at(3, 0), at(2, 0)), Some(8));
    assert_eq!(b.movement_cost(&grid, ID, at(2, 0), at(1, 1)), Some(12));
    assert_eq!(
        b.movement_cost(&grid, UnitId(2), at(2, 0), at(1, 1)),
        Some(6)
    );
    b.apply(&mut grid, step(at(2, 0))).unwrap();
    assert_eq!(b.ap_units(ID), budget - 8);
    assert_eq!(
        b.apply(&mut grid, step(at(1, 1))),
        Err(BattleError::NotEnoughAp)
    );
    b.apply(&mut grid, step(at(3, 0))).unwrap();
    assert_eq!(b.ap_units(ID), budget - 8 - 4);
}

#[test]
fn two_dry_activations_kill_only_the_silt_and_delay_does_not_tick() {
    let mut grid = street(false);
    let mut b = Battle::new(vec![
        silt(ID, at(1, 0), 9),
        trooper(2, Side::Squad, at(8, 0), 5),
        trooper(3, Side::Enemy, at(6, 0), 1),
    ]);
    b.apply(&mut grid, Command::Delay { unit: ID }).unwrap();
    assert_eq!(b.unit(ID).unwrap().dry_turns(), 0);
    for _ in 0..2 {
        b.apply(&mut grid, Command::EndTurn).unwrap();
    }
    assert_eq!(b.active(), Some(ID));
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert_eq!(b.unit(ID).unwrap().dry_turns(), 1);
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert!(b.unit(ID).is_none());
    assert_eq!(b.active(), Some(UnitId(2)));
    assert_eq!(b.units().count(), 2);
}

#[test]
fn skipped_dry_turns_count_and_replay_from_the_same_commands() {
    use sim::replay::{Command::Battle as Order, apply, replay};
    let start = SimState::mission(street(false), 9, encounter(at(1, 0), at(8, 0)), 0);
    let log = [
        Order(Command::KnockDown { unit: ID }),
        Order(Command::KnockDown { unit: ID }),
        Order(Command::EndTurn),
    ];
    let mut live = start.clone();
    for (index, command) in log.iter().enumerate() {
        apply(&mut live, command).unwrap();
        let restored = replay(start.clone(), &log[..=index]);
        assert_eq!(state_hash(&live), state_hash(&restored));
        let actor = restored.battle().unwrap().unit(ID);
        if index < 2 {
            assert_eq!(actor.unwrap().dry_turns(), 1);
        } else {
            assert!(actor.is_none());
        }
    }
}

#[test]
fn crossing_a_pool_or_being_flooded_resets_the_dry_clock() {
    let mut grid = street(true);
    let mut b = encounter(at(2, 0), at(8, 0));
    for _ in 0..2 {
        b.apply(&mut grid, Command::EndTurn).unwrap();
    }
    assert_eq!(b.unit(ID).unwrap().dry_turns(), 1);
    b.apply(&mut grid, step(at(3, 0))).unwrap();
    assert_eq!(b.unit(ID).unwrap().dry_turns(), 0);
    b.apply(&mut grid, step(at(2, 0))).unwrap();
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert_eq!(b.unit(ID).unwrap().dry_turns(), 1);

    let mut grid = street(false);
    let mut b = encounter(at(3, 0), at(8, 0));
    b.apply(&mut grid, Command::EndTurn).unwrap();
    grid.damage(MAIN, 99);
    b.apply(&mut grid, Command::EndTurn).unwrap();
    assert_eq!(b.unit(ID).unwrap().dry_turns(), 0);
}

#[test]
fn a_dry_silt_can_still_attack_and_old_recordings_stay_water_bound() {
    let mut grid = street(false);
    let mut b = encounter(at(1, 0), at(2, 0));
    b.apply(
        &mut grid,
        Command::Attack {
            unit: ID,
            target: UnitId(2),
        },
    )
    .unwrap();
    assert_eq!(
        b.unit(UnitId(2)).unwrap().hp(),
        10 - sim::battle::ATTACK_DAMAGE
    );
    let legacy = SimState::mission(grid, 1, b, 0).with_amphibious_silt(false);
    assert_eq!(
        legacy
            .battle()
            .unwrap()
            .check(legacy.grid(), step(at(0, 0))),
        Err(BattleError::NeedsWater)
    );
}

#[test]
fn cutting_a_conduit_into_the_water_kills_every_silt_in_it() {
    let mut grid = street(true);
    let mut b = Battle::new(vec![
        trooper(1, Side::Squad, at(7, 0), 9),
        silt(UnitId(2), at(4, 0), 5),
        silt(UnitId(3), at(2, 1), 4),
        trooper(4, Side::Enemy, at(0, 0), 1),
    ]);
    b.apply(
        &mut grid,
        Command::AttackPart {
            unit: UnitId(1),
            at: CONDUIT,
        },
    )
    .unwrap();
    assert!(is_live(&grid, at(4, 0)));
    assert!(b.unit(UnitId(2)).is_none());
    assert!(b.unit(UnitId(3)).is_none());
    // An ordinary enemy on dry floor is untouched, so the battle goes on.
    assert!(b.unit(UnitId(4)).is_some());
    assert_eq!(b.outcome(), None);
    assert_eq!(b.active(), Some(UnitId(1)));
}

#[test]
fn a_silt_that_steps_into_live_water_dies_and_the_next_turn_starts() {
    let mut grid = street(true);
    grid.damage(CONDUIT, 99);
    assert!(is_live(&grid, at(3, 0)));
    let mut b = Battle::new(vec![
        silt(UnitId(1), at(2, 0), 9),
        trooper(2, Side::Squad, at(8, 0), 5),
        trooper(3, Side::Enemy, at(0, 0), 1),
    ]);
    b.apply(
        &mut grid,
        Command::Move {
            unit: UnitId(1),
            to: at(3, 0),
        },
    )
    .unwrap();
    assert!(b.unit(UnitId(1)).is_none());
    assert_eq!(b.active(), Some(UnitId(2)));
    assert!(b.ap(UnitId(2)) > 0, "the next unit gets its turn's AP");
}

#[test]
fn one_ordinary_hit_kills_a_silt() {
    let mut grid = street(true);
    let mut b = Battle::new(vec![
        trooper(1, Side::Squad, at(2, 0), 9),
        silt(UnitId(2), at(3, 0), 5),
        trooper(3, Side::Enemy, at(0, 0), 1),
    ]);
    assert_eq!(b.unit(UnitId(2)).unwrap().hp(), SILT_HP);
    b.apply(
        &mut grid,
        Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .unwrap();
    assert!(b.unit(UnitId(2)).is_none());
}

#[test]
fn silt_pursue_on_land_then_return_to_water_before_drying_out() {
    let mut grid = street(true);
    let mut b = encounter(at(3, 0), at(0, 0));
    let plan = plan_turn(&grid, &b);
    assert!(plan.contains(&step(at(1, 1))), "{plan:?}");
    for cmd in plan {
        b.apply(&mut grid, cmd).unwrap();
    }
    assert_eq!(b.unit(ID).unwrap().dry_turns(), 1);
    b.apply(&mut grid, Command::EndTurn).unwrap();
    let retreat = plan_turn(&grid, &b);
    for cmd in retreat {
        b.apply(&mut grid, cmd).unwrap();
    }
    let u = b.unit(ID).unwrap();
    assert!(is_water(&grid, u.pos()));
    assert_eq!(u.dry_turns(), 0);
}

#[test]
fn silt_choose_a_wet_detour_over_the_dry_shortcut() {
    let mut g = TileGridBuilder::new(5, 2, 1);
    for x in 0..5 {
        for y in 0..2 {
            g.place(at(x, y), floor());
        }
        g.water(at(x, 1));
    }
    g.water(at(0, 0));
    let grid = g.build();
    let b = encounter(at(0, 0), at(4, 0));
    let plan = plan_turn(&grid, &b);
    assert_eq!(plan.first(), Some(&step(at(1, 1))), "{plan:?}");
    assert!(
        plan.iter()
            .all(|cmd| !matches!(cmd,Command::Move{to,..} if !is_water(&grid,*to)))
    );
}

#[test]
fn a_silt_hashes_differently_from_an_ordinary_enemy() {
    let state = |kind: UnitKind| {
        SimState::mission(
            street(true),
            7,
            Battle::new(vec![
                Unit::new(UnitId(1), Side::Enemy, at(4, 0), SILT_HP, 9).with_kind(kind),
                trooper(2, Side::Squad, at(8, 0), 1),
            ]),
            0,
        )
    };
    assert_ne!(
        state_hash(&state(UnitKind::Standard)),
        state_hash(&state(UnitKind::Silt))
    );
}
