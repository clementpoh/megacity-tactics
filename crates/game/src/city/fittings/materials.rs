//! Share the city texture baker and the same five sets of maps across every
//! tactical address. Tints and UV offsets only cost a material handle.
use super::*;
use crate::city::texture::Finish;
use Finish::*;
use bevy::math::Affine2;
use sim::sites::Building;

type PaintKey = (Finish, u32);
const WHITE: u32 = 0xffffff;

// The floor and gallery share a family but can have different jobs. Keep
// coloured runners, badges and brass separate from these broad tints.
fn scheme(site: Location, upper: bool) -> PaintKey {
    use Building::*;
    if site.area() == Area::Glasshouse && !upper {
        return (Porcelain, 0xffe7db);
    }
    if site.area() == Area::Tunnels {
        return if upper {
            (Steel, 0xfff6ea)
        } else {
            (Concrete, 0xf2ddc4)
        };
    }
    match (site.building(), upper) {
        (Senate, false) => (Marble, 0xfff6e8),
        (Senate, true) => (Marble, 0xffdeb5),
        (Skyward, false) => (Marble, 0xd5edf8),
        (Skyward, true) => (Porcelain, 0x90c9ed),
        (Reserve, false) if site.area() == Area::Offices => (Oak, WHITE),
        (Reserve, false) if site.area() == Area::Vault => (Steel, WHITE),
        (Reserve, false) => (Marble, WHITE),
        // The black galleries need a lighter stone where only lamps reach.
        (Reserve, true) if site.floor() < 0 => (Marble, 0xada3ae),
        (Reserve, true) => (Marble, 0x817986),
        (Wellspring, false) if site.area() == Area::Control => (Marble, WHITE),
        (Wellspring, false) if site.area() == Area::Substation => (Steel, WHITE),
        (Wellspring, _) => (Steel, 0xffe3b2),
        (Palace, false) if site.area() == Area::Reservoir => (Marble, WHITE),
        (Palace, false) if site.area() == Area::Treatment => (Porcelain, WHITE),
        (Palace, _) => (Porcelain, 0x9deaf6),
        (Amarant, false) if matches!(site.area(), Area::Laboratory | Area::Beds) => {
            (Porcelain, WHITE)
        }
        (Amarant, _) => (Porcelain, 0xedffcb),
        (Pax, _) => (Concrete, 0xaac4d4),
        (Panorama, false) if site.area() == Area::Studio => (Oak, WHITE),
        (Panorama, _) => (Steel, 0xd7f7ff),
        (Caisson, false) if site.area() == Area::Halls => (Steel, WHITE),
        (Caisson, false) => (Concrete, 0xffe2bc),
        (Caisson, true) => (Steel, WHITE),
        _ => match site.area().architecture() {
            Architecture::Residential => (Oak, WHITE),
            Architecture::Garden | Architecture::Arcade => (Porcelain, WHITE),
            Architecture::Works if upper => (Steel, WHITE),
            Architecture::Works => (Concrete, WHITE),
            Architecture::Civic => (Marble, WHITE),
        },
    }
}

type Mat = Handle<StandardMaterial>;
pub(super) struct Materials {
    pieces: BTreeMap<Finish, Mat>,
    paving: BTreeMap<PaintKey, [Mat; 4]>,
    damp: [Mat; 4],
    vault: Mat,
}

impl Materials {
    pub(super) fn new(
        materials: &mut Assets<StandardMaterial>,
        mut images: Option<&mut Assets<Image>>,
    ) -> Self {
        let mut pieces = BTreeMap::new();
        for finish in [Marble, Oak, Steel, Porcelain, Concrete] {
            let material = images
                .as_deref_mut()
                .map_or_else(StandardMaterial::default, |images| finish.material(images));
            pieces.insert(finish, materials.add(material));
        }
        let worn: BTreeMap<_, _> = [Marble, Oak, Steel, Porcelain, Concrete]
            .into_iter()
            .filter_map(|finish| Some((finish, finish.wear(images.as_deref_mut()?))))
            .collect();
        let mut paving = BTreeMap::new();
        for site in Building::all().flat_map(Building::locations) {
            for upper in [false, true] {
                let key = scheme(site, upper);
                paving.entry(key).or_insert_with(|| {
                    let mut material = materials.get(&pieces[&key.0]).unwrap().clone();
                    material.base_color = color(key.1);
                    if let Some(map) = worn.get(&key.0) {
                        material.metallic_roughness_texture = Some(map.clone());
                        material.perceptual_roughness = 1.;
                        material.metallic = 1.;
                    }
                    std::array::from_fn(|i| {
                        material.uv_transform = tile_uv(i);
                        materials.add(material.clone())
                    })
                });
            }
        }
        // Irrigation darkens the paving without breaking the tile repeat.
        let mut wet = materials.get(&pieces[&Porcelain]).unwrap().clone();
        wet.base_color = color(0xb1cebf);
        wet.perceptual_roughness = 0.13;
        let damp = std::array::from_fn(|i| {
            wet.uv_transform = tile_uv(i);
            materials.add(wet.clone())
        });
        // Dry stone. A polished vault would show lamps as spots in the dark.
        let mut stone = materials.get(&pieces[&Marble]).unwrap().clone();
        stone.perceptual_roughness = 0.78;
        Self {
            pieces,
            paving,
            damp,
            vault: materials.add(stone),
        }
    }

    pub(super) fn piece(&self, finish: Finish) -> Mat {
        self.pieces[&finish].clone()
    }

    pub(super) fn vault(&self) -> Mat {
        self.vault.clone()
    }

    pub(super) fn floor(&self, site: Location, p: GridPos) -> Mat {
        let i = usize::from(p.x % 2 + 2 * (p.y % 2));
        self.paving[&scheme(site, p.z > 0)][i].clone()
    }

    pub(super) fn damp(&self, p: GridPos) -> Mat {
        self.damp[usize::from(p.x % 2 + 2 * (p.y % 2))].clone()
    }
}

// Enamel meshes are centred on the cell with V pointing north. Map their
// local coordinates onto a two-tile repeat, even at a cutaway or a hole.
fn tile_uv(i: usize) -> Affine2 {
    let centre = Vec2::new(0.25 + 0.5 * (i % 2) as f32, 0.75 - 0.5 * (i / 2) as f32);
    Affine2::from_scale_angle_translation(Vec2::splat(Enamel.span() / 2.), 0., centre)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floor_uvs_continue_across_each_tile_and_repeat() {
        for i in 0..4 {
            for (bit, direction) in [(1, Vec2::X), (2, Vec2::NEG_Y)] {
                let edge = direction * 0.5 / Enamel.span();
                let delta =
                    tile_uv(i).transform_point2(edge) - tile_uv(i ^ bit).transform_point2(-edge);
                assert!(delta.distance(delta.round()) < 0.00001);
            }
        }
    }

    #[test]
    fn every_landmark_has_a_distinct_palette_and_shares_the_same_maps() {
        let mut images = Assets::default();
        let mut materials = Assets::default();
        let library = Materials::new(&mut materials, Some(&mut images));
        assert_eq!(images.len(), 5 * 3);
        let palettes: std::collections::BTreeSet<_> = Building::LANDMARKS
            .into_iter()
            .map(|b| {
                let site = b.locations().next().unwrap();
                [scheme(site, false), scheme(site, true)]
            })
            .collect();
        assert_eq!(palettes.len(), Building::LANDMARKS.len());
        for ((finish, _), variants) in &library.paving {
            let source = materials.get(&library.pieces[finish]).unwrap();
            for variant in variants {
                let m = materials.get(variant).unwrap();
                assert_eq!(m.base_color_texture, source.base_color_texture);
                assert_eq!(m.normal_map_texture, source.normal_map_texture);
                assert!(
                    m.metallic_roughness_texture.is_some(),
                    "{finish:?} needs a wear map"
                );
            }
        }
    }
}
