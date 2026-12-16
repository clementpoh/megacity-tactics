//! Sculta-authored models. Bevy loads the exported scenes as shared assets.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

pub(crate) mod actors;
pub(crate) mod fall;
pub(crate) mod gear;
pub(crate) mod motion;
pub(crate) mod scenery;
pub(crate) mod silt;
pub(crate) mod window;

/// Every model file name the game can load. The asset test compares this list with the shipped GLBs.
pub fn required_models() -> Vec<String> {
    use actors::Actor;
    use scenery::Scenery;
    let mut names = Actor::ALL.map(|actor| actor.name().to_string()).to_vec();
    names.extend(Scenery::ALL.iter().map(|s| s.name().to_string()));
    names.extend(gear::Helmet::ALL.map(|helmet| helmet.name().to_string()));
    names.push("carbine".to_string());
    names.sort();
    names.dedup();
    names
}

pub(crate) fn scene(server: &AssetServer, name: &str) -> Handle<WorldAsset> {
    server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")))
}
