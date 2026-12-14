//! The game must find its shipped models wherever the binary is run from. Bevy resolves
//! assets relative to the binary by default, which hid every model in `target/debug`. The
//! asset root is the crate's own `assets` folder, fixed at compile time, and these tests pin
//! that it holds the models the code asks for.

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
fn every_model_the_code_asks_for_is_in_the_asset_root() {
    let models = asset_root().join("models");
    let entries: Vec<_> = std::fs::read_dir(&models)
        .unwrap_or_else(|e| panic!("cannot read {models:?}: {e}"))
        .filter_map(Result::ok)
        .collect();
    assert!(
        entries.len() >= 42,
        "expected the shipped models, found {}",
        entries.len()
    );
    let required = megacity_tactics::required_models();
    assert!(!required.is_empty());
    for name in &required {
        assert!(
            models.join(format!("{name}.glb")).is_file(),
            "missing model {name}.glb"
        );
    }
}
