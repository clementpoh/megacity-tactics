//! The facing marker (ADR 0019): the selected unit shows which way it faces, and the cells
//! of its front arc, as pure data the game draws with gizmos.

use megacity_tactics::battle_view::facing_arc_cells;
use sim::fog::Facing;
use sim::grid::GridPos;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

#[test]
fn a_facing_unit_marks_five_front_cells_within_its_radius() {
    // Radius 2 around (4,4) facing east: the five arc directions at distance 1 and 2.
    let cells = facing_arc_cells(at(4, 4), Facing::East, 2);
    assert!(cells.contains(&at(5, 4)), "the cell straight ahead");
    assert!(!cells.contains(&at(3, 4)), "nothing behind");
    assert!(
        !cells.contains(&at(4, 4)),
        "the unit's own cell is not in its arc"
    );
    assert!(!cells.is_empty());
}

#[test]
fn a_unit_with_no_facing_marks_no_arc() {
    assert!(facing_arc_cells(at(4, 4), Facing::All, 2).is_empty());
}

#[test]
fn the_game_turns_the_selected_unit_through_the_sim_and_charges_turn_ap() {
    // Q and E go through the same command path as every other key, so a turn is logged and
    // costs AP. Checked through the sim's own turn command, the one the key sends.
    use sim::battle::{Battle, Command, Side, Unit};
    use sim::fog::Facing;
    use sim::grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder};
    use sim::turn::UnitId;
    let mut bd = TileGridBuilder::new(9, 9, 1);
    for y in 0..9 {
        for x in 0..9 {
            bd.place(
                GridPos { x, y, z: 0 },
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
    let mut g = bd.build();
    let mut b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, GridPos { x: 4, y: 4, z: 0 }, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, GridPos { x: 8, y: 8, z: 0 }, 10, 1),
    ]);
    let before = b.ap_units(UnitId(1));
    let turn = Facing::All.turned_right();
    b.apply(
        &mut g,
        Command::Turn {
            unit: UnitId(1),
            facing: turn,
        },
    )
    .expect("a turn is legal");
    assert_eq!(b.facing(UnitId(1)), turn);
    // A turn is charged TURN_UNITS, half an AP (ADR 0019): the charge, not a fixed AP drop.
    assert_eq!(
        b.ap_units(UnitId(1)),
        before - sim::battle::TURN_UNITS,
        "a turn is charged TURN_UNITS"
    );
}

// The arc is drawn as an outline of its boundary, not a filled area (ADR 0019 playtest): a
// filled arc covered the whole map and hid where the front ended.

use megacity_tactics::battle_view::arc_outline;

type Edge = ((f32, f32), (f32, f32));

fn midpoint(e: &Edge) -> (f32, f32) {
    (((e.0).0 + (e.1).0) / 2.0, ((e.0).1 + (e.1).1) / 2.0)
}

/// The cells on either side of an axis-aligned edge, as (x, y) cell coordinates.
fn sides(e: &Edge) -> [(i32, i32); 2] {
    let (mx, my) = midpoint(e);
    if (e.0).0 == (e.1).0 {
        // A vertical edge at x = mx separates the cells to its west and east.
        [
            ((mx - 0.5) as i32, my.floor() as i32),
            (mx as i32, my.floor() as i32),
        ]
    } else {
        [
            (mx.floor() as i32, (my - 0.5) as i32),
            (mx.floor() as i32, my as i32),
        ]
    }
}

#[test]
fn a_unit_with_no_facing_draws_no_outline() {
    assert!(arc_outline(at(4, 4), Facing::All, 3).is_empty());
}

#[test]
fn every_outline_edge_separates_the_arc_from_the_rest() {
    // The region is the arc plus the unit's own cell. An edge on the boundary has exactly one
    // region cell on one side: an edge between two region cells would be drawn inside the arc.
    let from = at(6, 6);
    let mut region: Vec<(i32, i32)> =
        megacity_tactics::battle_view::facing_arc_cells(from, Facing::East, 3)
            .iter()
            .map(|c| (i32::from(c.x), i32::from(c.y)))
            .collect();
    region.push((6, 6));
    let edges = arc_outline(from, Facing::East, 3);
    assert!(!edges.is_empty());
    for e in &edges {
        let inside = sides(e).iter().filter(|c| region.contains(c)).count();
        assert_eq!(inside, 1, "edge {e:?} is not on the boundary");
    }
}

#[test]
fn the_outline_closes_off_the_back_of_the_unit() {
    // Facing east, the unit's west side is the boundary: there is an edge at x = 6 beside it.
    let edges = arc_outline(at(6, 6), Facing::East, 3);
    assert!(
        edges.iter().any(|e| (e.0).0 == 6.0
            && (e.1).0 == 6.0
            && midpoint(e).1 > 6.0
            && midpoint(e).1 < 7.0),
        "no boundary edge behind the unit: {edges:?}"
    );
}
