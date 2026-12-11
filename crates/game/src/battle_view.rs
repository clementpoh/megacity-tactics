//! The tactical battle in the game: drawing units, taking input, running enemy turns
//! and showing the HUD.
//!
//! The battle itself lives in `sim`. `BattleSim` holds a `SimState`, and the only way to
//! change it is `send`, which runs the command through `replay::apply`, so every change
//! is a replayable command (ADR 0006). Systems read the state; they never edit it.

use std::collections::VecDeque;
use std::time::Duration;

use bevy::prelude::*;
use sim::ap::AP_CAP;
use sim::battle::{Battle, BattleError, Command, Outcome, Side};
use sim::enemy_ai::plan_turn;
use sim::grid::{GridPos, TileGrid};
use sim::replay::{Command as SimCommand, SimState, StepError, apply};
use sim::turn::UnitId;

use crate::View;
use crate::battle_input::command_for_click;

/// The running battle. Read with `state`; change only with `send`.
#[derive(Resource)]
pub struct BattleSim {
    state: SimState,
    /// The state the session started from, for restarts and replays.
    start: SimState,
    /// Why the last command was refused, if it was. Cleared by the next accepted one.
    refusal: Option<StepError>,
    /// Every command sent, in order, so a session can be replayed (AGENTS.md, "Runtime
    /// checks": record every playtest session).
    log: Vec<SimCommand>,
}

impl BattleSim {
    pub fn new(state: SimState) -> Self {
        Self {
            start: state.clone(),
            state,
            refusal: None,
            log: Vec::new(),
        }
    }

    /// The state the session started from. `replay(start, log)` gives `state`.
    pub fn start(&self) -> &SimState {
        &self.start
    }

    /// Why the last command was refused, if it was.
    pub fn refusal(&self) -> Option<StepError> {
        self.refusal
    }

    /// Back to the starting state, with an empty log.
    pub fn restart(&mut self) {
        self.state = self.start.clone();
        self.log.clear();
        self.refusal = None;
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

    /// Run one battle command through the replay layer and log it. A refused command
    /// is logged too (it still advances the tick), and its reason kept for the HUD.
    pub fn send(&mut self, command: Command) {
        let c = SimCommand::Battle(command);
        self.refusal = apply(&mut self.state, &c).err();
        self.log.push(c);
    }
}

/// A unit's drawn marker: which unit it shows, and the cell it was last drawn at.
#[derive(Component, Clone, Copy, Debug)]
pub struct UnitMarker(pub UnitId, pub GridPos);

/// The HUD text node.
#[derive(Component)]
pub struct Hud;

/// Space ends the active squad unit's turn; D delays it; R restarts the mission.
pub fn end_turn_and_delay_keys(keys: Res<ButtonInput<KeyCode>>, mut sim: ResMut<BattleSim>) {
    if keys.just_pressed(KeyCode::KeyR) {
        sim.restart();
        return;
    }
    let Some(active) = squad_active(&sim) else {
        return;
    };
    if keys.just_pressed(KeyCode::Space) {
        sim.send(Command::EndTurn);
    } else if keys.just_pressed(KeyCode::KeyD) {
        sim.send(Command::Delay { unit: active });
    }
}

/// Paces enemy turns so the player can follow them: one planned command each time the
/// timer fires. Without this resource, enemy turns play out instantly.
#[derive(Resource, Debug)]
pub struct EnemyPace {
    timer: Timer,
    plan: VecDeque<Command>,
    /// The log length the plan was made for; anything else means it is stale.
    log_len: usize,
}

impl EnemyPace {
    pub fn new(delay: Duration) -> Self {
        Self {
            timer: Timer::new(delay, TimerMode::Repeating),
            plan: VecDeque::new(),
            log_len: 0,
        }
    }
}

/// Play enemy turns through the AI until a squad unit is active or the battle is
/// decided: all at once, or one command per tick when `EnemyPace` is present.
pub fn run_enemy_turns(
    mut sim: ResMut<BattleSim>,
    pace: Option<ResMut<EnemyPace>>,
    time: Res<Time>,
) {
    match pace {
        Some(pace) => run_enemy_paced(&mut sim, pace.into_inner(), time.delta()),
        None => run_enemy_instantly(&mut sim),
    }
}

fn enemy_active(sim: &BattleSim) -> bool {
    sim.battle().is_some_and(|b| {
        b.outcome().is_none()
            && b.active()
                .and_then(|id| b.unit(id))
                .is_some_and(|u| u.side() == Side::Enemy)
    })
}

fn run_enemy_paced(sim: &mut BattleSim, pace: &mut EnemyPace, delta: Duration) {
    if !enemy_active(sim) {
        pace.plan.clear();
        pace.timer.reset();
        return;
    }
    if pace.plan.is_empty() || pace.log_len != sim.log().len() {
        let Some(battle) = sim.battle() else { return };
        pace.plan = plan_turn(&sim.state().grid, battle).into();
        // A plan that does not end the turn would be asked for again forever.
        if pace.plan.back() != Some(&Command::EndTurn) {
            pace.plan.push_back(Command::EndTurn);
        }
        pace.log_len = sim.log().len();
    }
    pace.timer.tick(delta);
    if !pace.timer.just_finished() {
        return;
    }
    if let Some(c) = pace.plan.pop_front() {
        sim.send(c);
        pace.log_len = sim.log().len();
    }
}

/// Bounded so a stuck plan can't hang the frame.
fn run_enemy_instantly(sim: &mut BattleSim) {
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
    let line = hud_lines(battle, sim.refusal());
    for mut text in &mut hud {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}

/// The HUD's text: outcome or whose turn it is, turn order, controls, and why the last
/// command was refused.
pub fn hud_lines(battle: &Battle, refusal: Option<StepError>) -> String {
    let mut lines = Vec::new();
    match battle.outcome() {
        Some(Outcome::SquadWon) => lines.push("Squad wins".to_string()),
        Some(Outcome::EnemyWon) => lines.push("Squad defeated".to_string()),
        None => match battle.active().and_then(|id| battle.unit(id)) {
            Some(u) => {
                let side = match u.side() {
                    Side::Squad => "squad",
                    Side::Enemy => "enemy",
                };
                lines.push(format!(
                    "Round {}  |  Unit {} ({side})  |  AP {}/{AP_CAP}  |  HP {}",
                    battle.round_number(),
                    u.id().0,
                    battle.ap(u.id()),
                    u.hp(),
                ));
                let order: Vec<String> = battle
                    .queue_ids()
                    .filter_map(|id| battle.unit(id))
                    .map(|u| {
                        let tag = if u.side() == Side::Squad { "S" } else { "E" };
                        format!("{tag}{} ({} HP)", u.id().0, u.hp())
                    })
                    .collect();
                lines.push(format!("Turn order: {}", order.join(", ")));
            }
            None => lines.push(format!("Round {}", battle.round_number())),
        },
    }
    lines.push(
        "Click: move (green) or attack (red) | Space: end turn | D: delay | Up/Down: level | R: restart"
            .to_string(),
    );
    if let Some(r) = refusal {
        lines.push(explain(r).to_string());
    }
    lines.join("\n")
}

/// A short reason for a refused command, in the player's terms.
pub fn explain(refusal: StepError) -> &'static str {
    match refusal {
        StepError::NoBattle => "No battle is running.",
        StepError::Battle(e) => match e {
            BattleError::NotActive => "It is not that unit's turn.",
            BattleError::UnknownUnit => "That unit is not in the battle.",
            BattleError::NotEnoughAp => "Not enough AP.",
            BattleError::Occupied => "Someone is already standing there.",
            BattleError::OffMap => "That is off the map.",
            BattleError::NotAdjacent => "Move one tile at a time.",
            BattleError::OutOfRange => "Too far to attack: get next to the target.",
            BattleError::FriendlyFire => "That is one of ours.",
            BattleError::CannotDelay => "Cannot delay: already delayed, or last to act.",
            BattleError::BattleOver => "The battle is over. Press R to play again.",
            BattleError::Blocked => "Blocked: units walk on floor or rubble only.",
            BattleError::KnockedDown => "Knocked down: this unit cannot act yet.",
            BattleError::NotTargetable => "Not a target: only walls and props can be attacked.",
            BattleError::UnknownCivilian => "No civilian like that nearby.",
            BattleError::AlreadyEvacuating => "That civilian is already on the way out.",
            BattleError::NotSquad => "Only the squad can give civilians orders.",
        },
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
    /// Time between enemy commands. Zero plays each enemy turn instantly.
    pub enemy_delay: Duration,
}

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        if !self.enemy_delay.is_zero() {
            app.insert_resource(EnemyPace::new(self.enemy_delay));
        }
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
        // Tile outlines need gizmos, which headless test apps do not load.
        if app.is_plugin_added::<bevy::gizmos::GizmoPlugin>() {
            app.add_systems(Update, draw_highlights.after(sync_units));
        }
    }
}

/// How much AP a unit would have left on a reachable cell, as a display tier. The
/// thresholds are provisional: they match the 4-AP turn (ADR 0003).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReachTier {
    /// Three or more AP left: a free move.
    Plenty,
    /// One or two AP left: the unit would be nearly spent.
    Little,
    /// No AP left: the unit would end its turn there.
    None,
}

/// The display tier for a cell where `ap` AP remain.
pub fn reach_tier(ap: u8) -> ReachTier {
    match ap {
        3.. => ReachTier::Plenty,
        1..=2 => ReachTier::Little,
        0 => ReachTier::None,
    }
}

fn tier_colour(tier: ReachTier) -> Color {
    match tier {
        ReachTier::Plenty => Color::srgb(0.3, 1.0, 0.4),
        ReachTier::Little => Color::srgb(1.0, 0.8, 0.2),
        ReachTier::None => Color::srgb(0.8, 0.35, 0.2),
    }
}

/// Outline every cell the active squad unit can reach, coloured by the AP left there,
/// and the enemies it can attack from where it stands (red). The cells come from
/// `Battle::reach`, so the display never shows a move the game would refuse.
fn draw_highlights(sim: Res<BattleSim>, view: Option<Res<View>>, mut gizmos: Gizmos) {
    let Some(battle) = sim.battle() else { return };
    let Some(me) = squad_active(&sim).and_then(|id| battle.unit(id)) else {
        return;
    };
    let grid = &sim.state().grid;
    for (cell, ap_left) in battle.reach(grid) {
        if view.as_ref().is_some_and(|v| !v.0.shows(cell.z)) {
            continue;
        }
        draw_cell(&mut gizmos, cell, tier_colour(reach_tier(ap_left)));
    }
    for cell in neighbours(me.pos()) {
        if view.as_ref().is_some_and(|v| !v.0.shows(cell.z)) {
            continue;
        }
        let Some(c @ Command::Attack { .. }) = command_for_click(grid, battle, cell) else {
            continue;
        };
        if battle.check(grid, c).is_ok() {
            draw_cell(&mut gizmos, cell, Color::srgb(1.0, 0.25, 0.2));
        }
    }
}

fn draw_cell(gizmos: &mut Gizmos, cell: GridPos, color: Color) {
    let centre = Vec3::new(
        f32::from(cell.x) + 0.5,
        floor_height(cell.z) + 0.02,
        f32::from(cell.y) + 0.5,
    );
    gizmos.rect(
        Isometry3d::new(centre, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        Vec2::splat(0.9),
        color,
    );
}

/// The six cells a unit can step to: four on its level, one above, one below.
fn neighbours(p: GridPos) -> impl Iterator<Item = GridPos> {
    [
        p.x.checked_add(1).map(|x| GridPos { x, ..p }),
        p.x.checked_sub(1).map(|x| GridPos { x, ..p }),
        p.y.checked_add(1).map(|y| GridPos { y, ..p }),
        p.y.checked_sub(1).map(|y| GridPos { y, ..p }),
        p.z.checked_add(1).map(|z| GridPos { z, ..p }),
        p.z.checked_sub(1).map(|z| GridPos { z, ..p }),
    ]
    .into_iter()
    .flatten()
}

/// Height of the walkable surface on level `z` (floor slabs are 0.2 tiles thick).
pub fn floor_height(z: u8) -> f32 {
    f32::from(z) + 0.2
}

/// The cell a mouse ray points at. Tries the viewed level first, then each level below
/// it, and takes the first whose cell holds a map part, so clicking the ground beside a
/// platform still finds the ground.
pub fn pick_cell(ray: Ray3d, grid: &TileGrid, top_level: u8) -> Option<GridPos> {
    (0..=top_level).rev().find_map(|z| {
        let point =
            ray.plane_intersection_point(Vec3::Y * floor_height(z), InfinitePlane3d::new(Vec3::Y))?;
        if point.x < 0.0 || point.z < 0.0 || point.x >= 65535.0 || point.z >= 65535.0 {
            return None;
        }
        // Truncation to the containing cell is intended; the range check above keeps
        // the casts from wrapping.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let cell = GridPos {
            x: point.x as u16,
            y: point.z as u16,
            z,
        };
        grid.get(cell).map(|_| cell)
    })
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

/// Left click: pick the cell under the cursor on the viewed level (or the first level
/// below it with something there) and send the command that click means. The cell
/// maths is `pick_cell`, and `command_for_click` decides the command; both are tested
/// headless.
fn mouse_click(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    view: Option<Res<View>>,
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
    let grid = &sim.state().grid;
    let top = view.map_or(grid.dims().2.saturating_sub(1), |v| v.0.level());
    if let Some(cell) = pick_cell(ray, grid, top) {
        click_cell(&mut sim, cell);
    }
}
