//! Permanent waterworks use the starting plan for the masonry. Live surfaces
//! still belong to individual cells so fog, evaporation and charge work normally.
use super::*;
use sim::grid::{PartKind, Surface as WaterState};

pub(crate) fn contains(site: Location, grid: &TileGrid, p: GridPos) -> bool {
    if grid.fitted() {
        return grid.permanent_pool(p);
    }
    // Legacy layouts have no pool metadata.
    // Only the original wet floor can have masonry. The Reservoir ward also
    // has a service channel outside the central plan. Pump Street and the
    // isolated puddle beside the Hub utilities keep their flood overlays.
    let built_in = (site.area() != Area::Market && site.plan_position(p).is_some())
        || site.building().district() == sim::heat::DistrictId(1);
    built_in
        && matches!(
            grid.surface(p),
            Some(WaterState::Water | WaterState::ElectrifiedWater { .. })
        )
        && grid.get(p).is_some_and(|part| part.kind == PartKind::Floor)
}

pub(crate) fn edges(site: Location, grid: &TileGrid, p: GridPos) -> u8 {
    tiles::edges(p, |q| contains(site, grid, q))
}

pub(crate) const WATERLINE: f32 = 0.134;
pub(super) const BED: f32 = -0.09;

pub(super) fn mesh(edges: u8) -> Mesh {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    m.block(up(BED - 0.04), v(1., 0.08, 1.), 0., NAVY.tint(0x075068));
    for i in 0..4 {
        if edges & (1 << i) == 0 {
            continue;
        }
        let angle = i as f32 * std::f32::consts::FRAC_PI_2;
        let out = radial(angle);
        // Let the long banks run through the corners. Shorten the returns
        // where they meet to keep the stone caps from overlapping.
        let trim = |side: u8| {
            if i % 2 == 1 && edges & (1 << side) != 0 {
                0.1
            } else {
                0.
            }
        };
        let (left, right) = (trim(2), trim(0));
        let length = 1. - left - right;
        let mid = Vec3::Z * ((left - right) * 0.5);
        let mut strip = |offset, y, h, width, paint| {
            m.block(
                mid + out * offset + up(y),
                v(length, h, width),
                angle,
                paint,
            );
        };
        strip(0.45, 0.04, 0.26, 0.1, GLASS.tint(0x185366));
        strip(0.45, 0.183, 0.034, 0.1, STONE);
        strip(0.431, 0.201, 0.006, 0.019, BRASS);
        // A mineral tide line and short streaks below the coping.
        strip(
            0.397,
            WATERLINE + 0.007,
            0.022,
            0.009,
            COPPER.tint(0x307b75),
        );
        strip(0.409, 0.2, 0.002, 0.018, STONE.tint(0x9ab5a0));
        strip(0.382, 0.08, 0.045, 0.036, WATER.tint(0x4fd6be));
        for (t, h) in [(-0.35, 0.024), (-0.27, 0.015), (0.19, 0.03)] {
            m.block(
                mid + out * 0.393 + tangent(angle) * (t * length) + up(0.166 - h * 0.5),
                v(0.045, h, 0.005),
                angle,
                COPPER.tint(0x669889),
            );
        }
    }
    m.mesh()
}

pub(crate) fn material(images: Option<&mut Assets<Image>>) -> StandardMaterial {
    let mut material = StandardMaterial {
        base_color: Color::srgba(1., 1., 1., 0.73),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.17,
        reflectance: 0.55,
        ..default()
    };
    if let Some(images) = images {
        let (colour, normals) = super::super::texture::basin_maps();
        material.base_color_texture = Some(images.add(colour));
        material.normal_map_texture = Some(images.add(normals));
    }
    material
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::sites::Building;
    use std::collections::BTreeSet;

    #[test]
    fn banks_follow_the_original_pool_perimeter_in_both_wings() {
        let mut areas = BTreeSet::new();
        for site in Building::all().flat_map(Building::locations) {
            let state = site.mission(
                site.building().owner(sim::prototype_map::DISTRICT_OWNER),
                0,
                17,
            );
            let grid = state.grid();
            let wet_floor = |p| {
                grid.surface(p).is_some()
                    && grid.get(p).is_some_and(|part| part.kind == PartKind::Floor)
            };
            for (p, part) in grid.iter().filter(|(p, _)| grid.surface(*p).is_some()) {
                let (shape, shade) = crate::part_look(part.unwrap());
                let fit = Fitting::resolve(Some(site), p, grid, Look::Part(shape, shade));
                let service = site.plan_position(p).is_none()
                    && p.y == 3
                    && (5..=17).contains(&p.x)
                    && grid.surface(GridPos { x: 11, ..p }).is_some();
                if !wet_floor(p)
                    || site.area() == Area::Market
                    || (!service && site.plan_position(p).is_none())
                {
                    assert!(!matches!(fit, Some(Fitting::Basin(_))));
                    continue;
                }
                let Some(Fitting::Basin(mask)) = fit else {
                    panic!("missing basin in {site:?} at {p:?}")
                };
                if !service {
                    areas.insert((site.area(), site.wing() == sim::sites::Wing::Front));
                }
                for (bit, x, y) in [
                    (1, p.x, p.y + 1),
                    (2, p.x + 1, p.y),
                    (4, p.x, p.y - 1),
                    (8, p.x - 1, p.y),
                ] {
                    let q = GridPos { x, y, ..p };
                    assert_eq!(mask & bit == 0, wet_floor(q), "{site:?} {p:?} {q:?}");
                }
            }
        }
        assert_eq!(areas.len(), 8 * 2);
    }
}
