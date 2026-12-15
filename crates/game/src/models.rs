//! Sculta-authored models. Bevy loads the exported scenes as shared assets.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

pub(crate) mod actors;
pub(crate) mod gear;
pub(crate) mod motion;
pub(crate) mod scenery;
pub(crate) mod window;

/// Every model file name the game can load, built from the same enums and name functions the
/// loaders use, so this list cannot drift from the code. The asset-root test checks each one
/// exists in `assets/models` (a missing model shows as an invisible unit).
pub const COMBATANT_VARIANTS: [actors::Variant; 3] = [
    actors::Variant::Normal,
    actors::Variant::Active,
    actors::Variant::Burning,
];

/// The civilian variants the loader requests: calm, leaving and witness.
pub const CIVILIAN_VARIANTS: [actors::Variant; 3] = [
    actors::Variant::Normal,
    actors::Variant::Leaving,
    actors::Variant::Witness,
];

pub fn required_models() -> Vec<String> {
    use actors::Actor;
    use scenery::Scenery;
    let mut names: Vec<String> = Actor::COMBATANTS
        .iter()
        .flat_map(|a| COMBATANT_VARIANTS.iter().map(move |v| a.model_name(*v)))
        .chain(
            Actor::CIVILIANS
                .iter()
                .flat_map(|a| CIVILIAN_VARIANTS.iter().map(move |v| a.model_name(*v))),
        )
        .collect();
    names.extend(Scenery::ALL.iter().map(|s| s.name().to_string()));
    names.extend(gear::Helmet::ALL.map(|helmet| helmet.name().to_string()));
    names.sort();
    names.dedup();
    names
}

fn scene(server: &AssetServer, name: &str) -> Handle<WorldAsset> {
    server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")))
}
