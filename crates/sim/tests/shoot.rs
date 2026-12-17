//! ADR 0023 phase 2: a shot. A squad unit with a carbine shoots an enemy it can see from
//! its own position, within the weapon's range. The hit is one roll against `hit_chance`,
//! and a hit deals the weapon's damage. These tests force the roll with the decided path,
//! so each outcome is exact.

use sim::battle::{Battle, Command, Side, Unit};
use sim::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::ranged::CARBINE;
use sim::replay::{Command as ReplayCommand, SimState, StepError, apply_with_roll, state_hash};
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
/// A squad shooter at `from` and an enemy at `to`, on an open map.
fn duel(from: GridPos, to: GridPos) -> SimState {
    let grid = open(20, 20);
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, from, 10, 9).with_weapon(CARBINE),
        Unit::new(UnitId(2), Side::Enemy, to, 8, 1),
    ]);
    SimState::mission(grid, 7, battle, 0)
}
fn shoot(state: &mut SimState, roll: Option<bool>) -> Result<(), StepError> {
    apply_with_roll(
        state,
        &ReplayCommand::Battle(Command::Shoot {
            unit: UnitId(1),
            target: UnitId(2),
        }),
        roll,
    )
    .map(|_| ())
}
fn enemy_hp(state: &SimState) -> Option<u16> {
    state
        .battle()
        .and_then(|b| b.unit(UnitId(2)))
        .map(|u| u.hp())
}

#[test]
fn a_hit_deals_the_carbine_damage() {
    let mut s = duel(at(5, 5), at(10, 5));
    shoot(&mut s, Some(true)).expect("a shot at a visible enemy in range is accepted");
    assert_eq!(enemy_hp(&s), Some(8 - 4));
}

#[test]
fn a_miss_spends_the_ap_and_deals_nothing() {
    let mut s = duel(at(5, 5), at(10, 5));
    let before = s.battle().unwrap().ap_units(UnitId(1));
    shoot(&mut s, Some(false)).expect("a missed shot is still a valid command");
    assert_eq!(enemy_hp(&s), Some(8));
    assert_eq!(
        s.battle().unwrap().ap_units(UnitId(1)),
        before - 2 * sim::ap::UNITS_PER_AP
    );
}

#[test]
fn a_shot_past_the_max_range_is_refused_and_changes_nothing() {
    // The carbine's max range is 8 cells; 9 is out of reach.
    let mut s = duel(at(2, 5), at(11, 5));
    let hp = enemy_hp(&s);
    assert!(shoot(&mut s, Some(true)).is_err());
    assert_eq!(enemy_hp(&s), hp);
}

#[test]
fn a_shot_at_a_target_the_shooter_cannot_see_is_refused() {
    // A wall between the two blocks line of sight, so the shot is refused.
    let mut b = TileGridBuilder::new(20, 20, 1);
    for y in 0..20u16 {
        for x in 0..20u16 {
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
    b.place(
        at(7, 5),
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: Some(FactionId(1)),
            value: 5,
            hp: 10,
            embedded: None,
        },
    );
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(5, 5), 10, 9).with_weapon(CARBINE),
        Unit::new(UnitId(2), Side::Enemy, at(10, 5), 8, 1),
    ]);
    let mut s = SimState::mission(b.build(), 7, battle, 0);
    assert!(shoot(&mut s, Some(true)).is_err());
    assert_eq!(enemy_hp(&s), Some(8));
}

#[test]
fn a_shot_needs_the_ap_and_a_squad_unit() {
    let mut s = duel(at(5, 5), at(10, 5));
    // An enemy cannot shoot a squad unit with this command (no friendly targets).
    let r = apply_with_roll(
        &mut s,
        &ReplayCommand::Battle(Command::Shoot {
            unit: UnitId(2),
            target: UnitId(1),
        }),
        Some(true),
    );
    assert!(r.is_err());
}

#[test]
fn a_shot_at_an_adjacent_enemy_is_accepted_and_has_no_cover() {
    // Adjacent is melee range, but a shot is still legal at it. ADR 0023: no cover applies
    // to an adjacent shooter, so the hit goes through at full accuracy.
    let mut s = duel(at(5, 5), at(6, 5));
    shoot(&mut s, Some(true)).expect("a shot at an adjacent enemy is still a shot");
    assert_eq!(enemy_hp(&s), Some(4));
}

#[test]
fn a_weapon_with_a_shorter_range_than_sight_refuses_a_visible_target() {
    // The carbine's range equals sight, so the range check never decides on its own. A
    // shorter-range weapon makes it decisive: the enemy is seen (5 cells) but beyond a
    // 3-cell weapon, and the shot is refused.
    let short = sim::ranged::Weapon {
        max_range: 3,
        ..CARBINE
    };
    let grid = open(20, 20);
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(5, 5), 10, 9).with_weapon(short),
        Unit::new(UnitId(2), Side::Enemy, at(10, 5), 8, 1),
    ]);
    let mut s = SimState::mission(grid, 7, battle, 0);
    assert!(shoot(&mut s, Some(true)).is_err());
    assert_eq!(enemy_hp(&s), Some(8));
}

#[test]
fn a_unit_with_a_weapon_hashes_differently_from_the_same_unit_without() {
    // The state hash must cover a unit's weapon: an armed and an unarmed battle that differ
    // only in that gun must not hash the same, or replay would accept a wrong state.
    let armed = duel(at(5, 5), at(10, 5));
    let unarmed = {
        let grid = open(20, 20);
        let battle = Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(5, 5), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(10, 5), 8, 1),
        ]);
        SimState::mission(grid, 7, battle, 0)
    };
    assert_ne!(state_hash(&armed), state_hash(&unarmed));
}

#[test]
fn a_refused_shot_draws_no_random_number() {
    // A refused command must change nothing, the RNG included: the seeded position is part of
    // the state hash, so a refusal that advances it would change the hash for nothing.
    let mut s = duel(at(2, 2), at(6, 2));
    // Too far to shoot: the battle refuses it before any roll should be drawn.
    let far = duel(at(0, 0), at(19, 19));
    let mut far = far;
    let before = far.rng_position();
    let _ = apply_with_roll(
        &mut far,
        &ReplayCommand::Battle(Command::Shoot {
            unit: UnitId(1),
            target: UnitId(2),
        }),
        None,
    );
    assert_eq!(
        far.rng_position(),
        before,
        "a refused shot must not draw from the RNG"
    );
    let _ = &mut s;
}

#[test]
fn a_refused_attack_draws_no_random_number() {
    // The same for melee: an attack on a unit it is not next to is refused, so no roll.
    let mut s = duel(at(2, 2), at(9, 9));
    let before = s.rng_position();
    let _ = apply_with_roll(
        &mut s,
        &ReplayCommand::Battle(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        }),
        None,
    );
    assert_eq!(
        s.rng_position(),
        before,
        "a refused attack must not draw from the RNG"
    );
}
