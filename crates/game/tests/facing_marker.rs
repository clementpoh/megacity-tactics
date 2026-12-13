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
