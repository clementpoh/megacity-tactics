//! Exercise the actual panel tree and camera resources without a renderer.
use bevy::prelude::*;
use megacity_tactics::battle_view::{BattlePaused, BattlePlugin, BattleSim, CombatLogExpanded};
use megacity_tactics::camera::{CameraFocus, CameraRig, CameraTarget, start_focus};
use megacity_tactics::fog::FogMemory;
use megacity_tactics::{MapViewPlugin, View};
use sim::battle::Command;
use sim::grid::GridPos;
use sim::prototype_map::{prototype_map, prototype_state, prototype_units};

fn battle() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: start_focus(&prototype_units()),
        })
        .add_plugins(BattlePlugin {
            state: prototype_state(),
            enemy_delay: std::time::Duration::ZERO,
        });
    app.world_mut().spawn(Window::default());
    app.update();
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

fn shows(app: &mut App, text: &str) -> bool {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .any(|t| t.contains(text))
}

#[test]
fn turn_spending_updates_the_agent_panel_and_help_replaces_the_log() {
    let mut app = battle();
    assert!(shows(&mut app, "4 / 6 AP"));
    assert!(!shows(&mut app, "MAP KEY"));
    press(&mut app, KeyCode::KeyQ);
    assert!(shows(&mut app, "3.5 / 6 AP"));
    press(&mut app, KeyCode::KeyH);
    assert!(shows(&mut app, "MAP KEY"));
    press(&mut app, KeyCode::KeyL);
    assert!(shows(&mut app, "COMBAT LOG"));
    assert!(!shows(&mut app, "MAP KEY"));
    press(&mut app, KeyCode::Escape);
    assert!(!app.world().resource::<CombatLogExpanded>().0);
    app.insert_resource(BattlePaused);
    app.update();
    assert!(!shows(&mut app, "End turn"));
}

#[test]
fn focus_preserves_zoom_and_restart_resets_the_view_and_history() {
    let mut app = battle();
    let opening = app.world().resource::<FogMemory>().clone();
    let destination = GridPos { x: 2, y: 1, z: 0 };
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        let unit = sim.battle().unwrap().active().unwrap();
        sim.send(Command::Move {
            unit,
            to: destination,
        });
        assert!(!sim.combat_log().all().is_empty());
    }
    {
        let mut target = app.world_mut().resource_mut::<CameraTarget>();
        target.rig.zoom(4.);
        target.rig.rotate(1.);
        target.focus = (21., 21.);
    }
    let offset = app.world().resource::<CameraTarget>().rig.offset();
    press(&mut app, KeyCode::Tab);
    let target = app.world().resource::<CameraTarget>();
    assert_eq!(target.focus, (2.5, 1.5));
    assert_eq!(target.rig.offset(), offset);
    press(&mut app, KeyCode::KeyQ);
    assert_ne!(*app.world().resource::<FogMemory>(), opening);
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::KeyL);
    press(&mut app, KeyCode::KeyR);
    let target = app.world().resource::<CameraTarget>();
    assert_eq!(target.focus, start_focus(&prototype_units()));
    assert_eq!(target.focus, app.world().resource::<CameraFocus>().0);
    assert_eq!(target.rig.offset(), CameraRig::default().offset());
    assert_eq!(
        app.world().resource::<CameraRig>().offset(),
        target.rig.offset()
    );
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    assert_eq!(*app.world().resource::<FogMemory>(), opening);
    assert!(
        app.world()
            .resource::<BattleSim>()
            .combat_log()
            .all()
            .is_empty()
    );
    assert!(!app.world().resource::<CombatLogExpanded>().0);
}

fn hover_button(app: &mut App, name: &str) {
    let world = app.world_mut();
    // Supply the physical rectangles normally computed by the UI layout pass.
    let button = world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .find(|(text, _)| text.0 == name)
        .unwrap()
        .1
        .parent();
    let panel = world.get::<ChildOf>(button).unwrap().parent();
    let point = Vec2::new(430., 340.);
    for entity in [button, panel] {
        world.get_mut::<ComputedNode>(entity).unwrap().size = Vec2::new(118., 40.);
        world
            .entity_mut(entity)
            .insert(UiGlobalTransform::from_translation(point));
    }
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .set_cursor_position(Some(point));
}

#[test]
fn mode_button_explains_the_number_keys_and_cycles_without_spending() {
    let mut app = battle();
    hover_button(&mut app, "Standard");
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    for hint in [
        "1  Quick · 1.5 AP · 55% base",
        "2  Standard · 2 AP · 75% base",
        "3  Aimed · 3 AP · 90% base",
    ] {
        assert!(shows(&mut app, hint), "{hint}");
    }
    assert!(
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .any(|t| t.as_str() == "Aimed")
    );
    assert!(app.world().resource::<BattleSim>().log().is_empty());
}

#[test]
fn clicking_end_turn_sends_one_command_even_when_held() {
    let mut app = battle();
    hover_button(&mut app, "End turn");
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
    app.update();
    let sim = app.world().resource::<BattleSim>();
    assert_eq!(sim.log(), &[sim::replay::Command::Battle(Command::EndTurn)]);
}

#[test]
fn objective_focus_cycles_levels_without_revealing_terrain() {
    let mut app = battle();
    let plan = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "amarant")
        .unwrap()
        .1;
    app.world_mut().resource_mut::<BattleSim>().launch(plan);
    app.update();
    let memory = app.world().resource::<FogMemory>().clone();
    for (key, z) in [
        (KeyCode::KeyO, 0),
        (KeyCode::KeyO, plan.location.levels() - 1),
        (KeyCode::Tab, 0),
    ] {
        press(&mut app, key);
        assert_eq!(app.world().resource::<View>().0.level(), z);
        assert_eq!(app.world().resource::<FogMemory>(), &memory);
    }
}

#[test]
fn crossing_unseen_stairs_and_lifts_follows_the_agent_both_ways() {
    use sim::{
        battle::{Battle, Side, Unit},
        replay::SimState,
        turn::UnitId,
    };
    let plan = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "excavation")
        .unwrap()
        .1;
    let start = plan.start();
    let grid = start.grid();
    let lift = GridPos { x: 13, y: 4, z: 0 };
    assert_eq!(grid.dims().2, 5);
    let stairs = grid.iter().filter_map(|(p, part)| {
        part.is_some_and(|a| a.kind == sim::grid::PartKind::Stairs)
            .then_some(p)
    });
    for pos in stairs.chain([lift]) {
        let mut app = battle();
        app.insert_resource(View(
            megacity_tactics::view::LevelView::new(grid.dims().2).at(pos.z),
        ));
        let b = Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, pos, 10, 9),
            Unit::new(
                UnitId(2),
                Side::Enemy,
                GridPos { x: 21, y: 15, z: 0 },
                10,
                1,
            ),
        ]);
        app.insert_resource(BattleSim::new(SimState::mission(grid.clone(), 17, b, 0)));
        app.update();
        for level in [pos.z + 1, pos.z] {
            press(&mut app, KeyCode::KeyX);
            let sim = app.world().resource::<BattleSim>();
            assert_eq!(sim.refusal(), None);
            assert_eq!(
                sim.battle().unwrap().unit(UnitId(1)).unwrap().pos().z,
                level
            );
            assert_eq!(app.world().resource::<View>().0.level(), level);
        }
    }
}

#[test]
fn automatic_cut_tracks_the_camera_and_restores_the_deck_without_changing_sight() {
    use megacity_tactics::CellPos;
    use sim::{
        battle::{Battle, Side, Unit},
        replay::SimState,
        turn::UnitId,
    };
    let mut app = battle();
    let ground = GridPos { x: 18, y: 6, z: 0 };
    let near = GridPos { x: 17, y: 5, z: 1 };
    let far = GridPos { x: 19, y: 7, z: 1 };
    let unknown = GridPos { x: 21, y: 8, z: 1 };
    let actors = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, ground, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, GridPos { x: 2, y: 2, z: 0 }, 10, 1),
    ]);
    app.insert_resource(BattleSim::new(SimState::mission(
        prototype_map(),
        17,
        actors,
        0,
    )));
    app.insert_resource(FogMemory::default());
    app.world_mut()
        .resource_mut::<FogMemory>()
        .update(&[near, far].into_iter().collect());
    app.world_mut().resource_mut::<CameraTarget>().focus = (18.5, 6.5);
    app.world_mut().resource_mut::<CameraFocus>().0 = (18.5, 6.5);
    app.update();
    let memory = app.world().resource::<FogMemory>().clone();
    let shown = |app: &mut App, p| {
        app.world_mut()
            .query::<(&CellPos, &Visibility)>()
            .iter(app.world())
            .any(|(pos, v)| pos.0 == p && *v != Visibility::Hidden)
    };
    assert!(!shown(&mut app, near));
    assert!(shown(&mut app, far));
    assert!(!shown(&mut app, unknown));
    let mut rig = CameraRig::default();
    rig.rotate(std::f32::consts::PI);
    app.world_mut().resource_mut::<CameraTarget>().rig = rig;
    app.insert_resource(rig);
    app.update();
    assert!(shown(&mut app, near));
    assert!(!shown(&mut app, far));
    press(&mut app, KeyCode::PageUp);
    assert!(shown(&mut app, near) && shown(&mut app, far));
    assert!(!shown(&mut app, unknown));
    press(&mut app, KeyCode::PageDown);
    assert!(!shown(&mut app, near) && !shown(&mut app, far));
    press(&mut app, KeyCode::Home);
    assert!(shown(&mut app, near) && !shown(&mut app, far));
    assert_eq!(&memory, app.world().resource::<FogMemory>());
}

#[test]
fn walking_past_the_stairs_follows_the_final_destination_once() {
    use sim::{
        battle::{Battle, Side, Unit},
        replay::SimState,
        turn::UnitId,
    };
    let mut app = battle();
    let grid = megacity_tactics::playtest::sections()
        .next()
        .unwrap()
        .1
        .start()
        .grid()
        .clone();
    let stairs = GridPos { x: 5, y: 4, z: 0 };
    assert!(sim::path::stairs_link(
        &grid,
        stairs,
        GridPos { z: 1, ..stairs }
    ));
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, GridPos { z: 1, ..stairs }, 10, 9),
        Unit::new(
            UnitId(2),
            Side::Enemy,
            GridPos { x: 21, y: 15, z: 0 },
            10,
            1,
        ),
    ]);
    app.insert_resource(BattleSim::new(SimState::mission(grid, 17, b, 0)));
    press(&mut app, KeyCode::PageUp);
    let to = GridPos { x: 6, ..stairs };
    megacity_tactics::battle_view::click_cell(&mut app.world_mut().resource_mut::<BattleSim>(), to);
    app.update();
    assert_eq!(app.world().resource::<BattleSim>().log().len(), 2);
    assert_eq!(app.world().resource::<View>().0.focused_level(), Some(0));
    assert_eq!(app.world().resource::<CameraTarget>().focus, (6.5, 4.5));
    press(&mut app, KeyCode::PageUp);
    app.update();
    assert_eq!(app.world().resource::<View>().0.focused_level(), Some(1));
}

#[test]
fn automatic_cut_clears_multiple_decks_above_an_upper_agent() {
    use megacity_tactics::{CellPos, view::LevelView};
    use sim::{
        battle::{Battle, Side, Unit},
        grid::TileGridBuilder,
        replay::SimState,
        turn::UnitId,
    };
    let mut app = battle();
    let mut grid = TileGridBuilder::new(24, 24, 4);
    let floor = prototype_map()
        .get(GridPos { x: 1, y: 1, z: 0 })
        .unwrap()
        .clone();
    let agent = GridPos { x: 12, y: 12, z: 1 };
    let enemy = GridPos { x: 2, y: 2, z: 0 };
    let near = GridPos { x: 11, y: 11, z: 2 };
    let high = GridPos { x: 10, y: 10, z: 3 };
    for p in [agent, enemy, near, high] {
        grid.place(p, floor.clone());
    }
    let actors = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, agent, 10, 9),
        Unit::new(UnitId(2), Side::Enemy, enemy, 10, 1),
    ]);
    let grid = grid.build();
    app.insert_resource(megacity_tactics::MapGrid(grid.clone()));
    app.insert_resource(BattleSim::new(SimState::mission(grid, 17, actors, 0)));
    app.insert_resource(View(LevelView::new(4)));
    let mut memory = FogMemory::default();
    memory.update(&[agent, near, high].into_iter().collect());
    app.insert_resource(memory);
    app.world_mut().resource_mut::<CameraTarget>().focus = (12.5, 12.5);
    app.world_mut().resource_mut::<CameraFocus>().0 = (12.5, 12.5);
    app.update();
    let shown = |app: &mut App| {
        [agent, near, high].map(|p| {
            app.world_mut()
                .query::<(&CellPos, &Visibility)>()
                .iter(app.world())
                .find(|(pos, _)| pos.0 == p)
                .unwrap()
                .1
                != Visibility::Hidden
        })
    };
    assert_eq!(shown(&mut app), [true, false, false]);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(shown(&mut app), [true, true, true]);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(shown(&mut app), [true, true, false]);
    press(&mut app, KeyCode::Home);
    assert_eq!(shown(&mut app), [true, false, false]);
}

#[test]
fn deck_selection_frames_known_terrain_even_when_the_sight_cone_includes_empty_air() {
    let mut app = battle();
    for plan in megacity_tactics::playtest::areas() {
        for location in plan
            .location
            .building()
            .locations()
            .filter(|s| s.area() == plan.location.area())
        {
            app.world_mut()
                .resource_mut::<BattleSim>()
                .launch(sim::city::MissionPlan { location, ..plan });
            app.update();
            let sim = app.world().resource::<BattleSim>();
            let grid = sim.state().grid();
            let memory = app.world().resource::<FogMemory>();
            let known = grid
                .iter()
                .filter(|(p, part)| part.is_some() && memory.knows(*p))
                .map(|(p, _)| p.z)
                .max()
                .unwrap();
            let rise = sim.storey().base(known);
            let deck: Vec<_> = grid
                .iter()
                .filter(|(p, part)| p.z == known && part.is_some() && memory.knows(*p))
                .map(|(p, _)| Vec2::new(f32::from(p.x) + 0.5, f32::from(p.y) + 0.5))
                .collect();
            let battle = sim.battle().unwrap();
            let reach = battle.reach(grid);
            assert!(reach.keys().any(|&p| memory.knows(p)), "{location:?}");
            for &to in reach.keys().filter(|p| memory.knows(**p)) {
                let steps = megacity_tactics::battle_input::commands_for_click(grid, battle, to);
                let mut attempt = BattleSim::new(sim.state().clone());
                for step in steps {
                    attempt.send(step);
                    assert_eq!(attempt.refusal(), None, "{location:?} {to:?}");
                }
                let unit = battle.active().unwrap();
                assert_eq!(
                    attempt.battle().unwrap().unit(unit).unwrap().pos(),
                    to,
                    "{location:?}"
                );
            }
            let opening = memory.clone();
            press(&mut app, KeyCode::PageUp);
            assert_eq!(
                app.world().resource::<View>().0.focused_level(),
                Some(location.levels() - 1)
            );
            let target = app.world().resource::<CameraTarget>();
            assert!(
                deck.iter()
                    .any(|p| p.distance(target.focus.into()) <= 0.2 * target.rig.distance()),
                "{location:?}"
            );
            let aimed =
                target.rig.transform(target.focus).translation.y - target.rig.offset().1 - 0.45;
            assert!((aimed - rise).abs() < 0.001, "{location:?}");
            press(&mut app, KeyCode::Home);
            assert_eq!(app.world().resource::<View>().0.focused_level(), None);
            assert_eq!(*app.world().resource::<FogMemory>(), opening);
        }
    }
}

#[test]
fn mode_switches_are_free_and_watch_ends_the_activation() {
    let mut app = battle();
    assert!(shows(&mut app, "Standard"));
    let first = app
        .world()
        .resource::<BattleSim>()
        .battle()
        .unwrap()
        .active()
        .unwrap();
    for (key, mode) in [
        (KeyCode::Digit3, "Aimed"),
        (KeyCode::Digit3, "Aimed"),
        (KeyCode::Digit1, "Quick"),
        (KeyCode::Digit2, "Standard"),
        (KeyCode::Digit1, "Quick"),
    ] {
        press(&mut app, key);
        assert!(shows(&mut app, mode));
        assert!(app.world().resource::<BattleSim>().log().is_empty());
    }
    press(&mut app, KeyCode::KeyG);
    app.update();
    assert!(shows(&mut app, "Standard"));
    let sim = app.world().resource::<BattleSim>();
    let b = sim.battle().unwrap();
    assert_ne!(b.active(), Some(first));
    assert!(b.unit(first).unwrap().watching());
    assert_eq!(b.ap_units(first), 8);
    assert_eq!(sim.log().len(), 1);
}
