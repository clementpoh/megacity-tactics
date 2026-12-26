//! The camera that follows turns, the pace of enemy turns and the overview, on the real plugin
//! without a renderer.
use bevy::prelude::*;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::camera::CameraTarget;
use megacity_tactics::settings::{EnemySpeed, Settings};
use megacity_tactics::{MapViewPlugin, View};
use sim::battle::{Battle, Command, Side, Unit};
use sim::fog::Facing;
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::replay::SimState;
use sim::turn::UnitId;
use std::time::Duration;

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// An open yard. A wall across column 12 hides whatever stands beyond it.
fn yard() -> TileGrid {
    let mut grid = TileGridBuilder::new(24, 9, 1);
    for y in 0..9 {
        for x in 0..24 {
            let kind = if x == 12 {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            grid.place(
                at(x, y),
                MapPart {
                    kind,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 9,
                    embedded: None,
                },
            );
        }
    }
    grid.build()
}

/// Agents at the west end and one enemy, who acts between them. The pace is too slow to see
/// an enemy command in the test, unless something hurries it.
fn app(enemy: GridPos) -> App {
    let unit = |id, side, pos, initiative, facing| {
        Unit::with_facing(UnitId(id), side, pos, 10, initiative, facing)
    };
    let battle = Battle::new(vec![
        unit(1, Side::Squad, at(1, 4), 9, Facing::East),
        unit(11, Side::Enemy, enemy, 5, Facing::West),
        unit(2, Side::Squad, at(1, 8), 1, Facing::East),
    ]);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(50),
        ))
        .add_plugins(MapViewPlugin {
            grid: yard(),
            focus: (2., 4.),
        })
        .add_plugins(BattlePlugin {
            state: SimState::mission(yard(), 1, battle, 0),
            enemy_delay: Duration::from_secs(60),
        });
    app.world_mut().spawn(Window::default());
    app.update();
    app
}

fn focus(app: &App) -> (f32, f32) {
    app.world().resource::<CameraTarget>().focus
}
fn active(app: &App) -> Option<UnitId> {
    app.world().resource::<BattleSim>().battle()?.active()
}
fn send(app: &mut App, command: Command) {
    app.world_mut().resource_mut::<BattleSim>().send(command);
    let sim = app.world().resource::<BattleSim>();
    assert_eq!(sim.refusal(), None);
    app.update();
}
fn walk_enemy(app: &mut App, to: GridPos) {
    let unit = UnitId(11);
    send(app, Command::Move { unit, to });
}
fn tap(app: &mut App, key: KeyCode) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}
fn shows(app: &mut App, text: &str) -> bool {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .any(|t| t.contains(text))
}

#[test]
fn the_camera_goes_to_an_enemy_in_sight_and_then_to_the_next_agent() {
    let mut app = app(at(8, 4));
    send(&mut app, Command::EndTurn);
    assert_eq!(active(&app), Some(UnitId(11)));
    let before = focus(&app);
    walk_enemy(&mut app, at(7, 4));
    assert_ne!(focus(&app), before);
    assert_eq!(focus(&app), (7.5, 4.5));
    // A step this small is already in the middle of the view.
    walk_enemy(&mut app, at(6, 4));
    assert_eq!(focus(&app), (7.5, 4.5));
    send(&mut app, Command::EndTurn);
    assert_eq!(active(&app), Some(UnitId(2)));
    assert_eq!(focus(&app), (1.5, 8.5));
}

#[test]
fn an_enemy_out_of_sight_never_moves_the_camera() {
    let mut app = app(at(20, 4));
    send(&mut app, Command::EndTurn);
    let before = focus(&app);
    walk_enemy(&mut app, at(19, 4));
    walk_enemy(&mut app, at(18, 4));
    assert_eq!(focus(&app), before);
}

#[test]
fn the_camera_stays_put_when_following_is_off() {
    let mut app = app(at(8, 4));
    app.world_mut().resource_mut::<Settings>().camera_follow = false;
    let before = focus(&app);
    send(&mut app, Command::EndTurn);
    walk_enemy(&mut app, at(7, 4));
    send(&mut app, Command::EndTurn);
    assert_eq!(focus(&app), before);
}

#[test]
fn holding_the_end_turn_key_skips_an_enemy_turn_and_a_tap_does_not() {
    let mut app = app(at(20, 4));
    tap(&mut app, KeyCode::Space);
    assert_eq!(active(&app), Some(UnitId(11)));
    tap(&mut app, KeyCode::Space);
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(active(&app), Some(UnitId(11)), "a tap waits for the pace");
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Space);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    for _ in 0..10 {
        app.update();
    }
    // The same press does not run on and end the next agent's turn.
    assert_eq!(active(&app), Some(UnitId(2)));
}

#[test]
fn instant_enemy_turns_need_no_key() {
    let mut app = app(at(20, 4));
    app.world_mut().resource_mut::<Settings>().enemy_speed = EnemySpeed::Instant;
    tap(&mut app, KeyCode::Space);
    app.update();
    assert_eq!(active(&app), Some(UnitId(2)));
}

#[test]
fn the_mission_menu_changes_both_settings() {
    let mut app = app(at(20, 4));
    tap(&mut app, KeyCode::Escape);
    assert!(shows(&mut app, "Enemy turns · Normal"));
    assert!(shows(&mut app, "Camera follows turns · On"));
    tap(&mut app, KeyCode::KeyE);
    tap(&mut app, KeyCode::KeyC);
    app.update();
    assert!(shows(&mut app, "Enemy turns · Fast"));
    assert!(shows(&mut app, "Camera follows turns · Off"));
}

#[test]
fn the_overview_frames_the_map_holds_the_battle_and_goes_back() {
    let mut app = app(at(20, 4));
    app.world_mut().resource_mut::<Settings>().enemy_speed = EnemySpeed::Instant;
    let camera = *app.world().resource::<CameraTarget>();
    let view = app.world().resource::<View>().0;
    tap(&mut app, KeyCode::KeyM);
    app.update();
    assert!(shows(&mut app, "MAP OVERVIEW"));
    assert!(!shows(&mut app, "End turn"), "the battle panels step aside");
    let above = *app.world().resource::<CameraTarget>();
    assert_eq!(above.focus, (12., 4.5));
    assert!(above.rig.distance() > camera.rig.distance());
    let (x, y, z) = above.rig.offset();
    assert!(y > 10. * x.hypot(z), "it looks almost straight down");

    // The end-turn key does nothing here.
    tap(&mut app, KeyCode::Space);
    assert_eq!(active(&app), Some(UnitId(1)));

    tap(&mut app, KeyCode::KeyM);
    app.update();
    assert!(!shows(&mut app, "MAP OVERVIEW") && shows(&mut app, "End turn"));
    let back = app.world().resource::<CameraTarget>();
    assert_eq!((back.rig, back.focus), (camera.rig, camera.focus));
    assert_eq!(app.world().resource::<View>().0, view);
}

#[test]
fn standalone_openings_keep_the_observers_and_first_defender_in_view() {
    use megacity_tactics::playtest::Study;
    let mut app = app(at(17, 4));
    for study in [Study::Borer, Study::Office] {
        app.world_mut()
            .resource_mut::<BattleSim>()
            .launch_study(study);
        app.update();
        let b = app.world().resource::<BattleSim>().battle().unwrap();
        let agent = b.unit(b.active().unwrap()).unwrap();
        assert_eq!(agent.side(), Side::Squad);
        let p = agent.pos();
        let middle = (f32::from(p.x) + 0.5, f32::from(p.y) + 0.5);
        if study == Study::Office {
            assert_eq!(app.world().resource::<View>().0.focused_level(), Some(p.z));
            assert_eq!(focus(&app), middle);
        } else {
            assert!(Vec2::from(middle).distance(Vec2::from(focus(&app))) < 3.);
        }
    }
}
