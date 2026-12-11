//! The prototype mission map (AGENTS.md, "Current milestone", item 1: a 3D grid with
//! 2 levels). Grey-box layout for now: a floor on each level and a wall line on the
//! upper level, so the level switch has something to show. A short concrete wall on the
//! ground level carries a water main (milestone item 3), so one shot can damage two
//! factions' property.

use crate::battle::{Battle, Side, Unit};
use crate::grid::{
    Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, TileGrid,
    TileGridBuilder,
};
use crate::replay::SimState;
use crate::turn::UnitId;

/// Placeholder faction ids until the roster lives in data files.
pub const DISTRICT_OWNER: FactionId = FactionId(1);
pub const WATER_MONOPOLY: FactionId = FactionId(2);

/// The ground-level wall cells, x 10..14 at y = 4. The water main runs through the
/// middle one.
pub const GROUND_WALL_Y: u16 = 4;
pub const GROUND_WALL_X: std::ops::Range<u16> = 10..14;
pub const WATER_MAIN_AT: GridPos = GridPos { x: 12, y: 4, z: 0 };

/// Where civilians leave the map (ADR 0008, amended): the middle of each ground-level
/// edge, standing in for street ends. Placeholders until maps are authored.
pub const EXITS: [GridPos; 4] = [
    GridPos { x: 12, y: 0, z: 0 },
    GridPos { x: 0, y: 12, z: 0 },
    GridPos { x: 23, y: 12, z: 0 },
    GridPos { x: 12, y: 23, z: 0 },
];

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
            part(PartKind::Wall, Material::Glass, Some(DISTRICT_OWNER), 100),
        );
    }
    for x in GROUND_WALL_X {
        let p = GridPos {
            x,
            y: GROUND_WALL_Y,
            z: 0,
        };
        let mut wall = part(PartKind::Wall, Material::Concrete, Some(DISTRICT_OWNER), 50);
        if p == WATER_MAIN_AT {
            wall.embedded = Some(Embedded {
                system: EmbeddedSystem::WaterMain,
                owner: Some(WATER_MONOPOLY),
                value: 200,
            });
        }
        grid.place(p, wall);
    }
    for p in EXITS {
        grid.exit(p);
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
    fn every_ground_cell_has_a_floor_except_the_ground_wall() {
        let g = prototype_map();
        let (w, d, _) = PROTOTYPE_SIZE;
        for y in 0..d {
            for x in 0..w {
                let expected = if y == GROUND_WALL_Y && GROUND_WALL_X.contains(&x) {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                let part = g.get(GridPos { x, y, z: 0 });
                assert_eq!(part.map(|p| p.kind), Some(expected), "({x},{y})");
            }
        }
    }

    #[test]
    fn the_map_lists_its_exits_on_standable_ground() {
        let g = prototype_map();
        assert_eq!(g.exits(), &{
            let mut e = EXITS;
            e.sort();
            e
        });
        for p in EXITS {
            assert!(crate::path::is_standable(&g, p), "{p:?}");
        }
    }

    #[test]
    fn one_ground_wall_carries_the_water_main() {
        let g = prototype_map();
        let mains: Vec<GridPos> = g
            .iter()
            .filter(|(_, part)| part.is_some_and(|p| p.embedded.is_some()))
            .map(|(p, _)| p)
            .collect();
        assert_eq!(mains, vec![WATER_MAIN_AT]);
        let main = g.get(WATER_MAIN_AT).and_then(|p| p.embedded);
        assert_eq!(main.map(|e| e.system), Some(EmbeddedSystem::WaterMain));
        assert_eq!(main.and_then(|e| e.owner), Some(WATER_MONOPOLY));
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
