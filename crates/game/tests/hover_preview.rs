//! The hover preview (docs/design/interface/tactical-ux.md, "Hover preview"): what a hovered cell would do, from
//! the same sim calls the click uses. It must agree with the click cell for cell.

use megacity_tactics::hover::{HoverPreview, preview_for_cell};
use sim::battle::{Battle, Command, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder};
use sim::turn::UnitId;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn floor(w: u16, h: u16) -> sim::grid::TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(
                at(x, y),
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
    b.build()
}

#[test]
fn a_reachable_cell_previews_the_route_and_the_ap_left() {
    let g = floor(9, 9);
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 4), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    match preview_for_cell(&g, &b, at(6, 4)) {
        HoverPreview::Move { steps, ap_left } => {
            assert_eq!(
                steps.last(),
                Some(&at(6, 4)),
                "the route ends at the hovered cell"
            );
            assert_eq!(steps.len(), 2, "two single steps east");
            assert_eq!(ap_left, 2, "4 AP minus two steps of 1 AP");
        }
        other => panic!("expected a move preview, got {other:?}"),
    }
}

#[test]
fn the_preview_agrees_with_the_click_on_every_cell() {
    // The click may issue one command or a route of moves (commands_for_click). The preview
    // is a move exactly when the click issues at least one move, and every move the click
    // issues is one the battle accepts in turn. A preview never promises what a click refuses.
    let g = floor(7, 7);
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(3, 3), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(6, 6), 10, 1),
    ]);
    for y in 0..7 {
        for x in 0..7 {
            let cell = at(x, y);
            let previewed = matches!(preview_for_cell(&g, &b, cell), HoverPreview::Move { .. });
            let commands = megacity_tactics::battle_input::commands_for_click(&g, &b, cell);
            let clicked_moves = !commands.is_empty()
                && commands.iter().all(|c| matches!(c, Command::Move { .. }))
                && accepted_in_turn(&g, &b, &commands);
            assert_eq!(
                previewed, clicked_moves,
                "cell {cell:?}: preview and click disagree"
            );
        }
    }
}

/// Whether the battle accepts each command in turn, from the state after the one before.
fn accepted_in_turn(grid: &sim::grid::TileGrid, battle: &Battle, commands: &[Command]) -> bool {
    let mut b = battle.clone();
    let mut g = grid.clone();
    commands.iter().all(|c| b.apply(&mut g, *c).is_ok())
}

#[test]
fn a_cell_out_of_reach_is_refused_with_no_route() {
    let g = floor(9, 9);
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 8), 10, 1),
    ]);
    assert!(matches!(
        preview_for_cell(&g, &b, at(8, 0)),
        HoverPreview::Unreachable
    ));
}

#[test]
fn a_blocked_cell_is_never_previewed_as_a_move() {
    // A wall the unit cannot cross: the click issues nothing for it, so the preview must not
    // offer a move there. This is the case a route-less preview would get wrong.
    use sim::grid::{MapPart, Material, PartKind, TileGridBuilder};
    let mut bd = TileGridBuilder::new(5, 1, 1);
    for x in 0..5 {
        let kind = if x == 2 {
            PartKind::Wall
        } else {
            PartKind::Floor
        };
        bd.place(
            at(x, 0),
            MapPart {
                kind,
                material: Material::Concrete,
                owner: None,
                value: 10,
                hp: 5,
                embedded: None,
            },
        );
    }
    let g = bd.build();
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(4, 0), 10, 1),
    ]);
    assert!(
        !matches!(
            preview_for_cell(&g, &b, at(2, 0)),
            HoverPreview::Move { .. }
        ),
        "the wall is not a move"
    );
    assert!(
        !matches!(
            preview_for_cell(&g, &b, at(3, 0)),
            HoverPreview::Move { .. }
        ),
        "the cell behind it is not a move"
    );
}
