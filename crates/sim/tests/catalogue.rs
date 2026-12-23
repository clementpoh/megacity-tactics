//! The Catalogue's facts describe the units the game really fields (ADR 0050).
use sim::{
    battle::{Footprint, Unit, UnitKind, bulwark_study, large_stoker_study, vatborn_study},
    catalogue::{Card, Fact},
    grid::{Cloud, GridPos, Surface},
    replay::SimState,
    silt::silt,
    turn::UnitId,
};
use std::collections::BTreeSet;

fn creature(state: &SimState) -> Option<Unit> {
    let mut units = state.battle()?.units();
    units.find(|u| u.kind() != UnitKind::Standard).cloned()
}

#[test]
fn creature_cards_match_the_units_in_play() {
    let at = GridPos { x: 0, y: 0, z: 0 };
    let units = [
        Some(silt(UnitId(1), at, 3)),
        creature(&large_stoker_study()),
        creature(&bulwark_study()),
        creature(&vatborn_study()),
    ];
    for unit in units {
        let unit = unit.unwrap();
        let card = Card::of_unit(unit.kind()).unwrap();
        let has = |fact| card.lines().iter().any(|l| l.fact == fact);
        assert!(has(Fact::Hp(unit.hp())), "{card:?} hit points");
        assert_eq!(
            has(Fact::LargeBody),
            unit.footprint() == Footprint::Square,
            "{card:?} body"
        );
    }
}

#[test]
fn every_creature_surface_and_cloud_has_a_card() {
    use sim::battle::HeatOrgan;
    assert_eq!(Card::of_unit(UnitKind::Standard), None);
    let mapped: BTreeSet<_> = [
        UnitKind::Silt,
        UnitKind::Window,
        UnitKind::Stoker(HeatOrgan::Unknown),
        UnitKind::Bulwark,
        UnitKind::Vatborn,
    ]
    .into_iter()
    .filter_map(Card::of_unit)
    .chain([
        Card::of_surface(Surface::Water),
        Card::of_surface(Surface::ElectrifiedWater { rounds: 1 }),
        Card::of_surface(Surface::Fire { rounds: 1 }),
        Card::of_cloud(Cloud::Steam { rounds: 1 }),
        Card::Carbine,
    ])
    .collect();
    assert_eq!(mapped, Card::ALL.iter().copied().collect());
}
