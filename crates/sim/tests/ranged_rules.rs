//! ADR 0023 phase 1: the pure rules for a shot, with no change to play. The hit chance
//! is one number out of 100, clamped to 5..=95, and cover is read from the grid on the
//! shooter's side of the target.

use sim::fog::Facing;
use sim::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::ranged::{
    CARBINE, Cover, FULL_COVER, HEIGHT_BONUS, MAX_HIT, MIN_HIT, RANGE_PENALTY, REACTION_PENALTY,
    Weapon, cover_against, hit_chance,
};

fn wall(m: Material) -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: m,
        owner: Some(FactionId(1)),
        value: 5,
        hp: 10,
        embedded: None,
    }
}
fn prop(m: Material) -> MapPart {
    MapPart {
        kind: PartKind::Prop,
        material: m,
        owner: Some(FactionId(1)),
        value: 5,
        hp: 10,
        embedded: None,
    }
}
/// A wall destroyed in play, which leaves rubble. The builder rejects rubble on purpose
/// (rubble only comes from destruction), so this goes through `damage` as real play does.
fn rubble_at(p: GridPos) -> TileGrid {
    let mut b = TileGridBuilder::new(20, 20, 2);
    b.place(p, wall(Material::Concrete));
    let mut g = b.build();
    g.damage(p, 10);
    g
}
fn grid_with(parts: &[(GridPos, MapPart)]) -> TileGrid {
    let mut b = TileGridBuilder::new(20, 20, 2);
    for (p, part) in parts {
        b.place(*p, part.clone());
    }
    b.build()
}
fn g(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

#[test]
fn no_shot_is_certain_at_either_end() {
    // The clamp: heavy cover with a watch penalty falls to the 5% floor, and a shot
    // whose raw chance exceeds 95 is held at the ceiling. The carbine's raw chance tops
    // out at 85 (75 + HEIGHT_BONUS), so the ceiling is reached through a stronger weapon.
    let low = hit_chance(&CARBINE, 8, Cover::Full, true, false);
    assert_eq!(low, MIN_HIT);
    let sniper = Weapon {
        accuracy: 100,
        ..CARBINE
    };
    let high = hit_chance(&sniper, 1, Cover::None, false, true);
    assert_eq!(high, MAX_HIT);
    assert_eq!(hit_chance(&CARBINE, 1, Cover::None, false, true), 85);
}

#[test]
fn the_adr_worked_examples_match_exactly() {
    // ADR 0023, carbine (accuracy 75, optimal range 5, RANGE_PENALTY 5).
    assert_eq!(hit_chance(&CARBINE, 4, Cover::None, false, false), 75);
    assert_eq!(hit_chance(&CARBINE, 7, Cover::Half, false, false), 45);
    assert_eq!(hit_chance(&CARBINE, 8, Cover::Full, false, false), 20);
    assert_eq!(hit_chance(&CARBINE, 8, Cover::Full, true, false), 5);
    assert_eq!(hit_chance(&CARBINE, 6, Cover::Half, false, true), 60);
    assert_eq!(hit_chance(&CARBINE, 3, Cover::None, true, false), 60);
}

#[test]
fn range_beyond_optimal_costs_one_penalty_per_cell() {
    let at_optimal = hit_chance(&CARBINE, CARBINE.optimal_range, Cover::None, false, false);
    let one_past = hit_chance(
        &CARBINE,
        CARBINE.optimal_range + 1,
        Cover::None,
        false,
        false,
    );
    assert_eq!(at_optimal - one_past, RANGE_PENALTY);
}

#[test]
fn the_named_constants_are_the_adr_values() {
    assert_eq!((MIN_HIT, MAX_HIT), (5, 95));
    assert_eq!(REACTION_PENALTY, 15);
    assert_eq!(HEIGHT_BONUS, 10);
    assert_eq!(sim::scrutiny::GUNFIRE_ROUND, 1);
}

#[test]
fn cover_is_the_wall_on_the_shooters_side_not_the_far_side() {
    // Target at (10,10). Shooter to the east at (15,10). A wall at (11,10) is east of the
    // target, between it and the shooter: full cover.
    let grid = grid_with(&[(g(11, 10), wall(Material::Concrete))]);
    assert_eq!(cover_against(&grid, g(10, 10), g(15, 10)), Cover::Full);
    // The same wall, on the far side, gives no cover from the east.
    let far = grid_with(&[(g(9, 10), wall(Material::Concrete))]);
    assert_eq!(cover_against(&far, g(10, 10), g(15, 10)), Cover::None);
}

#[test]
fn a_corner_counts_on_the_shooters_side() {
    // Shooter to the north-east; the diagonal neighbour on that side is cover too.
    let grid = grid_with(&[(g(11, 9), wall(Material::Concrete))]);
    assert_eq!(cover_against(&grid, g(10, 10), g(15, 5)), Cover::Full);
}

#[test]
fn props_and_rubble_are_half_cover_and_glass_is_half() {
    let props = grid_with(&[(g(11, 10), prop(Material::Wood))]);
    assert_eq!(cover_against(&props, g(10, 10), g(15, 10)), Cover::Half);
    let rub = rubble_at(g(11, 10));
    assert_eq!(cover_against(&rub, g(10, 10), g(15, 10)), Cover::Half);
    let glass = grid_with(&[(g(11, 10), wall(Material::Glass))]);
    assert_eq!(cover_against(&glass, g(10, 10), g(15, 10)), Cover::Half);
}

#[test]
fn the_best_cover_counts_and_cover_does_not_stack() {
    let grid = grid_with(&[
        (g(11, 10), prop(Material::Wood)),
        (g(11, 9), wall(Material::Concrete)),
    ]);
    assert_eq!(cover_against(&grid, g(10, 10), g(15, 10)), Cover::Full);
}

#[test]
fn an_adjacent_shooter_gets_no_cover() {
    let grid = grid_with(&[(g(11, 10), wall(Material::Concrete))]);
    assert_eq!(cover_against(&grid, g(10, 10), g(11, 10)), Cover::None);
}

#[test]
fn cover_is_read_from_the_grid_so_breaking_a_wall_removes_it() {
    let standing = grid_with(&[(g(11, 10), wall(Material::Concrete))]);
    assert_eq!(cover_against(&standing, g(10, 10), g(15, 10)), Cover::Full);
    let rubbled = rubble_at(g(11, 10));
    assert_eq!(cover_against(&rubbled, g(10, 10), g(15, 10)), Cover::Half);
}

#[test]
fn the_facing_arg_is_unused_by_ranged_cover() {
    // The flank bonus is melee only (ADR 0019); cover ignores the target's facing.
    let _ = Facing::North;
    let grid = grid_with(&[(g(11, 10), wall(Material::Concrete))]);
    assert_eq!(cover_against(&grid, g(10, 10), g(15, 10)), Cover::Full);
}

#[test]
fn the_hit_chance_stays_in_the_clamp_for_every_input() {
    // Property over the whole input space the ADR allows: range 0..=8, every cover,
    // both watch states, both height states.
    for range in 0..=8u16 {
        for cover in [Cover::None, Cover::Half, Cover::Full] {
            for watch in [false, true] {
                for height in [false, true] {
                    let p = hit_chance(&CARBINE, range, cover, watch, height);
                    assert!((MIN_HIT..=MAX_HIT).contains(&p), "{p} out of clamp");
                }
            }
        }
    }
}

#[test]
fn weapon_is_a_plain_value() {
    let w: Weapon = CARBINE;
    assert_eq!(
        (w.ap, w.damage, w.accuracy, w.optimal_range, w.max_range),
        (2, 4, 75, 5, 8)
    );
}

#[test]
fn cover_is_mirror_symmetric_for_off_axis_shooters() {
    // Target (10,10). A shooter at (12,11) and its mirror (12,9) must get the same cover from
    // the same wall positions: the cover side is symmetric about the line to the shooter.
    let wall_south = grid_with(&[(g(10, 11), wall(Material::Concrete))]);
    let wall_north = grid_with(&[(g(10, 9), wall(Material::Concrete))]);
    assert_eq!(
        cover_against(&wall_south, g(10, 10), g(12, 11)),
        cover_against(&wall_north, g(10, 10), g(12, 9)),
        "a wall on the shooter's side must count the same for both mirror shooters"
    );
    let wall_se = grid_with(&[(g(11, 11), wall(Material::Concrete))]);
    let wall_ne = grid_with(&[(g(11, 9), wall(Material::Concrete))]);
    assert_eq!(
        cover_against(&wall_se, g(10, 10), g(12, 11)),
        cover_against(&wall_ne, g(10, 10), g(12, 9)),
    );
}

#[test]
fn an_off_axis_shooter_uses_the_side_nearest_it() {
    // Shooter at (12,11) from target (10,10), with +y pointing south: the offset (2,1) is 18
    // degrees from south-east and 27 from east, so the nearest direction is south-east and
    // the side is south-east, east and south. A wall to the north-east is off that side.
    let south = grid_with(&[(g(10, 11), wall(Material::Concrete))]);
    assert_eq!(cover_against(&south, g(10, 10), g(12, 11)), Cover::Full);
    let north_east = grid_with(&[(g(11, 9), wall(Material::Concrete))]);
    assert_eq!(
        cover_against(&north_east, g(10, 10), g(12, 11)),
        Cover::None
    );
}

#[test]
fn a_miss_hits_the_best_cover_and_breaks_ties_in_ring_order() {
    use sim::battle::{Battle, Command, Side, Unit};
    use sim::ranged::shot_preview;
    use sim::turn::UnitId;

    let shooter = Unit::new(UnitId(1), Side::Squad, g(15, 10), 10, 9).with_weapon(CARBINE);
    let target = Unit::new(UnitId(2), Side::Enemy, g(10, 10), 8, 1);
    let mut grid = grid_with(&[
        (g(11, 10), prop(Material::Wood)),
        (g(11, 9), wall(Material::Metal)),
        (g(11, 11), wall(Material::Concrete)),
    ]);
    let preview = shot_preview(&grid, &shooter, &target).unwrap();
    assert_eq!(preview.cover, Some(g(11, 11)));
    assert_eq!(preview.chance, CARBINE.accuracy - FULL_COVER);
    let shot = Command::Shoot {
        unit: shooter.id(),
        target: target.id(),
    };
    let mut battle = Battle::new(vec![shooter, target]);
    battle.apply_with_hit(&mut grid, shot, false).unwrap();
    assert_eq!(grid.get(g(11, 11)).unwrap().hp, 10 - CARBINE.damage);
    assert_eq!(grid.get(g(11, 10)).unwrap().hp, 10);
    assert_eq!(grid.get(g(11, 9)).unwrap().hp, 10);
}

#[test]
fn height_does_not_cancel_cover() {
    // ADR 0023, review: a shooter on a higher level gets the height bonus, and the target
    // keeps its cover. The side is read from x and y, so the same wall counts from above.
    let above = GridPos { x: 16, y: 10, z: 1 };
    let grid = grid_with(&[(g(11, 10), prop(Material::Wood))]);
    assert_eq!(cover_against(&grid, g(10, 10), above), Cover::Half);
    let wall_grid = grid_with(&[(g(11, 10), wall(Material::Concrete))]);
    assert_eq!(cover_against(&wall_grid, g(10, 10), above), Cover::Full);
    // From below too: a shooter on the street meets the same wall beside a target on the deck.
    let deck = GridPos { x: 10, y: 10, z: 1 };
    let deck_wall = grid_with(&[(GridPos { x: 11, y: 10, z: 1 }, wall(Material::Concrete))]);
    assert_eq!(cover_against(&deck_wall, deck, g(16, 10)), Cover::Full);
}

#[test]
fn a_shooter_within_one_cell_on_another_level_gets_no_cover() {
    // Nothing stands between them in x and y, whichever level the shooter is on.
    let grid = grid_with(&[(g(11, 10), wall(Material::Concrete))]);
    assert_eq!(
        cover_against(&grid, g(10, 10), GridPos { x: 11, y: 10, z: 1 }),
        Cover::None
    );
}

#[test]
fn the_office_deck_worked_example_matches_the_preview() {
    // ADR 0023: 6 cells, half cover, shooting down from the office deck:
    // 75 - 1 x 5 - 20 + 10 = 60. Cover used to be dropped between levels, giving 80.
    use sim::battle::{Side, Unit};
    use sim::ranged::shot_preview;
    use sim::turn::UnitId;

    let shooter = Unit::new(
        UnitId(1),
        Side::Squad,
        GridPos { x: 16, y: 10, z: 1 },
        10,
        9,
    )
    .with_weapon(CARBINE);
    let target = Unit::new(UnitId(2), Side::Enemy, g(10, 10), 8, 1);
    let grid = grid_with(&[(g(11, 10), prop(Material::Wood))]);
    let preview = shot_preview(&grid, &shooter, &target).unwrap();
    assert_eq!(preview.chance, 60);
    assert_eq!(preview.cover, Some(g(11, 10)));
}
