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
    SimState::mission(
        walled(),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(5, 5), 10, 5),
        ]),
        0,
    )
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
    let text = hud_lines(s.battle().unwrap(), None);
    assert!(
        text.contains("Turn order: S1 (10 HP), E2 (10 HP)"),
        "{text}"
    );
    assert!(text.contains("AP 4/6"), "{text}");
}

#[test]
fn r_alone_preserves_progress_and_an_explicit_restart_restores_the_start() {
    let mut app = app(None);
    app.update();
    press(&mut app, KeyCode::Space); // the enemy plays its turn too
    assert!(!sim(&app).log().is_empty());
    let before = state_hash(sim(&app).state());
    press(&mut app, KeyCode::KeyR);
    assert_eq!(before, state_hash(sim(&app).state()));
    app.world_mut().resource_mut::<BattleSim>().restart();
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

// Statuses in the HUD (ADR 0009): the turn order tags each unit that is burning or knocked
// down, with the turns left, so a player sees who is burning without opening anything.

#[test]
fn a_burning_unit_is_tagged_in_the_turn_order() {
    let s = state();
    let mut g = s.grid().clone();
    let mut b = s.battle().unwrap().clone();
    b.apply(&mut g, Command::Ignite { unit: UnitId(2) })
        .unwrap();
    let text = hud_lines(&b, None);
    assert!(
        text.contains(&format!("E2 (10 HP, burning {})", sim::battle::BURN_TURNS)),
        "{text}"
    );
    assert!(
        text.contains("S1 (10 HP)"),
        "an unaffected unit keeps its plain tag: {text}"
    );
}

#[test]
fn a_knocked_down_unit_is_tagged_in_the_turn_order() {
    // Knock the enemy down while it waits, so it is still down when the HUD is read.
    let s = state();
    let mut g = s.grid().clone();
    let mut b = s.battle().unwrap().clone();
    b.apply(&mut g, Command::KnockDown { unit: UnitId(2) })
        .unwrap();
    let text = hud_lines(&b, None);
    assert!(text.contains("E2 (10 HP, knocked down)"), "{text}");
}

#[test]
fn the_turn_order_distinguishes_prone_from_a_lost_turn() {
    // Put the target later in initiative so its entry is still in the queue.
    let mut sim = SimState::mission(
        walled(),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 5),
            Unit::new(UnitId(2), Side::Enemy, at(1, 2), 10, 9)
                .with_kind(sim::battle::UnitKind::Vatborn),
        ]),
        0,
    );
    let punch = Command::Attack {
        unit: UnitId(2),
        target: UnitId(1),
    };
    sim::events::apply_with_events_decided(&mut sim, &sim::replay::Command::Battle(punch), true)
        .unwrap();
    let text = hud_lines(sim.battle().unwrap(), None);
    assert!(text.contains("prone · stand 1 AP"), "{text}");
    assert!(!text.contains("knocked down"));
}

#[test]
fn a_unit_with_two_statuses_shows_both() {
    let s = state();
    let mut g = s.grid().clone();
    let mut b = s.battle().unwrap().clone();
    b.apply(&mut g, Command::Ignite { unit: UnitId(2) })
        .unwrap();
    b.apply(&mut g, Command::KnockDown { unit: UnitId(2) })
        .unwrap();
    let text = hud_lines(&b, None);
    assert!(
        text.contains(&format!(
            "E2 (10 HP, burning {}, knocked down)",
            sim::battle::BURN_TURNS
        )),
        "{text}"
    );
}

#[test]
fn a_unit_that_walks_into_fire_in_the_game_is_burning_in_the_hud() {
    // Through the game's own BattleSim::send, not the sim directly. The squad unit at (3,1)
    // attacks the gas-line wall at (3,0) until it breaks: the release sets fire on the cells
    // round it. The unit then steps into a burning cell, and the HUD must show it burning.
    use sim::grid::{Embedded, EmbeddedSystem, FactionId};
    let mut g = TileGridBuilder::new(7, 3, 1);
    for y in 0..3 {
        for x in 0..7 {
            g.place(at(x, y), part(PartKind::Floor));
        }
    }
    g.place(
        at(3, 0),
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: Some(FactionId(0)),
            value: 50,
            hp: 1,
            embedded: Some(Embedded {
                system: EmbeddedSystem::GasLine,
                owner: Some(FactionId(0)),
                value: 40,
            }),
        },
    );
    let s = SimState::mission(
        g.build(),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(3, 1), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(6, 2), 10, 5),
        ]),
        0,
    );
    let mut bs = megacity_tactics::battle_view::BattleSim::new(s);
    // One attack breaks the wall (hp 1) and releases the gas line.
    bs.send(Command::AttackPart {
        unit: UnitId(1),
        at: at(3, 0),
    });
    assert!(
        bs.state().grid().surface(at(2, 0)).is_some()
            || bs.state().grid().surface(at(3, 1)).is_some(),
        "the released gas line set fire beside the wall"
    );
    // The unit attacked from (3,1), so it stands there. It has 2 AP left: step to (2,1),
    // which is not burning, then to (2,0), which is. Entering the burning cell must set it
    // burning, and the HUD must say so.
    assert!(
        bs.state().grid().surface(at(2, 0)).is_some(),
        "(2,0) must be burning for the step to test fire"
    );
    bs.send(Command::Move {
        unit: UnitId(1),
        to: at(2, 1),
    });
    bs.send(Command::Move {
        unit: UnitId(1),
        to: at(2, 0),
    });
    let text = hud_lines(bs.battle().unwrap(), None);
    assert!(
        text.contains("S1 (10 HP, burning"),
        "the squad unit that walked into fire must show as burning: {text}"
    );
}

#[test]
fn a_unit_that_walks_into_electrified_water_in_the_game_loses_its_turn() {
    // Through the game's send path, the sim surface tests' sequence: a water main and a power
    // conduit stand as walls; breaking each (one attack, from a cell orthogonally beside it)
    // floods the main's cells and electrifies the water the conduit touches. Unit 3 waits on
    // a dry cell, (1,2), next to live water at (2,2): it must start its turn off the water, or
    // the surface knocks it down at once and the knockdown is spent before it can step. It
    // then steps onto the live water, and the HUD shows it down.
    use sim::grid::{Embedded, EmbeddedSystem, FactionId};
    let wall = |sys: EmbeddedSystem| MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: Some(FactionId(0)),
        value: 50,
        hp: 1,
        embedded: Some(Embedded {
            system: sys,
            owner: Some(FactionId(0)),
            value: 40,
        }),
    };
    let mut g = TileGridBuilder::new(9, 5, 1);
    for y in 0..5 {
        for x in 0..9 {
            g.place(at(x, y), part(PartKind::Floor));
        }
    }
    g.place(at(4, 2), wall(EmbeddedSystem::WaterMain));
    g.place(at(5, 2), wall(EmbeddedSystem::PowerConduit));
    let s = SimState::mission(
        g.build(),
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(4, 1), 10, 9),
            Unit::new(UnitId(2), Side::Squad, at(5, 1), 10, 8),
            Unit::new(UnitId(3), Side::Squad, at(1, 2), 10, 5),
            Unit::new(UnitId(4), Side::Enemy, at(8, 4), 10, 1),
        ]),
        0,
    );
    let mut bs = megacity_tactics::battle_view::BattleSim::new(s);
    bs.send(Command::AttackPart {
        unit: UnitId(1),
        at: at(4, 2),
    });
    assert_eq!(bs.refusal(), None, "unit 1 breaks the water main");
    bs.send(Command::EndTurn);
    bs.send(Command::AttackPart {
        unit: UnitId(2),
        at: at(5, 2),
    });
    assert_eq!(bs.refusal(), None, "unit 2 cuts the conduit");
    bs.send(Command::EndTurn);
    assert_eq!(
        bs.battle().unwrap().active(),
        Some(UnitId(3)),
        "unit 3 has the turn"
    );
    assert!(
        bs.state().grid().surface(at(1, 2)).is_none(),
        "unit 3 waits on a dry cell, so it starts its turn standing"
    );
    assert!(
        matches!(
            bs.state().grid().surface(at(2, 2)),
            Some(sim::grid::Surface::ElectrifiedWater { .. })
        ),
        "the cell beside unit 3 is live"
    );
    bs.send(Command::Move {
        unit: UnitId(3),
        to: at(2, 2),
    });
    let text = hud_lines(bs.battle().unwrap(), None);
    // Stepping onto live water knocks the active unit down, and ADR 0009 skips its turn at
    // once and spends the knockdown there. So the step must be accepted and must pass the
    // turn on: the next unit is the enemy.
    assert_eq!(bs.refusal(), None, "the step into live water is accepted");
    assert_eq!(
        bs.battle().unwrap().active(),
        Some(UnitId(4)),
        "the knocked-down unit's turn passed on: {text}"
    );
}
