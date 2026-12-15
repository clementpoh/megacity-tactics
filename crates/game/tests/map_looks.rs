//! What the map view draws for each cell, and how civilians look. Pure functions, so no
//! window is needed; the live redraw follows `MapGrid` through these.

use megacity_tactics::battle_view::{CivilianState, civilian_look};
use megacity_tactics::{Layer, Look, Shade, Shape, SurfaceShade, cell_looks};
use sim::battle::{Command, Side, Unit};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::grid::GridPos;
use sim::prototype_map::{CONDUIT_AT, MARKET_GAS_AT, SPINE_GAS_AT, WATER_MAIN_AT, prototype_map};
use sim::replay::{Command as SimCommand, SimState, apply};
use sim::turn::UnitId;

fn part_look(g: &sim::grid::TileGrid, p: GridPos) -> Option<Look> {
    cell_looks(g, p)
        .into_iter()
        .find(|(layer, _)| *layer == Layer::Part)
        .map(|(_, look)| look)
}

#[test]
fn each_city_system_has_its_own_colour() {
    let g = prototype_map();
    let shades = [WATER_MAIN_AT, CONDUIT_AT, SPINE_GAS_AT, MARKET_GAS_AT].map(|p| part_look(&g, p));
    assert_eq!(
        shades,
        [
            Some(Look::Part(Shape::Block, Shade::WaterMain)),
            Some(Look::Part(Shape::Block, Shade::PowerConduit)),
            Some(Look::Part(Shape::Block, Shade::GasLine)),
            Some(Look::Part(Shape::Block, Shade::GasLine)),
        ]
    );
}

/// Break the water main on the prototype map: its cell draws as rubble under water.
#[test]
fn a_burst_main_draws_rubble_and_water() {
    let squad = UnitId(1);
    // Put the squad next to the main through the battle's own rules.
    let mut s = SimState::mission(
        prototype_map(),
        1,
        sim::battle::Battle::new(vec![
            Unit::new(squad, Side::Squad, GridPos { x: 11, y: 10, z: 0 }, 10, 9),
            Unit::new(
                UnitId(10),
                Side::Enemy,
                GridPos { x: 20, y: 18, z: 0 },
                8,
                1,
            ),
        ]),
        0,
    );
    for _ in 0..2 {
        let c = SimCommand::Battle(Command::AttackPart {
            unit: squad,
            at: WATER_MAIN_AT,
        });
        assert_eq!(apply(&mut s, &c), Ok(()));
    }
    let looks = cell_looks(s.grid(), WATER_MAIN_AT);
    assert!(looks.contains(&(Layer::Part, Look::Part(Shape::Heap, Shade::Rubble))));
    assert!(looks.contains(&(Layer::Surface, Look::Surface(SurfaceShade::Water))));
}

#[test]
fn civilians_look_calm_until_they_witness() {
    let c = Civilian::new(
        CivilianId(1),
        GridPos { x: 0, y: 0, z: 0 },
        Affiliation::Public,
    );
    let look = civilian_look(&c);
    assert_eq!(look.state, CivilianState::Calm);
    assert!(!look.staff);
    let staff = Civilian::new(
        CivilianId(2),
        GridPos { x: 0, y: 0, z: 0 },
        Affiliation::Faction(sim::grid::FactionId(2)),
    );
    assert!(civilian_look(&staff).staff);
}
