//! Partial floors above the first balcony. Two stair runs step inward as
//! they climb. Each flight has its own landing, so a cell never has both
//! an up and a down action. Mirror the plan for the service return.
use super::*;

pub(super) fn build(site: Location, grid: &mut TileGridBuilder, owner: FactionId) {
    let style = site.area().architecture();
    let at = |x, y, z| GridPos {
        x: if site.wing() == crate::sites::Wing::Service {
            23 - x
        } else {
            x
        },
        y,
        z,
    };
    for z in 2..site.levels() {
        // The first return runs along x=19. Leave four steps between
        // successive flights so the upper route can be crossed in stages.
        let landing = 19 - u16::from(z - 2) * 4;
        for y in [6, 15] {
            grid.place(
                at(landing, y, z - 1),
                part(PartKind::Stairs, Material::Metal, Some(owner), 20),
            );
        }
        // Bend the walk around an open well. Offset alternate galleries
        // to expose lower walkways from above.
        let spine = match (style, z) {
            (_, 4) => 5,
            (_, 3) => 16,
            (Civic, _) => 6,
            (Garden, _) => 10,
            (Works, _) => 8,
            (Residential, _) => 13,
            (Arcade, _) => 4,
        };
        let inside = spine.min(landing - 4);
        let outside = spine.max(landing);
        for y in 5..=16 {
            for x in inside.saturating_sub(2)..=outside + 1 {
                let crossing = matches!(y, 6 | 15) && (inside..=outside).contains(&x);
                let walk = x == spine && (6..=15).contains(&y);
                // Gallery boxes, greenhouse terraces, hoist landings,
                // shared apartment landings and a mid-span lookout.
                let bay = match style {
                    Civic => x.abs_diff(spine) <= 2 && matches!(y, 6..=8 | 13..=15),
                    Garden => x.abs_diff(spine) <= 2 && (9..=12).contains(&y),
                    Works => x.abs_diff(spine) <= 1 && matches!(y, 5..=7 | 14..=16),
                    Residential => x.abs_diff(spine) <= 2 && matches!(y, 5..=7 | 10..=11 | 14..=16),
                    Arcade => x.abs_diff(spine) <= 1 && (8..=13).contains(&y),
                };
                if !(crossing || walk || bay) {
                    continue;
                }
                let furniture = bay && x + 1 == spine && matches!(y, 7 | 10 | 14);
                let (kind, value) = if furniture {
                    (PartKind::Prop, 30)
                } else {
                    (PartKind::Floor, 8)
                };
                grid.place(at(x, y, z), part(kind, Material::Metal, Some(owner), value));
            }
        }
    }
}
