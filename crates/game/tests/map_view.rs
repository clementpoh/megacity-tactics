//! Headless tests for the map view wiring: key presses, level visibility and
//! spawning. No window or GPU is needed: the app runs on `MinimalPlugins` with the
//! same systems the game uses.

use bevy::prelude::*;
use megacity_tactics::view::LevelView;
use megacity_tactics::{CellLevel, View, apply_level_visibility, handle_level_keys};
use sim::grid::{FactionId, GridPos, MapPart, Material, PartKind, TileGridBuilder};

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: Some(FactionId(0)),
        value: 1,
        hp: 5,
        embedded: None,
    }
}

/// An app with the input and level systems, and one cell on each of 3 levels.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(View(LevelView::new(3)))
        .add_systems(Update, (handle_level_keys, apply_level_visibility).chain());
    for level in 0..3u8 {
        app.world_mut()
            .spawn((CellLevel(level), Visibility::Inherited));
    }
    app
}

fn visible_levels(app: &mut App) -> Vec<u8> {
    let mut v: Vec<u8> = app
        .world_mut()
        .query::<(&CellLevel, &Visibility)>()
        .iter(app.world())
        .filter(|(_, vis)| **vis != Visibility::Hidden)
        .map(|(l, _)| l.0)
        .collect();
    v.sort_unstable();
    v
}

fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(key);
    // Clear just_pressed so the next press is a new event.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
}

#[test]
fn starts_showing_every_level() {
    let mut app = app();
    app.update();
    assert_eq!(visible_levels(&mut app), vec![0, 1, 2]);
}

#[test]
fn down_arrow_hides_the_top_level() {
    let mut app = app();
    press(&mut app, KeyCode::ArrowDown);
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    assert_eq!(visible_levels(&mut app), vec![0, 1]);
}

#[test]
fn up_arrow_raises_the_view() {
    let mut app = app();
    press(&mut app, KeyCode::ArrowDown);
    press(&mut app, KeyCode::ArrowDown);
    assert_eq!(app.world().resource::<View>().0.level(), 0);
    press(&mut app, KeyCode::ArrowUp);
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    assert_eq!(visible_levels(&mut app), vec![0, 1]);
}

#[test]
fn page_keys_also_switch_levels() {
    let mut app = app();
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(visible_levels(&mut app), vec![0]);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(visible_levels(&mut app), vec![0, 1]);
}

#[test]
fn keys_cannot_move_the_view_past_either_end() {
    let mut app = app();
    for _ in 0..5 {
        press(&mut app, KeyCode::ArrowUp);
    }
    assert_eq!(app.world().resource::<View>().0.level(), 2);
    for _ in 0..5 {
        press(&mut app, KeyCode::ArrowDown);
    }
    assert_eq!(app.world().resource::<View>().0.level(), 0);
    assert_eq!(visible_levels(&mut app), vec![0]);
}

#[test]
fn unrelated_keys_do_nothing() {
    let mut app = app();
    press(&mut app, KeyCode::KeyA);
    assert_eq!(app.world().resource::<View>().0.level(), 2);
}

#[test]
fn plugin_spawns_one_entity_per_map_part() {
    let mut b = TileGridBuilder::new(4, 4, 2);
    b.place(GridPos { x: 0, y: 0, z: 0 }, part(PartKind::Floor));
    b.place(GridPos { x: 1, y: 0, z: 0 }, part(PartKind::Floor));
    b.place(GridPos { x: 2, y: 2, z: 1 }, part(PartKind::Wall));
    let grid = b.build();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(megacity_tactics::MapViewPlugin { grid });
    app.update();

    let mut levels: Vec<u8> = app
        .world_mut()
        .query::<&CellLevel>()
        .iter(app.world())
        .map(|l| l.0)
        .collect();
    levels.sort_unstable();
    assert_eq!(levels, vec![0, 0, 1]);
}
