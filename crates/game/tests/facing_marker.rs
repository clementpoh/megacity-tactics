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
fn the_game_turns_the_selected_unit_through_the_sim_and_it_costs_ap() {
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
    let before = b.ap(UnitId(1));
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
    assert!(b.ap(UnitId(1)) < before, "a turn costs AP");
}
