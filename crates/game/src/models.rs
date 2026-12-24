//! Sculta-authored models. Bevy loads the exported scenes as shared assets.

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

/// All shipped models, including equipment held for future loadouts.
pub fn required_models() -> Vec<String> {
    use actors::Actor;
    use scenery::Scenery;
    let mut names = Actor::ALL.map(|actor| actor.name().to_string()).to_vec();
    names.extend(Scenery::ALL.iter().map(|s| s.base().name().to_string()));
    for slot in gear::SQUAD_GEAR {
        names.push(slot.standard.to_string());
        names.extend(slot.alternatives.iter().copied().map(str::to_string));
    }
    names.extend(gear::SERVICE_NUMBERS.map(str::to_string));
    names.push("carbine".to_string());
    names.sort();
    names.dedup();
    names
}

pub(crate) fn scene(server: &AssetServer, name: &str) -> Handle<WorldAsset> {
    server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")))
}
