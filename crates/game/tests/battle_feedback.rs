//! Headless tests for the battle's feedback and controls: refusal reasons on the HUD,
//! level-aware click picking, restart, and paced enemy turns.

use std::time::Duration;

use bevy::prelude::*;
use megacity_tactics::battle_view::{
    BattleSim, EnemyPace, Hud, end_turn_and_delay_keys, floor_height, hud_lines, hud_text,
    pick_cell, run_enemy_turns, sync_units,
};
use sim::battle::{Battle, BattleError, Command, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::prototype_map::prototype_map;
use sim::replay::{SimState, StepError, replay, state_hash};
use sim::turn::UnitId;

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 1,
        embedded: None,
    }
}

/// A 6 x 6 floor with a wall at (1, 0).
fn walled() -> TileGrid {
    let mut b = TileGridBuilder::new(6, 6, 1);
    for y in 0..6 {
        for x in 0..6 {
            let kind = if (x, y) == (1, 0) {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            b.place(GridPos { x, y, z: 0 }, part(kind));
        }
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn state() -> SimState {
    let mut s = SimState::new(walled(), 1);
    s.battle = Some(Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 5),
    ]));
    s
}

fn app(pace: Option<EnemyPace>) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(BattleSim::new(state()))
        .add_systems(
            Update,
            (
                end_turn_and_delay_keys,
                run_enemy_turns,
                sync_units,
                hud_text,
            )
                .chain(),
        );
    if let Some(p) = pace {
        app.insert_resource(p);
    }
    app.world_mut().spawn((Text::new(""), Hud));
    app
}

fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}

fn hud(app: &mut App) -> String {
    app.world_mut()
        .query::<(&Text, &Hud)>()
        .iter(app.world())
        .next()
        .unwrap()
        .0
        .0
        .clone()
}

fn sim(app: &App) -> &BattleSim {
    app.world().resource::<BattleSim>()
}

#[test]
fn walking_into_a_wall_is_refused_and_the_hud_says_why() {
    let mut app = app(None);
    app.update();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        });
    assert_eq!(
        sim(&app).refusal(),
        Some(StepError::Battle(BattleError::Blocked))
    );
    app.update();
    assert!(hud(&mut app).contains("Blocked"), "{}", hud(&mut app));

    // The next accepted command clears it.
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Move {
            unit: UnitId(1),
            to: at(0, 1),
        });
    assert_eq!(sim(&app).refusal(), None);
}

#[test]
fn the_hud_lists_the_turn_order_with_hp() {
    let s = state();
    let text = hud_lines(s.battle.as_ref().unwrap(), None);
    assert!(
        text.contains("Turn order: S1 (10 HP), E2 (10 HP)"),
        "{text}"
    );
    assert!(text.contains("AP 4/6"), "{text}");
}

#[test]
fn r_restarts_from_the_starting_state() {
    let mut app = app(None);
    app.update();
    press(&mut app, KeyCode::Space); // the enemy plays its turn too
    assert!(!sim(&app).log().is_empty());
    press(&mut app, KeyCode::KeyR);
    assert!(sim(&app).log().is_empty());
    assert_eq!(state_hash(sim(&app).state()), state_hash(&state()));
}

#[test]
fn a_paced_enemy_plays_one_command_per_tick_and_the_log_still_replays() {
    // A 1 ns timer fires on every update that has any elapsed time.
    let mut app = app(Some(EnemyPace::new(Duration::from_nanos(1))));
    app.update();
    press(&mut app, KeyCode::Space);
    let after_space = sim(&app).log().len();
    let mut updates = 0;
    while battle_active_side(&app) == Side::Enemy {
        std::thread::sleep(Duration::from_millis(1));
        app.update();
        updates += 1;
        assert!(updates < 100, "the enemy never finished its turn");
    }
    let enemy_commands = sim(&app).log().len() - after_space;
    assert!(
        enemy_commands > 1,
        "the enemy moved several times: {enemy_commands}"
    );
    assert!(
        updates >= enemy_commands,
        "at most one enemy command per update"
    );
    let s = sim(&app);
    assert_eq!(
        state_hash(&replay(s.start().clone(), s.log())),
        state_hash(s.state())
    );
}

fn battle_active_side(app: &App) -> Side {
    let b = sim(app).battle().unwrap();
    b.unit(b.active().unwrap()).unwrap().side()
}

/// A ray pointing straight down onto the middle of cell (x, y).
fn ray_down_at(x: f32, y: f32) -> Ray3d {
    Ray3d::new(Vec3::new(x + 0.5, 50.0, y + 0.5), Dir3::NEG_Y)
}

#[test]
fn a_click_on_the_platform_picks_the_upper_level() {
    // The prototype office deck covers x 14..22, y 2..9 on level 1.
    assert_eq!(
        pick_cell(ray_down_at(15.0, 4.0), &prototype_map(), 1),
        Some(GridPos { x: 15, y: 4, z: 1 })
    );
}

#[test]
fn a_click_beside_the_platform_falls_through_to_the_ground() {
    assert_eq!(
        pick_cell(ray_down_at(1.0, 1.0), &prototype_map(), 1),
        Some(at(1, 1))
    );
}

#[test]
fn viewing_the_ground_picks_the_ground_under_the_platform() {
    assert_eq!(
        pick_cell(ray_down_at(15.0, 4.0), &prototype_map(), 0),
        Some(at(15, 4))
    );
}

#[test]
fn a_click_off_the_map_picks_nothing() {
    let grid = prototype_map();
    assert_eq!(pick_cell(ray_down_at(-3.0, 2.0), &grid, 1), None);
    assert_eq!(pick_cell(ray_down_at(40.0, 2.0), &grid, 1), None);
}

#[test]
fn a_slanted_ray_lands_on_the_floor_surface() {
    // Aim at the floor-top point of cell (2, 2) from the side, as the camera does.
    let target = Vec3::new(2.5, floor_height(0), 2.5);
    let origin = target + Vec3::new(-10.0, 10.0, -10.0);
    let ray = Ray3d::new(origin, Dir3::new(target - origin).unwrap());
    assert_eq!(pick_cell(ray, &prototype_map(), 0), Some(at(2, 2)));
}
