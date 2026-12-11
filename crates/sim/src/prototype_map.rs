//! The prototype mission map (AGENTS.md, "Current milestone", item 1: a 3D grid with
//! 2 levels). Grey-box layout for now: a floor on each level and a wall line on the
//! upper level, so the level switch has something to show. A short concrete wall on the
//! ground level carries a water main (milestone item 3), so one shot can damage two
//! factions' property.

use crate::grid::{
    Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, TileGrid,
    TileGridBuilder,
};

/// Placeholder faction ids until the roster lives in data files.
pub const DISTRICT_OWNER: FactionId = FactionId(1);
pub const WATER_MONOPOLY: FactionId = FactionId(2);

/// The ground-level wall cells, x 10..14 at y = 4. The water main runs through the
/// middle one.
pub const GROUND_WALL_Y: u16 = 4;
pub const GROUND_WALL_X: std::ops::Range<u16> = 10..14;
pub const WATER_MAIN_AT: GridPos = GridPos { x: 12, y: 4, z: 0 };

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
    grid.build()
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
