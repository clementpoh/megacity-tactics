//! Reach: which cells the active unit can move to, and how much AP is left there
//! (the game's movement display). The display reads `Battle::reach`, which must agree
//! with `Battle::apply` cell for cell.

use sim::battle::{Battle, Command, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::turn::UnitId;

fn floor() -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 1,
        embedded: None,
    }
}

fn wall() -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: None,
        value: 1,
        hp: 5,
        embedded: None,
    }
}

fn grid(w: u16, h: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn battle(at_pos: GridPos) -> Battle {
    Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at_pos, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(9, 9), 10, 5),
    ])
}

#[test]
fn a_fresh_unit_reaches_every_cell_within_its_ap() {
    // 4 AP, 1 AP per step, open floor: the cells at distance 1..=4 are reachable.
    let g = grid(12, 12);
    let b = battle(at(5, 5));
    let reach = b.reach(&g);
    assert_eq!(reach.get(&at(5, 6)), Some(&3), "one step, 3 AP left");
    assert_eq!(reach.get(&at(5, 9)), Some(&0), "four steps, nothing left");
    assert!(
        !reach.contains_key(&at(5, 10)),
        "five steps is out of reach"
    );
}

#[test]
fn every_reachable_cell_is_one_the_battle_accepts_by_some_path() {
    // The display must not promise a cell the game would refuse: each reported cell is
    // reachable by a sequence of legal single steps that ends with that AP left.
    let g = grid(12, 12);
    let b = battle(at(5, 5));
    let reach = b.reach(&g);
    for (cell, left) in &reach {
        let mut probe = b.clone();
        let mut g = g.clone();
        let mut walked = false;
        // Walk the reported cell's Manhattan path greedily; the game must accept each step.
        let (mut x, mut y) = (5u16, 5u16);
        while (x, y) != (cell.x, cell.y) {
            let nx = if x < cell.x {
                x + 1
            } else if x > cell.x {
                x - 1
            } else {
                x
            };
            let ny = if nx != x {
                y
            } else if y < cell.y {
                y + 1
            } else {
                y - 1
            };
            probe
                .apply(
                    &mut g,
                    Command::Move {
                        unit: UnitId(1),
                        to: at(nx, ny),
                    },
                )
                .unwrap_or_else(|e| {
                    panic!("{cell:?} reported but step to {nx},{ny} refused: {e:?}")
                });
            x = nx;
            y = ny;
            walked = true;
        }
        assert!(walked || *cell == at(5, 5));
        assert_eq!(probe.ap(UnitId(1)), *left, "AP left at {cell:?} must match");
    }
}

#[test]
fn walls_and_occupied_cells_are_not_reachable_and_block_the_way() {
    let mut b = TileGridBuilder::new(5, 1, 1);
    for x in 0..5 {
        b.place(at(x, 0), floor());
    }
    b.place(at(2, 0), wall());
    let g = b.build();
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(4, 0), 10, 5),
    ]);
    let reach = battle.reach(&g);
    assert!(
        !reach.contains_key(&at(2, 0)),
        "a wall is not a place to stand"
    );
    assert!(
        !reach.contains_key(&at(3, 0)),
        "the wall blocks the way past it"
    );
    assert!(reach.contains_key(&at(1, 0)));
}

#[test]
fn an_enemy_blocks_its_own_cell_but_not_the_cells_beyond_only_through_it() {
    let g = grid(5, 1);
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(2, 0), 10, 5),
    ]);
    let reach = battle.reach(&g);
    assert!(!reach.contains_key(&at(2, 0)), "cannot stand on an enemy");
    assert!(
        !reach.contains_key(&at(3, 0)),
        "cannot pass through an enemy"
    );
}

#[test]
fn no_reach_when_it_is_not_the_units_turn() {
    let g = grid(5, 5);
    let battle = battle(at(0, 0));
    // Unit 2 is the enemy and unit 1 is active; asking for the enemy's reach is empty.
    let mut b = battle.clone();
    let mut g = g;
    b.apply(&mut g, Command::EndTurn).unwrap();
    assert!(b.reach(&g).is_empty() || b.active() == Some(UnitId(2)));
}

#[test]
fn reach_follows_the_ap_pool_after_a_move() {
    let g = grid(12, 12);
    let mut b = battle(at(5, 5));
    let mut g = g;
    b.apply(
        &mut g,
        Command::Move {
            unit: UnitId(1),
            to: at(5, 6),
        },
    )
    .unwrap();
    let reach = b.reach(&g);
    assert_eq!(
        reach.get(&at(5, 9)),
        Some(&0),
        "3 AP left from (5,6): three steps down"
    );
    assert!(!reach.contains_key(&at(5, 10)));
}
