//! The prototype mission map (AGENTS.md, "Current milestone", item 1: a 3D grid with
//! 2 levels). Grey-box layout for now: a floor on each level and a wall line on the
//! upper level, so the level switch has something to show.

use crate::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGrid};

/// Prototype map size: width, depth, levels.
pub const PROTOTYPE_SIZE: (u16, u16, u8) = (24, 24, 2);

/// Build the prototype map. Pure: the same call always returns the same map.
pub fn prototype_map() -> TileGrid {
    let (w, d, l) = PROTOTYPE_SIZE;
    let mut grid = TileGrid::new(w, d, l);
    for y in 0..d {
        for x in 0..w {
            grid.set(
                GridPos { x, y, z: 0 },
                Some(part(PartKind::Floor, Material::Concrete, None, 0)),
            );
        }
    }
    for y in 8..16 {
        for x in 4..20 {
            grid.set(
                GridPos { x, y, z: 1 },
                Some(part(PartKind::Floor, Material::Concrete, None, 0)),
            );
        }
    }
    for x in 4..20 {
        grid.set(
            GridPos { x, y: 12, z: 1 },
            Some(part(
                PartKind::Wall,
                Material::Glass,
                Some(FactionId(1)),
                100,
            )),
        );
    }
    grid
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
