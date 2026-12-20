//! One binding per key in each input context. The same key may be used
//! by a different context because a modal owns its entire input frame.
use bevy::prelude::*;
use megacity_tactics::controls::{BACK, Bind, Bindings, CONFIRM, Scope};
use std::collections::HashSet;

#[test]
fn each_context_has_unique_defaults_and_every_handler_uses_the_registry() {
    let bindings = Bindings::default();
    for scope in [Scope::Battle, Scope::City, Scope::Menu] {
        let mut seen = HashSet::from([BACK, CONFIRM]);
        for &b in Bind::ALL.iter().filter(|b| b.scope() == scope) {
            assert!(seen.insert(bindings.key(b)), "duplicate {b:?}");
            assert_ne!(bindings.label(b), "?");
        }
    }
    let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if path.extension().is_some_and(|e| e == "rs")
                && path.file_name().unwrap() != "controls.rs"
            {
                let src = std::fs::read_to_string(&path).unwrap();
                let handlers = src.split("#[cfg(test)]\nmod tests").next().unwrap();
                assert!(
                    !handlers.contains("KeyCode::"),
                    "unregistered key in {path:?}"
                );
            }
        }
    }
}

#[test]
fn bindings_round_trip_conflicts_are_atomic_and_reset_persists() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("saves/keys.json");
    let mut b = Bindings::load(path.clone()).unwrap();
    b.rebind(Bind::Use, KeyCode::KeyJ).unwrap();
    b.rebind(Bind::Mail, KeyCode::KeyJ).unwrap();
    assert!(b.rebind(Bind::Shove, KeyCode::KeyJ).is_err());
    assert!(b.rebind(Bind::Shove, KeyCode::ShiftRight).is_err());
    assert!(b.rebind(Bind::Shove, BACK).is_err());
    let mut loaded = Bindings::load(path.clone()).unwrap();
    assert_eq!(loaded.key(Bind::Shove), KeyCode::KeyR);
    assert_eq!(loaded.key(Bind::Use), KeyCode::KeyJ);
    assert_eq!(loaded.key(Bind::Mail), KeyCode::KeyJ);
    loaded.reset().unwrap();
    assert_eq!(Bindings::load(path).unwrap().label(Bind::Use), "F");
}
