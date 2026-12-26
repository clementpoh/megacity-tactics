//! Sculta and Blender models. Bevy loads the exported scenes as shared assets.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

pub(crate) mod actors;
pub(crate) mod crews;
pub(crate) mod fall;
pub(crate) mod gear;
pub(crate) mod motion;
pub(crate) mod people;
pub(crate) mod scenery;
pub(crate) mod scenery_finish;
pub(crate) mod silt;
pub(crate) mod window;

pub(crate) const CITY_ORNAMENTS: [&str; 2] = ["daymark-landmarks", "daymark-rim"];
pub(crate) const NURSERY_CASE: &str = "nursery-case";
pub(crate) const NURSERY_LEAVES: [&str; 4] = [
    "nursery-leaves-0",
    "nursery-leaves-1",
    "nursery-leaves-2",
    "nursery-leaves-3",
];

/// All shipped models, including equipment held for future loadouts.
pub fn required_models() -> Vec<String> {
    use actors::Actor;
    use scenery::Scenery;
    let mut names = Actor::ALL.map(|actor| actor.name().to_string()).to_vec();
    names.extend(Scenery::ALL.iter().map(|s| s.base().name().to_string()));
    names.extend(gear::worn_models().map(str::to_string));
    names.push("carbine".to_string());
    names.extend(CITY_ORNAMENTS.map(str::to_owned));
    names.push(NURSERY_CASE.to_string());
    names.extend(NURSERY_LEAVES.map(str::to_owned));
    names.sort();
    names.dedup();
    names
}

pub(crate) fn scene(server: &AssetServer, name: &str) -> Handle<WorldAsset> {
    server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")))
}

/// Blender fittings are authored in place with a single vertex-painted primitive.
pub(crate) fn fitting(server: &AssetServer, name: &str) -> Handle<Mesh> {
    server.load(
        GltfAssetLabel::Primitive {
            mesh: 0,
            primitive: 0,
        }
        .from_asset(format!("models/{name}.glb")),
    )
}
