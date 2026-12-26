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
fn model_geometry_and_texture_payloads_are_unique() {
    let models = asset_root().join("models");
    let mut geometry = HashMap::new();
    let mut images = HashMap::new();
    let mut required = BTreeSet::new();
    let mut shipped = BTreeSet::new();
    for name in shipped_glbs() {
        let data = fs::read(models.join(&name)).unwrap();
        let json_len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let doc: serde_json::Value = serde_json::from_slice(&data[20..20 + json_len]).unwrap();
        let binary = glb_binary(&data);
        let bytes = |index: &serde_json::Value| {
            let v = &doc["bufferViews"][index.as_u64().unwrap() as usize];
            let start = v["byteOffset"].as_u64().unwrap_or(0) as usize;
            &binary[start..start + v["byteLength"].as_u64().unwrap() as usize]
        };
        // Compare whole models, ignoring palette, texture and animation data.
        // Shared subassemblies (such as a shopfront) are intentional.
        let mut streams = Vec::new();
        for mesh in doc["meshes"].as_array().unwrap() {
            for part in mesh["primitives"].as_array().unwrap() {
                let mut attributes = part["attributes"].as_object().unwrap().clone();
                if let Some(indices) = part.get("indices") {
                    attributes.insert("indices".into(), indices.clone());
                }
                for (attribute, index) in attributes {
                    let accessor = &doc["accessors"][index.as_u64().unwrap() as usize];
                    streams.push((attribute, bytes(&accessor["bufferView"]).to_vec()));
                }
            }
        }
        if let Some(other) = geometry.insert(streams, name.clone()) {
            panic!("{name} duplicates {other} geometry");
        }
        for image in doc["images"].as_array().into_iter().flatten() {
            if let Some(uri) = image["uri"].as_str() {
                required.insert(uri.to_owned());
            } else if let Some(other) =
                images.insert(bytes(&image["bufferView"]).to_vec(), name.clone())
            {
                panic!("{name} duplicates an image in {other}");
            }
        }
    }
    for entry in fs::read_dir(models).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "png") {
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            let data = fs::read(&path).unwrap();
            assert!(data.starts_with(b"\x89PNG\r\n\x1a\n"), "{name}");
            if let Some(other) = images.insert(data, name.clone()) {
                panic!("{name} duplicates an image in {other}");
            }
            shipped.insert(name);
        }
    }
    required.extend(megacity_tactics::scenery_textures());
    required.extend(["squad-worn.png".to_owned(), "enemy-worn.png".to_owned()]);
    assert_eq!(shipped, required);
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

#[test]
fn rigid_creatures_batch_each_finish_once_per_joint() {
    for (model, budget) in [
        ("borer", 25),
        ("husk", 19),
        ("husk-shell", 17),
        ("murmuration", 40),
    ] {
        let data = fs::read(asset_root().join(format!("models/{model}.glb"))).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let doc: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        let nodes = doc["nodes"].as_array().unwrap();
        let mut count = 0;
        for joint in nodes {
            let mut finishes = BTreeSet::new();
            for child in joint["children"].as_array().into_iter().flatten() {
                let Some(mesh) = nodes[child.as_u64().unwrap() as usize]["mesh"].as_u64() else {
                    continue;
                };
                for part in doc["meshes"][mesh as usize]["primitives"]
                    .as_array()
                    .unwrap()
                {
                    assert!(
                        finishes.insert(part["material"].as_u64().unwrap()),
                        "{model} repeats a finish at {}",
                        joint["name"]
                    );
                    count += 1;
                }
            }
        }
        assert!(
            (1..=budget).contains(&count),
            "{model} has {count} primitives"
        );
    }
}
