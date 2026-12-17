//! Every key the game binds must bind to one action only. A key used for two actions is a bug
//! the player feels as "the wrong thing happened". This test reads the handler source, not a
//! hand-written table, so it sees the real bindings and cannot go stale.

use std::collections::BTreeMap;
use std::path::Path;

/// Each `KeyCode::X` in a handler, with the function it sits in as its action. Two bindings
/// in the same function are two actions for that function's key-handling, so a key may appear
/// once per function; the same key in two functions is a clash.
fn bindings_in(src: &str, file: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut current_fn = String::from("(top level)");
    for line in src.lines() {
        if let Some(rest) = line
            .trim_start()
            .strip_prefix("fn ")
            .or_else(|| line.trim_start().strip_prefix("pub fn "))
            .or_else(|| line.trim_start().strip_prefix("pub(super) fn "))
            && let Some(name) = rest.split('(').next()
        {
            current_fn = format!("{file}::{name}");
        }
        let mut rest = line;
        while let Some(i) = rest.find("KeyCode::") {
            let after = &rest[i + "KeyCode::".len()..];
            let key: String = after.chars().take_while(|c| c.is_alphanumeric()).collect();
            let len = key.len();
            if len > 0 {
                out.push((key, current_fn.clone()));
            }
            rest = &after[len..];
        }
    }
    out
}

#[test]
fn no_key_is_bound_by_two_different_handlers() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut by_key: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut dirs = vec![src_dir.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).expect("game src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let file = path.strip_prefix(&src_dir).unwrap().to_string_lossy();
                let src = std::fs::read_to_string(&path).expect("read");
                for (key, handler) in bindings_in(&src, &file) {
                    by_key.entry(key).or_default().push(handler);
                }
            }
        }
    }
    for (key, handlers) in &by_key {
        let mut distinct = handlers.clone();
        distinct.sort_unstable();
        distinct.dedup();
        // Space is the one shared key on purpose: it ends the turn in the battle and continues
        // from the city map, and the two never run together (the battle is paused while the
        // city is up). Any other key bound in two handlers is a clash.
        let allowed = key == "Space" && distinct.len() == 2;
        assert!(
            distinct.len() <= 1 || allowed,
            "{key} is bound in more than one handler: {distinct:?}"
        );
    }
}
