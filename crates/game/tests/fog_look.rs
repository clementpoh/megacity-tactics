//! How a cell is drawn under fog of war (ADR 0013): visible, remembered or unseen. The
//! choice and the memory are pure, so they are tested without a window.

use std::collections::BTreeSet;

use megacity_tactics::fog::{FogLook, FogMemory, fog_look};
use sim::grid::GridPos;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

#[test]
fn a_cell_in_view_is_visible() {
    let mut mem = FogMemory::default();
    let view: BTreeSet<GridPos> = [at(1, 1)].into_iter().collect();
    mem.update(&view);
    assert_eq!(fog_look(&mem, &view, at(1, 1)), FogLook::Visible);
}

#[test]
fn a_cell_seen_before_but_not_now_is_remembered() {
    let mut mem = FogMemory::default();
    mem.update(&[at(1, 1)].into_iter().collect());
    let now: BTreeSet<GridPos> = BTreeSet::new();
    mem.update(&now);
    assert_eq!(fog_look(&mem, &now, at(1, 1)), FogLook::Remembered);
}

#[test]
fn a_cell_never_seen_is_unseen() {
    let mem = FogMemory::default();
    let view: BTreeSet<GridPos> = BTreeSet::new();
    assert_eq!(fog_look(&mem, &view, at(4, 4)), FogLook::Unseen);
}

#[test]
fn memory_only_grows_as_the_squad_sees_new_cells() {
    let mut mem = FogMemory::default();
    mem.update(&[at(0, 0)].into_iter().collect());
    mem.update(&[at(5, 5)].into_iter().collect());
    assert!(mem.knows(at(0, 0)), "an earlier sighting is kept");
    assert!(mem.knows(at(5, 5)));
    assert!(!mem.knows(at(9, 9)));
}

#[test]
fn a_remembered_cell_hides_units_and_civilians_but_keeps_its_terrain() {
    use megacity_tactics::fog::shows_units;
    assert!(shows_units(FogLook::Visible));
    assert!(
        !shows_units(FogLook::Remembered),
        "no units in remembered cells"
    );
    assert!(!shows_units(FogLook::Unseen));
}

#[test]
fn squad_markers_are_always_shown_and_enemies_only_in_view() {
    use megacity_tactics::fog::marker_shown;
    assert!(
        marker_shown(FogLook::Unseen, true),
        "a squad unit is always shown"
    );
    assert!(
        marker_shown(FogLook::Visible, false),
        "an enemy in view is shown"
    );
    assert!(
        !marker_shown(FogLook::Remembered, false),
        "an enemy out of view is hidden"
    );
    assert!(
        !marker_shown(FogLook::Unseen, false),
        "an unseen enemy is hidden"
    );
}

#[test]
fn a_marker_is_shown_only_when_both_its_level_and_its_fog_allow_it() {
    use megacity_tactics::fog::shown_with_level;
    // The level rule and the fog rule must both agree: neither overrides the other.
    assert!(shown_with_level(true, FogLook::Visible, false));
    assert!(
        !shown_with_level(false, FogLook::Visible, false),
        "above the viewed level stays hidden"
    );
    assert!(
        !shown_with_level(true, FogLook::Remembered, false),
        "out of view stays hidden"
    );
    assert!(
        shown_with_level(true, FogLook::Unseen, true),
        "a squad unit is always shown on its level"
    );
}

#[test]
fn only_never_seen_terrain_is_hidden() {
    use megacity_tactics::fog::terrain_shown;
    // Visible and remembered terrain are drawn; only cells never seen are hidden (ADR 0013).
    assert!(terrain_shown(FogLook::Visible));
    assert!(
        terrain_shown(FogLook::Remembered),
        "remembered terrain stays drawn"
    );
    assert!(!terrain_shown(FogLook::Unseen));
}
