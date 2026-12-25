//! Oil, leaking gas and sprinkler foam (ADR 0010 and 0026, amended 2026-12-25).

use proptest::prelude::*;
use sim::battle::{Battle, BattleError, Command, Side, Unit};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::events::{Event, apply_with_events};
use sim::grid::{
    BlastProfile, Cloud, DamageOutcome, Device, Embedded, EmbeddedSystem, FOAM_ROUNDS, FactionId,
    GAS_FLASH, GAS_LEAK_ROUNDS, GAS_TANK_BLAST, GridPos, MapPart, Material, OIL_FIRE_ROUNDS,
    OIL_FIREBALL, PartKind, Surface, TANK_HP, TileGrid, TileGridBuilder,
};
use sim::los::{Obstruction, trace, trace_shot};
use sim::replay::{Command as ReplayCommand, SimState, apply};
use sim::turn::UnitId;

const STALL_OWNER: FactionId = FactionId(1);
const UTILITY: FactionId = FactionId(3);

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

fn wall(hp: u16, system: Option<EmbeddedSystem>) -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: Some(STALL_OWNER),
        value: 20,
        hp,
        embedded: system.map(|system| Embedded {
            system,
            owner: Some(UTILITY),
            value: 50,
        }),
    }
}

fn tank(system: EmbeddedSystem) -> MapPart {
    MapPart {
        kind: PartKind::Prop,
        material: Material::Metal,
        owner: Some(STALL_OWNER),
        value: 30,
        hp: TANK_HP,
        embedded: Some(Embedded {
            system,
            owner: Some(UTILITY),
            value: 100,
        }),
    }
}

/// A `w` x `d` concrete floor on `levels` levels, with `parts` placed over it.
fn map(w: u16, d: u16, levels: u8, parts: &[(GridPos, MapPart)]) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, levels);
    for z in 0..levels {
        for y in 0..d {
            for x in 0..w {
                b.place(GridPos { x, y, z }, floor());
            }
        }
    }
    for (p, part) in parts {
        b.place(*p, part.clone());
    }
    b.build()
}

const SYSTEM_HP: u16 = 8;

fn oil(g: &TileGrid) -> Vec<GridPos> {
    covered(g, |s| s == Surface::Oil)
}
fn lit(g: &TileGrid) -> Vec<GridPos> {
    covered(g, |s| matches!(s, Surface::BurningOil { .. }))
}
fn foam(g: &TileGrid) -> Vec<GridPos> {
    covered(g, |s| matches!(s, Surface::Foam { .. }))
}
fn covered(g: &TileGrid, is: impl Fn(Surface) -> bool) -> Vec<GridPos> {
    g.iter()
        .map(|(p, _)| p)
        .filter(|&p| g.surface(p).is_some_and(&is))
        .collect()
}
fn gas(g: &TileGrid) -> Vec<GridPos> {
    g.iter()
        .map(|(p, _)| p)
        .filter(|&p| matches!(g.cloud(p), Some(Cloud::Gas { .. })))
        .collect()
}
/// A blast that lights one cell and harms nothing.
const MATCH: BlastProfile = BlastProfile {
    radius: 0,
    source_damage: 0,
    area_damage: 0,
    unit_damage: 0,
    fire: true,
};
fn barrel() -> MapPart {
    MapPart {
        hp: 4,
        ..tank(EmbeddedSystem::OilBarrel)
    }
}

#[test]
fn a_shot_oil_barrel_spills_and_a_spark_then_lights_the_whole_slick() {
    let mut g = map(9, 5, 1, &[(at(2, 2), barrel()), (at(4, 2), barrel())]);
    assert!(g.damage_chain(at(2, 2), 4).blasts.is_empty());
    assert_eq!(oil(&g).len(), 5);
    g.damage_chain(at(4, 2), 4);
    assert_eq!(oil(&g).len(), 9, "the two slicks share a cell");
    let end = at(5, 2);
    g.explode(end, MATCH);
    assert_eq!((oil(&g).len(), lit(&g).len()), (0, 9));
    assert_eq!(
        g.surface(at(1, 2)),
        Some(Surface::BurningOil {
            rounds: OIL_FIRE_ROUNDS
        })
    );
    for _ in 1..OIL_FIRE_ROUNDS {
        g.tick_surfaces();
        assert_eq!(lit(&g).len(), 9);
    }
    g.tick_surfaces();
    assert!(lit(&g).is_empty(), "the fuel is spent");
}

#[test]
fn burning_oil_hides_what_is_in_it_and_behind_it_until_foam_covers_it() {
    // Three heads, so that their foam covers the whole row.
    let heads = [at(3, 4), at(4, 4), at(5, 4)];
    let sprinkler = wall(SYSTEM_HP, Some(EmbeddedSystem::Sprinkler));
    let mut parts = heads.map(|p| (p, sprinkler.clone())).to_vec();
    parts.push((at(4, 2), barrel()));
    let mut g = map(9, 5, 1, &parts);
    g.damage_chain(at(4, 2), 4);
    let sees = |g: &TileGrid, a, b| {
        let seen = trace(g, a, b).is_ok();
        assert_eq!(seen, trace(g, b, a).is_ok(), "{a:?} and {b:?}");
        seen
    };
    let (west, east) = (at(0, 2), at(8, 2));
    assert!(
        sees(&g, west, east),
        "oil that is not burning hides nothing"
    );
    g.explode(at(4, 2), MATCH);
    assert!(!sees(&g, west, east), "behind it");
    assert!(!sees(&g, west, at(4, 2)), "in it");
    assert_eq!(trace(&g, west, east), Err(Obstruction::Smoke(at(3, 2))));
    assert!(
        sees(&g, at(2, 2), at(3, 2)),
        "neighbours still see each other"
    );
    assert!(sees(&g, at(0, 0), at(8, 0)), "past it");
    assert!(trace_shot(&g, west, east).is_ok(), "a bullet flies through");
    // Plain fire has no such smoke.
    g.explode(at(1, 0), MATCH);
    assert!(sees(&g, at(0, 0), at(8, 0)));
    for p in heads {
        g.damage_chain(p, SYSTEM_HP);
    }
    assert!(sees(&g, west, east), "foam puts out the row");
}

#[test]
fn an_oil_barrel_that_fire_breaks_bursts_and_lands_burning() {
    let mut g = map(7, 5, 1, &[(at(3, 2), barrel())]);
    g.explode(at(2, 2), MATCH);
    let tick = g.tick_surfaces();
    assert_eq!(tick.blasts.len(), 1);
    assert_eq!(tick.blasts[0].profile, OIL_FIREBALL);
    assert_eq!((lit(&g).len(), oil(&g).len()), (5, 0));
}

#[test]
fn an_oil_line_spills_two_steps_and_water_neither_lifts_nor_douses_it() {
    let mut g = map(
        9,
        7,
        1,
        &[
            (at(3, 3), wall(SYSTEM_HP, Some(EmbeddedSystem::OilLine))),
            (at(5, 3), wall(SYSTEM_HP, Some(EmbeddedSystem::WaterMain))),
        ],
    );
    g.damage_chain(at(3, 3), SYSTEM_HP);
    let slick = oil(&g);
    assert!(slick.contains(&at(1, 3)) && slick.contains(&at(3, 1)) && !slick.contains(&at(5, 3)));
    g.explode(at(1, 3), MATCH);
    let burning = lit(&g);
    assert_eq!(burning, slick);
    g.damage_chain(at(5, 3), SYSTEM_HP);
    assert_eq!(lit(&g), burning);
    assert_eq!(g.surface(at(6, 3)), Some(Surface::Water));
}

#[test]
fn oil_doubles_a_step_and_rubble_under_it_costs_no_more() {
    let mut g = map(5, 5, 1, &[(at(2, 2), barrel())]);
    g.damage_chain(at(2, 2), 4);
    let cost = |to| sim::path::step_cost(&g, at(1, 1), to);
    assert_eq!(cost(at(2, 1)), Some(8));
    assert_eq!(cost(at(2, 2)), Some(12), "rubble and oil together");
    assert_eq!(cost(at(0, 1)), Some(4));
}

#[test]
fn a_cut_conduit_lights_the_oil_beside_it() {
    let mut g = map(
        6,
        5,
        1,
        &[
            (at(2, 2), barrel()),
            (
                at(4, 2),
                wall(SYSTEM_HP, Some(EmbeddedSystem::PowerConduit)),
            ),
        ],
    );
    g.damage_chain(at(2, 2), 4);
    g.damage_chain(at(4, 2), SYSTEM_HP);
    assert_eq!(lit(&g).len(), 5);
}

#[test]
fn a_damaged_gas_tank_leaks_two_steps_and_then_stands_empty() {
    let mut g = map(9, 9, 1, &[(at(4, 4), tank(EmbeddedSystem::GasTank))]);
    let hit = g.damage_chain(at(4, 4), 4);
    assert_eq!(hit.leaks, [at(4, 4)]);
    assert!(gas(&g).is_empty(), "the round is the warning");
    let mut sizes = vec![];
    let mut spent = vec![];
    for _ in 0..GAS_LEAK_ROUNDS {
        let tick = g.tick_surfaces();
        sizes.push(gas(&g).len());
        spent.extend(tick.isolated);
    }
    assert_eq!(sizes, [4, 12, 12]);
    assert_eq!(spent.len(), 1, "the lost gas is billed once");
    assert_eq!(g.get(at(4, 4)).map(|p| (p.hp, p.embedded)), Some((4, None)));
    g.tick_surfaces();
    assert_eq!(gas(&g).len(), 12);
    g.tick_surfaces();
    assert!(gas(&g).is_empty());
    assert!(g.damage_chain(at(4, 4), 4).blasts.is_empty());
}

#[test]
fn a_shut_valve_stops_a_leak() {
    let mut b = TileGridBuilder::new(5, 3, 1);
    for y in 0..3 {
        for x in 0..5 {
            b.place(at(x, y), floor());
        }
    }
    b.place(at(2, 0), wall(SYSTEM_HP, Some(EmbeddedSystem::GasLine)));
    b.device(at(1, 1), Device::Shutoff(at(2, 0)));
    let g = b.build();
    let fight = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(4, 2), 10, 1),
    ]);
    let mut s = SimState::mission(g, 0, fight, 0);
    apply(
        &mut s,
        &ReplayCommand::Damage {
            at: at(2, 0),
            amount: 4,
        },
    )
    .unwrap();
    assert_eq!(s.grid().leaking(at(2, 0)), Some(GAS_LEAK_ROUNDS));
    let order = |c| ReplayCommand::Battle(c);
    apply(
        &mut s,
        &order(Command::Interact {
            unit: UnitId(1),
            at: at(1, 1),
        }),
    )
    .unwrap();
    for _ in 0..4 {
        apply(&mut s, &order(Command::EndTurn)).unwrap();
    }
    assert!(gas(s.grid()).is_empty());
}

#[test]
fn a_lit_cloud_goes_off_at_once_and_hurts_everyone_in_it_but_no_wall() {
    let leak = |g: &mut TileGrid| {
        g.damage_chain(at(4, 4), 4);
        g.tick_surfaces();
        g.tick_surfaces();
    };
    let mut g = map(
        9,
        9,
        1,
        &[
            (at(4, 4), tank(EmbeddedSystem::GasTank)),
            (at(4, 1), wall(20, None)),
        ],
    );
    leak(&mut g);
    let mut cloud = gas(&g);
    cloud.sort();
    let flash = g.explode(at(2, 4), MATCH);
    let [_, blast] = &flash.blasts[..] else {
        panic!("the match and one flash: {:?}", flash.blasts)
    };
    assert_eq!((blast.profile, &blast.area), (GAS_FLASH, &cloud));
    assert!(flash.outcomes.is_empty(), "no part is damaged");
    assert!(gas(&g).is_empty());
    let mut burnt = covered(&g, Surface::burns);
    burnt.sort();
    assert_eq!(burnt, cloud);
}

#[test]
fn a_leak_that_reaches_a_fire_catches_units_and_bystanders() {
    let mut g = map(9, 3, 1, &[(at(4, 1), tank(EmbeddedSystem::GasTank))]);
    // The fire is two steps from the tank, so the gas needs two rounds to find it.
    g.explode(at(2, 1), MATCH);
    g.damage_chain(at(4, 1), 4);
    let near = Unit::new(UnitId(1), Side::Squad, at(5, 1), 10, 9);
    let far = Unit::new(UnitId(2), Side::Enemy, at(8, 0), 10, 1);
    let captive = Civilian::new(CivilianId(1), at(4, 0), Affiliation::Public);
    let mut battle = Battle::with_civilians(vec![near, far], vec![captive]);
    battle.set_beat(UnitId(2), vec![at(8, 0)]).ok();
    let mut s = SimState::mission(g, 0, battle, 0);
    let end = ReplayCommand::Battle(Command::EndTurn);
    for _ in 0..2 {
        apply(&mut s, &end).unwrap();
    }
    assert_eq!(gas(s.grid()).len(), 4);
    assert_eq!(s.battle().unwrap().unit(UnitId(1)).unwrap().hp(), 10);
    let mut heard = false;
    for _ in 0..2 {
        apply(&mut s, &end).unwrap();
        heard |= gas(s.grid()).is_empty();
    }
    assert!(heard);
    let hp = |id| s.battle().unwrap().unit(UnitId(id)).unwrap().hp();
    assert!(hp(1) <= 10 - GAS_FLASH.unit_damage);
    assert_eq!(hp(2), 10);
    assert!(s.event_scrutiny() >= sim::scrutiny::EXPLOSION_ROUND);
}

#[test]
fn foam_smothers_everything_and_nothing_burns_through_it() {
    let sprinkler = wall(SYSTEM_HP, Some(EmbeddedSystem::Sprinkler));
    let mut g = map(
        9,
        5,
        1,
        &[
            (at(4, 2), barrel()),
            (at(2, 2), sprinkler),
            (at(0, 2), wall(SYSTEM_HP, Some(EmbeddedSystem::WaterMain))),
        ],
    );
    g.damage_chain(at(4, 2), 4);
    g.damage_chain(at(0, 2), SYSTEM_HP);
    g.explode(at(5, 2), MATCH);
    assert_eq!(lit(&g).len(), 5);
    g.damage_chain(at(2, 2), SYSTEM_HP);
    let safe = foam(&g);
    assert!(safe.contains(&at(4, 2)) && safe.contains(&at(1, 2)) && safe.contains(&at(2, 0)));
    assert!(safe.iter().all(|&p| g.cloud(p).is_none()), "no steam");
    g.explode(at(3, 2), GAS_TANK_BLAST);
    assert_eq!(foam(&g), safe);
    for _ in 0..FOAM_ROUNDS {
        g.tick_surfaces();
    }
    assert!(foam(&g).is_empty());
    assert_eq!(g.surface(at(1, 2)), None, "what it covered is gone");
}

#[test]
fn fire_beside_a_sprinkler_sets_it_off_once() {
    let sprinkler = wall(20, Some(EmbeddedSystem::Sprinkler));
    let mut g = map(7, 5, 1, &[(at(3, 2), sprinkler)]);
    g.explode(at(1, 2), MATCH);
    assert!(g.tick_surfaces().sprinklers.is_empty(), "two steps away");
    g.explode(at(2, 2), MATCH);
    let tick = g.tick_surfaces();
    assert_eq!(tick.sprinklers, [at(3, 2)]);
    assert!(tick.outcomes.is_empty() && tick.isolated.is_empty());
    assert!(covered(&g, Surface::burns).is_empty());
    assert!(!g.sprinkler_ready(at(3, 2)));
}

#[test]
fn a_sprinkler_control_works_once_and_reports_it() {
    let mut b = TileGridBuilder::new(5, 3, 1);
    for y in 0..3 {
        for x in 0..5 {
            b.place(at(x, y), floor());
        }
    }
    b.place(at(2, 0), wall(20, Some(EmbeddedSystem::Sprinkler)));
    b.device(at(1, 1), Device::Sprinkler(at(2, 0)));
    let fight = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(4, 2), 10, 1),
    ]);
    let mut s = SimState::mission(b.build(), 0, fight, 0);
    let press = ReplayCommand::Battle(Command::Interact {
        unit: UnitId(1),
        at: at(1, 1),
    });
    let events = apply_with_events(&mut s, &press).unwrap();
    assert!(events.contains(&Event::Sprinkler { at: at(2, 0) }));
    assert!(!foam(s.grid()).is_empty());
    assert_eq!(s.event_scrutiny(), 0);
    let again = apply(&mut s, &press).unwrap_err();
    assert_eq!(
        again,
        sim::replay::StepError::Battle(BattleError::Unavailable)
    );
}

#[test]
fn an_old_start_leaks_nothing() {
    let g = map(5, 5, 1, &[(at(2, 2), tank(EmbeddedSystem::GasTank))]);
    let mut s = SimState::new(g, 0).without_spills();
    apply(
        &mut s,
        &ReplayCommand::Damage {
            at: at(2, 2),
            amount: 4,
        },
    )
    .unwrap();
    assert_eq!(s.grid().leaking(at(2, 2)), None);
}

proptest! {
    /// One spark lights every cell of a slick and sets off every cell of a cloud, each in
    /// exactly one flash, and leaves no gas beside a flame.
    #[test]
    fn one_spark_lights_all_of_it_once(
        spots in prop::collection::btree_set((0u16..9, 0u16..9), 1..6),
        kinds in prop::collection::vec(0u8..3, 6),
        spark in (0u16..9, 0u16..9),
    ) {
        let parts: Vec<_> = spots
            .iter()
            .zip(kinds)
            .map(|(&(x, y), kind)| {
                (at(x, y), match kind {
                    0 => barrel(),
                    1 => tank(EmbeddedSystem::GasTank),
                    _ => wall(20, None),
                })
            })
            .collect();
        let mut g = map(9, 9, 1, &parts);
        for (p, part) in &parts {
            if part.embedded.is_some() {
                g.damage_chain(*p, 4);
            }
        }
        g.tick_surfaces();
        g.tick_surfaces();
        let clouds = gas(&g);
        let damage = g.explode(at(spark.0, spark.1), MATCH);
        let flashed: Vec<GridPos> = damage
            .blasts
            .iter()
            .filter(|b| b.profile == GAS_FLASH)
            .flat_map(|b| b.area.clone())
            .collect();
        let once: std::collections::BTreeSet<_> = flashed.iter().copied().collect();
        prop_assert_eq!(once.len(), flashed.len());
        prop_assert!(once.iter().all(|p| clouds.contains(p)));
        for p in lit(&g) {
            for q in sim::grid::neighbours_on_level(p) {
                prop_assert_ne!(g.surface(q), Some(Surface::Oil));
            }
        }
        for p in gas(&g) {
            prop_assert!(!g.surface(p).is_some_and(Surface::burns));
        }
        prop_assert!(damage.outcomes.iter().all(|(_, o)| !matches!(o, DamageOutcome::NoPart)));
    }
}
