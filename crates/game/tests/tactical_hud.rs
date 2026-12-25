//! Exercise the actual panel tree and camera resources without a renderer.
mod support;
use bevy::prelude::*;
use megacity_tactics::battle_view::{BattlePaused, BattlePlugin, BattleSim, CombatLogExpanded};
use megacity_tactics::camera::{CameraFocus, CameraRig, CameraTarget, start_focus};
use megacity_tactics::fog::FogMemory;
use megacity_tactics::{MapViewPlugin, View};
use sim::battle::Command;
use sim::grid::GridPos;
use sim::prototype_map::{prototype_map, prototype_state, prototype_units};
use support::shortcut;

fn battle() -> App {
    battle_with(prototype_state())
}
fn battle_with(state: sim::replay::SimState) -> App {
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
            state,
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
fn resize_rebuilds_the_tactical_panels_once_and_restores_button_labels() {
    let mut app = battle();
    for width in [430., 640., 1280.] {
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .resolution
            .set(width, 720.);
        app.update();
        let world = app.world_mut();
        let mut texts = world.query::<&Text>();
        let mut count = |s: &str| texts.iter(world).filter(|t| t.0 == s).count();
        assert_eq!(count("ROUND 01"), 1);
        assert_eq!(count("End turn"), 1);
        assert_eq!(count("Help"), usize::from(width == 640.));
        assert_eq!(count("Controls"), usize::from(width == 1280.));
        assert_eq!(count("Log"), usize::from(width >= 640.));
    }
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
    press(&mut app, KeyCode::KeyY);
    let target = app.world().resource::<CameraTarget>();
    assert_eq!(target.focus, (2.5, 1.5));
    assert_eq!(target.rig.offset(), offset);
    press(&mut app, KeyCode::KeyQ);
    assert_ne!(*app.world().resource::<FogMemory>(), opening);
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::KeyL);
    press(&mut app, KeyCode::Escape); // close log
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::KeyR);
    press(&mut app, KeyCode::Enter);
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

// Mode names also appear as passive status text on the agent panel.
fn icon_row(world: &mut World, name: &str) -> Entity {
    world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .filter(|(text, _)| text.0 == name)
        .map(|(_, parent)| parent.parent())
        .find(|&row| {
            world.get::<Children>(row).is_some_and(|children| {
                children
                    .iter()
                    .any(|e| world.get::<ImageNode>(e).is_some_and(|i| i.rect.is_some()))
            })
        })
        .unwrap_or_else(|| panic!("missing icon beside {name}"))
}

fn hover_button(app: &mut App, name: &str) {
    let world = app.world_mut();
    // Supply the physical rectangles normally computed by the UI layout pass.
    let button = icon_row(world, name);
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

fn exercise(cells: &[GridPos], civilian: bool) -> App {
    use sim::{
        battle::{Battle, Side, Unit},
        civilians::{Affiliation, Civilian, CivilianId},
        grid::{Device, MapPart, Material, PartKind, TileGridBuilder},
        turn::UnitId,
    };
    let mut grid = TileGridBuilder::new(9, 7, 2);
    for x in 0..9 {
        for y in 0..7 {
            grid.place(
                pos(x, y),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    hp: 10,
                    value: 0,
                    embedded: None,
                },
            );
        }
    }
    grid.device(pos(2, 3), Device::Curtain);
    let mut units = vec![
        Unit::new(UnitId(1), Side::Squad, pos(2, 2), 10, 10).with_weapon(sim::ranged::CARBINE),
    ];
    for (i, &at) in cells.iter().enumerate() {
        units.push(Unit::new(UnitId(10 + i as u16), Side::Enemy, at, 1, 4));
    }
    let crowd = if civilian {
        vec![Civilian::new(CivilianId(1), pos(3, 2), Affiliation::Public)]
    } else {
        vec![]
    };
    let battle = Battle::with_civilians(units, crowd);
    battle_with(sim::replay::SimState::mission(grid.build(), 1, battle, 0))
}

fn pos(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn left(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .reset_all();
}

#[test]
fn cycling_targets_and_modes_costs_nothing_until_confirmed() {
    use KeyCode::*;
    let mut app = exercise(&[pos(5, 2), pos(3, 2), pos(2, 5)], false);
    press(&mut app, Tab);
    assert!(shows(&mut app, "Enemy 10"));
    assert!(shows(&mut app, "Possible noise"));
    assert!(shows(&mut app, "Confirm Standard"));
    let sim = app.world().resource::<BattleSim>();
    let b = sim.battle().unwrap();
    let actor = b.unit(b.active().unwrap()).unwrap();
    let victim = b.unit(sim::turn::UnitId(10)).unwrap();
    let expected = [
        sim::ranged::ShotMode::Quick,
        sim::ranged::ShotMode::Standard,
        sim::ranged::ShotMode::Aimed,
    ]
    .map(|m| {
        let (p, _) = sim::ranged::shot_details(sim.state().grid(), actor, victim, m).unwrap();
        format!(
            "{}%   ·   {} AP",
            p.chance,
            f32::from(p.ap_units) / f32::from(sim::ap::UNITS_PER_AP)
        )
    });
    for title in expected {
        assert!(shows(&mut app, &title), "{title}");
    }
    press(&mut app, Tab);
    assert!(shows(&mut app, "Enemy 11"));
    assert!(shows(&mut app, "Melee"));
    assert!(shows(&mut app, "Shove"));
    press(&mut app, Escape);
    press(&mut app, Tab);
    press(&mut app, Digit1);
    assert!(shows(&mut app, "Confirm Quick"));
    press(&mut app, Digit3);
    assert!(shows(&mut app, "Confirm Aimed"));
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    press(&mut app, Enter);
    assert!(matches!(
        app.world().resource::<BattleSim>().log(),
        [sim::replay::Command::Battle(Command::AimedShot { .. })]
    ));
}

#[test]
fn pointer_and_keyboard_share_the_target_panel_and_confirm_once() {
    let mut app = exercise(&[pos(5, 2)], false);
    hover_button(&mut app, "Target");
    app.update();
    assert!(shortcut(&mut app, KeyCode::Digit1, "Quick · 1.5 AP · 55% base").is_some());
    hover_button(&mut app, "Target");
    left(&mut app);
    hover_button(&mut app, "Quick");
    left(&mut app);
    assert!(shows(&mut app, "Confirm Quick"));
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    hover_button(&mut app, "Confirm Quick");
    left(&mut app);
    assert!(matches!(
        app.world().resource::<BattleSim>().log(),
        [sim::replay::Command::Battle(Command::QuickShot { .. })]
    ));
}

#[test]
fn keyboard_cursor_operates_a_fixture_and_evacuates_without_revealing_hidden_targets() {
    use KeyCode::*;
    let mut app = exercise(&[pos(2, 5)], true);
    press(&mut app, Enter);
    press(&mut app, ArrowRight);
    assert!(shows(&mut app, "Block sight · passage stays open"));
    assert!(shows(&mut app, "Concrete floor · 10 HP"));
    press(&mut app, Enter);
    assert!(shows(&mut app, "Block sight · passage stays open"));
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    press(&mut app, Enter);
    assert!(matches!(
        app.world().resource::<BattleSim>().log(),
        [sim::replay::Command::Battle(Command::Interact { .. })]
    ));
    press(&mut app, Tab);
    assert!(shows(&mut app, "No visible enemies"));
    for key in [Enter, PageUp] {
        press(&mut app, key);
    }
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    for key in [PageDown, ArrowUp, Enter] {
        press(&mut app, key);
    }
    assert!(shows(&mut app, "Evacuate"));
    press(&mut app, Escape);
    press(&mut app, Enter);
    press(&mut app, Enter);
    assert!(matches!(
        app.world().resource::<BattleSim>().log(),
        [_, sim::replay::Command::Battle(Command::Evacuate { .. })]
    ));
}

#[test]
fn keyboard_only_mission_walks_finishes_and_replays() {
    use KeyCode::*;
    let mut app = exercise(&[pos(5, 2)], false);
    for key in [Enter, ArrowUp, Enter, Enter, Tab, Digit3, Enter] {
        press(&mut app, key);
    }
    let sim = app.world().resource::<BattleSim>();
    use sim::replay::Command::Battle;
    use sim::turn::UnitId;
    let unit = UnitId(1);
    assert_eq!(
        sim.log(),
        &[
            Battle(Command::Move {
                unit,
                to: pos(3, 2)
            }),
            Battle(Command::AimedShot {
                unit,
                target: UnitId(10)
            }),
        ]
    );
    assert_eq!(
        sim.battle().unwrap().outcome(),
        Some(sim::battle::Outcome::SquadWon)
    );
    assert_eq!(
        sim::replay::state_hash(&sim::replay::replay(sim.start().clone(), sim.log())),
        sim::replay::state_hash(sim.state())
    );
}

#[test]
fn unaffordable_choice_stays_open_and_respects_remapped_keys() {
    use KeyCode::*;
    use megacity_tactics::controls::{Bind, Bindings};
    let mut app = exercise(&[pos(6, 2)], false);
    app.world_mut()
        .resource_mut::<Bindings>()
        .rebind(Bind::Aimed, KeyJ)
        .unwrap();
    for key in [Enter, ArrowUp, ArrowUp, Enter, Enter, Tab, KeyJ, Enter] {
        press(&mut app, key);
    }
    let cap = shortcut(&mut app, KeyJ, "Aimed").unwrap();
    let world = app.world_mut();
    let aimed = icon_row(world, "Aimed");
    assert_eq!(world.get::<ChildOf>(cap).unwrap().parent(), aimed);
    assert!(shows(&mut app, "Aimed unavailable"));
    assert!(shows(&mut app, "needs 3 AP"));
    assert_eq!(app.world().resource::<BattleSim>().log().len(), 2);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    app.update();
    assert!(!shows(&mut app, "Aimed unavailable"));
    assert_eq!(app.world().resource::<BattleSim>().log().len(), 2);
}

#[test]
fn earned_knacks_update_existing_action_previews_without_spending() {
    use sim::soldiers::{Knacks, Lineup, Roster};
    let mut plan = megacity_tactics::playtest::areas().next().unwrap();
    let mut agent = Roster::default().members()[0].soldier;
    agent.knacks = Knacks::checked([6, 4, 0, 0, 0, 0, 0]).unwrap();
    plan.lineup = Lineup::checked([Some(agent), None, None, None]);
    for (button, hint, icon) in [
        ("Target", "Quick · 1 AP · 55% base · Quickdraw", "Quickdraw"),
        ("Guard", "Sentinel · first two enemy steps", "Sentinel"),
    ] {
        let mut app = battle();
        app.world_mut().resource_mut::<BattleSim>().launch(plan);
        app.update();
        hover_button(&mut app, button);
        app.update();
        if button == "Target" {
            assert!(shortcut(&mut app, KeyCode::Digit1, hint).is_some());
        }
        assert!(shows(&mut app, hint), "{hint}");
        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<&Name, With<ImageNode>>()
                .iter(world)
                .filter(|n| n.as_str() == icon)
                .count(),
            1
        );
        assert!(app.world().resource::<BattleSim>().log().is_empty());
    }
}

#[test]
fn a_steady_agent_sees_that_kneeling_is_free() {
    use sim::soldiers::{Knack, Knacks, Lineup, Roster};
    let mut plan = megacity_tactics::playtest::areas().next().unwrap();
    let mut agent = Roster::default().members()[0].soldier;
    for (count, hint) in [
        (4, "Kneel · 1 AP · stand 0.5 AP"),
        (5, "Kneel · 0 AP · stand 0 AP"),
    ] {
        agent.knacks =
            Knacks::checked(Knack::ALL.map(|k| if k == Knack::Steady { count } else { 0 }))
                .unwrap();
        plan.lineup = Lineup::checked([Some(agent), None, None, None]);
        let mut app = battle();
        app.world_mut().resource_mut::<BattleSim>().launch(plan);
        app.update();
        hover_button(&mut app, "Kneel");
        app.update();
        assert!(shows(&mut app, hint), "{hint}");
        assert!(app.world().resource::<BattleSim>().log().is_empty());
    }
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
        (KeyCode::KeyY, 0),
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

/// The floor button that shows `key`, or `None` when it is dimmed or missing.
fn floor_button(app: &mut App, key: &str) -> Option<Entity> {
    let world = app.world_mut();
    let cap = world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .find(|(text, _)| text.0 == key)
        .map(|(_, cap)| cap.parent())?;
    let button = world.get::<ChildOf>(cap).unwrap().parent();
    let live = world.get::<BackgroundColor>(button).unwrap().0.alpha() == 1.;
    live.then_some(button)
}

#[test]
fn floor_buttons_step_the_view_and_stop_at_the_ends() {
    let mut app = battle();
    let focused = |app: &App| app.world().resource::<View>().0.focused_level();
    let click = |app: &mut App, key: &str| {
        let button = floor_button(app, key).unwrap();
        let point = Vec2::new(430., 340.);
        let world = app.world_mut();
        // Cover the tiles too: the panel must keep the click off the map.
        let panels: Vec<_> = std::iter::successors(Some(button), |&e| {
            world.get::<ChildOf>(e).map(ChildOf::parent)
        })
        .collect();
        for entity in panels {
            world.get_mut::<ComputedNode>(entity).unwrap().size = Vec2::new(60., 27.);
            world
                .entity_mut(entity)
                .insert(UiGlobalTransform::from_translation(point));
        }
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .set_cursor_position(Some(point));
        let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
        mouse.press(MouseButton::Left);
        app.update();
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release(MouseButton::Left);
        mouse.clear();
        app.update();
    };
    assert_eq!(focused(&app), None);
    click(&mut app, "PgDn");
    assert_eq!(focused(&app), Some(0));
    assert!(floor_button(&mut app, "PgDn").is_none());
    click(&mut app, "PgUp");
    assert_eq!(focused(&app), Some(1));
    assert!(floor_button(&mut app, "PgUp").is_none());
    assert!(floor_button(&mut app, "PgDn").is_some());
    // Looking around costs nothing and is not a command.
    assert!(app.world().resource::<BattleSim>().log().is_empty());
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
    // The first step counts from the agent's floor, not from the top of the building.
    press(&mut app, KeyCode::PageUp);
    assert_eq!(shown(&mut app), [true, true, false]);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(shown(&mut app), [true, true, true]);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(shown(&mut app), [true, true, false]);
    press(&mut app, KeyCode::Home);
    assert_eq!(shown(&mut app), [true, false, false]);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.world().resource::<View>().0.focused_level(), Some(0));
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
            for _ in 0..location.levels() {
                press(&mut app, KeyCode::PageUp);
            }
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

#[test]
fn one_key_kneels_and_stands_and_the_button_follows() {
    let mut app = battle();
    let says = |app: &mut App, text: &str| {
        let world = app.world_mut();
        world.query::<&Text>().iter(world).any(|t| t.0 == text)
    };
    assert!(says(&mut app, "Kneel") && !says(&mut app, "Stand"));
    press(&mut app, KeyCode::KeyK);
    app.update();
    assert!(says(&mut app, "Stand") && !says(&mut app, "Kneel"));
    assert!(shows(&mut app, "3 / 6 AP"));
    let world = app.world_mut();
    let tags = world
        .query_filtered::<&Name, With<ImageNode>>()
        .iter(world)
        .filter(|n| n.as_str() == "Kneeling")
        .count();
    assert!(tags > 0, "the turn order shows the posture as a symbol");
    press(&mut app, KeyCode::KeyK);
    app.update();
    assert!(says(&mut app, "Kneel"));
    assert!(shows(&mut app, "2.5 / 6 AP"));
    let sim = app.world().resource::<BattleSim>();
    let unit = sim.battle().unwrap().active().unwrap();
    let orders = sim
        .log()
        .iter()
        .map(|c| format!("{c:?}"))
        .collect::<Vec<_>>();
    assert_eq!(orders.len(), 2);
    assert!(orders[0].contains("Kneel") && orders[1].contains("Stand"));
    assert!(!sim.battle().unwrap().unit(unit).unwrap().kneeling());
}

#[test]
fn stoker_study_shows_discovery_and_records_the_same_encounter_after_restart() {
    use sim::{
        battle::{HeatOrgan, UnitKind},
        replay::state_hash,
        turn::UnitId,
    };
    let dir = tempfile::tempdir().unwrap();
    let mut app = battle();
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.record_to(dir.path().into());
        sim.launch_stoker();
    }
    app.update();
    assert!(shows(&mut app, "Anatomy unknown"));
    assert!(shows(&mut app, "Marked"));
    let world = app.world_mut();
    let symbols = world
        .query_filtered::<&Name, With<ImageNode>>()
        .iter(world)
        .filter(|n| n.as_str() == "Marked")
        .count();
    assert!(symbols > 0, "the turn order shows the mark as a symbol");
    press(&mut app, KeyCode::Space);
    press(&mut app, KeyCode::KeyQ);
    assert!(shows(&mut app, "Heat organ exposed"));
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::AimedShot {
            unit: UnitId(2),
            target: UnitId(10),
        });
    app.update();
    assert!(shows(&mut app, "Heat organ disabled"));
    let sim = app.world().resource::<BattleSim>();
    let after = state_hash(sim.state());
    let start = state_hash(sim.start());
    assert_eq!(
        sim.battle().unwrap().unit(UnitId(10)).unwrap().kind(),
        UnitKind::Stoker(HeatOrgan::Disabled)
    );
    app.world_mut().resource_mut::<BattleSim>().restart();
    assert_eq!(
        state_hash(app.world().resource::<BattleSim>().state()),
        start
    );
    let mut actual = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| {
            state_hash(&megacity_tactics::playtest::replay_file(&entry.unwrap().path()).unwrap())
        })
        .collect::<Vec<_>>();
    actual.sort_unstable();
    let mut expected = [start, after];
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
fn restart_confirmation_and_cancel_own_their_entire_input_frame() {
    let mut app = battle();
    press(&mut app, KeyCode::KeyQ);
    press(&mut app, KeyCode::KeyR);
    let before = app.world().resource::<BattleSim>().log().to_vec();
    assert_eq!(before.len(), 1);
    press(&mut app, KeyCode::Escape);
    assert!(shows(&mut app, "MISSION MENU"));
    press(&mut app, KeyCode::KeyR);
    assert!(shows(&mut app, "Restart this mission?"));
    press(&mut app, KeyCode::Space);
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::Escape);
    assert_eq!(app.world().resource::<BattleSim>().log(), before);
    assert!(!shows(&mut app, "MISSION MENU"));
}

#[test]
fn changing_a_binding_in_the_menu_changes_the_hud_and_actual_input() {
    use megacity_tactics::controls::{Bind, Bindings};
    let mut app = battle();
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::KeyB);
    assert!(shows(&mut app, "KEY BINDINGS"));
    hover_button(&mut app, "Battle   /   Delay turn");
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .reset_all();
    assert!(shows(&mut app, "Press a new key"));
    press(&mut app, KeyCode::Space);
    assert!(shows(&mut app, "already used"));
    press(&mut app, KeyCode::KeyJ);
    let bindings = app.world().resource::<Bindings>();
    assert_eq!(bindings.key(Bind::Delay), KeyCode::KeyJ);
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::KeyH);
    assert!(shows(&mut app, "Delay turn"));
    assert!(
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .filter(|t| t.as_str() == "J")
            .count()
            >= 2
    );
    press(&mut app, KeyCode::Escape);
    press(&mut app, KeyCode::KeyT);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    press(&mut app, KeyCode::KeyJ);
    assert!(matches!(
        app.world().resource::<BattleSim>().log(),
        [sim::replay::Command::Battle(Command::Delay { .. })]
    ));
}

#[test]
fn control_wheel_changes_decks_without_zoom_and_accumulates_trackpad_pixels() {
    use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
    let mut app = battle();
    let distance = app.world().resource::<CameraTarget>().rig.distance();
    app.insert_resource(AccumulatedMouseScroll {
        unit: MouseScrollUnit::Pixel,
        delta: Vec2::new(0., -50.),
    });
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ControlRight);
    app.update();
    assert_eq!(app.world().resource::<View>().0.level(), 1);
    app.update();
    assert_eq!(app.world().resource::<View>().0.level(), 0);
    assert_eq!(
        app.world().resource::<CameraTarget>().rig.distance(),
        distance
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
    assert!(app.world().resource::<CameraTarget>().rig.distance() > distance);
}

#[test]
fn keyboard_only_rebinding_controls_the_cursor_and_target_cycle() {
    use KeyCode::*;
    let mut app = exercise(&[pos(5, 2)], false);
    // Target is on the second bindings page. Navigate there and
    // change a key without needing a pointer or a real window.
    for key in [
        Escape, KeyB, ArrowRight, ArrowDown, ArrowDown, ArrowDown, ArrowDown, ArrowDown, ArrowDown,
        ArrowDown, Enter,
    ] {
        press(&mut app, key);
    }
    assert!(shows(&mut app, "Press a new key"));
    press(&mut app, KeyJ);
    assert!(shortcut(&mut app, KeyJ, "Battle   /   Next visible enemy").is_some());
    for key in [Escape, Escape, Tab] {
        press(&mut app, key);
    }
    assert!(!shows(&mut app, "Confirm Standard"));
    press(&mut app, KeyJ);
    assert!(shows(&mut app, "Confirm Standard"));
    press(&mut app, ArrowLeft);
    assert!(shows(&mut app, "Confirm Quick"));
    press(&mut app, Escape);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
}

#[test]
fn enemy_selection_is_invalidated_when_the_mission_is_replaced() {
    let mut app = exercise(&[pos(5, 2)], false);
    press(&mut app, KeyCode::Tab);
    app.world_mut().resource_mut::<BattleSim>().restart();
    press(&mut app, KeyCode::Enter);
    assert!(!shows(&mut app, "Confirm Standard"));
    assert!(app.world().resource::<BattleSim>().log().is_empty());
}

#[test]
fn previously_selected_mode_needs_a_fresh_click_before_confirmation() {
    let mut app = exercise(&[pos(5, 2)], false);
    for key in [KeyCode::Tab, KeyCode::Digit3, KeyCode::Escape, KeyCode::Tab] {
        press(&mut app, key);
    }
    assert!(shows(&mut app, "Confirm Aimed"));
    hover_button(&mut app, "Aimed");
    left(&mut app);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    hover_button(&mut app, "Aimed");
    left(&mut app);
    assert!(matches!(
        app.world().resource::<BattleSim>().log(),
        [sim::replay::Command::Battle(Command::AimedShot { .. })]
    ));
}

#[test]
fn east_ward_menu_previews_and_cancels_an_individual_departure() {
    use sim::battle::trial::TrialOrder;
    let mut app = battle();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .launch_trial(sim::battle::trial::TrialKind::EastWard, None)
        .unwrap();
    app.update();
    assert!(shows(&mut app, "Rescue nurse C20"));
    assert!(shows(&mut app, "Return sealed"));
    assert!(shows(&mut app, "Leak copy"));
    for _ in 0..70 {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        let b = sim.battle().unwrap();
        let id = b.active().unwrap();
        let grid = sim.state().grid();
        let pos = b.unit(id).unwrap().pos();
        if id == sim::turn::UnitId(1) && grid.is_exit(pos) {
            break;
        }
        let cmd = if id == sim::turn::UnitId(1) {
            let path =
                sim::path::find_path(grid, pos, sim::prototype_map::EXITS[0], |p| !b.grid_free(p))
                    .unwrap();
            let step = Command::Move {
                unit: id,
                to: path.steps[0],
            };
            if b.check(grid, step).is_ok() {
                step
            } else {
                Command::EndTurn
            }
        } else {
            Command::EndTurn
        };
        sim.send(cmd);
    }
    app.update();
    let tick = app.world().resource::<BattleSim>().state().tick();
    for key in [KeyCode::Enter, KeyCode::Enter] {
        press(&mut app, key);
    }
    assert!(shows(&mut app, "Leave the hospital"));
    assert!(shows(&mut app, "leaves permanently"));
    for key in [KeyCode::Escape, KeyCode::Escape] {
        press(&mut app, key);
    }
    assert_eq!(app.world().resource::<BattleSim>().state().tick(), tick);
    for key in [KeyCode::Enter, KeyCode::Enter, KeyCode::Enter] {
        press(&mut app, key);
    }
    let sim = app.world().resource::<BattleSim>();
    assert!(matches!(
        sim.log().last(),
        Some(sim::replay::Command::Battle(Command::Trial {
            order: TrialOrder::Extract,
            ..
        }))
    ));
    assert!(sim.battle().unwrap().unit(sim::turn::UnitId(1)).is_none());
}

#[test]
fn tram_briefing_tracks_the_worker_and_two_offers_without_hospital_orders() {
    let mut app = battle();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .launch_trial(sim::battle::trial::TrialKind::LastTram, None)
        .unwrap();
    app.update();
    for label in [
        "THE LAST TRAM",
        "Evacuate 0/3",
        "Mira Vey",
        "Caisson +2",
        "Senate +2",
        "before press",
    ] {
        assert!(shows(&mut app, label), "{label}");
    }
    assert!(!shows(&mut app, "Return sealed"));
    assert!(!shows(&mut app, "Nurse safe"));
}

#[test]
fn ledger_briefing_shows_both_exclusions_before_transmission() {
    let mut app = battle();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .launch_trial(sim::battle::trial::TrialKind::DryLedger, None)
        .unwrap();
    app.update();
    for text in [
        "THE DRY LEDGER",
        "Evidence  0/2",
        "Shift desk",
        "Caisson +2",
        "Senate +2",
        "no list",
        "Selective or Publish",
    ] {
        assert!(shows(&mut app, text), "{text}");
    }
}

#[test]
fn large_stoker_is_one_selectable_contact_and_restarts_at_full_size() {
    use KeyCode::*;
    use sim::replay::state_hash;
    use sim::turn::UnitId;
    let dir = tempfile::tempdir().unwrap();
    let mut app = battle();
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.record_to(dir.path().into());
        sim.launch_large_stoker();
    }
    app.update();
    let start = state_hash(app.world().resource::<BattleSim>().state());
    assert!(shows(&mut app, "2×2 body"));
    press(&mut app, Space);
    press(&mut app, KeyQ);
    press(&mut app, Digit3);
    for _ in 0..2 {
        press(&mut app, Tab);
        assert!(shows(&mut app, "Stoker 2×2"));
        assert!(shows(&mut app, "Confirm Aimed"));
    }
    assert_eq!(app.world().resource::<BattleSim>().log().len(), 2);
    press(&mut app, Enter);
    app.update();
    assert!(shows(&mut app, "Heat organ disabled"));
    let sim = app.world().resource::<BattleSim>();
    let after = state_hash(sim.state());
    assert_ne!(after, start);
    assert_eq!(
        sim.battle()
            .unwrap()
            .unit(UnitId(10))
            .unwrap()
            .cells()
            .count(),
        4
    );
    app.world_mut().resource_mut::<BattleSim>().restart();
    assert_eq!(
        state_hash(app.world().resource::<BattleSim>().state()),
        start
    );
    let mut hashes: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|f| state_hash(&megacity_tactics::playtest::replay_file(&f.unwrap().path()).unwrap()))
        .collect();
    hashes.sort_unstable();
    let mut expected = [start, after];
    expected.sort_unstable();
    assert_eq!(hashes, expected);
}

#[test]
fn bulwark_study_previews_both_sides_and_preserves_the_recording() {
    use KeyCode::*;
    use megacity_tactics::playtest::{Study, replay_file};
    use sim::replay::state_hash;
    let dir = tempfile::tempdir().unwrap();
    let mut app = battle();
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.record_to(dir.path().into());
        sim.launch_study(Study::Bulwark);
    }
    app.update();
    let start = state_hash(app.world().resource::<BattleSim>().state());
    press(&mut app, Tab);
    // Tab opens the menu. Its selected order previews on the next frame.
    app.update();
    assert!(shows(&mut app, "Bulwark 2×2"));
    assert!(shows(&mut app, "Front plate · 0 damage"));
    assert!(shows(&mut app, "2 AP · 0 damage"));
    assert!(shows(&mut app, "Plate   ·   2 AP"));
    assert!(shows(&mut app, "50 collateral"));
    press(&mut app, Escape);
    press(&mut app, Space);
    press(&mut app, Tab);
    app.update();
    assert!(shows(&mut app, "Flank exposed"));
    assert!(shows(&mut app, "2 AP · 4 damage"));
    press(&mut app, Enter);
    app.update();
    let after = state_hash(app.world().resource::<BattleSim>().state());
    assert_ne!(after, start);
    app.world_mut().resource_mut::<BattleSim>().restart();
    assert_eq!(
        state_hash(app.world().resource::<BattleSim>().state()),
        start
    );
    let mut hashes: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|f| state_hash(&replay_file(&f.unwrap().path()).unwrap()))
        .collect();
    hashes.sort_unstable();
    let mut expected = [start, after];
    expected.sort_unstable();
    assert_eq!(hashes, expected);
}

#[test]
fn tram_abandonment_requires_confirmation_and_cancel_keeps_the_turn() {
    use sim::replay::state_hash;
    let mut app = battle();
    app.world_mut()
        .resource_mut::<BattleSim>()
        .launch_trial(sim::battle::trial::TrialKind::LastTram, None)
        .unwrap();
    app.update();
    let original = state_hash(app.world().resource::<BattleSim>().state());
    for attempt in 0..3 {
        for key in [
            KeyCode::Enter,
            KeyCode::Enter,
            KeyCode::ArrowUp,
            KeyCode::Enter,
        ] {
            press(&mut app, key);
        }
        assert!(shows(&mut app, "Abandon operation?"));
        assert!(shows(&mut app, "S4 · Missing"));
        assert!(shows(&mut app, "Mira Vey still inside"));
        assert!(shows(&mut app, "Senate request unfinished"));
        let sim = app.world().resource::<BattleSim>();
        assert_eq!(state_hash(sim.state()), original);
        assert!(sim.log().is_empty());
        match attempt {
            0 => press(&mut app, KeyCode::Escape),
            1 => {
                app.world_mut().resource_mut::<BattleSim>().restart();
                press(&mut app, KeyCode::Enter);
            }
            _ => press(&mut app, KeyCode::Enter),
        }
    }
    let sim = app.world().resource::<BattleSim>();
    assert_eq!(sim.log().len(), 1);
    assert_eq!(
        sim.battle().unwrap().outcome(),
        Some(sim::battle::Outcome::EnemyWon)
    );
}

#[test]
fn orchard_exit_preview_names_the_founder_and_cancels_without_spending_the_turn() {
    use megacity_tactics::playtest::Study;
    for study in [Study::OrchardSearch, Study::Founders] {
        check_orchard_departure(study);
    }
}

fn check_orchard_departure(study: megacity_tactics::playtest::Study) {
    use sim::{replay::state_hash, turn::UnitId};
    let mut app = battle();
    let unit = UnitId(4);
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.launch_study(study);
        for order in [
            Command::EndTurn,
            Command::EndTurn,
            Command::EndTurn,
            Command::Move {
                unit,
                to: GridPos { x: 1, y: 4, z: 1 },
            },
            Command::Move {
                unit,
                to: sim::orchard::EXITS[0],
            },
        ] {
            sim.send(order);
            assert_eq!(sim.refusal(), None);
        }
    }
    app.update();
    assert!(shows(&mut app, "At exit"));
    let sim = app.world().resource::<BattleSim>();
    let before = (state_hash(sim.state()), sim.log().len());
    for key in [KeyCode::Escape, KeyCode::Enter] {
        for _ in 0..3 {
            press(&mut app, KeyCode::Enter);
        }
        assert!(shows(&mut app, "Leaving this mission · Vale"));
        assert!(shows(&mut app, "Agents still standing inside · 3"));
        let sim = app.world().resource::<BattleSim>();
        assert_eq!((state_hash(sim.state()), sim.log().len()), before);
        press(&mut app, key);
    }
    let sim = app.world().resource::<BattleSim>();
    let b = sim.battle().unwrap();
    assert_eq!(sim.log().len(), before.1 + 1);
    assert!(b.safe_agent(unit).is_some());
    assert!(b.unit(unit).is_none());
    assert!(!b.queue_ids().any(|id| id == unit));
    assert_eq!(b.outcome(), None);
    assert!(shows(&mut app, "1 out"));
}

#[test]
fn vatborn_study_shows_the_cost_and_replays_after_restart() {
    use megacity_tactics::playtest::{Study, replay_file};
    use sim::replay::state_hash;
    let dir = tempfile::tempdir().unwrap();
    let mut app = battle();
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    sim.record_to(dir.path().into());
    sim.launch_study(Study::Vatborn);
    let start = state_hash(sim.state());
    app.update();
    press(&mut app, KeyCode::Tab);
    app.update();
    assert!(shows(&mut app, "Vatborn"));
    assert!(shows(&mut app, "No front plate"));
    assert!(shows(&mut app, "Punch · 1 tile"));
    assert!(shows(&mut app, "25 collateral"));
    assert!(shows(&mut app, "2 AP · 4 damage"));
    press(&mut app, KeyCode::Enter);
    app.update();
    let mut sim = app.world_mut().resource_mut::<BattleSim>();
    let after = state_hash(sim.state());
    assert_ne!(after, start);
    sim.restart();
    assert_eq!(state_hash(sim.state()), start);
    let mut recordings = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|f| state_hash(&replay_file(&f.unwrap().path()).unwrap()))
        .collect::<Vec<_>>();
    recordings.sort_unstable();
    let mut expected = [start, after];
    expected.sort_unstable();
    assert_eq!(recordings, expected);
}

#[test]
fn vatborn_recordings_preserve_the_original_landing_rules() {
    use megacity_tactics::playtest::{Study, replay_file};
    use sim::replay::state_hash;
    let dir = tempfile::tempdir().unwrap();
    let mut sim = BattleSim::new(prototype_state());
    sim.record_to(dir.path().into());
    sim.launch_study(Study::Vatborn);
    sim.send(Command::EndTurn);
    sim.send(Command::EndTurn);
    for command in sim::enemy_ai::plan_turn(sim.state().grid(), sim.battle().unwrap()) {
        sim.send(command);
        assert_eq!(sim.refusal(), None);
    }
    let log = sim.combat_log().all();
    assert_eq!(
        log.iter()
            .filter(|s| s.as_str() == "S1 thrown 1 tile")
            .count(),
        1
    );
    assert!(
        !log.iter()
            .any(|s| s == "S1 moves" || s == "Pushed one tile")
    );
    let path = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let replayed = replay_file(&path).unwrap();
    let position = |s: &sim::replay::SimState| {
        s.battle()
            .unwrap()
            .unit(sim::turn::UnitId(1))
            .unwrap()
            .pos()
    };
    assert_eq!(state_hash(&replayed), state_hash(sim.state()));
    assert_eq!(position(&replayed), GridPos { x: 3, y: 5, z: 0 });
    let recording = std::fs::read_to_string(&path).unwrap();
    let (header, commands) = recording.split_once('\n').unwrap();
    let mut header: serde_json::Value = serde_json::from_str(header).unwrap();
    header["version"] = 17.into();
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("haymakers");
    let earlier = dir.path().join("v17.jsonl");
    std::fs::write(&earlier, format!("{header}\n{commands}")).unwrap();
    assert_eq!(
        position(&replay_file(&earlier).unwrap()),
        GridPos { x: 2, y: 5, z: 0 }
    );
    header["version"] = 16.into();
    header["layout"]
        .as_object_mut()
        .unwrap()
        .remove("prone_landings");
    let legacy = dir.path().join("v16.jsonl");
    std::fs::write(&legacy, format!("{header}\n{commands}")).unwrap();
    assert_eq!(
        position(&replay_file(&legacy).unwrap()),
        GridPos { x: 4, y: 5, z: 0 }
    );
}

#[test]
fn a_haymaker_warns_for_the_whole_response_and_survives_replay() {
    use megacity_tactics::playtest::{Study, replay_file};
    use sim::turn::UnitId;
    let mut app = battle();
    let dir = tempfile::tempdir().unwrap();
    let cell = GridPos { x: 3, y: 5, z: 0 };
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.record_to(dir.path().into());
        sim.launch_study(Study::Vatborn);
        sim.send(Command::Move {
            unit: UnitId(1),
            to: cell,
        });
        sim.send(Command::EndTurn);
        sim.send(Command::EndTurn);
        for order in sim::enemy_ai::plan_turn(sim.state().grid(), sim.battle().unwrap()) {
            sim.send(order);
        }
    }
    app.update();
    assert!(shows(&mut app, "HAYMAKER · 2 tiles"));
    assert!(shows(&mut app, "Leave the red tile"));
    let path = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let restored = replay_file(&path).unwrap();
    let sim = app.world().resource::<BattleSim>();
    assert_eq!(
        sim::replay::state_hash(sim.state()),
        sim::replay::state_hash(&restored)
    );
    assert_eq!(
        restored
            .battle()
            .unwrap()
            .unit(UnitId(10))
            .unwrap()
            .haymaker_target(),
        Some(cell)
    );
    app.world_mut()
        .resource_mut::<BattleSim>()
        .send(Command::Move {
            unit: UnitId(1),
            to: GridPos { y: 4, ..cell },
        });
    press(&mut app, KeyCode::Space);
    app.update();
    assert!(shows(&mut app, "HAYMAKER · 2 tiles"));
    press(&mut app, KeyCode::Space);
    app.update();
    let sim = app.world().resource::<BattleSim>();
    assert!(
        sim.combat_log()
            .all()
            .iter()
            .any(|s| s == "Haymaker misses")
    );
    assert_eq!(sim.battle().unwrap().unit(UnitId(1)).unwrap().hp(), 10);
    assert_eq!(
        sim::replay::state_hash(sim.state()),
        sim::replay::state_hash(&replay_file(&path).unwrap())
    );
}

#[test]
fn pax_starts_in_the_field_without_an_extra_decision() {
    let mut app = battle();
    let plan = megacity_tactics::playtest::sections()
        .find(|(name, _)| *name == "pax")
        .unwrap()
        .1;
    app.world_mut().resource_mut::<BattleSim>().launch(plan);
    app.update();
    assert!(shows(&mut app, "Pax Silver"));
    assert!(shows(&mut app, "Silver takes priority"));
    assert!(shows(&mut app, "Amarant · sheltering staff"));
    assert!(shows(&mut app, "Civilians safe  0/3"));
    let wide = *app.world().resource::<CameraTarget>();
    let world = app.world_mut();
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .resolution
        .set(640., 480.);
    world.resource_mut::<BattleSim>().launch(plan);
    app.update();
    let compact = app.world().resource::<CameraTarget>();
    assert!(compact.rig.distance() > wide.rig.distance());
    assert!(shows(&mut app, "Silver takes priority"));
    press(&mut app, KeyCode::Space);
    assert_eq!(
        app.world().resource::<BattleSim>().log(),
        &[sim::replay::Command::Battle(Command::EndTurn)]
    );
}

#[test]
fn two_taps_standalone_marks_the_lift_and_traces_from_the_agent_menu() {
    use sim::{
        battle::taps::{LIFT, Lead, bay},
        turn::UnitId,
    };
    let mut app = battle();
    let dir = tempfile::tempdir().unwrap();
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        sim.record_to(dir.path().into());
        sim.launch(megacity_tactics::playtest::two_taps());
    }
    app.update();
    press(&mut app, KeyCode::KeyO);
    assert_eq!(app.world().resource::<CameraTarget>().focus, (5.5, 0.5));
    let unit = UnitId(1);
    {
        let mut sim = app.world_mut().resource_mut::<BattleSim>();
        // Stop one step short so the agent has AP to investigate on arrival.
        for _ in 0..40 {
            let b = sim.battle().unwrap();
            let from = b.unit(unit).unwrap().pos();
            if from == bay(LIFT) {
                break;
            }
            let grid = sim.state().grid();
            let path = sim::path::find_path(grid, from, bay(LIFT), |p| !b.grid_free(p)).unwrap();
            let step = Command::Move {
                unit,
                to: path.steps[0],
            };
            let advance =
                b.check(grid, step).is_ok() && (path.steps.len() > 1 || b.round_number() > 1);
            sim.send(if advance { step } else { Command::EndTurn });
            assert_eq!(sim.refusal(), None);
        }
    }
    app.update();
    assert!(shows(&mut app, "Lift log matches "));
    assert!(support::shortcut(&mut app, KeyCode::KeyO, "Markers").is_some());
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    assert!(shows(&mut app, "Follow signal"));
    press(&mut app, KeyCode::Enter);
    app.update();
    assert!(shows(&mut app, "Signal traced to B42"));
    let sim = app.world().resource::<BattleSim>();
    let t = sim.battle().unwrap().two_taps().unwrap();
    assert_eq!(t.lead, Lead::Manifest);
    assert!(t.traced);
    let path = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let playback = megacity_tactics::playtest::replay_file(&path).unwrap();
    assert_eq!(
        sim::replay::state_hash(&playback),
        sim::replay::state_hash(sim.state())
    );
}

/// S1 beside a wall at (2, 1), perhaps with a civilian by it.
fn charge_beside(civilian: Option<GridPos>) -> App {
    use sim::battle::{Battle, Side, Unit};
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    use sim::equipment::{Belt, Loadout};
    use sim::grid::{Material, PartKind, TileGridBuilder};
    use sim::turn::UnitId;
    let mut grid = TileGridBuilder::new(9, 7, 1);
    let part = |kind, hp| sim::grid::MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        hp,
        value: 0,
        embedded: None,
    };
    for x in 0..9 {
        for y in 0..7 {
            grid.place(pos(x, y), part(PartKind::Floor, 10));
        }
    }
    grid.place(pos(2, 1), part(PartKind::Wall, 20));
    let kit = Loadout {
        belt: [Belt::BreachingCharge, Belt::None],
        ..Loadout::default()
    };
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, pos(2, 2), 10, 10).with_loadout(kit),
        Unit::new(UnitId(10), Side::Enemy, pos(8, 6), 1, 4),
    ];
    let crowd = civilian
        .map(|at| Civilian::new(CivilianId(1), at, Affiliation::Public))
        .into_iter()
        .collect();
    let battle = Battle::with_civilians(units, crowd);
    battle_with(sim::replay::SimState::mission(grid.build(), 1, battle, 0))
}

/// Open the actions for the wall to the north and move down to the charge.
fn choose_charge(app: &mut App) {
    press(app, KeyCode::Enter);
    for key in [
        KeyCode::ArrowUp,
        KeyCode::ArrowLeft,
        KeyCode::ArrowDown,
        KeyCode::ArrowRight,
    ] {
        press(app, key);
        press(app, KeyCode::Enter);
        if shows(app, "Place breaching charge") {
            return;
        }
        press(app, KeyCode::Escape);
        let back = match key {
            KeyCode::ArrowUp => KeyCode::ArrowDown,
            KeyCode::ArrowDown => KeyCode::ArrowUp,
            KeyCode::ArrowLeft => KeyCode::ArrowRight,
            _ => KeyCode::ArrowLeft,
        };
        press(app, back);
    }
    panic!("no charge on offer beside the agent");
}

#[test]
fn a_blast_that_would_hit_civilians_asks_for_a_second_click() {
    let name = "Place breaching charge";
    let placed = |app: &App| {
        let sim = app.world().resource::<BattleSim>();
        sim.battle().unwrap().charges().len()
    };
    let click = |app: &mut App| {
        hover_button(app, name);
        left(app);
    };

    let mut clear = charge_beside(None);
    choose_charge(&mut clear);
    click(&mut clear);
    assert_eq!(placed(&clear), 1, "nobody at risk, so one click is enough");

    let mut app = charge_beside(Some(pos(3, 1)));
    choose_charge(&mut app);
    assert!(!shows(&mut app, "Confirm?"));
    click(&mut app);
    assert_eq!(placed(&app), 0);
    assert!(app.world().resource::<BattleSim>().log().is_empty());
    assert!(shows(&mut app, "Confirm?"));
    assert!(shows(&mut app, "1 civilian in danger"));
    // Looking at another action withdraws the question.
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::ArrowDown);
    assert!(!shows(&mut app, "Confirm?"));
    click(&mut app);
    assert_eq!(placed(&app), 0);
    click(&mut app);
    assert_eq!(placed(&app), 1);
}
