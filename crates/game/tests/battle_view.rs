//! Headless tests for the battle wiring. The app runs on `MinimalPlugins` with the same
//! systems the game uses; no window or GPU.

use bevy::prelude::*;
use megacity_tactics::battle_view::{
    BattleSim, Hud, UnitMarker, end_turn_and_delay_keys, hud_text, run_enemy_turns, sync_units,
};
use sim::battle::{Battle, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::replay::SimState;
use sim::turn::UnitId;

fn floor() -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value: 0,
        hp: 1,
        embedded: None,
    }
}

fn arena() -> TileGrid {
    let mut b = TileGridBuilder::new(6, 6, 1);
    for y in 0..6 {
        for x in 0..6 {
            b.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b.build()
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn state(units: Vec<Unit>) -> SimState {
    let mut s = SimState::new(arena(), 1);
    s.battle = Some(Battle::new(units));
    s
}

fn app(units: Vec<Unit>) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(BattleSim::new(state(units)))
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

fn battle(app: &App) -> &Battle {
    app.world()
        .resource::<BattleSim>()
        .state()
        .battle
        .as_ref()
        .unwrap()
}

#[test]
fn space_ends_the_squad_units_turn() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 7),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    assert_eq!(battle(&app).active(), Some(UnitId(1)));
    press(&mut app, KeyCode::Space);
    assert_eq!(battle(&app).active(), Some(UnitId(2)));
}

#[test]
fn d_delays_the_squad_units_turn() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 7),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    press(&mut app, KeyCode::KeyD);
    assert_eq!(battle(&app).active(), Some(UnitId(2)));
    assert_eq!(battle(&app).queue_ids().last(), Some(UnitId(1)));
}

#[test]
fn enemy_turns_play_themselves_until_a_squad_unit_is_up() {
    // Squad unit ends its turn; the enemy acts through the AI with no input, and the
    // turn comes back to the squad.
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 0), 10, 5),
    ]);
    app.update();
    press(&mut app, KeyCode::Space);
    app.update();
    assert_eq!(battle(&app).active(), Some(UnitId(1)), "back to the squad");
    assert_eq!(battle(&app).round_number(), 2);
    let enemy = battle(&app).unit(UnitId(2)).unwrap();
    assert_ne!(enemy.pos(), at(5, 0), "the enemy moved on its own");
}

#[test]
fn every_unit_has_a_marker_and_dead_units_lose_theirs() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(
            UnitId(2),
            Side::Enemy,
            at(1, 0),
            sim::battle::ATTACK_DAMAGE,
            5,
        ),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    let count = |app: &mut App| {
        app.world_mut()
            .query::<&UnitMarker>()
            .iter(app.world())
            .count()
    };
    assert_eq!(count(&mut app), 3);
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(sim::battle::Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        });
    app.update();
    assert_eq!(count(&mut app), 2, "the dead enemy's marker is removed");
}

#[test]
fn markers_follow_their_units() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 5),
    ]);
    app.update();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(sim::battle::Command::Move {
            unit: UnitId(1),
            to: at(1, 0),
        });
    app.update();
    let mut q = app.world_mut().query::<&UnitMarker>();
    let marker = q.iter(app.world()).find(|m| m.0 == UnitId(1)).unwrap();
    assert_eq!(marker.1, at(1, 0));
}

#[test]
fn the_hud_shows_round_active_unit_and_ap() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 5),
    ]);
    app.update();
    let text = app
        .world_mut()
        .query::<(&Text, &Hud)>()
        .iter(app.world())
        .next()
        .unwrap()
        .0
        .0
        .clone();
    assert!(text.contains("Round 1"), "{text}");
    assert!(text.contains("Unit 1"), "{text}");
    assert!(text.contains("AP 4"), "{text}");
}

#[test]
fn the_hud_announces_the_outcome() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(
            UnitId(2),
            Side::Enemy,
            at(1, 0),
            sim::battle::ATTACK_DAMAGE,
            5,
        ),
    ]);
    app.update();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(sim::battle::Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        });
    app.update();
    let text = app
        .world_mut()
        .query::<(&Text, &Hud)>()
        .iter(app.world())
        .next()
        .unwrap()
        .0
        .0
        .clone();
    assert!(text.contains("Squad wins"), "{text}");
}

#[test]
fn every_change_goes_through_replay_and_advances_the_tick() {
    let mut app = app(vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 7),
        Unit::new(UnitId(3), Side::Enemy, at(5, 5), 10, 1),
    ]);
    app.update();
    let before = app.world().resource::<BattleSim>().state().tick;
    press(&mut app, KeyCode::Space);
    let after = app.world().resource::<BattleSim>().state().tick;
    assert_eq!(after, before + 1, "one key, one command, one tick");
}

#[test]
fn the_session_log_replays_to_the_same_state() {
    // Every command the game sends is recorded, so replaying the log from the starting
    // state reproduces the final state exactly (AGENTS.md: record every playtest session).
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(5, 0), 10, 5),
    ];
    let mut app = app(units.clone());
    app.update();
    press(&mut app, KeyCode::Space); // squad ends turn; enemy AI plays its turn
    app.update();
    let sim = app.world().resource::<BattleSim>();
    assert!(!sim.log().is_empty(), "commands were recorded");
    let replayed = sim::replay::replay(state(units), sim.log());
    assert_eq!(
        sim::replay::state_hash(&replayed),
        sim::replay::state_hash(sim.state()),
        "the recorded log reproduces the session"
    );
}

#[test]
fn a_full_squad_round_brings_the_enemies_closer_to_the_squad() {
    // The screenshot script plays a round; this checks the outcome from state, which is
    // what the picture can't show reliably: after one squad round, each enemy has moved
    // nearer to its nearest squad unit than it started.
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(0, 1), 10, 8),
        Unit::new(UnitId(10), Side::Enemy, at(5, 5), 10, 5),
    ];
    let mut app = app(units);
    app.update();
    let dist = |app: &App| {
        let b = battle(app);
        let e = b.unit(UnitId(10)).unwrap().pos();
        [UnitId(1), UnitId(2)]
            .into_iter()
            .map(|id| {
                let p = b.unit(id).unwrap().pos();
                p.x.abs_diff(e.x) + p.y.abs_diff(e.y)
            })
            .min()
            .unwrap()
    };
    let before = dist(&app);
    press(&mut app, KeyCode::Space);
    app.update();
    press(&mut app, KeyCode::Space);
    app.update();
    assert!(
        dist(&app) < before,
        "enemy should close the gap: {} -> {}",
        before,
        dist(&app)
    );
}
