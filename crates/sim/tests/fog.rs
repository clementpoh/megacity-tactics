//! Fog of war and enemy sight (ADR 0013, provisional). A unit sees cells it has line of
//! sight to within SIGHT_RADIUS, on the same level; the squad's view is the union of its
//! units' views; an enemy targets only squad units it can see.

use sim::battle::{Battle, Side, Unit};
use sim::enemy_ai::plan_turn;
use sim::fog::{SIGHT_RADIUS, sees, squad_view};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::turn::UnitId;

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 10,
        hp: 5,
        embedded: None,
    }
}

fn room(w: u16, d: u16, walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, 2);
    for y in 0..d {
        for x in 0..w {
            b.place(GridPos { x, y, z: 0 }, part(PartKind::Floor));
        }
    }
    for p in walls {
        b.place(*p, part(PartKind::Wall));
    }
    b.build()
}

const fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn unit(id: u16, side: Side, pos: GridPos) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, 5)
}

#[test]
fn the_radius_is_eight_steps() {
    // ADR 0013 review: 8 for the first playtest.
    assert_eq!(SIGHT_RADIUS, 8);
}

#[test]
fn a_unit_sees_an_open_cell_within_the_radius_and_not_beyond() {
    let g = room(20, 3, &[]);
    let r = SIGHT_RADIUS;
    assert!(
        sees(&g, at(0, 1), at(r, 1)),
        "the radius itself is in sight"
    );
    assert!(
        !sees(&g, at(0, 1), at(r + 1, 1)),
        "one step past the radius is out of sight"
    );
}

#[test]
fn distance_is_the_greater_of_x_and_y_so_diagonals_count_as_one_step() {
    // (0,0) to (r,r) is r diagonal steps: in range. One more diagonal is out.
    let g = room(12, 12, &[]);
    let r = SIGHT_RADIUS;
    assert!(sees(&g, at(0, 0), at(r, r)));
    assert!(!sees(&g, at(0, 0), at(r + 1, r + 1)));
}

#[test]
fn a_wall_blocks_sight_to_what_is_behind_it() {
    // A wall column at x = 3 hides (5,1) from (0,1); the wall cell itself is seen.
    let g = room(10, 3, &[at(3, 0), at(3, 1), at(3, 2)]);
    assert!(!sees(&g, at(0, 1), at(5, 1)), "the wall blocks the line");
    assert!(
        sees(&g, at(0, 1), at(3, 1)),
        "the wall's own cell is in view"
    );
}

#[test]
fn the_squad_view_is_the_union_of_its_units_views() {
    // Two squad units on opposite ends of a long row see two separate stretches.
    let g = room(20, 1, &[]);
    let b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0)),
        unit(2, Side::Squad, at(19, 0)),
        unit(3, Side::Enemy, at(10, 0)),
    ]);
    let view = squad_view(&g, &b);
    assert!(view.contains(&at(6, 0)), "seen by unit 1");
    assert!(view.contains(&at(13, 0)), "seen by unit 2");
    assert!(
        !view.contains(&at(10, 0)),
        "the middle is out of both ranges"
    );
}

#[test]
fn an_enemy_out_of_sight_is_not_in_the_squad_view() {
    let g = room(20, 1, &[]);
    let b = Battle::new(vec![
        unit(1, Side::Squad, at(0, 0)),
        unit(2, Side::Enemy, at(15, 0)),
    ]);
    assert!(!squad_view(&g, &b).contains(&at(15, 0)));
}

#[test]
fn an_enemy_that_cannot_see_the_squad_does_not_approach_it() {
    // The squad unit is ten steps away: beyond the enemy's radius, so the enemy does not
    // walk toward it. It ends its turn instead.
    let g = room(20, 3, &[]);
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 1)),
        unit(2, Side::Squad, at(10, 1)),
    ]);
    let plan = plan_turn(&g, &b);
    assert_eq!(
        plan,
        vec![sim::battle::Command::EndTurn],
        "no approach to an unseen unit"
    );
}

#[test]
fn an_enemy_that_can_see_the_squad_still_approaches_it() {
    let g = room(20, 3, &[]);
    let b = Battle::new(vec![
        unit(1, Side::Enemy, at(0, 1)),
        unit(2, Side::Squad, at(5, 1)),
    ]);
    let plan = plan_turn(&g, &b);
    assert!(
        plan.iter()
            .any(|c| matches!(c, sim::battle::Command::Move { .. })),
        "a visible squad unit draws the enemy in: {plan:?}"
    );
}

// Sight crosses a level only through a gap: a floor, wall or prop over the drop blocks it, and an
// open or stair cell does not. Pinned because the suite otherwise passes whether or not the rule
// holds (the prototype has no cross-level pairs at the start).
#[test]
fn sight_crosses_a_level_only_through_a_gap() {
    use sim::fog::sees;
    use sim::grid::{GridPos, MapPart, Material, PartKind, TileGridBuilder};
    let p = |x, y, z| GridPos { x, y, z };
    let part = |k| MapPart {
        kind: k,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 10,
        embedded: None,
    };
    let world = |slab: bool| {
        let mut b = TileGridBuilder::new(12, 12, 2);
        for y in 0..12 {
            for x in 0..12 {
                b.place(p(x, y, 0), part(PartKind::Floor));
                let k = if slab {
                    PartKind::Floor
                } else {
                    PartKind::Rubble
                };
                b.place(
                    p(x, y, 1),
                    part(if x == 3 && y == 2 {
                        PartKind::Stairs
                    } else {
                        k
                    }),
                );
            }
        }
        b.build()
    };
    // A solid slab over the drop blocks sight, even with stairs beside the line.
    assert!(
        !sees(&world(true), p(2, 2, 1), p(4, 2, 0)),
        "a slab over the drop blocks sight"
    );
    // The same world with the slab open lets sight through, in both directions.
    assert!(
        sees(&world(false), p(2, 2, 1), p(4, 2, 0)),
        "an open upper cell lets sight down"
    );
    assert!(sees(&world(false), p(4, 2, 0), p(2, 2, 1)), "and up");
}
