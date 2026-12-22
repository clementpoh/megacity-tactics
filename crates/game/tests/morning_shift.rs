//! Play through the opening with real key presses and replay the recorded walk.
use bevy::prelude::*;
use megacity_tactics::{
    MapViewPlugin,
    battle_view::{BattlePlugin, BattleSim, MorningShiftPlugin},
    playtest::replay_file,
};
use sim::{
    grid::GridPos,
    prototype_map::{prototype_map, prototype_state},
    replay::state_hash,
    turn::UnitId,
};

fn investigation(dir: &tempfile::TempDir) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: (3., 3.),
        })
        .add_plugins(BattlePlugin {
            state: prototype_state(),
            enemy_delay: std::time::Duration::ZERO,
        });
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    sim.record_to(dir.path().into());
    app.add_plugins(MorningShiftPlugin);
    app.world_mut().spawn(Window::default());
    app.update();
    app
}

fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
}

fn count(app: &mut App, line: &str) -> usize {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .filter(|t| t.contains(line))
        .count()
}

#[test]
fn both_orchard_leads_reveal_the_same_case_and_replay_the_founders_walk() {
    for first in [KeyCode::Digit1, KeyCode::Digit2] {
        let dir = tempfile::tempdir().unwrap();
        let mut app = investigation(&dir);
        assert_eq!(count(&mut app, "Five inspectors overdue"), 2);
        assert_eq!(count(&mut app, "End turn"), 0);
        tap(&mut app, KeyCode::Space);
        assert!(app.world().resource::<BattleSim>().log().is_empty());
        for (i, key) in [first, KeyCode::Enter].into_iter().enumerate() {
            tap(&mut app, key);
            let log = (first == KeyCode::Digit2) == (i == 0);
            if log {
                assert_eq!(count(&mut app, "06:42"), 5);
                assert_eq!(count(&mut app, "06:42:17"), 0);
            } else {
                assert_eq!(count(&mut app, "all five homes"), 1);
            }
            tap(&mut app, KeyCode::Enter);
            if log {
                assert_eq!(count(&mut app, "06:42:17"), 5);
            } else {
                assert_eq!(count(&mut app, "green cord"), 1);
            }
            assert_eq!(count(&mut app, "Send Tomas"), i);
        }
        tap(&mut app, KeyCode::Enter);
        assert_eq!(count(&mut app, "Two taps"), 1);
        let sim = app.world().resource::<BattleSim>();
        let battle = sim.battle().unwrap();
        assert_eq!(battle.active(), Some(UnitId(2)));
        assert_eq!(
            battle.unit(UnitId(1)).unwrap().pos(),
            GridPos { x: 7, y: 5, z: 1 }
        );
        assert_eq!(
            battle.unit(UnitId(2)).unwrap().pos(),
            GridPos { x: 6, y: 4, z: 1 }
        );
        assert_eq!(battle.round_number(), 1);
        assert_eq!(sim.refusal(), None);
        let before = sim.version();
        tap(&mut app, KeyCode::Digit2);
        assert_eq!(count(&mut app, "Two taps"), 1);
        let sim = app.world().resource::<BattleSim>();
        assert_eq!(sim.version(), before);
        let recording = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            state_hash(&replay_file(&recording).unwrap()),
            state_hash(sim.state())
        );
        tap(&mut app, KeyCode::Enter);
        assert_eq!(count(&mut app, "Lift key returned warm"), 1);
        assert_eq!(count(&mut app, "Five badges read"), 1);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(count(&mut app, "Take command"), 0);
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(count(&mut app, "Last seen at the upper lift doors"), 1);
        assert_eq!(count(&mut app, "Take command"), 1);
        assert_eq!(count(&mut app, "End turn"), 0);
        assert_eq!(
            app.world().resource::<megacity_tactics::View>().0.level(),
            0
        );
        assert_eq!(app.world().resource::<BattleSim>().version(), before);
        tap(&mut app, KeyCode::Enter);
        app.update();
        assert_eq!(count(&mut app, "End turn"), 1);
        assert_eq!(count(&mut app, "Five badges read"), 0);
        let sim = app.world().resource::<BattleSim>();
        assert!(sim.log().is_empty());
        assert_eq!(
            state_hash(sim.state()),
            state_hash(&sim::orchard::search().with_extraction(None))
        );
        assert_eq!(count(&mut app, "Search the flooded gallery"), 1);
        assert_eq!(count(&mut app, "E13"), 0);
        assert_eq!(count(&mut app, "Tomas missing"), 1);
        assert_eq!(
            app.world().resource::<megacity_tactics::View>().0.level(),
            1
        );
        tap(&mut app, KeyCode::Space);
        assert_eq!(
            app.world()
                .resource::<BattleSim>()
                .battle()
                .unwrap()
                .active(),
            Some(UnitId(3))
        );
        let checkpoint = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|path| path != &recording)
            .unwrap();
        assert_eq!(
            state_hash(&replay_file(&checkpoint).unwrap()),
            state_hash(app.world().resource::<BattleSim>().state())
        );
        app.world_mut().resource_mut::<BattleSim>().restart();
        assert_eq!(
            state_hash(app.world().resource::<BattleSim>().state()),
            state_hash(&sim::orchard::search().with_extraction(None))
        );
    }
}

#[test]
fn restarting_the_investigation_clears_the_evidence_and_restores_the_party() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = investigation(&dir);
    tap(&mut app, KeyCode::Digit2);
    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(count(&mut app, "06:42:17"), 0);
    assert_eq!(count(&mut app, "Talk to the supervisor"), 1);
    let sim = app.world().resource::<BattleSim>();
    assert!(sim.log().is_empty());
    assert_eq!(
        state_hash(sim.state()),
        state_hash(&sim::orchard::mission())
    );
}

#[test]
fn restarting_during_the_ride_or_from_the_file_restores_six() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = investigation(&dir);
    for ticks in [3, 35, 60] {
        for _ in 0..6 {
            tap(&mut app, KeyCode::Enter);
        }
        for _ in 0..ticks {
            app.update();
        }
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(count(&mut app, "Talk to the supervisor"), 1);
        assert_eq!(
            app.world().resource::<megacity_tactics::View>().0.level(),
            1
        );
        assert_eq!(
            state_hash(app.world().resource::<BattleSim>().state()),
            state_hash(&sim::orchard::mission())
        );
    }
}

#[test]
fn orchard_clues_use_the_displayed_shortcuts_and_accept_map_clicks() {
    use megacity_tactics::controls::{Bind, Bindings};
    let dir = tempfile::tempdir().unwrap();
    let mut app = investigation(&dir);
    app.world_mut()
        .resource_mut::<Bindings>()
        .rebind(Bind::Two, KeyCode::KeyJ)
        .unwrap();
    app.update();
    assert_eq!(count(&mut app, "[J]   Read"), 1);
    tap(&mut app, KeyCode::Digit2);
    assert_eq!(count(&mut app, "06:42"), 0);
    tap(&mut app, KeyCode::KeyJ);
    assert_eq!(count(&mut app, "06:42"), 5);
    tap(&mut app, KeyCode::Escape);

    // Supply the rectangle a UI layout pass would have placed over the supervisor.
    let world = app.world_mut();
    let pin = world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .find(|(text, _)| text.0 == "1")
        .unwrap()
        .1
        .parent();
    let point = Vec2::new(320., 200.);
    world.get_mut::<ComputedNode>(pin).unwrap().size = Vec2::splat(34.);
    world
        .entity_mut(pin)
        .insert(UiGlobalTransform::from_translation(point));
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .set_cursor_position(Some(point));
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    assert_eq!(count(&mut app, "all five homes"), 1);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
}
