//! The painting of the place a case is in, laid beside its file.
use super::*;

/// The file in `assets/places`, cut by `scripts/crop_catalogue.py`. The Bureau's own offices
/// are not the Reserve's, though both are an administrative floor.
fn painting(site: Building, area: Area) -> Option<&'static str> {
    if site == Building::Office {
        return None;
    }
    Some(match area {
        Area::Banking => "banking",
        Area::Offices => "offices",
        Area::Vault => "vault",
        Area::Control => "control",
        Area::Substation => "substation",
        Area::Reservoir => "reservoir",
        Area::Treatment => "treatment",
        Area::Halls => "halls",
        Area::Tunnels => "tunnels",
        Area::Factory => "factory",
        Area::Hospital => "hospital",
        Area::Residence => "residence",
        Area::Market => "market",
        _ => return None,
    })
}

impl Layout {
    /// It lies in the free corner, so the file keeps its full height for text. A small window
    /// has no room for it.
    pub(super) fn place(&self, commands: &mut Commands, site: Building, area: Area) {
        let Some(picture) = painting(site, area).filter(|_| !self.small) else {
            return;
        };
        let Some(server) = &self.pictures else {
            return;
        };
        let width = (self.size.x * 0.27).clamp(260., 420.);
        commands
            .spawn((
                CityPanel,
                BlocksMap,
                GlobalZIndex(10),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(self.margin),
                    bottom: px(self.margin),
                    padding: UiRect::all(px(8)),
                    ..column(5.)
                },
                BackgroundColor(STOCK),
            ))
            .with_children(|p| {
                p.spawn((
                    ImageNode::new(server.load(format!("places/{picture}.png"))),
                    Node {
                        width: px(width),
                        height: px(width * 9. / 16.),
                        ..default()
                    },
                ));
                p.spawn(self.label(area.name(), 14., GREEN, true));
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_painting_is_wide_and_used_and_the_bureau_borrows_none() {
        let dir = crate::asset_root().join("places");
        let mut used = std::collections::BTreeSet::new();
        for site in Building::all() {
            for &area in site.areas() {
                let Some(picture) = painting(site, area) else {
                    continue;
                };
                assert_ne!(site, Building::Office);
                let file = format!("{picture}.png");
                let bytes = std::fs::read(dir.join(&file)).expect(&file);
                let size = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
                assert_eq!(size(16) * 9, size(20) * 16, "{file} is not 16 by 9");
                used.insert(file);
            }
        }
        for file in std::fs::read_dir(dir).unwrap() {
            let file = file.unwrap().file_name().into_string().unwrap();
            assert!(used.contains(&file), "{file} is for no place");
        }
    }
}
