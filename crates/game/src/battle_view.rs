//! The tactical battle in the game: drawing units, taking input, running enemy turns
//! and showing the HUD.
//!
//! The battle itself lives in `sim`. `BattleSim` holds a `SimState`, and the only way to
//! change it is `send`, which runs the command through `replay::step`, so every change
//! is a replayable command (ADR 0006). Systems read the state; they never edit it.

use bevy::prelude::*;
use sim::battle::{Battle, Command, Outcome, Side};
use sim::enemy_ai::plan_turn;
use sim::grid::{GridPos, TileGrid};
use sim::replay::{Command as SimCommand, SimState, step};
use sim::turn::UnitId;

use crate::battle_input::command_for_click;

/// The running battle. Read with `state`; change only with `send`.
#[derive(Resource)]
pub struct BattleSim {
    state: SimState,
    /// Every command sent, in order, so a session can be replayed (AGENTS.md, "Runtime
    /// checks": record every playtest session).
    log: Vec<SimCommand>,
}

impl BattleSim {
    pub fn new(state: SimState) -> Self {
        Self {
            state,
            log: Vec::new(),
        }
    }

    pub fn state(&self) -> &SimState {
        &self.state
    }

    pub fn battle(&self) -> Option<&Battle> {
        self.state.battle.as_ref()
    }

    pub fn log(&self) -> &[SimCommand] {
        &self.log
    }

    /// Run one battle command through the replay step.
    pub fn send(&mut self, command: Command) {
        let c = SimCommand::Battle(command);
        // `step` consumes the state and returns the next one. Swap in a placeholder that
        // shares no allocation worth keeping, so the map is moved, not copied.
        let placeholder = SimState::new(TileGrid::new(0, 0, 0), 0);
        let state = std::mem::replace(&mut self.state, placeholder);
        self.state = step(state, &c);
        self.log.push(c);
    }
}

/// A unit's drawn marker: which unit it shows, and the cell it was last drawn at.
#[derive(Component, Clone, Copy, Debug)]
pub struct UnitMarker(pub UnitId, pub GridPos);

/// The HUD text node.
#[derive(Component)]
pub struct Hud;

/// Space ends the active squad unit's turn; D delays it.
pub fn end_turn_and_delay_keys(keys: Res<ButtonInput<KeyCode>>, mut sim: ResMut<BattleSim>) {
    let Some(active) = squad_active(&sim) else {
        return;
    };
    if keys.just_pressed(KeyCode::Space) {
        sim.send(Command::EndTurn);
    } else if keys.just_pressed(KeyCode::KeyD) {
        sim.send(Command::Delay { unit: active });
    }
}

/// Play every enemy turn that is up, through the AI, until a squad unit is active or the
/// battle is decided. Bounded so a stuck plan can't hang the frame.
pub fn run_enemy_turns(mut sim: ResMut<BattleSim>) {
    for _ in 0..64 {
        let Some(battle) = sim.battle() else { return };
        if battle.outcome().is_some() {
            return;
        }
        let Some(active) = battle.active() else {
            return;
        };
        if battle.unit(active).map(|u| u.side()) != Some(Side::Enemy) {
            return;
        }
        let plan = plan_turn(&sim.state().grid, battle);
        if plan.is_empty() {
            return;
        }
        for c in plan {
            sim.send(c);
        }
    }
}

/// Turn a click on `cell` into a command for the active squad unit, and send it.
pub fn click_cell(sim: &mut BattleSim, cell: GridPos) {
    let Some(battle) = sim.battle() else { return };
    if let Some(c) = command_for_click(&sim.state().grid, battle, cell) {
        sim.send(c);
    }
}

/// Keep one marker per living unit, at its current cell. Spawns markers for new units,
/// moves them when units move, and despawns markers of dead units.
pub fn sync_units(
    mut commands: Commands,
    sim: Res<BattleSim>,
    mut markers: Query<(Entity, &mut UnitMarker, Option<&mut Transform>)>,
) {
    let Some(battle) = sim.battle() else { return };
    let mut seen = std::collections::BTreeSet::new();
    for (entity, mut marker, transform) in &mut markers {
        match battle.unit(marker.0) {
            Some(u) => {
                seen.insert(marker.0);
                if marker.1 != u.pos() {
                    marker.1 = u.pos();
                    if let Some(mut t) = transform {
                        t.translation = cell_centre(u.pos());
                    }
                }
            }
            None => commands.entity(entity).despawn(),
        }
    }
    for id in battle.unit_ids() {
        if !seen.contains(&id)
            && let Some(u) = battle.unit(id)
        {
            commands.spawn((
                UnitMarker(id, u.pos()),
                Transform::from_translation(cell_centre(u.pos())),
            ));
        }
    }
}

/// Round, active unit and its AP, or the outcome once the battle is decided.
pub fn hud_text(sim: Res<BattleSim>, mut hud: Query<&mut Text, With<Hud>>) {
    let Some(battle) = sim.battle() else { return };
    let line = match battle.outcome() {
        Some(Outcome::SquadWon) => "Squad wins".to_string(),
        Some(Outcome::EnemyWon) => "Squad defeated".to_string(),
        None => match battle.active() {
            Some(id) => {
                let side = match battle.unit(id).map(|u| u.side()) {
                    Some(Side::Squad) => "squad",
                    _ => "enemy",
                };
                format!(
                    "Round {}  |  Unit {} ({side})  |  AP {}\nClick: move or attack | Space: end turn | D: delay",
                    battle.round_number(),
                    id.0,
                    battle.ap(id)
                )
            }
            None => format!("Round {}", battle.round_number()),
        },
    };
    for mut text in &mut hud {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}

/// The active unit, if it is on the squad's side.
fn squad_active(sim: &BattleSim) -> Option<UnitId> {
    let battle = sim.battle()?;
    if battle.outcome().is_some() {
        return None;
    }
    let id = battle.active()?;
    (battle.unit(id)?.side() == Side::Squad).then_some(id)
}

/// World position of a cell's centre, standing on its level's floor.
pub fn cell_centre(p: GridPos) -> Vec3 {
    Vec3::new(
        f32::from(p.x) + 0.5,
        f32::from(p.z) + 0.6,
        f32::from(p.y) + 0.5,
    )
}

/// Draws and runs a battle on top of the map view: unit markers, click and key input,
/// enemy turns through the AI, and the HUD.
pub struct BattlePlugin {
    pub state: SimState,
}

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BattleSim::new(self.state.clone()))
            .add_systems(Startup, (spawn_hud, unit_assets))
            .add_systems(
                Update,
                (
                    mouse_click,
                    end_turn_and_delay_keys,
                    run_enemy_turns,
                    sync_units,
                    dress_markers,
                    hud_text,
                )
                    .chain(),
            );
    }
}

/// Shared meshes and materials for unit markers.
#[derive(Resource)]
struct UnitAssets {
    body: Handle<Mesh>,
    squad: Handle<StandardMaterial>,
    enemy: Handle<StandardMaterial>,
    active: Handle<StandardMaterial>,
}

fn unit_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(UnitAssets {
        body: meshes.add(Capsule3d::new(0.3, 0.6)),
        squad: materials.add(Color::srgb(0.2, 0.5, 0.95)),
        enemy: materials.add(Color::srgb(0.9, 0.25, 0.25)),
        active: materials.add(Color::srgb(1.0, 0.85, 0.2)),
    });
}

/// Give each marker a mesh and colour it by side, with the active unit highlighted.
fn dress_markers(
    mut commands: Commands,
    sim: Res<BattleSim>,
    assets: Option<Res<UnitAssets>>,
    markers: Query<(
        Entity,
        &UnitMarker,
        Option<&MeshMaterial3d<StandardMaterial>>,
    )>,
) {
    let (Some(assets), Some(battle)) = (assets, sim.battle()) else {
        return;
    };
    let active = battle.active();
    for (entity, marker, current) in &markers {
        let side = battle.unit(marker.0).map(|u| u.side());
        let want = if Some(marker.0) == active && battle.outcome().is_none() {
            assets.active.clone()
        } else if side == Some(Side::Enemy) {
            assets.enemy.clone()
        } else {
            assets.squad.clone()
        };
        if current.map(|m| &m.0) != Some(&want) {
            commands
                .entity(entity)
                .insert((Mesh3d(assets.body.clone()), MeshMaterial3d(want)));
        }
    }
}

fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
        Hud,
    ));
}

/// Left click: cast the cursor onto the ground plane of level 0 and send the command
/// that click means. The cell maths is the only untested part; `command_for_click` is
/// tested headless.
fn mouse_click(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut sim: ResMut<BattleSim>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let (Ok(window), Ok((camera, camera_transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
        return;
    };
    let Some(point) = ray.plane_intersection_point(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
    else {
        return;
    };
    if point.x < 0.0 || point.z < 0.0 {
        return;
    }
    // Truncation to the containing cell is intended; the casts can't wrap because the
    // values are non-negative and far below u16::MAX for any real map.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let cell = GridPos {
        x: point.x as u16,
        y: point.z as u16,
        z: 0,
    };
    click_cell(&mut sim, cell);
}
