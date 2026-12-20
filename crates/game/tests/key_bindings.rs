//! A key must bind to only one action at a time. Check the real handlers for
//! clashes, including new bindings for keys shared by the map and battle.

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
        if line.starts_with("const NUMBER_KEYS:") {
            current_fn = format!("{file}::NUMBER_KEYS");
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
                let file = path
                    .strip_prefix(&src_dir)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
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
        // BattlePaused gates the tactical controls while city_keys handles
        // the map. Permit only the exact pairs exercised in city_flow.
        let battle = match key.as_str() {
            "Space" => "battle_view.rs::end_turn_and_delay_keys",
            "ArrowLeft" | "ArrowRight" => "camera.rs::move_camera",
            "KeyL" | "Escape" => "battle_view/hud.rs::shortcut",
            _ => "",
        };
        let allowed = match key.as_str() {
            "Digit1" | "Digit2" | "Digit3" => {
                distinct == ["battle_view/hud.rs::shortcut", "city.rs::NUMBER_KEYS"]
            }
            _ => distinct == [battle, "city.rs::city_keys"],
        };
        assert!(
            distinct.len() <= 1 || allowed,
            "{key} is bound in more than one handler: {distinct:?}"
        );
    }
}
