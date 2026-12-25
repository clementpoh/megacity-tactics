//! Sculta palette and paving variants reuse the base scene, including its
//! animated nodes. Only the named material on the instance changes.
use super::scenery::{Scenery, Utility};
use bevy::{
    gltf::GltfMaterialName, image::ImageLoaderSettings, prelude::*,
    world_serialization::WorldInstanceReady,
};
use std::collections::BTreeMap;

#[derive(Component, Clone, Copy)]
pub(crate) struct Variant(pub Scenery);

impl Variant {
    fn slot(self) -> &'static str {
        match self.0.base() {
            Scenery::Wall | Scenery::Utility(_) | Scenery::BrokenUtility(_) => "utility enamel",
            Scenery::Stall => "dyed canvas",
            _ => "warm limestone paving",
        }
    }

    fn paint(self, material: &mut StandardMaterial, server: &AssetServer) {
        match self.0 {
            Scenery::WoodWall => material.base_color = Color::srgb(0.56, 0.36, 0.24),
            Scenery::StallTeal => material.base_color = Color::srgb(0.11, 0.61, 0.57),
            Scenery::Utility(Utility::Oil) | Scenery::BrokenUtility(Utility::Oil) => {
                material.base_color = Color::srgb(0.16, 0.11, 0.13);
            }
            Scenery::Utility(Utility::Foam) | Scenery::BrokenUtility(Utility::Foam) => {
                material.base_color = Color::srgb(0.80, 0.13, 0.11);
            }
            motif => {
                let path = format!("models/{}", motif.name());
                material.base_color_texture = Some(server.load(format!("{path}-color.png")));
                material.metallic_roughness_texture = Some(
                    server
                        .load_builder()
                        .with_settings(|s: &mut ImageLoaderSettings| s.is_srgb = false)
                        .load(format!("{path}-rough.png")),
                );
            }
        }
    }
}

#[derive(Component)]
pub(crate) struct Pending(Variant);

pub(crate) fn bind(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    variants: Query<&Variant>,
    children: Query<&Children>,
    names: Query<&GltfMaterialName>,
) {
    let Ok(&variant) = variants.get(event.entity) else {
        return;
    };
    for entity in children.iter_descendants(event.entity) {
        if names.get(entity).is_ok_and(|name| name.0 == variant.slot()) {
            commands.entity(entity).insert(Pending(variant));
        }
    }
}

type Cache = BTreeMap<(AssetId<StandardMaterial>, Scenery), Handle<StandardMaterial>>;

// The source material can arrive after WorldInstanceReady.
pub(crate) fn apply(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: Local<Cache>,
    mut pending: Query<(Entity, &Pending, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let Some(server) = server else { return };
    for (entity, &Pending(variant), mut material) in &mut pending {
        let Some(base) = materials.get(&material.0) else {
            continue;
        };
        let key = (material.0.id(), variant.0);
        if let Some(handle) = cache.get(&key) {
            material.0 = handle.clone();
        } else {
            let mut painted = base.clone();
            variant.paint(&mut painted, &server);
            material.0 = materials.add(painted);
            cache.insert(key, material.0.clone());
        }
        commands.entity(entity).remove::<Pending>();
    }
}

/// Textures requested directly by the view, outside the GLB dependency graph.
pub fn scenery_textures() -> impl Iterator<Item = String> {
    Scenery::ALL
        .into_iter()
        .filter(|&s| s.base() == Scenery::Paving && s != s.base())
        .flat_map(|s| ["color", "rough"].map(move |suffix| format!("{}-{suffix}.png", s.name())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn every_variant_targets_a_material_used_by_its_base_mesh() {
        for s in Scenery::ALL.into_iter().filter(|s| *s != s.base()) {
            let file = crate::asset_root().join(format!("models/{}.glb", s.base().name()));
            let glb = fs::read(file).unwrap();
            let n = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
            let doc: serde_json::Value = serde_json::from_slice(&glb[20..20 + n]).unwrap();
            let slot = Variant(s).slot();
            assert!(
                doc["meshes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .flat_map(|m| m["primitives"].as_array().unwrap())
                    .filter_map(|p| p["material"].as_u64())
                    .any(|id| doc["materials"][id as usize]["name"] == slot),
                "{s:?} needs {slot}"
            );
        }
    }

    #[test]
    fn two_stalls_share_the_variant_and_leave_the_original_canvas_untouched() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<StandardMaterial>()
            .add_systems(Update, apply);
        let base = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let ids = [0, 1].map(|_| {
            app.world_mut()
                .spawn((
                    Pending(Variant(Scenery::StallTeal)),
                    MeshMaterial3d(base.clone()),
                ))
                .id()
        });
        app.update();
        let [a, b] = ids.map(|id| {
            &app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(id)
                .unwrap()
                .0
        });
        assert_eq!(a, b);
        assert_ne!(a, &base);
        let paints = app.world().resource::<Assets<StandardMaterial>>();
        assert_eq!(paints.get(&base).unwrap().base_color, Color::WHITE);
        assert_eq!(
            paints.get(a).unwrap().base_color,
            Color::srgb(0.11, 0.61, 0.57)
        );
    }
}
