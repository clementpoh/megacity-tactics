//! The game must find its shipped models wherever the binary is run from. Bevy resolves
//! assets relative to the binary by default, which hid every model in `target/debug`. The
//! asset root is the crate's own `assets` folder, fixed at compile time, and these tests pin
//! that it holds the models the code asks for.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;

fn asset_root() -> PathBuf {
    megacity_tactics::asset_root()
}

#[test]
fn the_asset_root_is_the_crate_assets_folder() {
    let root = asset_root();
    assert!(
        root.is_absolute(),
        "a fixed root, not one relative to the binary: {root:?}"
    );
    assert!(
        root.ends_with("assets"),
        "the crate's assets folder: {root:?}"
    );
}

#[test]
fn shipped_glbs_match_the_models_the_game_loads() {
    let shipped = shipped_glbs();
    let required: BTreeSet<_> = megacity_tactics::required_models()
        .into_iter()
        .map(|name| format!("{name}.glb"))
        .collect();
    let missing: Vec<_> = required.difference(&shipped).collect();
    let extra: Vec<_> = shipped.difference(&required).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "missing GLBs: {missing:?}; unused GLBs: {extra:?}"
    );
}

#[test]
fn new_glbs_do_not_duplicate_binary_payloads() {
    let models = asset_root().join("models");
    let files: Vec<_> = shipped_glbs()
        .into_iter()
        .map(|name| {
            let data = fs::read(models.join(&name)).unwrap();
            (name, data)
        })
        .collect();
    let mut seen = HashMap::new();
    for (name, data) in &files {
        let payload = glb_binary(data);
        let Some(prior) = seen.insert(payload, name.as_str()) else {
            continue;
        };
        // Existing terrain palettes. Figure status colors are shared at runtime.
        assert!(
            matches!(
                (prior, name.as_str()),
                ("stall-teal.glb", "stall.glb") | ("wall.glb", "wood-wall.glb")
            ),
            "{prior} and {name} contain identical binary data. Reuse one GLB for color variants."
        );
    }
}

fn shipped_glbs() -> BTreeSet<String> {
    let models = asset_root().join("models");
    fs::read_dir(&models)
        .unwrap_or_else(|e| panic!("cannot read {models:?}: {e}"))
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".glb"))
        .collect()
}

fn glb_binary(glb: &[u8]) -> &[u8] {
    assert_eq!(&glb[..8], b"glTF\x02\0\0\0");
    assert_eq!(&glb[16..20], b"JSON");
    let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let binary = &glb[20 + json_len..];
    assert_eq!(&binary[4..8], b"BIN\0");
    let bin_len = u32::from_le_bytes(binary[..4].try_into().unwrap()) as usize;
    &binary[8..8 + bin_len]
}

#[test]
fn portrait_and_wear_textures_are_shipped() {
    for file in [
        "portraits/01.png",
        "portraits/02.png",
        "portraits/03.png",
        "portraits/04.png",
        "models/squad-worn.png",
        "models/enemy-worn.png",
    ] {
        let bytes = fs::read(asset_root().join(file)).unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{file}");
    }
}
