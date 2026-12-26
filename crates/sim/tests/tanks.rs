//! Gas and water tanks, and the one blast rule every explosion follows (ADR 0026).

mod support;
use proptest::prelude::*;
use sim::battle::{Battle, Command, Side, Unit};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::grid::{
    DamageOutcome, EmbeddedSystem, FIRE_PART_DAMAGE, GAS_TANK_BLAST, GridPos, MapPart, PartKind,
    Surface, TANK_FLOOD_RADIUS, TANK_HP, TileGrid,
};
use sim::replay::{Command as ReplayCommand, SimState, apply};
use sim::scrutiny::{BURST, EXPLOSION_ROUND, INJURY};
use sim::turn::UnitId;
use support::{STALL_OWNER, UTILITY, at, map, service_wall as wall, tank, thick_floor as floor};

fn burning(g: &TileGrid, p: GridPos) -> bool {
    matches!(g.surface(p), Some(Surface::Fire { .. }))
}

#[test]
fn a_tank_can_only_be_a_prop() {
    let mut in_wall = wall(TANK_HP, Some(EmbeddedSystem::GasTank));
    in_wall.kind = PartKind::Wall;
    let g = map(3, 1, 1, &[(at(1, 0), in_wall)]);
    assert_eq!(
        g.get(at(1, 0)),
        Some(&floor()),
        "a gas tank in a wall is refused"
    );
}

#[test]
fn a_gas_tank_blast_burns_two_steps_and_walls_shield_and_crack() {
    // The tank at (2, 2); a plain wall at (4, 2) stands between it and (5, 2).
    let mut g = map(
        8,
        5,
        1,
        &[
            (at(2, 2), tank(EmbeddedSystem::GasTank)),
            (at(4, 2), wall(20, None)),
        ],
    );
    let damage = g.damage_chain(at(2, 2), TANK_HP);
    assert_eq!(damage.blasts.len(), 1);
    let blast = &damage.blasts[0];
    assert_eq!(blast.profile, GAS_TANK_BLAST);
    for p in [at(2, 2), at(0, 2), at(2, 0), at(2, 4), at(3, 1), at(3, 2)] {
        assert!(
            blast.area.contains(&p) && burning(&g, p),
            "{p:?} is in the blast"
        );
    }
    for p in [at(5, 2), at(5, 1), at(0, 0)] {
        assert!(
            !blast.area.contains(&p),
            "{p:?} is out of reach or shielded"
        );
    }
    assert!(
        !burning(&g, at(5, 2)),
        "the wall shields the cell behind it"
    );
    assert_eq!(
        g.get(at(4, 2)).map(|p| p.hp),
        Some(20 - GAS_TANK_BLAST.area_damage)
    );
    // The tank's own outcome comes first and names both owners' losses.
    assert!(matches!(
        damage.outcomes.first(),
        Some((p, DamageOutcome::Destroyed { owner: Some(STALL_OWNER), released: Some(e), .. }))
            if *p == at(2, 2) && e.system == EmbeddedSystem::GasTank
    ));
}

#[test]
fn a_blast_sets_off_a_gas_line_and_another_tank_in_one_go() {
    // Tank A at (1, 1) reaches a gas line wall at (3, 1) and tank B at (1, 3). B's blast
    // reaches further south.
    let mut g = map(
        6,
        7,
        1,
        &[
            (at(1, 1), tank(EmbeddedSystem::GasTank)),
            (at(3, 1), wall(8, Some(EmbeddedSystem::GasLine))),
            (at(1, 3), tank(EmbeddedSystem::GasTank)),
        ],
    );
    let damage = g.damage_chain(at(1, 1), TANK_HP);
    let released: Vec<(GridPos, EmbeddedSystem)> = damage
        .outcomes
        .iter()
        .filter_map(|(p, o)| match o {
            DamageOutcome::Destroyed {
                released: Some(e), ..
            } => Some((*p, e.system)),
            _ => None,
        })
        .collect();
    assert_eq!(
        released,
        vec![
            (at(1, 1), EmbeddedSystem::GasTank),
            (at(3, 1), EmbeddedSystem::GasLine),
            (at(1, 3), EmbeddedSystem::GasTank),
        ],
        "nearest first, then by cell"
    );
    assert_eq!(damage.blasts.len(), 2);
    assert!(
        burning(&g, at(1, 5)),
        "the second tank's blast reached (1, 5)"
    );
}

#[test]
fn fire_beside_a_gas_tank_cooks_it_off_on_the_second_round() {
    // A gas line at (0, 0) bursts and lights (1, 0); the tank at (2, 0) is next to it.
    let mut g = map(
        5,
        3,
        1,
        &[
            (at(0, 0), wall(8, Some(EmbeddedSystem::GasLine))),
            (at(2, 0), tank(EmbeddedSystem::GasTank)),
        ],
    );
    let _ = g.damage_chain(at(0, 0), 8);
    assert!(burning(&g, at(1, 0)) && burning(&g, at(0, 1)));
    let first = g.tick_surfaces();
    assert!(first.blasts.is_empty());
    assert_eq!(
        g.get(at(2, 0)).map(|p| p.hp),
        Some(TANK_HP - FIRE_PART_DAMAGE)
    );
    let second = g.tick_surfaces();
    assert_eq!(second.blasts.len(), 1, "it goes up on the second tick");
    assert_eq!(g.get(at(2, 0)).map(|p| p.kind), Some(PartKind::Rubble));
}

#[test]
fn a_water_tank_floods_three_steps_without_a_blast() {
    let mut g = map(9, 3, 1, &[(at(4, 1), tank(EmbeddedSystem::WaterTank))]);
    let damage = g.damage_chain(at(4, 1), TANK_HP);
    assert!(damage.blasts.is_empty(), "no blast");
    let r = TANK_FLOOD_RADIUS;
    assert_eq!(g.surface(at(4 + r, 1)), Some(Surface::Water));
    assert_eq!(g.surface(at(4 - r, 1)), Some(Surface::Water));
    assert_eq!(g.surface(at(4 + r + 1, 1)), None);
}

#[test]
fn a_rooftop_water_tank_floods_only_the_roof() {
    let roof = |x, y| GridPos { x, y, z: 1 };
    let mut g = map(5, 3, 2, &[(roof(2, 1), tank(EmbeddedSystem::WaterTank))]);
    let _ = g.damage_chain(roof(2, 1), TANK_HP);
    assert_eq!(g.surface(roof(3, 1)), Some(Surface::Water));
    assert!(
        (0..5).all(|x| (0..3).all(|y| g.surface(at(x, y)).is_none())),
        "nothing pours onto the street"
    );
}

/// The squad unit at (1, 2) hits the tank at (2, 2). An enemy stands in the blast at
/// (3, 3), another behind a wall at (5, 2), and a civilian in the blast at (2, 4).
fn tank_fight() -> SimState {
    let grid = map(
        8,
        6,
        1,
        &[
            (at(2, 2), tank(EmbeddedSystem::GasTank)),
            (at(4, 2), wall(20, None)),
        ],
    );
    let battle = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(3, 3), 6, 5),
            Unit::new(UnitId(3), Side::Enemy, at(5, 2), 10, 4),
        ],
        vec![Civilian::new(CivilianId(1), at(2, 4), Affiliation::Public)],
    );
    SimState::mission(grid, 3, battle, 0)
}

fn hit_tank(s: &mut SimState) {
    let order = ReplayCommand::Battle(Command::AttackPart {
        unit: UnitId(1),
        at: at(2, 2),
    });
    assert!(apply(s, &order).is_ok());
}

#[test]
fn a_blast_hurts_every_unit_and_civilian_in_it_and_counts_as_gunfire() {
    let mut s = tank_fight();
    hit_tank(&mut s);
    assert_eq!(s.event_scrutiny(), 0, "the first hit only dents it");
    hit_tank(&mut s);
    let b = s.battle().unwrap();
    assert_eq!(
        b.unit(UnitId(1)).map(|u| u.hp()),
        Some(10 - GAS_TANK_BLAST.unit_damage),
        "the attacker stood in its own blast"
    );
    assert!(b.unit(UnitId(2)).is_none(), "6 damage kills the 6 HP enemy");
    assert_eq!(b.unit(UnitId(3)).map(|u| u.hp()), Some(10), "shielded");
    let c = b.crowd().get(CivilianId(1)).copied().unwrap();
    assert!(c.is_hurt());
    assert_eq!(c.hp(), 0);
    assert_eq!(
        c.down(),
        Some(sim::soldiers::Down::Bleeding(
            sim::soldiers::BLEED_OUT_TURNS
        ))
    );
    assert_eq!(b.crowd().witnesses().count(), 0);
    assert_eq!(b.crowd().hurt(), 1);
    assert_eq!(b.crowd().harmed_on_purpose(), 1);
    assert_eq!(s.event_scrutiny(), BURST + EXPLOSION_ROUND + 2 * INJURY);
    let summary = sim::results::mission_report(
        &s,
        sim::results::MissionContext {
            district_owner: STALL_OWNER,
            stance: sim::results::Stance::Requested,
        },
    );
    assert_eq!(summary.injury_cost, 40);
    assert_eq!(summary.cover_up_cost, 40);
    assert_eq!(s.collateral(), &[(STALL_OWNER, 30), (UTILITY, 100)].into());
}

#[test]
fn simultaneous_wipe_loses_combat() {
    let g = map(5, 5, 1, &[(at(2, 2), tank(EmbeddedSystem::GasTank))]);
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 1, 9),
        Unit::new(UnitId(2), Side::Enemy, at(3, 2), 1, 5),
    ]);
    let mut s = SimState::mission(g, 3, b, 0);
    hit_tank(&mut s);
    hit_tank(&mut s);
    let b = s.battle().unwrap();
    assert!(b.unit_ids().is_empty());
    assert_eq!(b.outcome(), Some(sim::battle::Outcome::EnemyWon));
}

proptest! {
    /// Every part releases at most once in a chain, and every destroyed part is reported
    /// once: no cell appears twice among the destroyed outcomes.
    #[test]
    fn each_part_is_destroyed_and_released_once(
        tanks in proptest::collection::btree_set((0u16..8, 0u16..8), 1..12),
        lines in proptest::collection::btree_set((0u16..8, 0u16..8), 0..6),
    ) {
        let mut parts: Vec<(GridPos, MapPart)> = tanks
            .iter()
            .map(|(x, y)| (at(*x, *y), tank(EmbeddedSystem::GasTank)))
            .collect();
        parts.extend(
            lines
                .iter()
                .filter(|p| !tanks.contains(p))
                .map(|(x, y)| (at(*x, *y), wall(8, Some(EmbeddedSystem::GasLine)))),
        );
        let mut g = map(8, 8, 1, &parts);
        let (first, _) = parts[0].clone();
        let damage = g.damage_chain(first, TANK_HP);
        let destroyed: Vec<GridPos> = damage
            .outcomes
            .iter()
            .filter(|(_, o)| matches!(o, DamageOutcome::Destroyed { .. }))
            .map(|(p, _)| *p)
            .collect();
        let mut unique = destroyed.clone();
        unique.sort();
        unique.dedup();
        prop_assert_eq!(unique.len(), destroyed.len());
        let tank_blasts = destroyed
            .iter()
            .filter(|p| tanks.contains(&(p.x, p.y)))
            .count();
        prop_assert_eq!(damage.blasts.len(), tank_blasts);
        for p in &destroyed {
            prop_assert_eq!(g.get(*p).map(|q| q.kind), Some(PartKind::Rubble));
        }
    }
}

#[test]
fn a_press_injury_counts_twice_and_a_blast_supersedes_a_shot() {
    let grid = map(8, 6, 1, &[(at(2, 2), tank(EmbeddedSystem::GasTank))]);
    let b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(1, 5), 10, 5).with_weapon(sim::ranged::CARBINE),
        ],
        vec![Civilian::press(CivilianId(1), at(2, 4))],
    );
    let mut s = SimState::mission(grid, 3, b, 0);
    hit_tank(&mut s);
    hit_tank(&mut s);
    let before = s.event_scrutiny();
    assert_eq!(before, BURST + EXPLOSION_ROUND + 4 * INJURY);
    assert!(apply(&mut s, &ReplayCommand::Battle(Command::EndTurn)).is_ok());
    assert!(
        sim::replay::apply_with_roll(
            &mut s,
            &ReplayCommand::Battle(Command::Shoot {
                unit: UnitId(2),
                target: UnitId(1)
            }),
            Some(false)
        )
        .is_ok()
    );
    assert_eq!(s.event_scrutiny(), before);
    let summary = sim::results::mission_report(
        &s,
        sim::results::MissionContext {
            district_owner: STALL_OWNER,
            stance: sim::results::Stance::Requested,
        },
    );
    assert_eq!(summary.civilians_hurt, 1);
    assert_eq!(summary.press_witnesses, 0);
    assert_eq!(summary.injury_cost, 80);
}

#[test]
fn civilian_bleedout_replays_and_replaces_the_injury_bill() {
    let start = tank_fight();
    let attack = ReplayCommand::Battle(Command::AttackPart {
        unit: UnitId(1),
        at: at(2, 2),
    });
    let mut commands = vec![attack.clone(), attack];
    // The civilian is still in the flames, so the timer loses two ticks per phase.
    commands.extend(vec![ReplayCommand::Battle(Command::EndTurn); 4]);
    let mut current = start.clone();
    for order in &commands {
        apply(&mut current, order).unwrap();
    }
    let end = sim::replay::replay(start.clone(), &commands);
    assert_eq!(
        sim::replay::state_hash(&current),
        sim::replay::state_hash(&end)
    );
    assert_eq!(end.battle().unwrap().crowd().dead().len(), 1);
    assert_eq!(
        end.event_scrutiny(),
        BURST + EXPLOSION_ROUND + 2 * sim::scrutiny::FIRE_ROUND + sim::scrutiny::DEATH
    );
    let report = sim::results::mission_report(
        &end,
        sim::results::MissionContext {
            district_owner: STALL_OWNER,
            stance: sim::results::Stance::Requested,
        },
    );
    assert_eq!(report.civilians_dead, 1);
    assert_eq!(report.civilians_hurt, 0);
    assert_eq!(report.injury_cost, 80);
    assert_eq!(report.standing.from_deaths, -1);
    let old = sim::replay::replay(start.with_legacy_injuries(), &commands);
    let crowd = old.battle().unwrap().crowd();
    assert!(crowd.dead().is_empty());
    assert_eq!(crowd.hurt(), 1);
    assert_eq!(
        old.event_scrutiny(),
        BURST + EXPLOSION_ROUND + 2 * sim::scrutiny::FIRE_ROUND + INJURY
    );
}

#[test]
fn shooting_a_prop_forecasts_only_observed_chain_reactions() {
    let target = at(4, 2);
    let second = at(6, 2);
    let grid = map(
        10,
        5,
        1,
        &[
            (target, tank(EmbeddedSystem::GasTank)),
            (second, tank(EmbeddedSystem::GasTank)),
        ],
    );
    let battle = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 2), 10, 9).with_weapon(sim::ranged::CARBINE),
            Unit::new(UnitId(2), Side::Enemy, at(9, 3), 8, 5),
        ],
        vec![Civilian::press(CivilianId(1), at(7, 2))],
    );
    let mut s = SimState::mission(grid, 3, battle, 0);
    let order = ReplayCommand::Battle(Command::ShootPart {
        unit: UnitId(1),
        at: target,
    });
    apply(&mut s, &order).unwrap();
    let damage = sim::ranged::CARBINE.damage;
    let known = s.grid().iter().map(|(p, _)| p).filter(|&p| p != second);
    let mut partial = s.grid().observed_terrain(known);
    let forecast = partial.damage_chain(target, damage);
    assert_eq!(forecast.blasts.len(), 1);
    assert!(!burning(&partial, at(7, 2)));
    assert_eq!(
        s.impact_scrutiny(&forecast, s.shot_scrutiny()),
        BURST + EXPLOSION_ROUND - s.event_scrutiny()
    );
    let mut seen = s.grid().clone();
    let chain = seen.damage_chain(target, damage);
    assert_eq!(chain.blasts.len(), 2);
    let expected =
        s.event_scrutiny() + s.shot_scrutiny() + s.impact_scrutiny(&chain, s.shot_scrutiny());
    apply(&mut s, &order).unwrap();
    assert_eq!(s.event_scrutiny(), expected);
    assert_eq!(expected, 2 * BURST + EXPLOSION_ROUND + 2 * INJURY);
    assert_eq!(s.collateral(), &[(STALL_OWNER, 60), (UTILITY, 200)].into());
    assert!(burning(s.grid(), at(7, 2)));
    assert_eq!(s.rng_position(), 3);
}

#[test]
fn a_confirmed_blast_marks_an_in_sight_civilian_as_deliberate() {
    let mut s = tank_fight();
    hit_tank(&mut s);
    hit_tank(&mut s);
    let crowd = s.battle().unwrap().crowd();
    assert_eq!(crowd.harmed_on_purpose(), 1);
    assert_eq!(crowd.hurt(), 1);
}

#[test]
fn a_hidden_civilian_in_the_blast_stays_accidental() {
    let grid = map(
        8,
        6,
        1,
        &[
            (at(2, 2), tank(EmbeddedSystem::GasTank)),
            (at(2, 3), wall(20, None)),
        ],
    );
    let battle = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(7, 5), 10, 1),
        ],
        vec![Civilian::new(CivilianId(1), at(3, 3), Affiliation::Public)],
    );
    let mut s = SimState::mission(grid, 3, battle, 0);
    hit_tank(&mut s);
    hit_tank(&mut s);
    let crowd = s.battle().unwrap().crowd();
    assert_eq!(crowd.hurt(), 1);
    assert_eq!(crowd.harmed_on_purpose(), 0);
    assert_eq!(s.event_scrutiny(), BURST + EXPLOSION_ROUND + INJURY);
}

#[test]
fn earlier_attempts_keep_blast_harm_accidental() {
    let mut s = tank_fight().without_deliberate_area();
    hit_tank(&mut s);
    hit_tank(&mut s);
    assert_eq!(s.battle().unwrap().crowd().harmed_on_purpose(), 0);
    assert_eq!(s.event_scrutiny(), BURST + EXPLOSION_ROUND + INJURY);
}

#[test]
fn a_chain_blast_stays_accidental_even_when_the_first_was_confirmed() {
    let target = at(4, 2);
    let second = at(6, 2);
    let grid = map(
        10,
        5,
        1,
        &[
            (target, tank(EmbeddedSystem::GasTank)),
            (second, tank(EmbeddedSystem::GasTank)),
        ],
    );
    let battle = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 2), 10, 9).with_weapon(sim::ranged::CARBINE),
            Unit::new(UnitId(2), Side::Enemy, at(9, 3), 8, 5),
        ],
        vec![Civilian::press(CivilianId(1), at(7, 2))],
    );
    let mut s = SimState::mission(grid, 3, battle, 0);
    let order = ReplayCommand::Battle(Command::ShootPart {
        unit: UnitId(1),
        at: target,
    });
    apply(&mut s, &order).unwrap();
    apply(&mut s, &order).unwrap();
    let crowd = s.battle().unwrap().crowd();
    assert_eq!(crowd.hurt(), 1);
    assert_eq!(crowd.harmed_on_purpose(), 0);
}
