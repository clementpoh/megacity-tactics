//! Sculta-authored models. Bevy loads the exported scenes as shared assets.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

pub(crate) mod actors;
pub(crate) mod motion;
pub(crate) mod scenery;

fn scene(server: &AssetServer, name: &str) -> Handle<WorldAsset> {
    server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")))
}
