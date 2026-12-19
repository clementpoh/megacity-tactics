//! Civilians flee chaos toward map exits (ADR 0008, amended): who flees, where they
//! go, what they avoid, and what they still see on the way.

use proptest::prelude::*;
use sim::battle::{Battle, Command, Side, Unit};
use sim::civilians::{
    Affiliation, Awareness, CIVILIAN_STEPS, Civilian, CivilianId, FLEE_RADIUS, Movement,
};
use sim::grid::{
    Embedded, EmbeddedSystem, GridPos, MapPart, Material, PartKind, Surface, TileGrid,
    TileGridBuilder,
};
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn part(kind: PartKind, embedded: Option<EmbeddedSystem>) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 10,
        hp: 5,
        embedded: embedded.map(|system| Embedded {
            system,
            owner: None,
            value: 0,
        }),
    }
}

/// A `w` x `d` floor with `walls`, `exits`, and a city system in a wall at each of
/// `bursts`, which is then destroyed so its surface is on the map.
fn map(
    w: u16,
    d: u16,
    walls: &[GridPos],
    exits: &[GridPos],
    bursts: &[(GridPos, EmbeddedSystem)],
) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, 1);
    for y in 0..d {
        for x in 0..w {
            b.place(at(x, y), part(PartKind::Floor, None));
        }
    }
    for p in walls {
        b.place(*p, part(PartKind::Wall, None));
    }
    for (p, system) in bursts {
        b.place(*p, part(PartKind::Wall, Some(*system)));
    }
    for p in exits {
        b.exit(*p);
    }
    let mut g = b.build();
    for (p, _) in bursts {
        let _ = g.damage(*p, 99);
    }
    g
}

/// A battle whose units stand out of the way in the bottom-right corner.
fn battle(w: u16, d: u16, civilians: &[(u16, GridPos)]) -> Battle {
    Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(w - 1, d - 1), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(w - 2, d - 1), 10, 5),
        ],
        civilians
            .iter()
            .map(|(id, p)| Civilian::new(CivilianId(*id), *p, Affiliation::Public))
            .collect(),
    )
}

/// End both units' turns: one round, so one civilian phase.
fn round(b: &mut Battle, g: &mut TileGrid) {
    for _ in 0..2 {
        assert!(b.apply(g, Command::EndTurn).is_ok());
    }
}

fn civilian(b: &Battle, id: u16) -> Option<Civilian> {
    b.crowd().get(CivilianId(id)).copied()
}

#[test]
fn a_civilian_near_fire_flees_to_an_exit_and_leaves() {
    // A gas line at (5, 0) sets (5, 1) alight; the civilian at (5, 3) is 2 tiles away.
    let mut g = map(
        9,
        9,
        &[],
        &[at(0, 3)],
        &[(at(5, 0), EmbeddedSystem::GasLine)],
    );
    let mut b = battle(9, 9, &[(1, at(5, 3))]);
    round(&mut b, &mut g);
    let c = civilian(&b, 1).unwrap();
    assert_eq!(c.movement(), Movement::Fleeing);
    assert_eq!(
        c.pos(),
        at(3, 3),
        "{CIVILIAN_STEPS} tiles toward the exit at (0, 3)"
    );
    round(&mut b, &mut g);
    round(&mut b, &mut g);
    assert_eq!(civilian(&b, 1), None, "it left from the exit");
    assert_eq!(b.crowd().evacuated().len(), 1);
}

#[test]
fn a_civilian_further_than_the_flee_radius_stays() {
    // A wall row at y = 6 hides the enemy, so the civilian does not flee it as a witness.
    let wall: Vec<GridPos> = (0..9).map(|x| at(x, 6)).collect();
    let mut g = map(
        9,
        9,
        &wall,
        &[at(0, 3)],
        &[(at(5, 0), EmbeddedSystem::GasLine)],
    );
    // Fire at (5, 1): (5, 1 + FLEE_RADIUS + 1) is one tile too far.
    let far = at(5, 2 + FLEE_RADIUS);
    let mut b = battle(9, 9, &[(1, far)]);
    round(&mut b, &mut g);
    let c = civilian(&b, 1).unwrap();
    assert_eq!(c.movement(), Movement::Staying);
    assert_eq!(c.pos(), far);
}

#[test]
fn flood_water_and_electrified_water_are_hazards_too() {
    for system in [EmbeddedSystem::WaterMain, EmbeddedSystem::PowerConduit] {
        // The conduit case needs water to electrify: a main beside it.
        let mut bursts = vec![(at(4, 0), EmbeddedSystem::WaterMain)];
        if system == EmbeddedSystem::PowerConduit {
            bursts.push((at(5, 0), system));
        }
        let mut g = map(9, 9, &[], &[at(8, 4)], &bursts);
        let mut b = battle(9, 9, &[(1, at(4, 4))]);
        round(&mut b, &mut g);
        let c = civilian(&b, 1).unwrap();
        assert_eq!(c.movement(), Movement::Fleeing, "{system:?}");
    }
}

#[test]
fn fleeing_civilians_route_around_hazards() {
    // Water from a main at (2, 0) covers (2, 1) and (2, 2) among others; the straight
    // way from (0, 1) to the exit at (4, 1) runs through it, so the route goes round
    // the bottom of the pool.
    let mut g = map(
        5,
        6,
        &[],
        &[at(4, 1)],
        &[(at(2, 0), EmbeddedSystem::WaterMain)],
    );
    let wet: Vec<GridPos> = g
        .iter()
        .map(|(p, _)| p)
        .filter(|p| g.surface(*p) == Some(Surface::Water))
        .collect();
    let mut b = battle(5, 6, &[(1, at(0, 1))]);
    for _ in 0..6 {
        round(&mut b, &mut g);
        if let Some(c) = civilian(&b, 1) {
            assert!(
                !wet.contains(&c.pos()),
                "stepped into water at {:?}",
                c.pos()
            );
        }
    }
    assert_eq!(civilian(&b, 1), None, "it still got out");
}

#[test]
fn listed_exits_replace_the_map_edge() {
    // (0, 2) is an edge tile but not an exit, so the civilian walks past it to (4, 2).
    let mut g = map(5, 5, &[], &[at(4, 2)], &[]);
    let mut b2 = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(4, 4), 10, 5),
        ],
        vec![Civilian::new(CivilianId(1), at(0, 2), Affiliation::Public)],
    );
    b2.apply(
        &mut g,
        Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(1),
        },
    )
    .unwrap();
    round(&mut b2, &mut g);
    let c = civilian(&b2, 1).unwrap();
    assert_ne!(
        c.pos(),
        at(0, 2),
        "not an exit, so it did not leave from there"
    );
    assert!(g.is_exit(at(4, 2)) && !g.is_exit(at(0, 2)));
}

#[test]
fn ties_between_exits_go_to_the_lowest_cell() {
    // Exits at (0, 2) and (4, 2) are both 2 away; (0, 2) is the lower cell.
    let mut g = map(
        5,
        5,
        &[],
        &[at(4, 2), at(0, 2)],
        &[(at(2, 4), EmbeddedSystem::GasLine)],
    );
    let mut b = battle(5, 5, &[(1, at(2, 2))]);
    round(&mut b, &mut g);
    assert_eq!(civilian(&b, 1).map(|c| c.pos()), Some(at(0, 2)));
}

#[test]
fn with_no_exit_reachable_a_civilian_backs_away_from_the_hazard() {
    // A room walled off from its only exit. Fire at (1, 1) from a gas line at (0, 1);
    // the civilian at (2, 1) moves away from it.
    let walls: Vec<GridPos> = (0..5).map(|y| at(5, y)).collect();
    let mut g = map(
        7,
        5,
        &walls,
        &[at(6, 2)],
        &[(at(0, 1), EmbeddedSystem::GasLine)],
    );
    // The units wait outside the room, out of sight, so the civilian flees only the fire
    // (a witness would run from the enemy it saw instead, ADR 0025).
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(6, 4), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(6, 0), 10, 5),
        ],
        vec![Civilian::new(CivilianId(1), at(2, 1), Affiliation::Public)],
    );
    round(&mut b, &mut g);
    let c = civilian(&b, 1).unwrap();
    assert_eq!(c.movement(), Movement::Fleeing);
    assert_eq!(c.awareness(), Awareness::Unaware);
    let from_fire = |p: GridPos| p.x.abs_diff(1) + p.y.abs_diff(1);
    assert!(
        from_fire(c.pos()) > from_fire(at(2, 1)),
        "moved to {:?}",
        c.pos()
    );
}

#[test]
fn a_fleeing_civilian_who_runs_into_view_becomes_a_witness() {
    // The enemy stands behind a wall line at y = 3 that hides the civilian. Fleeing
    // south-east to the exit takes it round the wall's end, into the enemy's view.
    let walls: Vec<GridPos> = (0..4).map(|x| at(x, 3)).collect();
    let mut g = map(
        7,
        7,
        &walls,
        &[at(6, 6)],
        &[(at(1, 0), EmbeddedSystem::GasLine)],
    );
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 6), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(1, 5), 10, 5)
                .with_kind(sim::battle::UnitKind::Window),
        ],
        vec![Civilian::new(CivilianId(1), at(1, 2), Affiliation::Public)],
    );
    assert_eq!(
        civilian(&b, 1).map(|c| c.awareness()),
        Some(Awareness::Unaware)
    );
    for _ in 0..3 {
        round(&mut b, &mut g);
    }
    let seen = b
        .crowd()
        .present()
        .iter()
        .chain(b.crowd().evacuated())
        .find(|c| c.id() == CivilianId(1))
        .map(|c| c.awareness());
    assert_eq!(seen, Some(Awareness::Witness));
}

proptest! {
    /// A civilian never steps into a hazard: after every round, each civilian either
    /// stands where it stood, or on a cell with no fire or water.
    #[test]
    fn civilians_never_step_into_a_hazard(
        mains in prop::collection::vec((0u16..8, 0u16..8), 0..3),
        gas in prop::collection::vec((0u16..8, 0u16..8), 0..2),
        people in prop::collection::vec((0u16..8, 0u16..8), 1..6),
    ) {
        let bursts: Vec<(GridPos, EmbeddedSystem)> = mains
            .into_iter()
            .map(|(x, y)| (at(x, y), EmbeddedSystem::WaterMain))
            .chain(gas.into_iter().map(|(x, y)| (at(x, y), EmbeddedSystem::GasLine)))
            .collect();
        let mut g = map(10, 10, &[], &[at(0, 9), at(9, 0)], &bursts);
        let civilians: Vec<(u16, GridPos)> = people
            .into_iter()
            .enumerate()
            .map(|(i, (x, y))| (i as u16, at(x, y)))
            .collect();
        let mut b = battle(10, 10, &civilians);
        for _ in 0..6 {
            let before: Vec<Civilian> = b.crowd().present().to_vec();
            let hazard: Vec<GridPos> = g
                .iter()
                .map(|(p, _)| p)
                .filter(|p| matches!(
                    g.surface(*p),
                    Some(Surface::Water | Surface::Fire { .. } | Surface::ElectrifiedWater { .. })
                ))
                .collect();
            round(&mut b, &mut g);
            for c in b.crowd().present() {
                let was = before.iter().find(|o| o.id() == c.id()).map(|o| o.pos());
                prop_assert!(
                    was == Some(c.pos()) || !hazard.contains(&c.pos()),
                    "civilian {:?} stepped into a hazard at {:?}", c.id(), c.pos()
                );
            }
        }
    }
}
