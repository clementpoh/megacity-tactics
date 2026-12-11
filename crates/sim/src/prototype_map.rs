//! The prototype mission map (AGENTS.md, "Current milestone", item 1: a 3D grid with
//! 2 levels). Grey-box layout for now: a floor on each level and a wall line on the
//! upper level, so the level switch has something to show.

use crate::battle::{Battle, Side, Unit};
use crate::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use crate::replay::SimState;
use crate::turn::UnitId;

/// Prototype map size: width, depth, levels.
pub const PROTOTYPE_SIZE: (u16, u16, u8) = (24, 24, 2);

/// Build the prototype map. Pure: the same call always returns the same map.
pub fn prototype_map() -> TileGrid {
    let (w, d, l) = PROTOTYPE_SIZE;
    let mut grid = TileGridBuilder::new(w, d, l);
    for y in 0..d {
        for x in 0..w {
            grid.place(
                GridPos { x, y, z: 0 },
                part(PartKind::Floor, Material::Concrete, None, 0),
            );
        }
    }
    for y in 8..16 {
        for x in 4..20 {
            grid.place(
                GridPos { x, y, z: 1 },
                part(PartKind::Floor, Material::Concrete, None, 0),
            );
        }
    }
    for x in 4..20 {
        grid.place(
            GridPos { x, y: 12, z: 1 },
            part(PartKind::Wall, Material::Glass, Some(FactionId(1)), 100),
        );
    }
    grid.build()
}

/// The prototype battle: a squad of 4 against 3 placeholder enemies on the ground level
/// (AGENTS.md, "Current milestone", item 2). Values are provisional (ADR 0003).
pub fn prototype_units() -> Vec<Unit> {
    let squad = [(2, 2, 9), (3, 2, 8), (2, 3, 7), (3, 3, 6)];
    let enemies = [(20, 20, 8), (21, 19, 5), (19, 21, 4)];
    let mut units = Vec::new();
    for (i, (x, y, init)) in squad.into_iter().enumerate() {
        units.push(Unit::new(
            UnitId(1 + i as u16),
            Side::Squad,
            GridPos { x, y, z: 0 },
            10,
            init,
        ));
    }
    for (i, (x, y, init)) in enemies.into_iter().enumerate() {
        units.push(Unit::new(
            UnitId(10 + i as u16),
            Side::Enemy,
            GridPos { x, y, z: 0 },
            8,
            init,
        ));
    }
    units
}

/// The prototype mission's starting state: the map, a fixed seed and the battle.
pub fn prototype_state() -> SimState {
    let mut state = SimState::new(prototype_map(), 1);
    state.battle = Some(Battle::new(prototype_units()));
    state
}

fn part(kind: PartKind, material: Material, owner: Option<FactionId>, value: u32) -> MapPart {
    MapPart {
        kind,
        material,
        owner,
        value,
        hp: 20,
        embedded: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_battle_is_a_squad_of_four_against_placeholder_enemies() {
        let units = prototype_units();
        let squad = units.iter().filter(|u| u.side() == Side::Squad).count();
        let enemies = units.iter().filter(|u| u.side() == Side::Enemy).count();
        assert_eq!(squad, 4);
        assert!(enemies >= 1);
    }

    #[test]
    fn every_unit_starts_on_its_own_floor_cell_of_the_map() {
        let g = prototype_map();
        let units = prototype_units();
        let mut cells = std::collections::BTreeSet::new();
        for u in &units {
            assert!(g.in_bounds(u.pos()), "unit {:?} is off the map", u.id());
            assert_eq!(
                g.get(u.pos()).map(|p| p.kind),
                Some(PartKind::Floor),
                "unit {:?} is not on a floor",
                u.id()
            );
            assert!(cells.insert(u.pos()), "two units share {:?}", u.pos());
        }
    }

    #[test]
    fn unit_ids_are_unique() {
        let units = prototype_units();
        let ids: std::collections::BTreeSet<_> = units.iter().map(|u| u.id()).collect();
        assert_eq!(ids.len(), units.len());
    }

    #[test]
    fn has_the_prototype_dimensions() {
        assert_eq!(prototype_map().dims(), PROTOTYPE_SIZE);
    }

    #[test]
    fn every_ground_cell_has_a_floor() {
        let g = prototype_map();
        let (w, d, _) = PROTOTYPE_SIZE;
        for y in 0..d {
            for x in 0..w {
                let part = g.get(GridPos { x, y, z: 0 });
                assert_eq!(part.map(|p| p.kind), Some(PartKind::Floor), "({x},{y})");
            }
        }
    }

    #[test]
    fn upper_level_is_a_platform_with_a_wall_line_on_it() {
        let g = prototype_map();
        let upper: Vec<(GridPos, PartKind)> = g
            .iter()
            .filter(|(p, _)| p.z == 1)
            .filter_map(|(p, part)| part.map(|part| (p, part.kind)))
            .collect();
        let walls: Vec<GridPos> = upper
            .iter()
            .filter(|(_, k)| *k == PartKind::Wall)
            .map(|(p, _)| *p)
            .collect();
        let floors = upper.iter().filter(|(_, k)| *k == PartKind::Floor).count();
        assert_eq!(walls.len(), 16);
        assert!(walls.iter().all(|p| p.y == 12 && (4..20).contains(&p.x)));
        assert_eq!(
            floors,
            16 * 8 - 16,
            "platform is x 4..20, y 8..16; the wall row y=12 takes 16 of its cells"
        );
    }
}
