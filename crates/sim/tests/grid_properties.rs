//! Property tests for the tactical grid (AGENTS.md, "Testing").
//!
//! Each property is an invariant that must hold for any map and any damage sequence,
//! so proptest generates many random cases and shrinks any failure to a minimal one.

use proptest::prelude::*;
use sim::grid::{
    DamageOutcome, Embedded, EmbeddedSystem, FLOOD_RADIUS, FactionId, GridPos, MapPart, Material,
    PartKind, Surface, TileGrid, TileGridBuilder,
};
use sim::replay::{Command, SimState, replay};
use std::collections::BTreeMap;

const W: u16 = 6;
const D: u16 = 6;
const L: u8 = 2;

fn pos_strategy() -> impl Strategy<Value = GridPos> {
    // Include one step past each edge, so out-of-bounds positions are exercised too.
    (0..=W, 0..=D, 0..=L).prop_map(|(x, y, z)| GridPos { x, y, z })
}

fn kind_strategy() -> impl Strategy<Value = PartKind> {
    prop_oneof![
        Just(PartKind::Floor),
        Just(PartKind::Wall),
        Just(PartKind::Prop)
    ]
}

fn part_strategy() -> impl Strategy<Value = MapPart> {
    (
        kind_strategy(),
        prop::option::of(0u8..4),
        0u32..10_000,
        // Hit points of at least 1: a 0-hp part is refused by the builder, since
        // `damage` would never leave one on the map (ADR 0006).
        1u16..500,
        prop::option::of(embedded_strategy()),
    )
        .prop_map(|(kind, owner, value, hp, embedded)| MapPart {
            kind,
            material: Material::Concrete,
            owner: owner.map(FactionId),
            value,
            hp,
            embedded,
        })
}

fn embedded_strategy() -> impl Strategy<Value = Embedded> {
    (
        prop_oneof![
            Just(EmbeddedSystem::WaterMain),
            Just(EmbeddedSystem::PowerConduit),
            Just(EmbeddedSystem::GasLine),
        ],
        prop::option::of(0u8..4),
        0u32..10_000,
    )
        .prop_map(|(system, owner, value)| Embedded {
            system,
            owner: owner.map(FactionId),
            value,
        })
}

/// Parts to place on the map, and damage to apply in order.
type Scenario = (Vec<(GridPos, MapPart)>, Vec<(GridPos, u16)>);

/// Up to 60 random parts at random cells (later placements overwrite earlier ones),
/// plus up to 80 damage events at random positions, some outside the map.
fn scenario() -> impl Strategy<Value = Scenario> {
    (
        prop::collection::vec((pos_strategy(), part_strategy()), 0..60),
        prop::collection::vec((pos_strategy(), 0u16..600), 0..80),
    )
}

fn build((parts, _): &Scenario) -> TileGrid {
    let mut b = TileGridBuilder::new(W, D, L);
    for (p, part) in parts {
        b.place(*p, part.clone());
    }
    b.build()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// A part that is destroyed becomes rubble on that cell, and the rubble keeps no value,
    /// no embedded system and no hit points. A raised floor leaves a hole (ADR 0055).
    #[test]
    fn destroyed_parts_become_rubble((parts, hits) in scenario()) {
        let mut g = build(&(parts, hits.clone()));
        for (p, amount) in hits {
            let raised_floor = p.z > 0 && g.get(p).is_some_and(|c| c.kind == PartKind::Floor);
            if let DamageOutcome::Destroyed { .. } = g.damage(p, amount) {
                if raised_floor {
                    prop_assert_eq!(g.get(p), None);
                    continue;
                }
                let part = g.get(p).expect("destroyed cell must still hold rubble");
                prop_assert_eq!(part.kind, PartKind::Rubble);
                prop_assert_eq!(part.value, 0);
                prop_assert_eq!(part.hp, 0);
                prop_assert_eq!(part.embedded, None);
            }
        }
    }

    /// Each part reports `Destroyed` at most once. After that the cell is rubble,
    /// and rubble reports `NoPart`, so collateral is never counted twice.
    #[test]
    fn each_part_is_reported_destroyed_at_most_once((parts, hits) in scenario()) {
        let mut g = build(&(parts, hits.clone()));
        let mut destroyed_at: std::collections::BTreeMap<GridPos, u32> = Default::default();
        for (p, amount) in hits {
            if let DamageOutcome::Destroyed { .. } = g.damage(p, amount) {
                *destroyed_at.entry(p).or_insert(0) += 1;
            }
        }
        for count in destroyed_at.values() {
            prop_assert_eq!(*count, 1);
        }
    }

    /// Damage outside the map changes nothing and reports `NoPart`.
    #[test]
    fn out_of_bounds_damage_is_a_no_op(x in W..=u16::MAX, y in 0..=u16::MAX, z in 0..=u8::MAX, amount in 0u16..=u16::MAX) {
        let mut b = TileGridBuilder::new(W, D, L);
        b.place(GridPos { x: 0, y: 0, z: 0 }, MapPart {
            kind: PartKind::Wall,
            material: Material::Metal,
            owner: Some(FactionId(1)),
            value: 5,
            hp: 9,
            embedded: None,
        });
        let mut g = b.build();
        let before = g.clone();
        let far = GridPos { x, y, z };
        prop_assert_eq!(g.damage(far, amount), DamageOutcome::NoPart);
        for ((pa, a), (pb, b)) in g.iter().zip(before.iter()) {
            prop_assert_eq!(pa, pb);
            prop_assert_eq!(a, b);
        }
    }

    /// Water only lies on cells that hold it (floor or rubble), on the level of a water
    /// main that burst, within `FLOOD_RADIUS` steps of it. Without a burst main there is
    /// no water at all.
    #[test]
    fn water_stays_near_burst_mains_on_cells_that_hold_it((parts, hits) in scenario()) {
        let mut g = build(&(parts, hits.clone()));
        let mut bursts = Vec::new();
        for (p, amount) in hits {
            if let DamageOutcome::Destroyed { released: Some(e), .. } = g.damage(p, amount)
                && e.system == EmbeddedSystem::WaterMain
            {
                bursts.push(p);
            }
        }
        for (p, part) in g.iter() {
            if g.surface(p) != Some(Surface::Water) {
                continue;
            }
            let part = part.expect("water must lie on a part");
            prop_assert!(matches!(part.kind, PartKind::Floor | PartKind::Rubble));
            let near = bursts.iter().any(|b| {
                b.z == p.z && b.x.abs_diff(p.x) + b.y.abs_diff(p.y) <= FLOOD_RADIUS
            });
            prop_assert!(near, "water at {:?} with bursts {:?}", p, bursts);
        }
    }

    /// The collateral tally equals the owned value of every part that ended as rubble or a hole
    /// (its own value to its owner, its embedded system's value to that owner), counted
    /// once. The builder refuses rubble, so all rubble at the end was destroyed here.
    #[test]
    fn collateral_counts_each_destroyed_part_once((parts, hits) in scenario()) {
        let start = build(&(parts, hits.clone()));
        let log: Vec<Command> = hits
            .iter()
            .map(|&(at, amount)| Command::Damage { at, amount })
            .collect();
        let end = replay(SimState::new(start.clone(), 0), &log);
        let mut expected: BTreeMap<FactionId, u32> = BTreeMap::new();
        for ((p, before), (_, after)) in start.iter().zip(end.grid().iter()) {
            let Some(before) = before else { continue };
            if after.is_some_and(|after| after.kind != PartKind::Rubble) {
                continue;
            }
            let embedded = before.embedded.map(|e| (e.owner, e.value));
            for (owner, value) in [(before.owner, before.value)].into_iter().chain(embedded) {
                if let Some(owner) = owner {
                    *expected.entry(owner).or_insert(0) += value;
                }
            }
            prop_assert!(before.kind != PartKind::Rubble, "{:?} started as rubble", p);
        }
        prop_assert_eq!(end.collateral(), &expected);
    }

    /// Damage never increases a part's hit points.
    #[test]
    fn damage_never_restores_hp((parts, hits) in scenario()) {
        let mut g = build(&(parts, hits.clone()));
        for (p, amount) in hits {
            let before = g.get(p).map(|part| part.hp);
            let _ = g.damage(p, amount);
            let after = g.get(p).map(|part| part.hp);
            if let (Some(b), Some(a)) = (before, after) {
                prop_assert!(a <= b);
            }
        }
    }
}
