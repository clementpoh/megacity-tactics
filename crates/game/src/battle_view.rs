//! The tactical battle in the game: drawing units, taking input, running enemy turns
//! and showing the HUD.
//!
//! The battle itself lives in `sim`. `BattleSim` holds a `SimState`, and the only way to
//! change it is `send`, which runs the command through `replay::apply`, so every change
//! is a replayable command (ADR 0006). Systems read the state; they never edit it.

use crate::models::actors::has_creature_rig;
use crate::models::motion::{hands, passenger};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::time::Duration;

mod callouts;
pub(crate) mod early_ward;
mod feedback;
mod field_kit;
mod follow;
mod hud;
pub(crate) mod icons;
mod inspection;
mod paint;
pub(crate) mod passage;
mod pips;
pub(crate) mod raid;
pub(crate) mod shift;
mod streetcraft;
mod uncanny;
use crate::controls::{Bind, Bindings, CONTEXT, Keyboard, SELECT};
pub use hud::HudInput;
pub(crate) use hud::menu::{Menu, free};
mod creatures;
mod dropped;
mod goods;
pub(super) mod orders;
mod targeting;
mod terrain;
use crate::combat_log::{CombatLog, part_name, utility_name};
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::world_serialization::WorldInstanceReady;
use sim::battle::{
    Battle, BattleError, Command, HuskState, Outcome, Side, Status, UnitKind, in_melee_reach,
};
use sim::city::MissionPlan;
use sim::civilians::{Affiliation, Awareness, Civilian, CivilianId, Movement, Role};
use sim::enemy_ai::plan_turn;
use sim::events::apply_with_events;
use sim::fog::{Arc, Facing, in_arc};
use sim::grid::{GridPos, PartKind, TileGrid};

use sim::replay::{Command as SimCommand, SimState, StepError, state_hash};
use sim::results::{MissionContext, MissionReport, mission_report};
use sim::scrutiny::Band;
use sim::turn::UnitId;

use crate::battle_input::{command_for_click, commands_for_click, free_to_shoot, shot_for_cell};
use crate::fog::{FogMemory, apply_fog, apply_fog_tint, apply_terrain_fog};
use crate::models::actors::{Accent, Actor, ActorLook, apply_actor_finishes, bind_actor_finishes};
use crate::models::fall::UnitFall;
use crate::models::gear::{
    KitMount, SERVICE_NUMBERS, helmet_parts, mount_kit_part, omit, pack, worn_models,
};
use crate::models::motion::{
    Bystander, CarbineEquipped, CivilianMotion, CombatCue, CombatPlayback, FIRE_SECONDS,
    Locomotion, PistolEquipped, SHOT_FLIGHT, ShotCue, ShotEnd, Stance, WalkMotion, play_locomotion,
};
use crate::models::silt::{bind_silt_body, pose_silt_bodies};
use crate::models::window::{WindowReveal, bind_window_reveal, play_window_reveals, pose_windows};
use crate::playtest::{Recorder, Study};
use crate::results::{FactionNames, PROTOTYPE_CONTEXT};
use crate::settings::{EnemySpeed, Settings};
use crate::symbols::Symbol;
use crate::{CellLevel, MapGrid, View};
use paint::{Brush, Face, INK, Paint};

/// The running battle. Read with `state`; change only with `send`.
#[derive(Resource)]
pub struct BattleSim {
    study: Option<Study>,
    plan: Option<MissionPlan>,
    state: SimState,
    /// The state the session started from, for restarts and replays.
    start: SimState,
    /// Why the last command was refused, if it was. Cleared by the next accepted one.
    refusal: Option<StepError>,
    /// Every command sent, in order, so a session can be replayed (AGENTS.md, "Runtime
    /// checks": record every playtest session).
    log: Vec<SimCommand>,
    /// What happened, one line per event, for the HUD's combat log (tactical-ux.md).
    combat_log: CombatLog,
    recorder: Option<Recorder>,
    pending: feedback::Pending,
    /// Identifies a mission instance even if a restart is followed by commands in the same frame.
    generation: u64,
    /// Counts every change (a command sent, a restart), so views can tell when to redraw.
    version: u64,
}

/// A campaign assignment paired with the exact attempt that is running it.
/// The borrow prevents a restart between calculating a report and saving its log.
#[derive(Clone, Copy)]
pub(crate) struct Dispatch<'a> {
    plan: MissionPlan,
    sim: &'a BattleSim,
}

impl<'a> Dispatch<'a> {
    pub(crate) fn parts(self) -> (MissionPlan, &'a BattleSim) {
        (self.plan, self.sim)
    }

    pub(crate) fn report(self) -> Option<MissionReport> {
        self.sim.battle()?.outcome()?;
        Some(mission_report(self.sim.state(), self.plan.context))
    }
}

impl BattleSim {
    pub fn new(state: SimState) -> Self {
        Self {
            study: None,
            plan: None,
            start: state.clone(),
            state,
            refusal: None,
            log: Vec::new(),
            combat_log: CombatLog::default(),
            recorder: None,
            pending: default(),
            generation: 0,
            version: 0,
        }
    }

    /// Goes up by one on every command sent and every restart.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Identifies a fresh mission even when other commands land on its first frame.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// The state the session started from. `replay(start, log)` gives `state`.
    pub fn start(&self) -> &SimState {
        &self.start
    }

    /// Every line of the mission so far (the expanded combat log, tactical-ux.md).
    pub fn combat_log(&self) -> &CombatLog {
        &self.combat_log
    }

    /// Why the last command was refused, if it was.
    pub fn refusal(&self) -> Option<StepError> {
        self.refusal
    }

    /// Enable disk recording for missions launched from the city.
    pub fn record_to(&mut self, directory: std::path::PathBuf) {
        self.recorder = Some(Recorder::new(directory));
    }

    pub fn storey(&self) -> crate::view::Storey {
        if self.is_orchard() {
            return crate::view::Storey::Hall;
        }
        self.location()
            .map(|s| crate::view::Storey::for_area(s.area()))
            .unwrap_or_default()
    }

    pub fn location(&self) -> Option<sim::sites::Location> {
        self.plan
            .filter(|p| {
                !p.is_opening()
                    && p.two_taps.is_none()
                    && p.third_shift.is_none()
                    && p.early_ward.is_none()
                    && p.raid.is_none()
            })
            .map(|p| p.location)
    }

    pub(crate) fn vatborn_escape(&self) -> bool {
        self.plan
            .is_some_and(|p| p.graft == Some(sim::city::Graft::Vatborn))
    }

    pub(crate) fn bulwark_breach(&self) -> bool {
        self.plan
            .is_some_and(|p| p.graft == Some(sim::city::Graft::Bulwark))
    }

    pub(crate) fn contact(&self) -> Option<sim::city::Contact> {
        self.plan?.contact
    }

    // Recall only the original survey. No live terrain or occupants behind fog.
    pub(crate) fn remembered_lift(&self) -> Option<GridPos> {
        let plan = self.plan?;
        let contact = plan.contact?;
        if plan.location.area() != sim::sites::Area::Tunnels
            || !plan.lineup?.members().any(|s| s.id == contact.agent)
        {
            return None;
        }
        self.start
            .grid()
            .fixtures()
            .iter()
            .find_map(|&(pos, fixture)| {
                (fixture == sim::grid::Fixture::Lift && pos.z == 0).then_some(pos)
            })
    }

    pub(crate) fn context(&self) -> MissionContext {
        self.plan.map_or(PROTOTYPE_CONTEXT, |plan| plan.context)
    }

    /// The raid being played, if nobody called the squad out.
    pub(crate) fn raid(&self) -> Option<sim::results::Raid> {
        self.context().stance.raid()
    }

    pub(crate) fn dispatch(&self, plan: MissionPlan) -> Option<Dispatch<'_>> {
        (self.plan == Some(plan)).then_some(Dispatch { plan, sim: self })
    }

    pub(crate) fn in_investigation(&self) -> bool {
        self.study == Some(Study::Orchard)
    }

    /// Only campaigns begun before ADR 0054 lose Tomas at the lift.
    pub(crate) fn lost_tomas(&self) -> bool {
        self.plan
            .is_some_and(|p| p.opening == Some(sim::orchard::Party::Six))
    }

    pub(crate) fn is_orchard(&self) -> bool {
        self.plan.is_some_and(MissionPlan::is_opening)
            || matches!(
                self.study,
                Some(Study::Orchard | Study::OrchardSearch | Study::Founders)
            )
    }

    /// Isolated Stoker encounter with its own recording and no campaign journal.
    pub fn launch_stoker(&mut self) {
        self.launch_study(Study::Stoker);
    }

    pub fn launch_large_stoker(&mut self) {
        self.launch_study(Study::LargeStoker);
    }

    pub fn launch_study(&mut self, study: Study) {
        self.plan = None;
        self.study = Some(study);
        self.start = match study {
            Study::OrchardSearch | Study::Founders => study.start().with_extraction(None),
            _ => study.start(),
        };
        if let Some(recorder) = &mut self.recorder {
            recorder.set_study(study, sim::orchard::Party::Four, &self.start);
        }
        self.restart();
    }

    /// Start a campaign dispatch or standalone section preview.
    pub fn launch(&mut self, mission: MissionPlan) {
        let state = mission.start();
        self.begin(
            mission,
            if mission.two_taps.is_some()
                || mission.third_shift.is_some()
                || mission.early_ward.is_some()
            {
                state.with_extraction(None)
            } else {
                state
            },
        );
    }

    pub(crate) fn launch_campaign(&mut self, plan: MissionPlan, city: &sim::city::Campaign) {
        self.begin(plan, city.start_operation(plan));
    }

    /// Resume into a fresh recording. The source and campaign journal stay untouched.
    pub fn launch_trial(
        &mut self,
        kind: sim::battle::trial::TrialKind,
        file: Option<&std::path::Path>,
    ) -> std::io::Result<FogMemory> {
        let start = file
            .map(|path| {
                let reader = std::io::BufReader::new(std::fs::File::open(path)?);
                crate::playtest::trial_commands(reader, kind, None)
            })
            .transpose()?
            .unwrap_or_else(|| crate::playtest::TrialStart::fresh(kind));
        self.start_trial(kind, start)
    }

    pub(crate) fn start_trial(
        &mut self,
        kind: sim::battle::trial::TrialKind,
        start: crate::playtest::TrialStart,
    ) -> std::io::Result<FogMemory> {
        let (plan, state) = SimState::trial(kind)
            .ok_or_else(|| std::io::Error::other("Standalone mission is unavailable"))?;
        self.begin(plan, start.apply_rules(state));
        let mut memory = FogMemory::default();
        memory.refresh(self);
        for cmd in start.commands {
            self.send(cmd);
            memory.refresh(self);
        }
        self.pending = default();
        Ok(memory)
    }

    fn begin(&mut self, mission: MissionPlan, state: SimState) {
        self.study = None;
        self.plan = Some(mission);
        self.start = state;
        if let Some(recorder) = &mut self.recorder {
            recorder.set_mission(mission, &self.start);
        }
        self.restart();
    }

    // Restore the combat log without playing old animation cues on load.
    pub(crate) fn resume(
        &mut self,
        plan: MissionPlan,
        layout: &crate::playtest::Layout,
        entries: &[crate::playtest::Entry],
    ) {
        self.begin(plan, layout.start(plan));
        for command in entries {
            self.send(command.0);
        }
        self.pending = default();
    }

    /// Back to the starting state, with an empty log.
    pub fn restart(&mut self) {
        if let Some(recorder) = &mut self.recorder {
            recorder.restart();
            recorder.note_hash(state_hash(&self.start));
        }
        self.state = self.start.clone();
        self.log.clear();
        self.combat_log = CombatLog::default();
        self.pending = default();
        self.generation += 1;
        self.refusal = None;
        self.version += 1;
    }

    pub fn state(&self) -> &SimState {
        &self.state
    }

    pub fn battle(&self) -> Option<&Battle> {
        self.state.battle()
    }

    pub fn log(&self) -> &[SimCommand] {
        &self.log
    }

    pub(crate) fn waiting_for_impact(&self, playback: Option<&CombatPlayback>) -> bool {
        playback.is_some_and(|p| p.generation == self.generation && p.awaiting_cover_impact())
    }

    pub(crate) fn shot_in_progress(&self, playback: Option<&CombatPlayback>) -> bool {
        self.pending
            .combat_cues
            .iter()
            .any(|cue| cue.shot.is_some())
            || playback.is_some_and(|playback| {
                playback.generation == self.generation && playback.has_shot()
            })
    }

    pub(crate) fn defeat_in_progress(&self, playback: Option<&CombatPlayback>) -> bool {
        self.pending
            .combat_cues
            .iter()
            .any(|cue| !cue.defeated.is_empty())
            || playback.is_some_and(|playback| {
                playback.generation == self.generation && playback.has_defeat()
            })
    }

    /// Run one battle command through the replay layer and log it. A refused command
    /// is logged too (it still advances the tick), and its reason kept for the HUD.
    pub fn send(&mut self, command: Command) {
        if let Some(recorder) = &mut self.recorder {
            recorder.append(command);
        }
        let before = feedback::Before::capture(self.battle(), self.state.grid(), command);
        // What the squad could see before the command: the log and the tracers never
        // report an event it could not.
        let visible = self
            .battle()
            .map(|b| sim::fog::squad_view(self.state.grid(), b));
        let enemy = enemy_active(self);
        let c = SimCommand::Battle(command);
        self.refusal = match apply_with_events(&mut self.state, &c) {
            Ok(mut events) => {
                let raw = events.clone();
                if let Some(visible) = &visible {
                    let moved = events.iter().find_map(|e| match e {
                        sim::events::Event::Reaction { target, at, .. } if visible.contains(at) => {
                            Some(*target)
                        }
                        _ => None,
                    });
                    events.retain(|event| {
                        matches!(event, sim::events::Event::Killed {unit} if Some(*unit)==moved)
                            || feedback::visible_impact(event, &before, visible)
                    });
                }
                if let Command::Trial { unit, order } = command {
                    self.combat_log.push(format!(
                        "S{} · {}",
                        unit.0,
                        crate::trial::label(
                            self.battle().and_then(|b| b.trial()).map(|t| t.kind()),
                            order
                        )
                    ));
                }
                events.retain(|event| match event {
                    sim::events::Event::Vented { unit }
                    | sim::events::Event::HaymakerMiss { unit } => before.saw_creature(*unit),
                    _ => true,
                });
                self.combat_log.record(&events, &before.units);
                match command {
                    Command::CarryAgent { unit, target } => self
                        .combat_log
                        .push(format!("S{} picked up S{}", unit.0, target.0)),
                    Command::SetDownAgent { unit, .. } => self
                        .combat_log
                        .push(format!("S{} set their patient down", unit.0)),
                    // A hired guard who leaves has an event of their own.
                    Command::Extract { unit } if enemy.is_none() => {
                        self.combat_log.push(format!("S{} extracted", unit.0))
                    }
                    Command::Secure { .. } => self.combat_log.push("Field recovered".into()),
                    Command::Abandon { .. } => self.combat_log.push("Operation abandoned".into()),
                    Command::PullCivilian { unit, civilian } => self
                        .combat_log
                        .push(format!("S{} pulled C{} back", unit.0, civilian.0)),
                    Command::CarryCivilian { unit, civilian } => self
                        .combat_log
                        .push(format!("S{} picked up C{}", unit.0, civilian.0)),
                    _ => {}
                }
                before.log_casualties(&self.state, &mut self.combat_log);
                if let Some(visible) = &visible {
                    if let Some(line) = orders::heard_line(&before, visible, &raw) {
                        self.combat_log.push(line);
                    }
                    for line in orders::aftermath_lines(&before, &self.state, visible) {
                        self.combat_log.push(line);
                    }
                    let new = callouts::collect(&before, &self.state, &events, visible);
                    self.pending.callouts.extend(new);
                    if let Some(enemy) = enemy {
                        let ends = follow::watched_ends(
                            &before,
                            &self.state,
                            enemy,
                            command,
                            &events,
                            visible,
                        );
                        if let Some((first, second)) = ends {
                            self.pending.action = Some(first).or(self.pending.action);
                            self.pending.follow_next = second.or(self.pending.follow_next);
                        }
                    }
                }
                self.pending.process(before, command, &events);
                None
            }
            Err(error) => Some(error),
        };
        self.log.push(c);
        self.version += 1;
        if let Some(recorder) = &mut self.recorder {
            recorder.note_hash(state_hash(&self.state));
        }
    }
}

pub(crate) fn advance_combat_playback(
    mut sim: ResMut<BattleSim>,
    mut playback: ResMut<CombatPlayback>,
    time: Res<Time>,
    units: Query<(
        &UnitMarker,
        &WalkMotion,
        &UnitFall,
        &Transform,
        Has<WindowReveal>,
    )>,
) {
    if playback.generation != sim.generation {
        *playback = CombatPlayback::default();
        playback.generation = sim.generation;
    }
    if !sim.pending.combat_cues.is_empty() {
        playback
            .pending
            .extend(std::mem::take(&mut sim.pending.combat_cues));
    }
    playback.advance(time.delta_secs(), |actor| {
        let Some(unit) = sim.battle().and_then(|battle| battle.unit(actor)) else {
            return false;
        };
        units.iter().any(|(marker, walk, fall, pose, revealing)| {
            marker.0 == actor
                && (revealing
                    || walk.segment().is_some()
                    || creatures::pivoting(unit, pose.rotation)
                    || ((fall.is_occupied() || sim.pending.knockdowns.contains(&actor))
                        && unit.down().is_none()))
        })
    });
}

/// A unit's drawn marker: which unit it shows, and the cell it was last drawn at.
#[derive(Component, Clone, Copy, Debug)]
pub struct UnitMarker(pub UnitId, pub GridPos);

/// Plain-text summary for headless clients and accessibility tools.
#[derive(Component)]
pub struct Hud;

/// While this resource exists, the battle takes no input and enemies do not act: the
/// city map is on screen (`city::CityPlugin`).
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct BattlePaused;

/// Who sits in this seat of a standalone Orchard Row.
pub(crate) fn founder(id: UnitId) -> Option<sim::soldiers::SoldierId> {
    let seats = sim::orchard::Party::Four.seats(false);
    *seats.get(usize::from(id.0.checked_sub(1)?))?
}

/// Standalone searches have founder badges without a campaign roster.
pub(crate) fn seat_name(id: UnitId, search: Option<sim::orchard::Search>) -> String {
    search
        .and_then(|_| founder(id))
        .map_or_else(|| format!("S{}", id.0), |badge| badge.name())
}

/// Resolve from the dispatch, even after the agent has left the turn queue.
fn field_identity(battle: &Battle, id: UnitId) -> Option<sim::soldiers::SoldierId> {
    if id == sim::battle::withdrawal::SURVIVOR {
        battle.survivor()
    } else {
        battle.lineup().and_then(|l| l.at(id)).map(|s| s.id)
    }
}

pub(crate) fn field_name(battle: &Battle, id: UnitId) -> String {
    field_identity(battle, id)
        .map_or_else(|| seat_name(id, battle.objective().search()), |s| s.name())
}

pub(crate) use hud::morning;
pub use hud::morning::MorningShiftPlugin;

/// Normal orders and camera controls yield to the guided Orchard Row introduction.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TacticalControls;

/// A landing above the stairs can still be hidden by fog.
fn cross_level(sim: &BattleSim) -> Option<Command> {
    let unit = squad_active(sim)?;
    let at = sim.battle()?.unit(unit)?.pos();
    let grid = sim.state().grid();
    if grid.fixture(at) == Some(sim::grid::Fixture::Lift) {
        return Some(Command::Interact { unit, at });
    }
    neighbours(at)
        .find(|&to| sim::path::stairs_link(grid, at, to) && sim::path::is_standable(grid, to))
        .map(|to| Command::Move { unit, to })
}

/// What the Kneel or Stand button does and costs.
fn posture_hint(agent: &sim::battle::Unit) -> String {
    // A Steady agent does both for nothing.
    let price = |units| {
        if agent.has_knack(sim::soldiers::Knack::Steady) {
            terrain::ap(0)
        } else {
            terrain::ap(units)
        }
    };
    let rise = price(sim::battle::RISE_UNITS);
    if agent.kneeling() {
        format!("Stand · {rise}\nWalking stands up first")
    } else {
        format!(
            "Kneel · {} · stand {rise}\nYour shots +{} · Shots at you −{} from {}+ tiles\nMelee always hits you",
            price(sim::battle::KNEEL_AP * sim::ap::UNITS_PER_AP),
            sim::ranged::KNEEL_AIM,
            sim::ranged::KNEEL_PENALTY,
            sim::ranged::KNEEL_RANGE,
        )
    }
}

/// Kneel, or stand up again: an agent can only ever do one of them (ADR 0052).
fn posture_order(sim: &BattleSim, unit: UnitId) -> Command {
    let kneeling = sim
        .battle()
        .and_then(|b| b.unit(unit))
        .is_some_and(sim::battle::Unit::kneeling);
    if kneeling {
        Command::Stand { unit }
    } else {
        Command::Kneel { unit }
    }
}

/// Battle shortcuts and HUD buttons share the same commands.
pub fn end_turn_and_delay_keys(
    keys: Keyboard,
    mut sim: ResMut<BattleSim>,
    input: Option<Res<hud::HudInput>>,
) {
    let pressed = input.as_deref().and_then(|i| i.pressed);
    let Some(active) = squad_active(&sim) else {
        return;
    };
    if keys.pressed(Bind::End) || pressed == Some(hud::Action::End) {
        sim.send(Command::EndTurn);
    } else if pressed == Some(hud::Action::Watch) {
        sim.send(Command::Watch { unit: active });
    } else if pressed == Some(hud::Action::Kneel) {
        let order = posture_order(&sim, active);
        sim.send(order);
    } else if keys.pressed(Bind::Cross) {
        if let Some(c) = cross_level(&sim) {
            sim.send(c);
        }
    } else if keys.pressed(Bind::Delay) || pressed == Some(hud::Action::Delay) {
        sim.send(Command::Delay { unit: active });
    } else if keys.pressed(Bind::Left) || keys.pressed(Bind::Right) {
        // Q turns the unit one step left, E one step right (ADR 0019). A turn costs AP and
        // goes through the sim like every command, so it is logged and refused when it
        // cannot be afforded.
        let now = sim.battle().map_or(Facing::All, |b| b.facing(active));
        let facing = if keys.pressed(Bind::Left) {
            now.turned_left()
        } else {
            now.turned_right()
        };
        sim.send(Command::Turn {
            unit: active,
            facing,
        });
    }
}

/// Paces enemy turns so the player can follow them: one planned command each time the
/// timer fires. Without this resource, enemy turns play out instantly.
#[derive(Resource, Debug)]
pub struct EnemyPace {
    timer: Timer,
    plan: VecDeque<Command>,
    turn: Option<(u64, u32, UnitId)>,
    /// How long the player has held the end-turn key during this enemy turn.
    held: f32,
}

impl EnemyPace {
    pub fn new(delay: Duration) -> Self {
        Self {
            timer: Timer::new(delay, TimerMode::Repeating),
            plan: VecDeque::new(),
            turn: None,
            held: 0.,
        }
    }
}

/// Play enemy turns through the AI until a squad unit is active or the battle is
/// decided: all at once, or one command per tick when `EnemyPace` is present.
pub fn run_enemy_turns(
    mut sim: ResMut<BattleSim>,
    pace: Option<ResMut<EnemyPace>>,
    mut instant: Local<Option<EnemyPace>>,
    time: Res<Time>,
    assets: Option<Res<UnitAssets>>,
    playback: Option<Res<CombatPlayback>>,
    (keys, settings): (Option<Keyboard>, Option<Res<Settings>>),
) {
    // Finish a visible breach before accepting the walk through the opening.
    let animated = assets.is_some() && playback.is_some();
    if animated
        && (sim.pending.combat_cues.iter().any(|c| c.creature.is_some())
            || playback.is_some_and(|p| p.generation == sim.generation && p.creature_busy()))
    {
        return;
    }
    match pace {
        Some(pace) => {
            let pace = pace.into_inner();
            let speed = settings.map_or(EnemySpeed::Normal, |s| s.enemy_speed);
            pace.held = match keys {
                Some(keys) if keys.held(Bind::End) && enemy_active(&sim).is_some() => {
                    pace.held + time.delta_secs()
                }
                _ => 0.,
            };
            if in_swarm(&sim) {
                run_swarm(&mut sim, pace);
            } else if speed == EnemySpeed::Instant || pace.held >= SKIP_HOLD {
                hurry_enemies(&mut sim, pace, animated);
            } else if speed == EnemySpeed::Fast {
                run_enemy_paced(&mut sim, pace, time.delta() * 3);
            } else {
                run_enemy_paced(&mut sim, pace, time.delta());
            }
        }
        None => {
            // Keep the same plan across animation pauses. Replanning after a
            // strike could spend leftover AP on an extra attack.
            let pace = instant.get_or_insert_with(|| EnemyPace::new(Duration::ZERO));
            hurry_enemies(&mut sim, pace, animated);
        }
    }
}

/// How long the end-turn key is held before enemy turns are hurried through, in seconds. It is
/// longer than a tap, so ending a turn never skips the reply to it.
const SKIP_HOLD: f32 = 0.35;

/// Play enemy commands without waiting, up to the next one the player is shown in full.
fn hurry_enemies(sim: &mut BattleSim, pace: &mut EnemyPace, animated: bool) {
    let step = pace.timer.duration();
    for _ in 0..64 {
        if enemy_active(sim).is_none() {
            break;
        }
        run_enemy_paced(sim, pace, step);
        if sim.shot_in_progress(None)
            || (animated && sim.pending.combat_cues.iter().any(|c| c.creature.is_some()))
        {
            break;
        }
    }
}

/// Whoever is taking a turn without the player: an enemy, or the Vatborn on loan.
fn enemy_active(sim: &BattleSim) -> Option<UnitId> {
    let b = sim.battle().filter(|b| b.outcome().is_none())?;
    b.active().filter(|&id| b.plays_itself(id))
}

// Present consecutive Silt in one beat. Keep the individual replay commands and
// stop at the next actor, round boundary or a pending impact.
fn in_swarm(sim: &BattleSim) -> bool {
    sim.state().charter_rules() != 0
        && enemy_active(sim)
            .and_then(|id| sim.battle()?.unit(id))
            .is_some_and(|u| u.kind() == UnitKind::Silt)
}
fn run_swarm(sim: &mut BattleSim, pace: &mut EnemyPace) {
    let round = sim.battle().map(Battle::round_number);
    let step = pace.timer.duration();
    for _ in 0..64 {
        if !in_swarm(sim)
            || sim.battle().map(Battle::round_number) != round
            || sim.shot_in_progress(None)
        {
            break;
        }
        run_enemy_paced(sim, pace, step);
    }
}

fn run_enemy_paced(sim: &mut BattleSim, pace: &mut EnemyPace, delta: Duration) {
    if enemy_active(sim).is_none() {
        pace.plan.clear();
        pace.timer.reset();
        return;
    }
    let Some(battle) = sim.battle() else { return };
    let turn = battle
        .active()
        .map(|id| (sim.version(), battle.round_number(), id));
    if pace.plan.is_empty() || pace.turn != turn {
        pace.plan = plan_turn(sim.state().grid(), battle).into();
        // A plan that does not end the turn would be asked for again forever.
        if pace.plan.back() != Some(&Command::EndTurn) {
            pace.plan.push_back(Command::EndTurn);
        }
        pace.turn = turn;
    }
    pace.timer.tick(delta);
    if !pace.timer.just_finished() {
        return;
    }
    if let Some(c) = pace.plan.pop_front() {
        sim.send(c);
        if sim.shot_in_progress(None) {
            pace.plan.clear();
        }
        pace.turn = turn.map(|(_, round, id)| (sim.version(), round, id));
    }
}

/// Turn a click on `cell` into commands for the active squad unit, and send them in
/// order: one action, or one move per step of a walk. A walk stops at the first refused
/// step, so the HUD shows why.
pub fn click_cell(sim: &mut BattleSim, cell: GridPos) {
    let Some(battle) = sim.battle() else { return };
    let commands = commands_for_click(sim.state().grid(), battle, cell);
    issue_commands(sim, &commands);
}

/// A menu route can be interrupted by Guard just like a plain walk.
fn issue_commands(sim: &mut BattleSim, commands: &[Command]) {
    let Some(battle) = sim.battle() else { return };
    let Some(id) = battle.active() else { return };
    let round = battle.round_number();
    for &c in commands {
        if !sim
            .battle()
            .is_some_and(|b| b.same_turn(round, id) && b.outcome().is_none())
        {
            break;
        }
        sim.send(c);
        if sim.refusal().is_some() {
            return;
        }
    }
}

/// Keep the map view's copy of the grid in step with the simulation, so destroyed parts,
/// surfaces and steam are drawn as they change.
pub fn publish_grid(
    sim: Res<BattleSim>,
    grid: Option<ResMut<MapGrid>>,
    bounds: Option<ResMut<crate::MapBounds>>,
    playback: Option<Res<CombatPlayback>>,
    mut seen: Local<Option<u64>>,
    memory: Option<ResMut<FogMemory>>,
) {
    let Some(mut grid) = grid else { return };
    if *seen == Some(sim.version()) || sim.waiting_for_impact(playback.as_deref()) {
        return;
    }
    *seen = Some(sim.version());
    if let Some(mut memory) = memory {
        memory.refresh(&sim);
    }
    if let Some(mut bounds) = bounds {
        let (width, depth, _) = sim.state().grid().dims();
        bounds.width = f32::from(width);
        bounds.depth = f32::from(depth);
    }
    grid.0 = sim.state().grid().clone();
}

/// Only appearance changes require a fresh rig. A retry with the same crew
/// retains all its loaded attachments.
#[derive(Component, PartialEq, Eq)]
pub struct FieldDress {
    pub(crate) identity: sim::soldiers::SoldierId,
    main: sim::equipment::MainWeapon,
    secondary: sim::equipment::Secondary,
    armour: sim::equipment::Armour,
    pack: sim::equipment::Backpack,
    helmet: sim::equipment::Helmet,
}
impl FieldDress {
    fn for_unit(sim: &BattleSim, unit: &sim::battle::Unit) -> Option<Self> {
        if unit.side() != Side::Squad {
            return None;
        }
        let id = unit.id();
        // Use the same founder as the HUD in standalone Orchard Row.
        // A campaign lineup always takes precedence over the seat.
        let battle = sim.battle()?;
        let identity = field_identity(battle, id)
            .or_else(|| {
                (sim.is_orchard() || battle.objective().search().is_some())
                    .then(|| founder(id))
                    .flatten()
            })
            .unwrap_or(sim::soldiers::SoldierId(u64::from(id.0)));
        let kit = unit.loadout().unwrap_or_default();
        Some(Self {
            identity,
            main: kit.main,
            secondary: kit.secondary,
            armour: kit.armour,
            pack: kit.backpack,
            helmet: kit.helmet,
        })
    }
}

type UnitMotionParts = (
    Entity,
    &'static mut UnitMarker,
    Option<&'static mut Transform>,
    Option<&'static mut WalkMotion>,
    Option<&'static mut UnitFall>,
    Has<WindowReveal>,
    Option<&'static FieldDress>,
);

/// Keep one marker per unit, the dead included: a body lies where it fell. The marker keeps the exact simulation cell for
/// fog and picking, while the model travels along the accepted steps.
pub fn sync_units(
    mut commands: Commands,
    mut sim: ResMut<BattleSim>,
    time: Res<Time>,
    assets: Option<Res<UnitAssets>>,
    playback: Option<Res<CombatPlayback>>,
    mut markers: Query<UnitMotionParts>,
) {
    let storey = sim.storey();
    let mut steps = std::mem::take(&mut sim.pending.steps);
    if assets.is_none() {
        steps.clear();
    }
    let battle = sim.battle();
    let mut seen = std::collections::BTreeSet::new();
    for (entity, mut marker, transform, walk, mut fall, revealing, dress) in &mut markers {
        let Some(unit) = battle.and_then(|battle| battle.unit(marker.0)) else {
            if assets.is_some()
                && (sim
                    .pending
                    .combat_cues
                    .iter()
                    .any(|cue| cue.defeated.contains(&marker.0))
                    || playback.as_deref().is_some_and(|playback| {
                        playback.generation == sim.generation && playback.holds_target(marker.0)
                    }))
            {
                // Its body is already on file, and must not get a second marker.
                seen.insert(marker.0);
                // Silt can die in the same command that moves it onto live water.
                if let (Some(mut walk), Some(pending)) = (walk, steps.remove(&marker.0))
                    && let Some(&destination) = pending.destinations.last()
                {
                    *walk = WalkMotion::at(destination, sim.generation, storey);
                    marker.1 = destination;
                    commands.entity(entity).insert(CellLevel(destination.z));
                }
                continue;
            }
            // A body stays where it fell.
            if let (Some(body), Some(mut walk)) =
                (battle.and_then(|battle| battle.body(marker.0)), walk)
                && walk.generation == sim.generation
            {
                if marker.1 != body.pos() || walk.segment().is_some() {
                    marker.1 = body.pos();
                    *walk = WalkMotion::at(body.pos(), sim.generation, storey);
                    commands.entity(entity).insert(CellLevel(body.pos().z));
                }
                seen.insert(marker.0);
                continue;
            }
            commands.entity(entity).despawn();
            continue;
        };
        if dress != FieldDress::for_unit(&sim, unit).as_ref() {
            commands.entity(entity).despawn();
            continue;
        }
        // A study or mission restart can reuse an ID for another body.
        // Rebind the joints and initialise the new creature's facing at spawn.
        if walk
            .as_ref()
            .is_some_and(|w| w.generation != sim.generation)
            && (has_creature_rig(unit.kind())
                || matches!(unit.side(), Side::Faction(_))
                || unit.kind() == UnitKind::Window
                || fall
                    .as_ref()
                    .is_some_and(|f| has_creature_rig(f.kind) || f.kind == UnitKind::Window))
        {
            commands.entity(entity).despawn();
            continue;
        }
        seen.insert(marker.0);
        let position = unit.pos();
        let moved = marker.1 != position;
        if moved {
            marker.1 = position;
            commands.entity(entity).insert(CellLevel(position.z));
        }
        let Some(mut transform) = transform else {
            continue;
        };
        if let Some(mut walk) = walk {
            let accepted = steps.remove(&marker.0);
            if walk.generation != sim.generation {
                if let Some(fall) = fall.as_deref_mut() {
                    *fall = UnitFall::new(unit.kind(), unit.side() == Side::Squad);
                }
                let origin = accepted.as_ref().map_or(position, |steps| steps.origin);
                *walk = WalkMotion::at(origin, sim.generation, storey);
            }
            if moved && accepted.is_none() {
                *walk = WalkMotion::at(position, sim.generation, storey);
            } else if let Some(accepted) = accepted {
                for step in accepted.destinations {
                    walk.push(step, sim.state().grid());
                }
            }
            if !fall.as_deref().is_some_and(UnitFall::is_occupied) {
                match unit.kind() {
                    UnitKind::Silt => walk.advance_skitter(time.delta_secs()),
                    UnitKind::Window if !revealing => walk.advance_window(time.delta_secs()),
                    UnitKind::Window => {}
                    UnitKind::Vatborn => walk.advance(0.52 * time.delta_secs()),
                    UnitKind::Borer => walk.advance(0.62 * time.delta_secs()),
                    UnitKind::Husk(HuskState::Shell) => walk.advance(0.5 * time.delta_secs()),
                    UnitKind::Murmuration => walk.advance(2.2 * time.delta_secs()),
                    UnitKind::Bulwark => walk.advance(0.72 * time.delta_secs()),
                    UnitKind::Standard
                    | UnitKind::Stoker(_)
                    | UnitKind::Husk(HuskState::Living) => walk.advance(time.delta_secs()),
                }
            }
            let translation =
                creatures::body(Transform::from_translation(walk.translation()), unit).translation;
            if transform.translation != translation {
                transform.translation = translation;
            }
        } else if moved {
            transform.translation = storey.centre(position);
        }
    }
    if let Some(battle) = battle {
        let bodies = battle.fallen().iter().map(|u| u.id());
        for id in battle.unit_ids().into_iter().chain(bodies) {
            if !seen.contains(&id)
                && let Some(unit) = battle.unit(id).or_else(|| battle.body(id))
            {
                let pending = steps.remove(&id);
                let origin = pending.as_ref().map_or(unit.pos(), |steps| steps.origin);
                let mut walk = WalkMotion::at(origin, sim.generation, storey);
                if let Some(pending) = pending {
                    for step in pending.destinations {
                        walk.push(step, sim.state().grid());
                    }
                }
                let mut pose =
                    creatures::body(Transform::from_translation(storey.centre(origin)), unit);
                if has_creature_rig(unit.kind()) || battle.body(id).is_some() {
                    let (x, z) = unit.facing().step().unwrap_or((-1, 0));
                    pose.rotation = Quat::from_rotation_y((x as f32).atan2(z as f32));
                }
                let mut entity = commands.spawn((
                    UnitMarker(id, unit.pos()),
                    pose,
                    walk,
                    UnitFall::new(unit.kind(), unit.side() == Side::Squad),
                    CellLevel(unit.pos().z),
                    Visibility::Inherited,
                ));
                if let Some(dress) = FieldDress::for_unit(&sim, unit) {
                    entity.insert(dress);
                }
                if unit.side() == Side::Squad && unit.weapon().is_some() {
                    entity.insert(CarbineEquipped);
                } else if unit.weapon().is_some() {
                    entity.insert(PistolEquipped);
                }
                if assets.is_some()
                    && unit.kind() == UnitKind::Window
                    && sim
                        .start()
                        .battle()
                        .is_none_or(|start| start.unit(id).is_none())
                {
                    entity.insert(WindowReveal::default());
                }
            }
        }
    }
}

/// A civilian's drawn marker: who it shows, and how it was last drawn.
#[derive(Component, Clone, Copy, Debug)]
pub struct CivilianMarker(pub CivilianId, pub GridPos, pub CivilianLook);

/// A civilian's colour shows their state. Their outfit shows who they report to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CivilianLook {
    pub staff: bool,
    pub press: bool,
    pub state: CivilianState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CivilianState {
    /// Unaware and staying put.
    Calm,
    /// Unaware, and leaving because the squad asked.
    Leaving,
    /// Running from violence, noise, fire or water, but no witness.
    Afraid,
    /// Has seen a horror: a witness, whatever it does now.
    Witness,
}

pub fn civilian_look(c: &Civilian) -> CivilianLook {
    let state = match (c.awareness(), c.movement()) {
        (Awareness::Witness, _) => CivilianState::Witness,
        (Awareness::Unaware, Movement::Staying | Movement::Sheltering) => CivilianState::Calm,
        (Awareness::Unaware, Movement::Evacuating) => CivilianState::Leaving,
        (Awareness::Unaware, Movement::Fleeing) => CivilianState::Afraid,
    };
    CivilianLook {
        staff: matches!(c.affiliation(), Affiliation::Faction(_)),
        press: c.role() == Role::Press,
        state,
    }
}

/// The sim already places a passenger on the carrier's tile. For the
/// pickup, reconstruct the original floor pose until the shoulder takes the load.
fn lift_patient(
    mut floor: Transform,
    fall: &mut UnitFall,
    shoulder: passenger::Shoulder,
    id: UnitId,
    playback: &CombatPlayback,
    sim: &BattleSim,
) -> Transform {
    let mut amount = 1.;
    if let Some((g, t)) = playback
        .gesture(id)
        .filter(|(g, _)| g.task == hands::Task::Hoist)
        && let Some(unit) = sim.battle().and_then(|b| b.unit(id))
    {
        floor.translation += sim.storey().centre(g.at) - sim.storey().centre(unit.pos());
        amount = hands::lift(t);
    }
    shoulder.place(fall, floor, amount)
}

fn carry_agents(
    sim: Res<BattleSim>,
    playback: Res<CombatPlayback>,
    mut figures: Query<(
        &UnitMarker,
        &mut Transform,
        &mut UnitFall,
        &WalkMotion,
        Option<&Stance>,
    )>,
) {
    let Some(battle) = sim.battle() else { return };
    for patient in battle.units() {
        let lowering = playback.lowering(hands::Load::Agent(patient.id()));
        let Some(id) = patient.carrier().or(lowering.map(|l| l.0)) else {
            continue;
        };
        let Some((_, carrier, _, walk, stance)) = figures.iter().find(|(m, ..)| m.0 == id) else {
            continue;
        };
        let shoulder = passenger::Shoulder::new(id, carrier, walk, stance);
        if let Some((_, mut t, mut fall, ..)) =
            figures.iter_mut().find(|(m, ..)| m.0 == patient.id())
        {
            *t = match lowering {
                Some((_, blend)) => shoulder.place(&mut fall, *t, 1. - blend),
                None => lift_patient(*t, &mut fall, shoulder, id, &playback, &sim),
            };
        }
    }
}

type Carriers<'w, 's> = Query<
    'w,
    's,
    (
        &'static UnitMarker,
        &'static Transform,
        &'static WalkMotion,
        Option<&'static Stance>,
    ),
    Without<CivilianMarker>,
>;

/// Keep one marker per civilian on the map through its last step to an exit.
fn sync_civilians(
    mut commands: Commands,
    sim: Res<BattleSim>,
    time: Res<Time>,
    assets: Option<Res<UnitAssets>>,
    mut markers: Query<CivilianMarkerParts>,
    playback: Res<CombatPlayback>,
    carriers: Carriers,
) {
    let Some(battle) = sim.battle() else {
        for (entity, _, _, _, _, _, _) in &mut markers {
            commands.entity(entity).despawn();
        }
        return;
    };
    let storey = sim.storey();
    let crowd = battle.crowd();
    let actor_look = |look: CivilianLook, affiliation: Affiliation| {
        let actor = if look.press {
            Actor::Press
        } else if look.staff {
            Actor::Staff
        } else {
            Actor::Public
        };
        let accent = match look.state {
            CivilianState::Calm => match affiliation {
                Affiliation::Faction(id) if !look.press => Accent::Uniform(id),
                _ => Accent::Normal,
            },
            CivilianState::Leaving => Accent::Leaving,
            CivilianState::Afraid => Accent::Afraid,
            CivilianState::Witness => Accent::Witness,
        };
        ActorLook(actor, accent)
    };
    let mut seen = std::collections::BTreeSet::new();
    for (entity, mut marker, mut transform, mut walk, mut motion, mut fall, current) in &mut markers
    {
        let present = crowd.get(marker.0);
        let evacuee = || crowd.evacuated().iter().find(|c| c.id() == marker.0);
        let dead = crowd.dead().iter().find(|c| c.id() == marker.0);
        let Some(c) = present.or(dead).or_else(evacuee) else {
            commands.entity(entity).despawn();
            continue;
        };
        // Visiting officers share IDs across sites. Rebind their uniform
        // when the next dispatch reuses an actor with a different contract.
        if walk.generation != sim.generation && marker.2.staff {
            commands.entity(entity).despawn();
            continue;
        }
        seen.insert(marker.0);
        let look = civilian_look(c);
        let outfit_changed = marker.2 != look;
        let restarted = walk.generation != sim.generation;
        if restarted {
            *walk = WalkMotion::at(c.pos(), sim.generation, storey);
            *motion = CivilianMotion::default();
            *fall = UnitFall::default();
            transform.rotation = Quat::IDENTITY;
        }
        if look.state == CivilianState::Witness
            && (restarted || marker.2.state != CivilianState::Witness)
        {
            motion.witness(look.press);
        }
        if marker.1 != c.pos() {
            walk.push(c.pos(), sim.state().grid());
            commands.entity(entity).insert(CellLevel(c.pos().z));
        }
        if let Some(assets) = &assets {
            assets.dress(
                &mut commands.entity(entity),
                current,
                actor_look(look, c.affiliation()),
            );
        }
        if marker.1 != c.pos() || outfit_changed {
            *marker = CivilianMarker(c.id(), c.pos(), look);
        }
        if c.down().is_some() && present.is_none() {
            commands.entity(entity).despawn();
            continue;
        }
        if let Some(id) = c.carrier()
            && let Some((_, carrier, steps, stance)) = carriers.iter().find(|(m, ..)| m.0 == id)
        {
            *walk = WalkMotion::at(c.pos(), sim.generation, storey);
            *motion = CivilianMotion::default();
            let heading = fall.heading(transform.rotation);
            fall.advance(time.delta_secs(), c.down().is_some(), false);
            if c.down().is_none() {
                // Marched along in front of whoever has hold of them.
                *transform = carrier.mul_transform(Transform::from_xyz(0.2, 0., 0.24));
                continue;
            }
            let ground = fall.transform(walk.translation(), heading);
            *transform = lift_patient(
                ground,
                &mut fall,
                passenger::Shoulder::new(id, carrier, steps, stance),
                id,
                &playback,
                &sim,
            );
            continue;
        }
        if let Some((id, blend)) = playback.lowering(hands::Load::Civilian(c.id()))
            && let Some((_, carrier, steps, stance)) = carriers.iter().find(|(m, ..)| m.0 == id)
        {
            *walk = WalkMotion::at(c.pos(), sim.generation, storey);
            let shoulder = passenger::Shoulder::new(id, carrier, steps, stance);
            let ground = fall.transform(walk.translation(), fall.heading(transform.rotation));
            *transform = shoulder.place(&mut fall, ground, 1. - blend);
            continue;
        }
        let heading = fall.heading(transform.rotation);
        let lying = c.down().is_some() || c.is_dazed() || dead.is_some();
        if lying && walk.segment().is_some() {
            walk.advance(time.delta_secs());
        }
        fall.advance(time.delta_secs(), lying, false);
        if fall.is_occupied() {
            *motion = CivilianMotion::default();
            *transform = fall.transform(walk.translation(), heading);
            continue;
        }
        transform.rotation = Quat::from_rotation_y(heading);
        motion.fleeing = c.movement() == Movement::Fleeing;
        walk.advance(motion.advance(time.delta_secs()));
        if present.is_none() && walk.segment().is_none() {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = walk.translation();
        let standing = !look.press && walk.segment().is_none();
        motion.idle = if standing && look.state == CivilianState::Calm {
            Bystander::idle(c, sim.state().grid(), time.elapsed_secs())
        } else {
            default()
        };
        // Seeing a hit starts them fleeing (ADR 0025), but they stand until the
        // civilian phase. A witness has its own recoil.
        motion.react(
            time.delta_secs(),
            standing && look.state != CivilianState::Witness,
        );
        motion.hide(
            standing && crowd.is_hiding(sim.state().grid(), c.id()),
            time.delta_secs(),
        );
        let yaw = if motion.faces_horror(walk.segment().is_some()) {
            let from = c.pos();
            let grid = sim.state().grid();
            battle
                .unit_ids()
                .into_iter()
                .filter_map(|id| battle.unit(id))
                .filter(|u| u.side() == Side::Enemy && sim::fog::sees(grid, from, u.pos()))
                .map(|u| storey.centre(u.pos()) - storey.centre(from))
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
                .map(|direction| direction.x.atan2(direction.z))
        } else {
            walk.yaw().or(motion.idle.yaw)
        };
        if let Some(yaw) = yaw {
            transform.rotation = crate::camera::ease_rotation(
                transform.rotation,
                Quat::from_rotation_y(yaw),
                time.delta_secs(),
            );
        }
    }
    for c in crowd.present().iter().chain(crowd.dead()) {
        if seen.contains(&c.id()) {
            continue;
        }
        let look = civilian_look(c);
        let mut motion = CivilianMotion::default();
        motion.fleeing = c.movement() == Movement::Fleeing;
        if look.state == CivilianState::Witness {
            motion.witness(look.press);
        }
        let mut fall = UnitFall::default();
        if crowd.get(c.id()).is_none() {
            // Loaded after they died: already on the ground.
            fall.advance(1., true, false);
        }
        let mut e = commands.spawn((
            CivilianMarker(c.id(), c.pos(), look),
            Transform::from_translation(storey.centre(c.pos())),
            WalkMotion::at(c.pos(), sim.generation, storey),
            motion,
            fall,
            CellLevel(c.pos().z),
            Visibility::Inherited,
        ));
        if c.weapon().is_some() {
            e.insert(Holstered);
        }
        if let Some(assets) = &assets {
            assets.dress(&mut e, None, actor_look(look, c.affiliation()));
        }
    }
}

type CivilianMarkerParts = (
    Entity,
    &'static mut CivilianMarker,
    &'static mut Transform,
    &'static mut WalkMotion,
    &'static mut CivilianMotion,
    &'static mut UnitFall,
    Option<&'static ActorLook>,
);

#[derive(Clone, Copy, PartialEq)]
enum Prompt {
    Action(Bind),
    Click,
}

#[derive(Default, Resource)]
pub struct ShotHover {
    knacks: Vec<sim::soldiers::Knack>,
    mode: sim::ranged::ShotMode,
    text: Option<String>,
    /// The group the hovered enemy belongs to, for the patch beside the text.
    crew: Option<sim::crews::Crew>,
    prompts: Vec<(Prompt, String)>,
    cover: Option<GridPos>,
    landing: Option<GridPos>,
    overlay: targeting::Overlay,
    revision: Option<(u64, u64)>,
    /// Standing with the owner of the hovered part, when a campaign is running.
    standing: Option<i32>,
}

fn shot_hint(preview: sim::ranged::ShotPreview, grid: &TileGrid, names: &FactionNames) -> String {
    let mut hint = format!(
        "Shoot · {}% hit · {} AP",
        preview.chance,
        f32::from(preview.ap_units) / f32::from(sim::ap::UNITS_PER_AP)
    );
    if let Some(part) = preview.cover.and_then(|at| grid.get(at)) {
        if part.kind == PartKind::Rubble {
            hint.push_str("\nRubble absorbs a miss");
        } else {
            hint.push_str(&format!(
                "\nMiss hits {} · {} HP",
                part_name(part.kind),
                part.hp
            ));
            if let Some(owner) = part.owner {
                hint.push_str(&format!(" · {}", names.name(owner)));
            }
            if let Some(utility) = part.embedded {
                hint.push_str(&format!("\nAt risk · {}", utility_name(utility.system)));
                if let Some(owner) = utility.owner {
                    hint.push_str(&format!(" · {}", names.name(owner)));
                }
            }
        }
    }
    hint
}

pub fn hud_text(
    sim: Res<BattleSim>,
    aim: Option<Res<ShotHover>>,
    mut hud: Query<&mut Text, With<Hud>>,
) {
    let Some(battle) = sim.battle() else { return };
    let mut line = hud_lines(battle, sim.refusal());
    line.push('\n');
    line.push_str(&mission_line(sim.state()));
    if let Some(hint) = aim.as_deref().and_then(|aim| aim.text.as_deref()) {
        line.push('\n');
        line.push_str(hint);
    }
    for mut text in &mut hud {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}

/// A unit's HP and any statuses (ADR 0009), for the turn order: "10 HP" with no status,
/// "10 HP, burning 3" or "10 HP, down" with one, both when it has both.
fn unit_condition(battle: &Battle, u: &sim::battle::Unit) -> String {
    let mut text = if u.is_shell() {
        "shell".to_owned()
    } else {
        format!("{} HP", u.hp())
    };
    if u.armour() > 0 {
        text.push_str(&format!(", {} armour", u.armour()));
    }
    let status = unit_status(battle, u);
    if !status.is_empty() {
        text.push_str(&format!(", {status}"));
    }
    text
}

enum Condition {
    Marked,
    Guarding(u8),
    Bleeding(u8),
    Unconscious(u8),
    Restrained,
    Drying { turns: u8, left: u8 },
    Burning(u8),
    Dazzled,
    Ringing,
    Tonic,
    KnockedDown,
    Prone,
    Kneeling,
}

fn unit_conditions(battle: &Battle, u: &sim::battle::Unit) -> Vec<Condition> {
    let mut conditions = Vec::new();
    if u.mark().is_some() {
        conditions.push(Condition::Marked);
    }
    if u.watching() {
        conditions.push(Condition::Guarding(u.reactions_left()));
    }
    match u.down() {
        Some(sim::soldiers::Down::Bleeding(n)) => conditions.push(Condition::Bleeding(n)),
        Some(sim::soldiers::Down::Unconscious(n)) => conditions.push(Condition::Unconscious(n)),
        Some(sim::soldiers::Down::Restrained) => conditions.push(Condition::Restrained),
        None => {}
    }
    if u.dry_turns() > 0 {
        conditions.push(Condition::Drying {
            turns: sim::silt::DRY_LIMIT - u.dry_turns(),
            left: sim::silt::DRY_LIMIT.saturating_sub(u.dry_turns()),
        });
    }
    if let Some(turns) = battle.status_turns(u.id(), Status::Burning) {
        conditions.push(Condition::Burning(turns));
    }
    if battle.has_status(u.id(), Status::Dazzled) {
        conditions.push(Condition::Dazzled);
    }
    if battle.has_ringing_ears(u.id()) {
        conditions.push(Condition::Ringing);
    }
    if battle.has_status(u.id(), Status::Tonic) {
        conditions.push(Condition::Tonic);
    }
    if battle.has_status(u.id(), Status::KnockedDown) {
        conditions.push(Condition::KnockedDown);
    } else if battle.has_status(u.id(), Status::Prone) {
        conditions.push(Condition::Prone);
    } else if u.kneeling() {
        conditions.push(Condition::Kneeling);
    }
    conditions
}

fn unit_status(battle: &Battle, u: &sim::battle::Unit) -> String {
    unit_conditions(battle, u)
        .into_iter()
        .map(|condition| match condition {
            Condition::Marked => "Marked".into(),
            Condition::Guarding(n) => format!("Guarding ×{n}"),
            Condition::Bleeding(n) => format!("Bleed {n}"),
            Condition::Unconscious(n) => format!("Wake {n}"),
            Condition::Restrained => "Restrained".into(),
            Condition::Drying { turns, .. } => format!("drying · {turns} turn to water"),
            Condition::Burning(n) => format!("burning {n}"),
            Condition::Dazzled => format!("dazzled · −{} AP next turn", sim::battle::FLASH_AP),
            Condition::Ringing => format!(
                "ears ringing · −{} AP next turn",
                sim::battle::helmet::RINGING_AP
            ),
            Condition::Tonic => format!("tonic · −{} HP when the turn ends", sim::battle::DOSE_HP),
            Condition::KnockedDown => "knocked down".to_string(),
            Condition::Prone => format!("prone · stand {} AP", sim::battle::STAND_AP),
            Condition::Kneeling => "kneeling".into(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The same conditions as `unit_status`, as symbols with the turns or reactions left.
fn unit_symbols(battle: &Battle, u: &sim::battle::Unit) -> Vec<(Symbol, Option<u8>)> {
    let mut symbols = Vec::new();
    let mut dazzled = false;
    for condition in unit_conditions(battle, u) {
        match condition {
            Condition::Marked => symbols.push((Symbol::Marked, None)),
            Condition::Guarding(n) => symbols.push((Symbol::Guarding, Some(n))),
            Condition::Bleeding(n) => symbols.push((Symbol::Bleeding, Some(n))),
            Condition::Unconscious(n) => symbols.push((Symbol::Unconscious, Some(n))),
            Condition::Restrained => symbols.push((Symbol::Restrained, None)),
            Condition::Drying { left, .. } => symbols.push((Symbol::Drying, Some(left))),
            Condition::Burning(n) => symbols.push((Symbol::Burning, Some(n))),
            // Ringing ears cost AP next turn as well, so they show the same symbol.
            Condition::Dazzled | Condition::Ringing if !dazzled => {
                symbols.push((Symbol::Dazzled, None));
                dazzled = true;
            }
            Condition::Dazzled | Condition::Ringing => {}
            Condition::Tonic => symbols.push((Symbol::Tonic, None)),
            Condition::KnockedDown => symbols.push((Symbol::KnockedDown, None)),
            Condition::Prone => symbols.push((Symbol::Prone, None)),
            Condition::Kneeling => symbols.push((Symbol::Kneeling, None)),
        }
    }
    symbols
}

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
                    Side::Faction(_) => "independent",
                };
                lines.push(format!(
                    "Round {} · Unit {} ({side}) · AP {}/{} · HP {}",
                    battle.round_number(),
                    u.id().0,
                    battle.ap(u.id()),
                    u.endurance().cap(),
                    u.hp(),
                ));
                let order: Vec<String> = battle
                    .queue_ids()
                    .filter_map(|id| battle.unit(id))
                    .filter(|u| !matches!(u.side(), Side::Faction(_)) || battle.is_lent(u.id()))
                    .map(|u| {
                        let tag = crate::combat_log::prefix(u.side());
                        format!("{tag}{} ({})", u.id().0, unit_condition(battle, u))
                    })
                    .collect();
                lines.push(format!("Turn order: {}", order.join(", ")));
            }
            None => lines.push(format!("Round {}", battle.round_number())),
        },
    }
    lines.push("H   Controls and map key     L   Combat log".to_string());
    if let Some(r) = refusal {
        lines.push(explain(r).to_string());
    }
    lines.join("\n")
}

/// The mission's politics so far: scrutiny with its band (ADR 0012), witnesses and
/// civilians evacuated.
pub fn mission_line(state: &SimState) -> String {
    let (report, band, witnesses, press) = civic_status(state, PROTOTYPE_CONTEXT);
    let mut line = format!(
        "Scrutiny {} ({band}) · {press} · Witnesses {witnesses} · Evacuated {}",
        report.scrutiny, report.evacuated,
    );
    if let Some(fled) = fled_line(state) {
        line.push_str(&format!(" · {fled}"));
    }
    line
}

/// How many people ran off the map, and the scrutiny that drew (ADR 0028). They are part of
/// the evacuated count too, since they are safe.
fn fled_line(state: &SimState) -> Option<String> {
    let fled = state.battle()?.crowd().fled();
    (fled > 0).then(|| {
        let drawn = sim::scrutiny::from_fled(fled);
        format!("Fled {fled} · +{drawn} scrutiny")
    })
}

/// Tells the player that a burst main they may not have seen is not theirs to pay for, though
/// the noise still draws scrutiny (ADR 0053).
fn sabotage_line(state: &SimState) -> Option<String> {
    (!state.sabotage().is_empty()).then(|| "Damage by the other side · not our bill".to_owned())
}

/// People harmed so far, for the mission panel. Harm the squad meant costs the most, so it is
/// named apart (ADR 0027). Someone in a gang's hands comes first, even out of sight: people
/// shout, and there is still time to stop it (ADR 0053).
fn harm_line(state: &SimState, report: &MissionReport) -> Option<String> {
    let battle = state.battle()?;
    let meant = battle.crowd().harmed_on_purpose();
    let going = if battle.outcome().is_none() {
        battle.being_taken()
    } else {
        0
    };
    let counts = [
        ("being taken away", going),
        ("hurt", report.civilians_hurt as usize),
        ("by our hand", meant),
        ("dead", report.civilians_dead as usize),
        ("missing", report.civilians_taken as usize),
    ];
    let named: Vec<_> = counts
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(what, n)| format!("{n} {what}"))
        .collect();
    (!named.is_empty()).then(|| format!("Civilians · {}", named.join(" · ")))
}

/// When a placed charge goes off, in the turn order the player sees.
fn charge_line(battle: &Battle, charge: &sim::battle::Charge) -> String {
    let when = if charge.round < battle.round_number() {
        "this round"
    } else {
        "next round"
    };
    if charge.theirs {
        return format!("Enemy charge · get clear · goes off {when}");
    }
    let who = field_name(battle, charge.placer);
    let what = match charge.keystone {
        Some(sim::grid::Storey::Above) => "Keystone, floor above",
        Some(sim::grid::Storey::Below) => "Keystone, this floor",
        None => "Charge",
    };
    format!("{what} · {when}, {who}'s turn")
}

fn civic_status(
    state: &SimState,
    mission: MissionContext,
) -> (sim::results::MissionReport, &'static str, u32, String) {
    let report = mission_report(state, mission);
    let band = match report.scrutiny_band {
        Band::Low => "low",
        Band::Medium => "medium",
        Band::High => "high",
    };
    let witnesses = report.public_witnesses
        + report.press_witnesses
        + report.faction_witnesses.values().sum::<u32>();
    let press = if report.press_on_site {
        format!("Press on site, {} saw it", report.press_witnesses)
    } else if let Some(left) = sim::scrutiny::press_rounds_left(state) {
        let rounds = if left == 1 { "round" } else { "rounds" };
        format!("Press on the way, {left} {rounds} out")
    } else {
        format!("Press called at {}", state.press_threshold())
    };
    (report, band, witnesses, press)
}

/// A short reason for a refused command, in the player's terms.
pub fn explain(refusal: StepError) -> &'static str {
    match refusal {
        StepError::NoBattle => "No battle is running.",
        StepError::Battle(e) => match e {
            BattleError::Unavailable => "Control unavailable or door already open.",
            BattleError::HandsFull => "Set down what you are carrying first.",
            BattleError::ResistsShove => "Too heavy to shove.",
            BattleError::EmptyCell => {
                "The cell is empty. Only a spare cell fills it before headquarters."
            }
            BattleError::Kneeling => "Stand up first.",
            BattleError::Untrained => "This agent has not learned that.",
            BattleError::NotActive => "It is not that unit's turn.",
            BattleError::UnknownUnit => "That unit is not in the battle.",
            BattleError::NotEnoughAp => "Not enough AP.",
            BattleError::Occupied => "Someone is already standing there.",
            BattleError::OffMap => "That is off the map.",
            BattleError::NotAdjacent => "Move one tile at a time.",
            BattleError::OutOfRange => {
                "Target is out of reach or outside this agent's line of sight."
            }
            BattleError::FriendlyFire => "That is one of ours.",
            BattleError::CannotDelay => "Cannot delay: already delayed, or last to act.",
            BattleError::BattleOver => "The battle is over. Open the mission menu to restart.",
            BattleError::Blocked => "Blocked: units walk on floor or rubble only.",
            BattleError::KnockedDown => "Knocked down: this unit cannot act yet.",
            BattleError::NotTargetable => {
                "Not a target: only walls and props can be attacked. A charge can bring down a raised floor."
            }
            BattleError::UnknownCivilian => "No civilian like that nearby.",
            BattleError::AlreadyEvacuating => "That civilian is already on the way out.",
            BattleError::NotSquad => "Only the squad can give civilians orders.",
            BattleError::Press => "The press takes no orders from the agency.",
            BattleError::NeedsWater => "Silt can only move through flood water.",
            BattleError::LocksIn => "Someone in there would have no way out.",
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

/// Standing position for the standalone Pump Street prototype.
pub fn cell_centre(p: GridPos) -> Vec3 {
    crate::view::Storey::default().centre(p)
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
        if !app.is_plugin_added::<crate::keycap::KeycapPlugin>() {
            app.add_plugins(crate::keycap::KeycapPlugin);
        }
        if !self.enemy_delay.is_zero() {
            app.insert_resource(EnemyPace::new(self.enemy_delay));
        }
        app.insert_resource(BattleSim::new(self.state.clone()))
            .init_resource::<FogMemory>()
            .init_resource::<crate::cutaway::Cutaway>()
            .init_resource::<CombatPlayback>()
            .init_resource::<ShotHover>()
            .init_resource::<orders::Armed>()
            .init_resource::<crate::knack_icons::KnackIcons>()
            .init_resource::<crate::symbols::Symbols>()
            .init_resource::<crate::portraits::Portraits>()
            .init_resource::<FactionNames>()
            .init_resource::<CombatLogExpanded>()
            .init_resource::<hud::HudInput>()
            .init_resource::<Bindings>()
            .init_resource::<Menu>()
            .init_resource::<Settings>()
            .add_systems(
                Update,
                (hud::menu::handle, hud::menu::overview::survey)
                    .chain()
                    .in_set(TacticalControls)
                    .before(hud::input)
                    .run_if(not(resource_exists::<BattlePaused>)),
            )
            .add_systems(
                Update,
                (hud::menu::draw, hud::name_states).after(hud::render),
            )
            .add_systems(Startup, (hud::load_assets, unit_assets))
            .add_observer(hands::bind)
            .add_observer(passenger::bind)
            .add_observer(start_figure_player)
            .add_observer(crate::models::people::bind)
            .add_observer(crate::models::crews::bind)
            .add_observer(bind_actor_finishes)
            .add_observer(bind_silt_body)
            .add_observer(creatures::bind)
            .add_observer(bind_window_reveal)
            .add_systems(
                PostUpdate,
                (
                    crate::models::people::dye.run_if(resource_exists::<Assets<StandardMaterial>>),
                    apply_actor_finishes.run_if(resource_exists::<Assets<StandardMaterial>>),
                    (passenger::animate, hands::animate)
                        .chain()
                        .after(bevy::app::AnimationSystems)
                        .before(TransformSystems::Propagate),
                    pose_silt_bodies.before(TransformSystems::Propagate),
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        hud::input.run_if(free),
                        mouse_click.run_if(free),
                        (end_turn_and_delay_keys, run_enemy_turns)
                            .chain()
                            .run_if(no_shot_in_progress)
                            .run_if(free),
                    )
                        .chain()
                        .in_set(TacticalControls)
                        .run_if(not(resource_exists::<BattlePaused>)),
                    targeting::clear_stale,
                    targeting::sound_hint,
                    sync_units,
                    resolve_figure_assets,
                    advance_combat_playback,
                    dress_markers,
                    (
                        creatures::stride,
                        creatures::fly,
                        creatures::animate_organ,
                        creatures::flash,
                    ),
                    sync_kits,
                    (
                        sync_civilians,
                        dropped::sync,
                        goods::sync,
                        free_hands,
                        field_kit::belts,
                        field_kit::held_props,
                        carry_agents,
                        passage::gallery,
                        passage::sync,
                    ),
                    play_locomotion,
                    play_window_reveals,
                    pose_windows,
                    // Fog runs after both marker syncs, so a marker spawned this frame is
                    // hidden in the same frame and never shows for one frame (ADR 0013).
                    (
                        apply_fog,
                        crate::cutaway::update,
                        apply_terrain_fog,
                        apply_fog_tint,
                    )
                        .chain()
                        .after(crate::MapViewSet::Levels),
                    combat_log_text
                        .in_set(TacticalControls)
                        .run_if(free)
                        .run_if(not(resource_exists::<BattlePaused>)),
                    hud::render.in_set(TacticalControls),
                    (pips::show, callouts::show, uncanny::show),
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    publish_grid,
                    // Reset the street camera before the city dive reveals the squad.
                    hud::frame_squad,
                    follow::follow,
                )
                    .chain()
                    .after(advance_combat_playback)
                    .before(crate::MapViewSet::Levels),
            );
        app.init_resource::<Paint>()
            .add_systems(
                Update,
                (
                    (draw_highlights, draw_pins, draw_contract).run_if(not(overview_open)),
                    hud::menu::overview::chart,
                )
                    .in_set(TacticalControls)
                    .after(crate::cutaway::update)
                    .run_if(not(resource_exists::<BattlePaused>)),
            )
            .add_systems(PostUpdate, draw_shot.after(TransformSystems::Propagate));
        // Headless test apps paint too, but have no materials to show it with.
        if app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
            app.add_plugins(paint::PaintPlugin);
        }
    }
}

fn overview_open(menu: Res<Menu>) -> bool {
    menu.overview().is_some()
}

fn no_shot_in_progress(sim: Res<BattleSim>, playback: Res<CombatPlayback>) -> bool {
    !sim.shot_in_progress(Some(&playback))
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
/// The cells within `radius` steps of `from` that lie in the arc it sees, for the facing marker
/// (ADR 0019). Uses the sim's own arc rule, so the marker never disagrees with sight. A unit
/// with no facing has no arc and marks nothing. The unit's own cell is not in its arc.
pub fn facing_arc_cells(from: GridPos, facing: Facing, arc: Arc, radius: u16) -> Vec<GridPos> {
    if facing == Facing::All {
        return Vec::new();
    }
    let r = i32::from(radius);
    let mut cells = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            if dx == 0 && dy == 0 {
                continue;
            }
            let (Ok(x), Ok(y)) = (
                u16::try_from(i32::from(from.x) + dx),
                u16::try_from(i32::from(from.y) + dy),
            ) else {
                continue;
            };
            let cell = GridPos { x, y, z: from.z };
            if in_arc(from, cell, facing, arc) {
                cells.push(cell);
            }
        }
    }
    cells
}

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

// A shield marks the listed occupant when Pax is present. Use the marker’s
// actual visibility and animated position, like other tactical overlays.
fn draw_contract(
    sim: Res<BattleSim>,
    markers: Query<(&CivilianMarker, &WalkMotion, &Visibility)>,
    cameras: Query<&Transform, With<Camera3d>>,
    mut paint: ResMut<Paint>,
) {
    let Some(b) = sim.battle() else { return };
    let Some(cover) = b.protection() else { return };
    let Some(team) = b.team().filter(|t| t.faction == sim::sites::PAX) else {
        return;
    };
    let Ok(camera) = cameras.single() else { return };
    let Some((marker, motion, _)) = markers.iter().find(|(m, _, v)| {
        **v != Visibility::Hidden && cover.covers(m.0) && b.crowd().get(m.0).is_some()
    }) else {
        return;
    };
    let c = motion.translation() + Vec3::Y * 0.75;
    let [_, r, g, blue] = crate::city::fittings::ribbon(cover.tier).to_be_bytes();
    let ink = Color::srgb_u8(r, g, blue);
    let shield = [
        (-0.13, 0.12),
        (0.13, 0.12),
        (0.13, -0.02),
        (0.08, -0.11),
        (0., -0.17),
        (-0.08, -0.11),
        (-0.13, -0.02),
    ];
    let face = Face::of(camera);
    paint.marks.badge(face, c, &shield, ink);
    if team.pax_target(sim.state().grid(), b) == Some(marker.0) {
        let bar = [(-0.08, 0.05), (0.08, 0.05), (0.08, 0.01), (-0.08, 0.01)];
        paint.marks.badge(face, c, &bar, Color::WHITE);
    }
}

fn draw_pins(
    sim: Res<BattleSim>,
    view: Option<Res<View>>,
    markers: Query<(&UnitMarker, &WalkMotion, &Visibility)>,
    cameras: Query<&Transform, With<Camera3d>>,
    mut paint: ResMut<Paint>,
) {
    let Some(battle) = sim.battle() else { return };
    let active = squad_active(&sim);
    if let Ok(camera) = cameras.single() {
        for (marker, walk, visibility) in &markers {
            if *visibility != Visibility::Hidden
                && battle
                    .unit(marker.0)
                    .is_some_and(|unit| unit.side() == Side::Squad && unit.carrier().is_none())
                && view
                    .as_ref()
                    .and_then(|v| v.0.focused_level())
                    .is_none_or(|level| level == marker.1.z)
            {
                let face = Face::of(camera);
                if battle.unit(marker.0).is_some_and(|u| u.watching()) {
                    guard_eye(&mut paint.pins, face, walk.translation());
                } else {
                    let active = Some(marker.0) == active;
                    squad_pin(&mut paint.pins, face, walk.translation(), active);
                }
            }
        }
    }
}

/// An open eye over an agent on Guard.
fn guard_eye(pins: &mut Brush, face: Face, agent: Vec3) {
    let gold = Color::srgb(1., 0.8, 0.23);
    let c = agent + Vec3::Y * 0.72;
    let lid = |i: i32| {
        let t = i as f32 / 5. - 1.;
        (0.17 * t, 0.09 * (1. - t * t))
    };
    let eye: Vec<_> = (0..=10)
        .map(lid)
        .chain((1..10).rev().map(lid).map(|(x, y)| (x, -y)))
        .collect();
    pins.badge(face, c, &eye, gold);
    pins.dot(face, c, 0.058, INK.with_alpha(1.));
    pins.dot(face, c, 0.024, gold);
}

/// Anchor both the cross and its countdown in the same camera plane.
fn patient_badge(
    face: Face,
    storey: crate::view::Storey,
    at: GridPos,
    carrier: Option<Vec3>,
) -> Vec3 {
    match carrier {
        Some(root) => face.at(root + Vec3::Y * 0.67, 0.46, 0.),
        None => storey.centre(at).with_y(storey.floor(at.z) + 0.68),
    }
}

/// A pointer over a squad member. The active one is larger.
fn squad_pin(pins: &mut Brush, face: Face, agent: Vec3, active: bool) {
    let (width, tint) = if active {
        (0.13, hud::MINT)
    } else {
        (0.08, Color::srgb(0.77, 0.91, 1.))
    };
    let top = width * 1.1;
    let tip = agent + Vec3::Y * 0.59;
    pins.badge(face, tip, &[(-width, top), (width, top), (0., 0.)], tint);
}

/// Mark every cell the active squad unit can reach, filled by the AP left there,
/// the enemies it can attack from where it stands (red), the walls and props it can
/// break (orange) and the civilians it can send away (white). The cells come from
/// `Battle::reach`, so the display never shows a move the game would refuse.
#[derive(Default)]
struct ReachCache {
    revision: Option<u64>,
    cells: BTreeMap<GridPos, u8>,
    supports: streetcraft::SupportCache,
}

/// Where the charges will reach and the shells will walk, worked out once for each change to
/// the battle.
#[derive(Default)]
struct ChargeCache {
    revision: Option<(u64, u64)>,
    area: BTreeSet<GridPos>,
    steps: Vec<GridPos>,
}

const CHARGE: Color = Color::srgb(1., 0.42, 0.14);
const CHALK: Color = Color::srgb(0.96, 0.92, 0.82);
const LAMP: Color = Color::srgb(1., 0.86, 0.42);
const LITANY: Color = Color::srgb(0.8, 0.62, 0.95);

#[expect(
    clippy::too_many_arguments,
    reason = "One system owns the floor markings"
)]
fn draw_highlights(
    (mut reach, mut charged): (Local<ReachCache>, Local<ChargeCache>),
    (cut, menu): (Res<crate::cutaway::Cutaway>, Res<Menu>),
    sim: Res<BattleSim>,
    view: Option<Res<View>>,
    aim: Res<ShotHover>,
    memory: Res<FogMemory>,
    markers: Query<(&UnitMarker, &WalkMotion, &Visibility)>,
    cameras: Query<&Transform, With<Camera3d>>,
    mut paint: ResMut<Paint>,
) {
    let Some(battle) = sim.battle() else { return };
    let grid = sim.state().grid();
    let storey = sim.storey();
    let paint = &mut *paint;
    let face = cameras.iter().next().map(Face::of);
    if let Some(at) = sim.remembered_lift()
        && view.as_ref().is_none_or(|v| v.0.shows(at.z))
        && !cut.hides(at)
    {
        targeting::brackets(&mut paint.marks, storey, at, hud::MINT);
    }
    // The squad set most of them, and heard anyone else's being fixed (ADR 0053).
    for charge in battle.charges() {
        if view.as_ref().is_none_or(|v| v.0.shows(charge.at.z)) && !cut.hides(charge.at) {
            targeting::brackets(&mut paint.marks, storey, charge.at, CHARGE);
        }
    }
    let shown = |at: GridPos| view.as_ref().is_none_or(|v| v.0.shows(at.z)) && !cut.hides(at);
    draw_placed_gear(battle, grid, storey, paint, face, &shown, &memory);
    let revision = Some((sim.generation(), sim.version()));
    if charged.revision != revision {
        charged.revision = revision;
        charged.area = battle
            .charges()
            .iter()
            .flat_map(|c| {
                let blast = (!c.shaped).then(|| c.blast());
                targeting::charge_area(grid, &memory, c.at, blast)
            })
            .collect();
        charged.steps = battle.shell_steps(grid);
    }
    let mut levels: BTreeMap<u8, BTreeSet<(i32, i32)>> = BTreeMap::new();
    for &p in &charged.area {
        if view.as_ref().is_none_or(|v| v.0.shows(p.z)) && !cut.hides(p) {
            levels.entry(p.z).or_default().insert(column(p));
        }
    }
    for (z, area) in levels {
        let y = storey.floor(z) + 0.05;
        let wash = CHARGE.with_alpha(0.22);
        paint.tiles.region(&area, y, 0.5, wash, wash);
        paint.marks.dashes(&area, y, 2, 0.06, CHARGE);
    }
    // Where a studied shell will walk (research U10).
    for &p in &charged.steps {
        if view.as_ref().is_none_or(|v| v.0.shows(p.z)) && !cut.hides(p) {
            draw_cell(storey, paint, p, hud::CORAL);
            targeting::brackets(&mut paint.marks, storey, p, hud::CORAL);
        }
    }
    // A committed swing marks a cell throughout the responding turn.
    for u in battle.units() {
        if let Some(at) = u.haymaker_target()
            && memory.visible.contains(&u.pos())
            && memory.visible.contains(&at)
            && view.as_ref().is_none_or(|v| v.0.shows(at.z))
            && !cut.hides(at)
        {
            let danger = Color::srgb(1., 0.15, 0.055);
            draw_cell(storey, paint, at, danger);
            targeting::brackets(&mut paint.marks, storey, at, danger);
            let centre = storey.centre(at) - Vec3::Y * 0.33;
            for (width, tint) in [(0.13, INK), (0.08, danger)] {
                for dx in [-0.27, 0.27] {
                    let arm = Vec3::new(dx, 0., 0.27);
                    paint.marks.strip(centre - arm, centre + arm, width, tint);
                }
            }
        }
    }
    // The outline describes the observed body. It never changes terrain memory.
    for u in battle
        .units()
        .filter(|u| u.footprint() == sim::battle::Footprint::Square)
    {
        if view.as_ref().is_some_and(|v| !v.0.shows(u.pos().z))
            || !u
                .cells()
                .any(|p| memory.visible.contains(&p) && !cut.hides(p))
        {
            continue;
        }
        if let Some((_, walk, _)) = markers.iter().find(|(marker, _, visibility)| {
            marker.0 == u.id() && **visibility != Visibility::Hidden
        }) {
            let centre =
                walk.translation().with_y(storey.floor(u.pos().z) + 0.04) + Vec3::new(0.5, 0., 0.5);
            paint.marks.frame(centre, 0.98, 0.06, hud::CORAL);
            if u.kind() == UnitKind::Bulwark
                && let Some((x, z)) = u.facing().step()
            {
                let forward = Vec3::new(x as f32, 0., z as f32).normalize();
                paint.marks.pointer(
                    centre + forward * 1.03,
                    forward * 0.31,
                    0.8,
                    Color::srgb(1., 0.8, 0.26),
                );
            }
        }
    }
    for enemy in battle.units().filter(|u| u.mark().is_some()) {
        if let Some(at) = enemy.mark()
            && view.as_ref().is_none_or(|v| v.0.shows(at.z))
            && !cut.hides(at)
        {
            if memory.visible.contains(&at) {
                if enemy.occupies(at) {
                    targeting::body_brackets(
                        &mut paint.marks,
                        storey,
                        enemy.pos(),
                        Color::srgb(1., 0.48, 0.16),
                        enemy.footprint() == sim::battle::Footprint::Square,
                    );
                }
            } else if memory.knows(at) {
                targeting::brackets(&mut paint.marks, storey, at, Color::srgb(0.51, 0.76, 0.94));
            }
        }
    }
    if let Some(at) = menu.focus() {
        if let Some(u) = battle.units().find(|u| {
            u.footprint() == sim::battle::Footprint::Square
                && u.occupies(at)
                && memory.visible.contains(&at)
        }) {
            targeting::body_brackets(&mut paint.marks, storey, u.pos(), hud::MINT, true);
        } else if grid.get(at).is_none_or(|part| part.blocks()) {
            // On open floor the framed tile is enough, and corners would cross the figure.
            targeting::brackets(&mut paint.marks, storey, at, hud::MINT);
        }
    }
    if let Some(p) = aim.landing {
        draw_cell(storey, paint, p, hud::MINT);
    }
    // Somebody whom only a thermal visor shows. The steam hides most of the figure.
    for p in battle.heat_marks(grid) {
        if !cut.hides(p) && view.as_ref().is_none_or(|v| v.0.shows(p.z)) {
            targeting::brackets(&mut paint.marks, storey, p, HEAT);
        }
    }
    for watcher in battle.units().filter(|u| {
        match u.side() {
            Side::Squad => u.watching() || (aim.overlay.watch && Some(u.id()) == battle.active()),
            // An employer can drill its patrol to hold a lane (ADR 0022).
            Side::Enemy => u.watching() && u.cells().any(|p| memory.visible.contains(&p)),
            Side::Faction(_) => false,
        }
    }) {
        targeting::watch_field(grid, &memory, watcher, aim.overlay.watch).draw(
            paint,
            storey,
            grid,
            view.as_deref(),
            &cut,
        );
    }
    let Some(me) = squad_active(&sim).and_then(|id| battle.unit(id)) else {
        return;
    };
    aim.overlay.draw(paint, storey, grid, view.as_deref(), &cut);
    if let Some(at) = aim.cover
        && memory.visible.contains(&at)
        && view.as_ref().is_none_or(|v| v.0.shows(at.z))
        && !cut.hides(at)
    {
        targeting::brackets(&mut paint.marks, storey, at, Color::srgb(1., 0.73, 0.31));
    }
    // The ring travels with the model. Reach and facing still use the accepted cell.
    if let Some((_, walk, _)) = markers
        .iter()
        .find(|(marker, _, visibility)| marker.0 == me.id() && **visibility != Visibility::Hidden)
    {
        let lift = storey.floor(me.pos().z) + 0.06 - storey.centre(me.pos()).y;
        let centre = walk.translation() + Vec3::Y * lift;
        paint.marks.ring(centre, 0.36, 0.055, hud::MINT);
        if let Some((x, z)) = me.facing().step() {
            let ahead = Vec3::new(x as f32, 0., z as f32).normalize();
            let base = centre + ahead * 0.40;
            paint.marks.pointer(base, ahead * 0.17, 0.26, FACING);
        }
    }
    for &(at, _) in grid.fixtures() {
        if !cut.hides(at)
            && memory.visible.contains(&at)
            && view.as_ref().is_none_or(|v| v.0.shows(at.z))
            && let Some(f) = grid.fixture(at)
        {
            let h = match f {
                sim::grid::Fixture::Door => 1.55,
                sim::grid::Fixture::Lift => 0.25,
                _ => 1.05,
            };
            let p = storey.centre(at).with_y(storey.floor(at.z) + h);
            let tint = Color::srgb(0.15, 1., 0.93);
            if let Some(face) = face {
                let stud = [(0., 0.11), (0.11, 0.), (0., -0.11), (-0.11, 0.)];
                paint.marks.badge(face, p, &stud, tint);
                paint.marks.dot(face, p, 0.034, INK.with_alpha(1.));
            }
        }
    }
    reach.supports.refresh(&sim, &memory, me);
    reach.supports.draw(paint, storey, |at| {
        !cut.hides(at) && view.as_ref().is_none_or(|v| v.0.shows(at.z))
    });
    for c in battle.crowd().present() {
        let at = c.pos();
        if let Some(timer) = c.care_deadline(grid)
            && !cut.hides(at)
            && memory.visible.contains(&at)
            && view.as_ref().is_none_or(|v| v.0.shows(at.z))
        {
            let tint = if matches!(timer, sim::soldiers::Down::Bleeding(_))
                || c.threatened_by_fire(grid)
            {
                hud::CORAL
            } else {
                hud::MINT
            };
            // Keep the patient badge beside the chevron as the carrier walks.
            // Full-height corners would pass through the passenger's torso.
            let carried = c.carrier().and_then(|id| {
                markers
                    .iter()
                    .find(|(m, _, v)| m.0 == id && **v != Visibility::Hidden)
                    .map(|(_, walk, _)| walk.translation())
            });
            if let Some(face) = face {
                let centre = patient_badge(face, storey, at, carried);
                paint.marks.dot(face, centre, 0.17, INK.with_alpha(0.9));
                for (x, y) in [(0.12, 0.042), (0.042, 0.12)] {
                    let bar = [(-x, y), (x, y), (x, -y), (-x, -y)];
                    paint.marks.badge(face, centre, &bar, tint);
                }
                let heart = [
                    (-0.05, 0.042),
                    (0.05, 0.042),
                    (0.05, -0.042),
                    (-0.05, -0.042),
                ];
                paint.marks.sign(face, centre, &heart, tint);
            }
            if let Some(root) = carried {
                let floor = root + Vec3::Y * (storey.floor(at.z) + 0.05 - storey.centre(at).y);
                for x in [-Vec3::X, Vec3::X] {
                    for z in [-Vec3::Z, Vec3::Z] {
                        let corner = floor + (x + z) * 0.48;
                        for axis in [x, z] {
                            paint.marks.bar(corner, corner - axis * 0.2, 0.035, tint);
                        }
                    }
                }
            } else {
                targeting::brackets(&mut paint.marks, storey, at, tint);
            }
        }
    }
    for point in battle.objective().markers(battle) {
        if !cut.hides(point) && view.as_ref().is_none_or(|v| v.0.shows(point.z)) {
            let p = storey.centre(point).with_y(storey.floor(point.z) + 0.14);
            let colour = crate::trial::marker_colour(battle, point);
            paint.tiles.disc(p, 0.45, colour.with_alpha(0.22));
            paint.marks.ring(p, 0.47, 0.06, colour);
            if let Some(face) = face {
                let pin = [(-0.15, 0.24), (0.15, 0.24), (0., 0.)];
                paint.marks.badge(face, p + Vec3::Y * 1.25, &pin, colour);
            }
        }
    }
    if !aim.overlay.inspect && aim.overlay.lines.is_empty() {
        draw_facing(
            storey,
            &mut paint.marks,
            me.pos(),
            me.facing(),
            me.helmet(),
            view.as_deref(),
        );
    }
    if view.as_ref().is_none_or(|v| v.0.shows(me.pos().z)) {
        targeting::draw_cover(&mut paint.marks, storey, grid, &memory, me.pos());
    }
    if aim.overlay.inspect {
        if let Some((at, _)) = aim.overlay.origin
            && at != me.pos()
            && view.as_ref().is_none_or(|v| v.0.shows(at.z))
        {
            targeting::draw_cover(&mut paint.marks, storey, grid, &memory, at);
        }
        return;
    }
    if !aim.overlay.lines.is_empty() {
        return;
    }
    if reach.revision.replace(sim.version()) != Some(sim.version()) {
        reach.cells = battle.reach(grid);
    }
    draw_click_targets(
        battle,
        grid,
        storey,
        paint,
        &memory,
        &cut,
        view.as_deref(),
        me,
        &aim,
        &reach.cells,
    );
}

fn draw_placed_gear(
    battle: &Battle,
    grid: &TileGrid,
    storey: crate::view::Storey,
    paint: &mut Paint,
    face: Option<Face>,
    shown: &impl Fn(GridPos) -> bool,
    memory: &FogMemory,
) {
    for (at, _) in battle.chalked().filter(|&(at, _)| shown(at)) {
        let centre = storey.centre(at).with_y(storey.floor(at.z) + 0.08);
        for (more, tint) in [(0.05, INK), (0., CHALK)] {
            paint.marks.ring(centre, 0.4, 0.07 + more, tint);
            for z in [-0.24, 0.24] {
                let arm = Vec3::new(0.24, 0., z);
                paint
                    .marks
                    .strip(centre - arm, centre + arm, 0.07 + more, tint);
            }
        }
    }
    for (_, at) in battle.drones().filter(|&(_, at)| shown(at)) {
        let ground = storey.centre(at).with_y(storey.floor(at.z) + 0.08);
        paint.marks.ring(ground, 0.3, 0.05, hud::MINT);
        if let Some(face) = face {
            let body = ground + Vec3::Y * 1.7;
            for x in [-0.27, 0.27] {
                let rotor = face.at(body, x, 0.08);
                paint.pins.hoop(face, rotor, 0.15, 0.09, INK);
                paint.pins.hoop(face, rotor, 0.15, 0.05, hud::MINT);
            }
            paint.pins.dot(face, body, 0.2, INK);
            paint.pins.dot(face, body, 0.15, hud::MINT);
            paint.pins.dot(face, body, 0.06, INK);
        }
    }
    for (_, at) in battle.stand_ins().filter(|&(_, at)| shown(at)) {
        let ground = storey.centre(at).with_y(storey.floor(at.z) + 0.08);
        paint.marks.ring(ground, 0.3, 0.05, hud::MINT);
        if let Some(face) = face {
            // Head and shoulders, tapering to nothing where legs would be.
            let head = ground + Vec3::Y * 1.17;
            paint.pins.dot(face, head, 0.16, INK);
            paint.pins.dot(face, head, 0.13, hud::MINT);
            let body = [
                (0., -0.7),
                (0.23, 0.04),
                (0.23, 0.15),
                (0.14, 0.24),
                (-0.14, 0.24),
                (-0.23, 0.15),
                (-0.23, 0.04),
            ];
            paint
                .pins
                .badge(face, ground + Vec3::Y * 0.75, &body, hud::MINT);
        }
    }
    let haloes = battle
        .lamps()
        .map(|(at, _)| (at, targeting::lamp_area(grid, at), LAMP))
        .chain(
            battle
                .litany()
                .and_then(|id| battle.unit(id))
                .map(|u| (u.pos(), targeting::litany_area(grid, u.pos()), LITANY)),
        );
    for (at, area, tint) in haloes.filter(|&(at, ..)| shown(at)) {
        let floor = storey.floor(at.z) + 0.05;
        let area: BTreeSet<_> = area.into_iter().map(column).collect();
        paint.marks.dashes(&area, floor, 2, 0.06, tint);
        if let Some(face) = face.filter(|_| tint == LAMP) {
            let lamp = storey.centre(at).with_y(floor + 0.35);
            paint.pins.dot(face, lamp, 0.24, INK);
            paint.pins.dot(face, lamp, 0.18, tint);
        }
    }
    for at in grid
        .sealed_doors()
        .filter(|&at| shown(at) && memory.visible.contains(&at))
    {
        if let Some(face) = face {
            let lock = storey.centre(at).with_y(storey.floor(at.z) + 1.1);
            for (more, tint) in [(0.05, INK), (0., LAMP)] {
                paint
                    .pins
                    .hoop(face, face.at(lock, 0., 0.14), 0.12, 0.06 + more, tint);
                paint.pins.dot(face, lock, 0.16 + more / 2., tint);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_click_targets(
    battle: &Battle,
    grid: &TileGrid,
    storey: crate::view::Storey,
    paint: &mut Paint,
    memory: &FogMemory,
    cut: &crate::cutaway::Cutaway,
    view: Option<&View>,
    me: &sim::battle::Unit,
    aim: &ShotHover,
    reach: &BTreeMap<GridPos, u8>,
) {
    let shown =
        |cell: GridPos| cut.selectable(memory, cell) && view.is_none_or(|v| v.0.shows(cell.z));
    draw_reach(storey, paint, reach.iter().filter(|(c, _)| shown(**c)));
    let distant_enemies = battle
        .unit_ids()
        .into_iter()
        .filter_map(|id| battle.unit(id))
        .filter(|unit| unit.side() == Side::Enemy)
        .flat_map(|unit| unit.cells())
        .filter(|&at| !in_melee_reach(grid, me.pos(), at));
    for cell in neighbours(me.pos()).chain(distant_enemies) {
        if cut.hides(cell) || !memory.visible.contains(&cell) {
            continue;
        }
        if view.is_some_and(|v| !v.0.shows(cell.z)) {
            continue;
        }
        if battle
            .units()
            .any(|u| u.footprint() == sim::battle::Footprint::Square && u.occupies(cell))
        {
            continue;
        }
        let Some(command) = command_for_click(grid, battle, cell) else {
            continue;
        };
        let command = if let Command::Shoot { unit, target } = command {
            aim.mode.command(unit, target)
        } else {
            command
        };
        let colour = match command {
            Command::QuickShot { .. }
            | Command::AimedShot { .. }
            | Command::SidearmShot { .. }
            | Command::Attack { .. }
            | Command::Shoot { .. } => Color::srgb(1.0, 0.25, 0.2),
            Command::AttackPart { .. } => Color::srgb(1.0, 0.55, 0.1),
            Command::Interact { .. } => hud::MINT,
            Command::Stabilise { .. }
            | Command::Stim { .. }
            | Command::Heal { .. }
            | Command::HealCivilian { .. }
            | Command::StabiliseCivilian { .. }
            | Command::Restrain { .. }
            | Command::Evacuate { .. } => Color::srgb(1.0, 1.0, 1.0),
            _ => continue,
        };
        if battle.check(grid, command).is_ok() {
            draw_cell(storey, paint, cell, colour);
        }
    }
}

/// The arc a unit sees and its own cell, as columns and rows of the map (ADR 0019). It is
/// empty for a unit with no facing.
pub fn front_region(from: GridPos, facing: Facing, arc: Arc, radius: u16) -> BTreeSet<(i32, i32)> {
    let cells = facing_arc_cells(from, facing, arc, radius);
    if cells.is_empty() {
        return BTreeSet::new();
    }
    cells.into_iter().chain([from]).map(column).collect()
}

fn column(p: GridPos) -> (i32, i32) {
    (i32::from(p.x), i32::from(p.y))
}

/// The colour of a thermal visor's lens.
const HEAT: Color = Color::srgb(1., 0.55, 0.12);
const FACING: Color = Color::srgb(1., 0.88, 0.3);

/// Draws the edge of what the selected agent sees, as far and as wide as their helmet allows, so
/// the front reads at a glance (ADR 0019, 0024). It fades inward, so the lit side is the side in view.
fn draw_facing(
    storey: crate::view::Storey,
    marks: &mut Brush,
    from: GridPos,
    facing: Facing,
    helmet: sim::equipment::Helmet,
    view: Option<&View>,
) {
    if view.is_some_and(|v| !v.0.shows(from.z)) {
        return;
    }
    let y = storey.floor(from.z) + 0.06;
    let region = front_region(from, facing, helmet.arc(), helmet.sight());
    marks.region(
        &region,
        y,
        0.42,
        FACING.with_alpha(0.3),
        FACING.with_alpha(0.),
    );
    marks.region(&region, y, 0.045, FACING, FACING);
}

/// The tiles an agent can walk to. A full tile leaves AP to spare and a faint one leaves
/// little; a hollow tile ends the turn. The tint repeats what the fill says.
fn draw_reach<'a>(
    storey: crate::view::Storey,
    paint: &mut Paint,
    cells: impl Iterator<Item = (&'a GridPos, &'a u8)>,
) {
    for (&cell, &left) in cells {
        let tier = reach_tier(left);
        let tint = tier_colour(tier);
        let centre = floor_centre(storey, cell);
        match tier {
            ReachTier::Plenty => paint.tiles.tile(centre, 0.45, tint.with_alpha(0.42)),
            ReachTier::Little => paint.tiles.tile(centre, 0.45, tint.with_alpha(0.3)),
            ReachTier::None => {}
        }
        let (width, alpha) = match tier {
            ReachTier::None => (0.05, 0.95),
            _ => (0.03, 0.75),
        };
        paint
            .tiles
            .frame(centre, 0.45, width, tint.with_alpha(alpha));
    }
}

fn floor_centre(storey: crate::view::Storey, cell: GridPos) -> Vec3 {
    storey.centre(cell).with_y(storey.floor(cell.z) + 0.03)
}

fn draw_cell(storey: crate::view::Storey, paint: &mut Paint, cell: GridPos, color: Color) {
    let centre = floor_centre(storey, cell);
    paint.tiles.tile(centre, 0.45, color.with_alpha(0.25));
    paint.marks.frame(centre, 0.45, 0.06, color);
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

/// Walkable plane in the standalone Pump Street prototype.
pub fn floor_height(z: u8) -> f32 {
    crate::view::Storey::default().floor(z)
}

/// The cell a mouse ray points at. Tries the viewed level first, then each level below
/// it, and takes the first whose cell holds a map part, so clicking the ground beside a
/// platform still finds the ground.
pub fn pick_cell(ray: Ray3d, grid: &TileGrid, top_level: u8) -> Option<GridPos> {
    pick_known(crate::view::Storey::default(), ray, grid, top_level, |_| {
        true
    })
}
fn pick_known(
    storey: crate::view::Storey,
    ray: Ray3d,
    grid: &TileGrid,
    top_level: u8,
    known: impl Fn(GridPos) -> bool,
) -> Option<GridPos> {
    (0..=top_level).rev().find_map(|z| {
        let point =
            ray.plane_intersection_point(Vec3::Y * storey.floor(z), InfinitePlane3d::new(Vec3::Y))?;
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
        grid.get(cell).filter(|_| known(cell)).map(|_| cell)
    })
}

/// What `dress_markers` reads and changes on each unit marker.
type MarkerParts = (
    Entity,
    &'static UnitMarker,
    Option<&'static ActorLook>,
    Option<&'static mut Transform>,
    &'static WalkMotion,
    &'static mut UnitFall,
    Option<&'static mut Stance>,
);

/// Which colour a unit marker takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tint {
    Squad,
    Enemy,
    Uniform(sim::grid::FactionId),
    Active,
    Burning,
}

/// How a unit marker looks: its colour, and whether it lies flat (knocked down).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerLook {
    pub tint: Tint,
    pub lying: bool,
}

/// What the forecasts say about hitting the shell of a Husk (ADR 0060).
const SHELL_NOTE: &str = "Shell · 0 damage";

/// The look for a unit (ADR 0009). Burning beats the active highlight and the side colour,
/// since a fire on a unit is what the player most needs to spot. A knocked-down unit lies
/// flat and keeps its colour, so its side still shows.
pub fn marker_look(side: Side, active: bool, burning: bool, knocked_down: bool) -> MarkerLook {
    let tint = if burning {
        Tint::Burning
    } else if active {
        Tint::Active
    } else {
        match side {
            Side::Squad => Tint::Squad,
            Side::Enemy => Tint::Enemy,
            Side::Faction(f) => Tint::Uniform(f),
        }
    };
    MarkerLook {
        tint,
        lying: knocked_down,
    }
}

#[derive(Resource)]
pub struct UnitAssets {
    loading: BTreeMap<Actor, Handle<Gltf>>,
    models: BTreeMap<Actor, Handle<WorldAsset>>,
    locomotion: HashMap<AssetId<WorldAsset>, Locomotion>,
    kits: BTreeMap<&'static str, Handle<WorldAsset>>,
    parts: field_kit::Parts,
    carbine: Handle<WorldAsset>,
    pistol: Handle<StandardMaterial>,
}

impl UnitAssets {
    fn dress(&self, entity: &mut EntityCommands, current: Option<&ActorLook>, look: ActorLook) {
        let Some(model) = self.models.get(&look.0) else {
            return;
        };
        if current.is_none_or(|current| current.0 != look.0) {
            entity
                .remove::<Stance>()
                .insert(WorldAssetRoot(model.clone()));
        }
        if current != Some(&look) {
            entity.insert(look);
        }
    }
}

fn unit_assets(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    gltfs: Option<Res<Assets<Gltf>>>,
) {
    let (Some(server), Some(_)) = (server, gltfs) else {
        return;
    };
    let loading = Actor::ALL
        .into_iter()
        .map(|actor| (actor, actor.load(&server)))
        .collect();
    let kits = worn_models()
        .map(|name| (name, crate::models::scene(&server, name)))
        .collect();
    commands.insert_resource(UnitAssets {
        loading,
        models: BTreeMap::new(),
        locomotion: HashMap::new(),
        kits,
        parts: field_kit::Parts::new(&server),
        carbine: crate::models::scene(&server, "carbine"),
        pistol: server.add(StandardMaterial {
            base_color: Color::srgb(0.11, 0.12, 0.14),
            metallic: 0.6,
            perceptual_roughness: 0.42,
            ..default()
        }),
    });
}

fn resolve_figure_assets(
    gltfs: Option<Res<Assets<Gltf>>>,
    mut graphs: Option<ResMut<Assets<AnimationGraph>>>,
    assets: Option<ResMut<UnitAssets>>,
) {
    let (Some(gltfs), Some(assets)) = (gltfs, assets) else {
        return;
    };
    if assets.loading.is_empty() {
        return;
    }
    let UnitAssets {
        loading,
        models,
        locomotion,
        ..
    } = assets.into_inner();
    loading.retain(|key, handle| {
        // Loading the scene and each clip by label independently would parse the same
        // GLB multiple times and can respawn a figure after it has already been shown.
        let Some(gltf) = gltfs.get(handle) else {
            return true;
        };
        if let Some(model) = gltf.scenes.first() {
            if let (Some(graphs), Some(idle), Some(walk)) = (
                graphs.as_deref_mut(),
                gltf.named_animations.get("idle"),
                gltf.named_animations.get("walk"),
            ) {
                let mut graph = AnimationGraph::new();
                let idle = graph.add_clip(idle.clone(), 1., graph.root);
                let walk = graph.add_clip(walk.clone(), 1., graph.root);
                let combat = gltf
                    .named_animations
                    .get("attack")
                    .zip(gltf.named_animations.get("hit"))
                    .map(|(attack, hit)| {
                        [attack, hit].map(|clip| graph.add_clip(clip.clone(), 1., graph.root))
                    });
                let ranged = gltf
                    .named_animations
                    .get("ranged")
                    .map(|clip| graph.add_clip(clip.clone(), 1., graph.root));
                let mut optional_clip = |name| {
                    gltf.named_animations
                        .get(name)
                        .map(|clip| graph.add_clip(clip.clone(), 1., graph.root))
                };
                let carry = match ["carry_idle", "carry_walk", "carry_attack", "carry_hit"]
                    .map(&mut optional_clip)
                {
                    [Some(idle), Some(walk), Some(attack), Some(hit)] => {
                        Some([idle, walk, attack, hit])
                    }
                    _ => None,
                };
                let hurry = optional_clip("hurry");
                let witness = optional_clip("witness");
                let fallen = optional_clip("brace_pose")
                    .zip(optional_clip("defeat_pose"))
                    .map(|(brace, defeated)| [brace, defeated]);
                locomotion.insert(
                    model.id(),
                    Locomotion {
                        graph: graphs.add(graph),
                        idle,
                        walk,
                        combat,
                        ranged,
                        carry,
                        hurry,
                        witness,
                        fallen,
                    },
                );
            }
            models.insert(*key, model.clone());
        }
        false
    });
}

/// Wire the figure's animation graph and kit attachments once its scene is ready.
type FigureModels<'w, 's> = Query<
    'w,
    's,
    (
        &'static WorldAssetRoot,
        &'static ActorLook,
        Option<&'static UnitMarker>,
        Has<CarbineEquipped>,
        Has<PistolEquipped>,
        Has<Holstered>,
        Option<&'static FieldDress>,
    ),
    With<WalkMotion>,
>;

#[allow(clippy::too_many_arguments)]
fn start_figure_player(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    assets: Option<Res<UnitAssets>>,
    models: FigureModels,
    sim: Option<Res<BattleSim>>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    names: Query<&Name>,
) {
    let entity = event.entity;
    let (Some(assets), Ok((model, look, marker, armed, pistol, holstered, dress))) =
        (assets, models.get(entity))
    else {
        return;
    };
    if let Some(locomotion) = assets.locomotion.get(&model.id())
        && let Some(player) = children
            .iter_descendants(entity)
            .find(|&child| players.contains(child))
    {
        locomotion.attach(entity, player, &mut commands);
    }
    if matches!(look.0, Actor::Squad | Actor::Enemy) && marker.is_some() {
        Stance::bind(
            &mut commands,
            entity,
            dress.map(|d| d.identity),
            marker
                .filter(|_| look.0 == Actor::Enemy)
                .map(|m| (m.0, sim.as_ref().and_then(|s| s.battle()?.crew()))),
            &children,
            &names,
        );
    }
    if let (Some(dress), Some(agent)) = (dress, marker) {
        let mut mount = |socket: &str, models| {
            if let Some(part) = children
                .iter_descendants(entity)
                .find(|&child| names.get(child).is_ok_and(|label| label.as_str() == socket))
            {
                commands.entity(part).insert(KitMount(models));
            }
        };
        mount("helmet_socket", helmet_parts(dress.helmet));
        mount("backpack", pack(dress.armour, dress.pack));
        let UnitId(id) = agent.0;
        if let Some(number) = id
            .checked_sub(1)
            .and_then(|i| SERVICE_NUMBERS.get(usize::from(i)..=usize::from(i)))
        {
            mount("vest", number);
        }
        for part in children.iter_descendants(entity) {
            if names
                .get(part)
                .is_ok_and(|name| omit(dress.armour, name.as_str()))
            {
                commands.entity(part).insert(Visibility::Hidden);
            }
        }
    }
    let held = |name: &str| {
        children
            .iter_descendants(entity)
            .find(|&child| names.get(child).is_ok_and(|n| n.as_str() == name))
    };
    if let (Some(dress), Some(marker)) = (dress, marker) {
        if let Some((_, bones)) = crate::models::motion::rig(entity, &children, &names) {
            let bone = |label: &str| {
                bones
                    .iter()
                    .find(|&id| names.get(id).is_ok_and(|n| n.as_str() == label))
            };
            field_kit::suit(&mut commands, &assets.parts, marker.0, bone, dress);
        }
        if armed && let Some(socket) = held("carbine_socket") {
            field_kit::held(&mut commands, &assets, socket, marker.0, dress);
        }
    }
    if pistol && let Some(marker) = marker {
        let gun = sim
            .as_ref()
            .and_then(|sim| sim.battle()?.unit(marker.0)?.weapon());
        let model = if gun == Some(sim::ranged::MARKSMAN_RIFLE) {
            &LONG_GUN
        } else {
            &PISTOL
        };
        // A Window lets the gun hang from a stiff arm. It has no elbow to raise.
        let hand = held("forearm_R")
            .map(|hand| (hand, PISTOL_GRIP))
            .or_else(|| held("window_arm_right").map(|arm| (arm, DANGLING_GRIP)));
        if let Some((hand, grip)) = hand {
            model.spawn(
                &mut commands,
                &assets,
                hand,
                (GunVisual(marker.0, model.muzzle), grip),
            );
        }
    }
    if holstered && let Some(belt) = held("pelvis") {
        PISTOL.spawn(&mut commands, &assets, belt, HOLSTER);
    }
}

fn sync_kits(
    mut commands: Commands,
    assets: Option<Res<UnitAssets>>,
    worlds: Option<Res<Assets<WorldAsset>>>,
    mounts: Query<(Entity, &KitMount)>,
) {
    let (Some(assets), Some(worlds)) = (assets, worlds) else {
        return;
    };
    for (socket, &KitMount(parts)) in &mounts {
        let parts: Vec<_> = parts.iter().map(|&p| (p, assets.kits[p].id())).collect();
        if parts.iter().all(|&(_, model)| worlds.contains(model)) {
            commands.queue(move |world: &mut World| mount_kit_part(world, socket, parts));
        }
    }
}

/// A resident with a pistol on the hip. Anyone can see it (ADR 0021).
#[derive(Component)]
struct Holstered;

/// A held gun and its muzzle in the gun's own space. Shots leave from there.
#[derive(Component)]
struct GunVisual(UnitId, Vec3);

fn free_hands(
    sim: Res<BattleSim>,
    playback: Res<CombatPlayback>,
    mut props: Query<(&GunVisual, Has<field_kit::Sidearm>, &mut Visibility)>,
) {
    let Some(battle) = sim.battle() else { return };
    for (prop, small, mut visible) in &mut props {
        let drawn = playback
            .shot()
            .is_some_and(|(id, shot, _)| id == prop.0 && shot.sidearm);
        let hidden = small != drawn
            || field_kit::tool_visible(&playback, prop.0)
            || battle.carrying(prop.0)
            || battle.unit(prop.0).is_some_and(|u| u.carrier().is_some())
            || playback
                .gesture(prop.0)
                .is_some_and(|(g, _)| g.task != hands::Task::Reload);
        visible.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

use field_kit::Profile;

/// Shared tapered profiles in the existing hand socket.
struct GunModel {
    parts: &'static [(Profile, Vec3, Vec3)],
    muzzle: Vec3,
}

impl GunModel {
    fn spawn(
        &self,
        commands: &mut Commands,
        assets: &UnitAssets,
        parent: Entity,
        root: impl Bundle,
    ) {
        let grip = commands
            .spawn((ChildOf(parent), root, Visibility::Inherited))
            .id();
        for &(shape, size, at) in self.parts {
            commands.spawn((
                ChildOf(grip),
                Mesh3d(assets.parts.mesh(shape).clone()),
                MeshMaterial3d(assets.pistol.clone()),
                Transform::from_translation(at).with_scale(size),
            ));
        }
    }
}

/// A slide and a grip, small enough to read as a sidearm next to the carbine.
const PISTOL: GunModel = GunModel {
    parts: &[
        (
            Profile::Stream,
            Vec3::new(0.026, 0.032, 0.125),
            Vec3::new(0., 0.022, 0.045),
        ),
        (
            Profile::Case,
            Vec3::new(0.022, 0.066, 0.034),
            Vec3::new(0., -0.022, 0.),
        ),
    ],
    muzzle: Vec3::new(0., 0.022, 0.11),
};
/// A stock, a long barrel and a scope, to stand out from a pistol across the street.
const LONG_GUN: GunModel = GunModel {
    parts: &[
        (
            Profile::Stream,
            Vec3::new(0.026, 0.042, 0.21),
            Vec3::new(0., 0.022, 0.03),
        ),
        (
            Profile::Stream,
            Vec3::new(0.014, 0.014, 0.26),
            Vec3::new(0., 0.030, 0.25),
        ),
        (
            Profile::Crest,
            Vec3::new(0.022, 0.060, 0.10),
            Vec3::new(0., 0.004, -0.11),
        ),
        (
            Profile::Case,
            Vec3::new(0.022, 0.066, 0.034),
            Vec3::new(0., -0.022, 0.),
        ),
        (
            Profile::Stream,
            Vec3::new(0.020, 0.020, 0.09),
            Vec3::new(0., 0.046, 0.04),
        ),
    ],
    muzzle: Vec3::new(0., 0.030, 0.38),
};
/// Barrel down, on the front of the right hip where the jacket does not hide it.
const HOLSTER: Transform = Transform {
    translation: Vec3::new(0.052, 0.045, 0.058),
    rotation: Quat::from_xyzw(
        std::f32::consts::FRAC_1_SQRT_2,
        0.,
        0.,
        std::f32::consts::FRAC_1_SQRT_2,
    ),
    scale: Vec3::ONE,
};
/// In the right palm of a Window, barrel to the floor.
const DANGLING_GRIP: Transform = Transform {
    translation: Vec3::new(0.105, -0.085, 0.040),
    ..HOLSTER
};
/// In the palm at the end of the right forearm bone, with the barrel along the forearm and
/// upright once the arm is raised.
const PISTOL_GRIP: Transform = Transform {
    translation: Vec3::new(0., 0.155, 0.),
    rotation: Quat::from_xyzw(-0.6722, 0.2165, 0.2147, 0.6733),
    scale: Vec3::ONE,
};

fn impact_point(storey: crate::view::Storey, at: GridPos, end: ShotEnd) -> Vec3 {
    let mut target = storey.centre(at);
    target.y += match end {
        ShotEnd::Cover(PartKind::Rubble) => -0.29,
        ShotEnd::Cover(PartKind::Prop) => -0.10,
        ShotEnd::Unit(UnitKind::Silt) | ShotEnd::Miss(UnitKind::Silt) => -0.26,
        _ => 0.14,
    };
    target
}

fn draw_shot(
    sim: Res<BattleSim>,
    playback: Res<CombatPlayback>,
    view: Option<Res<View>>,
    guns: Query<(&GunVisual, &GlobalTransform, &InheritedVisibility)>,
    mut origin: Local<Option<Vec3>>,
    cameras: Query<&Transform, With<Camera3d>>,
    mut paint: ResMut<Paint>,
) {
    let Some((shooter, shot, elapsed)) = playback.shot() else {
        *origin = None;
        return;
    };
    let t = elapsed - FIRE_SECONDS;
    if t < 0. {
        *origin = None;
        return;
    }
    if view.as_deref().is_some_and(|view| !view.0.shows(shot.to.z)) {
        return;
    }
    let Some(face) = cameras.iter().next().map(Face::of) else {
        return;
    };
    let Some((held, gun, _)) = guns
        .iter()
        .find(|(gun, _, visible)| gun.0 == shooter && visible.get())
    else {
        return;
    };
    let muzzle = gun.transform_point(held.1);
    let start = *origin.get_or_insert(muzzle);
    let mut target = impact_point(sim.storey(), shot.to, shot.end);
    if matches!(shot.end, ShotEnd::Miss(_)) {
        let side = Vec3::Y.cross(target - start).normalize_or_zero();
        target += side * 0.34;
    }
    let amber = Color::srgb(1., 0.73, 0.31);
    let core = Color::srgb(1., 0.95, 0.8);
    if t < 0.045 {
        let size = 1. - t / 0.05;
        paint
            .marks
            .dot(face, muzzle, 0.15 * size, amber.with_alpha(0.35));
        paint.marks.dot(face, muzzle, 0.075 * size, core);
    }
    if t < SHOT_FLIGHT {
        let head = start.lerp(target, t / SHOT_FLIGHT);
        let tail = head - (target - start).normalize_or_zero() * head.distance(start).min(0.55);
        paint.marks.bar(tail, head, 0.055, amber.with_alpha(0.4));
        paint.marks.bar(tail.lerp(head, 0.35), head, 0.024, core);
    } else if !matches!(shot.end, ShotEnd::Miss(_)) && t < SHOT_FLIGHT + 0.10 {
        let size = 1. - (t - SHOT_FLIGHT) / 0.10;
        paint
            .marks
            .dot(face, target, 0.2 * size, amber.with_alpha(0.4));
        paint.marks.dot(face, target, 0.1 * size, core);
    }
}

/// The group an enemy belongs to, once the squad can see them. A creature on the same side
/// has none, so an unseen enemy must not show that it lacks one.
fn known_crew(
    battle: &Battle,
    grid: &TileGrid,
    unit: &sim::battle::Unit,
) -> Option<sim::crews::Crew> {
    let hired = unit.side() == Side::Enemy && !unit.kind().is_horror();
    let mut squad = battle
        .units()
        .filter(|u| u.side() == Side::Squad && u.down().is_none());
    battle
        .crew()
        .filter(|_| hired && squad.any(|agent| agent.sees_unit(grid, unit)))
}

fn unit_actor(unit: &sim::battle::Unit) -> Actor {
    match (unit.kind(), unit.side()) {
        (UnitKind::Stoker(_), _) => Actor::Stoker,
        (UnitKind::Bulwark, _) => Actor::Bulwark,
        (UnitKind::Vatborn, _) => Actor::Vatborn,
        (UnitKind::Borer, _) => Actor::Borer,
        (UnitKind::Husk(HuskState::Living), _) => Actor::Husk,
        (UnitKind::Husk(HuskState::Shell), _) => Actor::HuskShell,
        (UnitKind::Murmuration, _) => Actor::Murmuration,
        (UnitKind::Silt, _) => Actor::Silt,
        (UnitKind::Window, _) => Actor::Window,
        (UnitKind::Standard, Side::Squad) => Actor::Squad,
        (UnitKind::Standard, Side::Enemy) => Actor::Enemy,
        (UnitKind::Standard, Side::Faction(_)) => Actor::Staff,
    }
}

/// The heading from a flock to an agent on the next tile. It has no front of its own.
fn prey(battle: &Battle, flock: &sim::battle::Unit) -> Option<f32> {
    let at = flock.pos();
    battle
        .units()
        .filter(|u| u.side() == Side::Squad && u.down().is_none() && u.pos().z == at.z)
        .find(|u| sim::ranged::distance(u.pos(), at) == 1)
        .map(|u| {
            let ahead = |to: u16, from: u16| f32::from(to) - f32::from(from);
            ahead(u.pos().x, at.x).atan2(ahead(u.pos().y, at.y))
        })
}

/// Draw the unit's silhouette, accent, facing and posture from its current battle state.
fn dress_markers(
    mut commands: Commands,
    mut sim: ResMut<BattleSim>,
    assets: Option<Res<UnitAssets>>,
    rig: Option<Res<crate::camera::CameraRig>>,
    time: Res<Time>,
    (playback, aim, paused): (
        Res<CombatPlayback>,
        Res<ShotHover>,
        Option<Res<BattlePaused>>,
    ),
    mut markers: Query<MarkerParts>,
) {
    let mut knockdowns = std::mem::take(&mut sim.pending.knockdowns);
    let Some(battle) = sim.battle() else { return };
    let active = battle.active();
    // Headless test apps load no camera, so fall back to the default rig's view.
    let rig = rig.map_or_else(crate::camera::CameraRig::default, |r| *r);
    for (entity, marker, current, transform, walk, mut fall, stance) in &mut markers {
        let Some(unit) = battle.unit(marker.0) else {
            knockdowns.remove(&marker.0);
            let settled = !playback.holds_target(marker.0);
            let body = battle.body(marker.0);
            if let (Some(body), Some(assets)) = (body, &assets)
                && (settled || current.is_none())
            {
                let look = ActorLook(unit_actor(body), Accent::Normal);
                let look = match body.side() {
                    Side::Faction(f) => ActorLook(look.0, Accent::Uniform(f)),
                    _ => look,
                };
                assets.dress(&mut commands.entity(entity), current, look);
            }
            let lying = (settled && body.is_some()).then_some(crate::models::fall::DEFEAT_SECONDS);
            if let Some(mut transform) = transform
                && let Some(elapsed) = playback.defeat_time(marker.0).or(lying)
            {
                let heading = fall.heading(transform.rotation);
                if let Some(mut stance) = stance {
                    stance.work(None, None);
                }
                fall.collapse(elapsed);
                let offset = playback
                    .flight(marker.0, sim.storey())
                    .map_or(Vec3::ZERO, |p| p.0);
                let pose = fall.transform(walk.translation() + offset, heading);
                *transform = sim
                    .start()
                    .battle()
                    .and_then(|b| b.unit(marker.0))
                    .or(body)
                    .map_or(pose, |unit| creatures::body(pose, unit));
            }
            continue;
        };
        let look = marker_look(
            unit.side(),
            Some(marker.0) == active && battle.outcome().is_none(),
            battle.has_status(marker.0, Status::Burning),
            unit.down().is_some()
                || battle.has_status(marker.0, Status::KnockedDown)
                || battle.has_status(marker.0, Status::Prone),
        );
        let accent = match look.tint {
            Tint::Squad | Tint::Enemy => Accent::Normal,
            Tint::Uniform(f) => Accent::Uniform(f),
            Tint::Active => Accent::Active,
            Tint::Burning => Accent::Burning,
        };
        if let Some(assets) = &assets {
            // The shell gets up once the shot that killed the Husk has landed.
            let actor = match unit_actor(unit) {
                Actor::HuskShell if current.is_some() && playback.holds_target(marker.0) => {
                    Actor::Husk
                }
                actor => actor,
            };
            assets.dress(
                &mut commands.entity(entity),
                current,
                ActorLook(actor, accent),
            );
        }
        if let Some(mut t) = transform {
            let current_yaw = fall.heading(t.rotation);
            let yaw = unit.facing().step().map_or_else(
                || {
                    // An all-round Stoker keeps its last heading so orbiting
                    // the board doesn't drag the planted feet across tile edges.
                    if matches!(unit.kind(), UnitKind::Stoker(_)) {
                        current_yaw
                    } else if unit.flies() {
                        prey(battle, unit).unwrap_or(current_yaw)
                    } else {
                        rig.face_camera_yaw()
                    }
                },
                |(x, z)| (x as f32).atan2(z as f32),
            );
            let aiming = aim
                .overlay
                .aim
                .filter(|(id, _)| *id == marker.0 && paused.is_none());
            let yaw = aiming.map_or(yaw, |(_, at)| {
                let d = sim.storey().centre(at) - sim.storey().centre(unit.pos());
                if d.x == 0. && d.z == 0. {
                    yaw
                } else {
                    d.x.atan2(d.z)
                }
            });
            let gesture = playback
                .gesture(marker.0)
                .filter(|_| walk.segment().is_none() && !fall.is_occupied());
            let yaw = gesture.map_or(yaw, |(g, _)| {
                let offset = sim.storey().centre(g.at) - sim.storey().centre(unit.pos());
                if offset.x == 0. && offset.z == 0. {
                    yaw
                } else {
                    offset.x.atan2(offset.z)
                }
            });
            let yaw = playback
                .shot()
                .filter(|(shooter, shot, _)| *shooter == marker.0 && shot.from == marker.1)
                .map_or(yaw, |(_, shot, _)| {
                    let direction = sim.storey().centre(shot.to) - sim.storey().centre(shot.from);
                    direction.x.atan2(direction.z)
                });
            if assets.is_some() {
                let arrived = (walk.segment().is_none() || fall.is_occupied())
                    && playback
                        .flight(marker.0, sim.storey())
                        .is_none_or(|(_, progress)| progress > 0.);
                let fell_this_frame = arrived && knockdowns.remove(&marker.0);
                fall.advance(time.delta_secs(), look.lying && arrived, fell_this_frame);
            }
            let target = walk.yaw().unwrap_or(yaw);
            let heading = if fall.is_occupied() {
                current_yaw
            } else if has_creature_rig(unit.kind()) {
                let speed = if unit.kind() == UnitKind::Bulwark {
                    6.5
                } else {
                    10.5
                };
                let delta = target - current_yaw;
                let limit = speed * time.delta_secs();
                current_yaw + delta.sin().atan2(delta.cos()).clamp(-limit, limit)
            } else {
                let turned = crate::camera::ease_rotation(
                    Quat::from_rotation_y(current_yaw),
                    Quat::from_rotation_y(target),
                    time.delta_secs(),
                ) * Vec3::Z;
                turned.x.atan2(turned.z)
            };
            if let Some(mut stance) = stance {
                let baseline = sim
                    .start()
                    .battle()
                    .and_then(|b| b.unit(marker.0))
                    .map_or(unit.hp(), |u| u.hp());
                stance.set_health(playback.displayed_hp(marker.0, unit.hp()), baseline);
                stance.follow(walk, current_yaw, target, heading, time.delta_secs());
                let resting = walk.segment().is_none() && !fall.is_occupied();
                let idle = resting && unit.side() == Side::Squad;
                // Someone with a gun uses cover. Nobody else on that side does.
                let brace = resting
                    && !unit.kneeling()
                    && (idle || unit.weapon().is_some())
                    && active != Some(marker.0)
                    && targeting::beside_cover(sim.state().grid(), unit.pos());
                stance.ready(idle && aiming.is_some(), brace, time.delta_secs());
                let hold = if fall.is_occupied() || !battle.carrying(marker.0) {
                    None
                } else if battle.agent_passenger(marker.0).is_some()
                    || battle
                        .crowd()
                        .passenger(marker.0)
                        .is_some_and(|c| c.down().is_some())
                {
                    Some(hands::Task::Shoulder)
                } else {
                    Some(hands::Task::Carry)
                };
                stance.work(gesture, hold);
                stance.kneel(resting && unit.kneeling(), time.delta_secs());
            }
            let offset = playback
                .flight(marker.0, sim.storey())
                .map_or(Vec3::ZERO, |p| p.0);
            let pose = creatures::body(fall.transform(walk.translation() + offset, heading), unit);
            if *t != pose {
                *t = pose;
            }
        }
    }
    if assets.is_some() {
        knockdowns.retain(|&unit| battle.unit(unit).is_some());
        sim.pending.knockdowns = knockdowns;
    }
}

/// Optional plain-text combat log.
#[derive(Component)]
pub struct CombatLogPanel;

/// Expanded log: L toggles between the last lines and the whole mission. Presentation only.
#[derive(Resource, Default)]
pub struct CombatLogExpanded(pub bool);

/// Shows the log panel's text: the recent lines, or every line when expanded.
pub fn combat_log_text(
    sim: Res<BattleSim>,
    keys: Keyboard,
    mut expanded: ResMut<CombatLogExpanded>,
    mut panel: Query<&mut Text, With<CombatLogPanel>>,
    input: Option<Res<hud::HudInput>>,
    mut generation: Local<u64>,
) {
    let pressed = input
        .as_deref()
        .map_or_else(|| hud::shortcut(&keys), |i| i.pressed);
    if *generation != sim.generation
        || matches!(pressed, Some(hud::Action::Close | hud::Action::Help))
    {
        expanded.0 = false;
        *generation = sim.generation;
    } else if pressed == Some(hud::Action::Log) {
        expanded.0 = !expanded.0;
    }
    if panel.is_empty() {
        return;
    }
    let log = sim.combat_log();
    let lines: Vec<String> = if expanded.0 {
        log.all().to_vec()
    } else {
        log.recent()
    };
    for mut text in &mut panel {
        *text = Text::new(lines.join("\n"));
    }
}

pub(crate) fn fixture_label(f: sim::grid::Fixture) -> &'static str {
    use sim::grid::Fixture::*;
    match f {
        Device(d) => terrain::label(d),
        Door => "Open shutter",
        Console { .. } => "Console · open east shutter",
        Lift => "Ride lift",
        Vent => "Purge steam into the lobby",
    }
}

fn unit_role(unit: &sim::battle::Unit) -> &'static str {
    match unit.side() {
        Side::Faction(_) if unit.kind() == UnitKind::Vatborn => "Vatborn on loan",
        Side::Squad if unit.auxiliary() => "Civic rescuer",
        Side::Squad => "Agent",
        Side::Enemy => "Enemy",
        Side::Faction(sim::sites::PAX) => "Pax officer",
        Side::Faction(sim::prototype_map::BIOTECH_HOUSE) => "Amarant security",
        Side::Faction(_) => "Responder",
    }
}

fn protection_hint(sim: &BattleSim, memory: &FogMemory, cell: GridPos) -> Option<String> {
    if !memory.visible.contains(&cell) {
        return None;
    }
    let b = sim.battle()?;
    let protection = b.protection()?;
    let c = b
        .crowd()
        .present()
        .iter()
        .find(|c| c.pos() == cell && c.role() == Role::Bystander);
    let faction = b.occupant(cell).and_then(|u| match u.side() {
        Side::Faction(f) => Some(f),
        _ => None,
    });
    let tier = protection.tier.name();
    let target = b.team().and_then(|t| t.pax_target(sim.state().grid(), b));
    if let Some(team) = b
        .team()
        .filter(|t| faction == Some(sim::sites::PAX) || c.is_some_and(|c| t.is_pax_officer(c.id())))
    {
        let job = if c.is_some_and(|c| c.movement() != Movement::Staying) {
            "leaving".to_owned()
        } else if let Some(id) = target.filter(|id| {
            b.crowd()
                .get(*id)
                .is_some_and(|p| memory.visible.contains(&p.pos()))
        }) {
            let why = if protection.covers(id) {
                "contract priority"
            } else {
                "general assistance"
            };
            format!("helping C{} · {why}", id.0)
        } else {
            team.status().to_owned()
        };
        return Some(format!("Pax {tier} · {job}"));
    }
    let c = c?;
    if matches!(c.affiliation(), Affiliation::Faction(_)) {
        return None;
    }
    let label = if protection.covers(c.id()) {
        tier
    } else {
        "Civic Minimum"
    };
    let help = if target == Some(c.id()) {
        " · Pax approaching"
    } else {
        ""
    };
    Some(format!("{label}{help}"))
}

/// An order given by a click on the map, waiting for a second one at the same revision.
type Asked = (Command, (u64, u64));

/// Hold back a click whose blast would hit civilians in sight until it is repeated. True
/// while the order waits.
fn spare_crowd(
    asked: &mut Option<Asked>,
    aim: &mut ShotHover,
    sim: &BattleSim,
    memory: &FogMemory,
    order: Command,
    click: bool,
) -> bool {
    let now = (order, (sim.generation(), sim.version()));
    let waiting = *asked == Some(now);
    if !click && !waiting {
        // Pointing at something else withdraws the question.
        *asked = None;
        return false;
    }
    let people = targeting::blast_crowd(sim, memory, order);
    if people == 0 || (click && waiting) {
        *asked = None;
        return false;
    }
    *asked = Some(now);
    aim.text
        .get_or_insert_default()
        .push_str(&targeting::ask(people));
    true
}

fn hud_detail(sim: &BattleSim, hovered: Option<hud::Action>) -> Option<String> {
    let report = mission_report(sim.state(), sim.context());
    match hovered? {
        hud::Action::Scrutiny => {
            let next = sim::scrutiny::Band::next(report.scrutiny).map_or_else(
                || "high band".to_owned(),
                |(band, more)| format!("{more} more to {band:?}"),
            );
            Some(format!(
                "Scrutiny {} · {:?} · low to {} · medium to {} · {next}",
                report.scrutiny,
                report.scrutiny_band,
                sim::scrutiny::LOW_MAX,
                sim::scrutiny::MEDIUM_MAX
            ))
        }
        hud::Action::Press => {
            let (_, _, _, press) = civic_status(sim.state(), sim.context());
            Some(format!(
                "{press} · press arrives at scrutiny {}",
                sim::scrutiny::PRESS_ARRIVES
            ))
        }
        _ => None,
    }
}

/// Left click: pick the cell under the cursor on the viewed level (or the first level
/// below it with something there) and send the command that click means. The cell
/// maths is `pick_cell`, and `command_for_click` decides the command; both are tested
/// headless.
fn mouse_click(
    (buttons, keys, input, mut menu): (
        Res<ButtonInput<MouseButton>>,
        Keyboard,
        Res<hud::HudInput>,
        ResMut<Menu>,
    ),
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    (view, memory, cut): (
        Option<Res<View>>,
        Res<FogMemory>,
        Res<crate::cutaway::Cutaway>,
    ),
    (playback, names, city): (
        Res<CombatPlayback>,
        Res<FactionNames>,
        Option<Res<crate::city::CityLayer>>,
    ),
    (mut aim, mut cache, mut asked, mut armed): (
        ResMut<ShotHover>,
        Local<targeting::WalkCache>,
        Local<Option<Asked>>,
        ResMut<orders::Armed>,
    ),
    mut sim: ResMut<BattleSim>,
) {
    if hover_hud(
        &sim, &playback, &memory, &names, &input, &mut menu, &mut aim,
    ) {
        return;
    }
    if input.blocked
        || sim.shot_in_progress(Some(&playback))
        || sim.waiting_for_impact(Some(&playback))
    {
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
    let force_shot = keys.held(Bind::Fire);
    let alt = keys.held(Bind::Sight);
    let grid = sim.state().grid();
    let top = view.map_or(grid.dims().2.saturating_sub(1), |v| v.0.level());
    aim.revision = Some((sim.generation(), sim.version()));
    let picked = sim
        .battle()
        .and_then(|b| {
            b.units().find_map(|u| {
                let at = u.pos();
                if !has_creature_rig(u.kind())
                    || at.z > top
                    || !creatures::under_cursor(ray, sim.storey().centre(at), u)
                {
                    return None;
                }
                u.cells()
                    .find(|p| memory.visible.contains(p) && !cut.hides(*p))
            })
        })
        .or_else(|| pick_known(sim.storey(), ray, grid, top, |p| cut.selectable(&memory, p)));
    if let Some(unit) = squad_active(&sim)
        && let Some(actor) = sim.battle().and_then(|b| b.unit(unit))
    {
        let from = actor.pos();
        let context = buttons.just_pressed(CONTEXT);
        if context || force_shot || keys.held(Bind::Shove) {
            // An adjacent void has no mesh to pick. Intersect the agent's deck
            // before falling through to the visible tile on a lower level.
            let mut at = picked;
            let mut rail = None;
            let z = picked.map_or(from.z, |p| p.z.max(from.z)).min(top);
            if let Some(point) = ray.plane_intersection_point(
                Vec3::Y * sim.storey().floor(z),
                InfinitePlane3d::new(Vec3::Y),
            ) && point.x >= 0.
                && point.z >= 0.
            {
                let tile = GridPos {
                    x: point.x as u16,
                    y: point.z as u16,
                    z,
                };
                if grid.in_bounds(tile) && !cut.hides(tile) {
                    if z == from.z
                        && grid.get(tile).is_none()
                        && from.x.abs_diff(tile.x) <= 1
                        && from.y.abs_diff(tile.y) <= 1
                    {
                        at = Some(tile);
                    }
                    rail = terrain::edge(grid, tile, point.xz(), |p| {
                        memory.visible.contains(&p) && !cut.hides(p)
                    });
                }
            }
            if context {
                if rail.is_none()
                    && let Some(air) = at
                    && air.z == from.z
                    && grid.get(air).is_none()
                    && let Some(to) = grid.rail_to(from, air)
                {
                    rail = Some((from, to));
                }
                if let Some(cell) = rail.map(|r| r.0).or(at)
                    && let Some(c) = terrain::choices(
                        &sim,
                        &memory,
                        &names,
                        cell,
                        Some(cursor),
                        rail,
                        input.mode,
                    )
                {
                    menu.show(c, &sim, &memory, &names, &mut aim);
                } else {
                    aim.text = Some("Choose a visible tile".into());
                }
                return;
            }
            let click = buttons.just_pressed(SELECT);
            if keys.held(Bind::Shove) {
                if let Some(at) = at
                    && memory.visible.contains(&at)
                    && at.z == from.z
                    && in_melee_reach(grid, from, at)
                {
                    terrain::shortcut(
                        &mut sim,
                        &memory,
                        &mut aim,
                        Command::Shove { unit, at },
                        click,
                    );
                } else {
                    aim.text = Some("Choose a visible neighbour to shove".into());
                }
                return;
            }
            if force_shot && let Some((deck, to)) = rail {
                terrain::shortcut(
                    &mut sim,
                    &memory,
                    &mut aim,
                    Command::ShootRail { unit, deck, to },
                    click,
                );
                return;
            }
        }
    }
    let Some(cell) = picked else {
        if alt && let Some(me) = squad_active(&sim).and_then(|id| sim.battle()?.unit(id)) {
            cache.preview(&mut aim, &sim, &memory, me.pos(), true);
        }
        return;
    };
    if let Some(owner) = sim.state().grid().get(cell).and_then(|part| part.owner)
        && let Some(city) = city.as_ref()
    {
        aim.standing = Some(city.campaign.standing(owner));
    }
    if let Some(order) = armed_belt_click(
        &buttons, grid, cell, &memory, &mut asked, &mut aim, &mut armed, &sim,
    ) {
        if let Some(order) = order {
            sim.send(order);
            armed.0 = None;
        }
        return;
    }
    if force_shot
        && let Some(battle) = sim.battle()
        && let Some(order) = crate::battle_input::force_command(grid, battle, cell)
    {
        let click = buttons.just_pressed(SELECT);
        aim.prompts.clear();
        aim.text = Some(match order {
            Command::SubdueCivilian { .. } => {
                "Civilian: deliberate harm, +2 scrutiny · choose again to go ahead".into()
            }
            _ => "Kills (deliberate)".into(),
        });
        if let Err(error) = battle.check(grid, order) {
            aim.text = Some(explain(StepError::Battle(error)).to_owned());
            return;
        }
        if matches!(order, Command::SubdueCivilian { .. }) {
            let now = (order, (sim.generation(), sim.version()));
            let waiting = *asked == Some(now);
            if click && waiting {
                *asked = None;
                sim.send(order);
            } else if click {
                *asked = Some(now);
            } else if !waiting {
                *asked = None;
            }
            return;
        }
        if click {
            sim.send(order);
        }
        return;
    }
    // Selecting a visible enemy is always a preview, even at melee range.
    if buttons.just_pressed(SELECT)
        && memory.visible.contains(&cell)
        && sim.battle().is_some_and(|b| {
            b.units()
                .any(|u| u.occupies(cell) && u.side() == Side::Enemy)
        })
        && let Some(c) =
            terrain::choices(&sim, &memory, &names, cell, Some(cursor), None, input.mode)
    {
        menu.show(c, &sim, &memory, &names, &mut aim);
        return;
    }
    if memory.visible.contains(&cell) {
        aim.text = crate::city::fittings::traces::inspect(&sim, cell).map(str::to_owned);
    }
    if memory.visible.contains(&cell)
        && let Some(fixture) = grid.fixture(cell)
        && let Some(unit) = squad_active(&sim)
    {
        let command = Command::Interact { unit, at: cell };
        let action = fixture_label(fixture);
        let prompt = match sim.battle().map(|b| b.check(grid, command)) {
            _ if grid.sealed(cell) => Some("Sealed"),
            Some(Err(BattleError::OutOfRange)) => Some("Move alongside"),
            Some(Err(BattleError::Occupied | BattleError::Unavailable))
                if inspection::hidden_link(grid, &memory, cell) =>
            {
                None
            }
            // A lift preview must not reveal an unseen occupant upstairs.
            Some(Err(BattleError::Occupied)) if fixture == sim::grid::Fixture::Lift => None,
            Some(Err(e)) => Some(explain(StepError::Battle(e))),
            _ => None,
        };
        aim.text = Some(match fixture {
            sim::grid::Fixture::Device(sim::grid::Device::Barrel | sim::grid::Device::Cart) => {
                aim.prompts
                    .push((Prompt::Action(Bind::Shove), "Shove".into()));
                action.to_owned()
            }
            sim::grid::Fixture::Device(sim::grid::Device::Locked) => action.to_owned(),
            _ => {
                let hint = if let Some(reason) = prompt {
                    format!("{action}  /  {reason}")
                } else {
                    let cost = sim.battle().unwrap().interaction_cost(unit, fixture);
                    aim.prompts.push((
                        Prompt::Action(Bind::Use),
                        format!("Use · {}", terrain::ap(cost)),
                    ));
                    action.to_owned()
                };
                match aim.text.as_deref() {
                    Some(trace) if sim.is_orchard() => format!("{hint}\n{trace}"),
                    _ => hint,
                }
            }
        });
        if !force_shot && !alt {
            inspection::fixture(grid, &memory, cell, &mut aim);
        } else {
            aim.prompts.clear();
        }
        if keys.pressed(Bind::Use) {
            sim.send(command);
            return;
        }
    }
    if let Some(battle) = sim.battle()
        && let Some(agent) = battle.active().and_then(|unit| battle.unit(unit))
        && (force_shot || !in_melee_reach(grid, agent.pos(), cell))
        && let Some(Command::Shoot { target, .. }) = shot_for_cell(grid, battle, cell)
        && let Some(victim) = battle.unit(target)
    {
        aim.prompts.clear();
        targeting::target(&mut aim, &sim, &memory, &names, agent, victim);
        return;
    }
    if force_shot
        && memory.visible.contains(&cell)
        && let Some(battle) = sim.battle()
        && let Some(agent) = squad_active(&sim).and_then(|id| battle.unit(id))
        && grid.targetable(cell)
    {
        let order = Command::TerrainShot {
            unit: agent.id(),
            at: cell,
        };
        let click = buttons.just_pressed(SELECT);
        if targeting::part(&mut aim, &sim, &memory, &names, agent, cell)
            && !spare_crowd(&mut asked, &mut aim, &sim, &memory, order, click)
            && click
        {
            sim.send(order);
        }
        return;
    }
    if !force_shot
        && let Some(battle) = sim.battle()
        && let Some(agent) = battle.active().and_then(|id| battle.unit(id))
        && in_melee_reach(grid, agent.pos(), cell)
        && let Some(command @ Command::Attack { target, .. }) =
            command_for_click(grid, battle, cell)
        && let Some(victim) = battle.unit(target)
    {
        let (_, cell) = agent.contact(grid, victim).unwrap_or((agent.pos(), cell));
        let chance = victim.melee_chance(agent.pos(), cell);
        let style = if victim.is_shell() {
            SHELL_NOTE
        } else if victim.plated_from(agent.pos()) {
            "Front plate · 0 damage"
        } else if chance == sim::battle::BASE_HIT_CHANCE {
            "Melee"
        } else {
            "Flank"
        };
        aim.prompts.clear();
        aim.text = Some(match battle.check(grid, command) {
            Ok(()) => format!("{style} · {chance}% hit · {} AP", sim::battle::ATTACK_AP),
            Err(error) => explain(StepError::Battle(error)).to_string(),
        });
    }
    if !force_shot
        && let Some(b) = sim.battle()
        && let Some(patient) = b
            .units()
            .find(|u| u.side() == Side::Squad && u.pos() == cell && u.down().is_some())
        && let Some(agent) = squad_active(&sim)
    {
        use sim::soldiers::{Down, STABILISE_AP};
        let save = Command::Stabilise {
            unit: agent,
            target: patient.id(),
        };
        aim.prompts.clear();
        aim.text = match b.care_deadline(grid, patient.id()) {
            Some(Down::Unconscious(_)) if b.threatened_by_fire(grid, patient.id()) => {
                Some("Stable · the fire will restart the bleeding".into())
            }
            Some(Down::Unconscious(n)) => Some(format!("Stable · wakes in {n} turns")),
            Some(Down::Restrained) => Some("Restrained".into()),
            Some(Down::Bleeding(n)) => Some(match b.check(grid, save) {
                Ok(()) if b.medic_revives(agent, patient.id()) => {
                    aim.knacks.push(sim::soldiers::Knack::Medic);
                    aim.prompts.push((
                        Prompt::Click,
                        format!(
                            "Revive at {} HP · {STABILISE_AP} AP",
                            sim::soldiers::WAKE_HP
                        ),
                    ));
                    format!("Medic · {n} turns left")
                }
                Ok(()) => {
                    aim.prompts
                        .push((Prompt::Click, format!("Stabilise · {STABILISE_AP} AP")));
                    format!("Bleeding · {n} turns left")
                }
                Err(BattleError::NotAdjacent) => {
                    format!("Move alongside to stabilise · {n} turns left")
                }
                Err(e) => explain(StepError::Battle(e)).to_owned(),
            }),
            None => None,
        };
    }
    if !force_shot
        && let Some(b) = sim.battle()
        && let Some(order @ Command::AttackPart { .. }) = command_for_click(grid, b, cell)
        && b.check(grid, order).is_ok()
        && spare_crowd(
            &mut asked,
            &mut aim,
            &sim,
            &memory,
            order,
            buttons.just_pressed(SELECT),
        )
    {
        return;
    }
    if !force_shot && buttons.just_pressed(SELECT) {
        click_cell(&mut sim, cell);
        return;
    }
    if !force_shot && (aim.text.is_none() || alt) {
        cache.preview(&mut aim, &sim, &memory, cell, alt);
    }
    if !force_shot && !alt {
        inspection::describe(&sim, &memory, &names, cell, &mut aim);
        if let Some(battle) = sim.battle()
            && let Some(agent) = squad_active(&sim).and_then(|id| battle.unit(id))
        {
            if let Some(line) = orders::pickup_line(battle, agent.pos(), cell) {
                let hint = aim.text.get_or_insert_default();
                if !hint.is_empty() {
                    hint.push('\n');
                }
                hint.push_str(&line);
            }
            if let Some(line) = orders::evacuate_line(&sim, cell)
                && matches!(
                    command_for_click(sim.state().grid(), battle, cell),
                    Some(Command::Evacuate { .. })
                )
            {
                let hint = aim.text.get_or_insert_default();
                if !hint.is_empty() {
                    hint.push('\n');
                }
                hint.push_str(&line);
            }
        }
    }
}

fn hover_hud(
    sim: &BattleSim,
    playback: &CombatPlayback,
    memory: &FogMemory,
    names: &FactionNames,
    input: &hud::HudInput,
    menu: &mut Menu,
    aim: &mut ShotHover,
) -> bool {
    *aim = ShotHover {
        mode: input.mode,
        ..default()
    };
    if let Some(line) = hud_detail(sim, input.hovered) {
        aim.text = Some(line);
    }
    if input.pressed == Some(hud::Action::Target)
        && !sim.shot_in_progress(Some(playback))
        && !sim.waiting_for_impact(Some(playback))
    {
        if sim.battle().is_some_and(|b| {
            b.active()
                .and_then(|id| b.unit(id))
                .is_some_and(|u| !free_to_shoot(b, u))
        }) {
            aim.text = Some(explain(StepError::Battle(BattleError::HandsFull)).into());
        } else if !menu.cycle(sim, memory, names, aim) {
            aim.text = Some("No visible enemies".into());
        }
        return true;
    }
    if input.hovered == Some(hud::Action::Kneel)
        && let Some(unit) = squad_active(sim)
        && let Some(actor) = sim.battle().and_then(|b| b.unit(unit))
    {
        aim.revision = Some((sim.generation(), sim.version()));
        if actor.has_knack(sim::soldiers::Knack::Steady) {
            aim.knacks.push(sim::soldiers::Knack::Steady);
        }
        aim.text = Some(posture_hint(actor));
        return true;
    }
    if let Some(action @ (hud::Action::Watch | hud::Action::Target)) = input.hovered
        && let Some(unit) = squad_active(sim)
        && let Some(battle) = sim.battle()
        && let Some(actor) = battle.unit(unit)
        && let Some(weapon) = actor.weapon()
    {
        aim.revision = Some((sim.generation(), sim.version()));
        aim.overlay.inspect = true;
        let proficiency = actor.soldier().map(|s| s.proficiency).unwrap_or_default();
        if action == hud::Action::Target {
            if actor.quickdraw_ready() {
                aim.knacks.push(sim::soldiers::Knack::Quickdraw);
            }
            aim.prompts = targeting::mode_hint(actor);
            return true;
        }
        aim.overlay.watch = true;
        aim.text = Some(
            if battle.ap_units(unit) >= sim::ranged::ShotMode::Standard.ap_units(weapon) {
                let steps = if actor.has_knack(sim::soldiers::Knack::Sentinel) {
                    aim.knacks.push(sim::soldiers::Knack::Sentinel);
                    "Sentinel · first two enemy steps in sight and range"
                } else {
                    "First enemy step in sight and range"
                };
                format!(
                    "Guard · {} AP · ends turn\n{steps}\nReaction −{} · Guard +{}\nExpires at your next turn",
                    weapon.ap,
                    sim::ranged::REACTION_PENALTY,
                    proficiency.guard
                )
            } else {
                format!("Guard · needs {} AP", weapon.ap)
            },
        );
        return true;
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn armed_belt_click(
    buttons: &ButtonInput<MouseButton>,
    grid: &TileGrid,
    cell: GridPos,
    memory: &FogMemory,
    asked: &mut Option<Asked>,
    aim: &mut ShotHover,
    armed: &mut orders::Armed,
    sim: &BattleSim,
) -> Option<Option<Command>> {
    if buttons.just_pressed(CONTEXT) && armed.0.is_some() {
        armed.0 = None;
        aim.text = Some("Belt item put away".into());
        return Some(None);
    }
    if let Some(item) = armed.0
        && let Some(battle) = sim.battle()
        && let Some(unit) = squad_active(sim)
        && let Some(order) = orders::belt_order(battle, grid, unit, item, cell)
    {
        aim.text = Some(format!(
            "{} · click the target",
            crate::symbols::belt_name(item)
        ));
        if let Command::Toss { at, item, .. } = order {
            let mut text = aim.text.take().unwrap_or_default();
            targeting::toss(&mut aim.overlay, sim, memory, unit, at, item, &mut text);
            aim.text = Some(text);
        } else if let Command::Throw { at, .. } = order {
            let mut text = aim.text.take().unwrap_or_default();
            targeting::steam(&mut aim.overlay, sim, memory, at, &mut text);
            aim.text = Some(text);
        } else if let Command::PlaceCharge { at, .. }
        | Command::PlaceHomeCharge { at, .. }
        | Command::PlaceShaped { at, .. } = order
        {
            let mut text = aim.text.take().unwrap_or_default();
            let blast = battle
                .unit(unit)
                .and_then(|actor| targeting::charge_blast(actor, order));
            targeting::charge(&mut aim.overlay, sim, memory, at, blast, &mut text);
            aim.text = Some(text);
        } else if let Command::Stun { .. } = order {
            if let Some(bearer) = battle.unit(unit) {
                let mut text = aim.text.take().unwrap_or_default();
                targeting::stun(&mut aim.overlay, sim, memory, bearer, &mut text);
                aim.text = Some(text);
            }
        } else if let Command::TurnKey { flow, .. } = order {
            if let Some(bearer) = battle.unit(unit) {
                let mut text = aim.text.take().unwrap_or_default();
                targeting::turn_key(&mut aim.overlay, sim, memory, bearer.pos(), flow, &mut text);
                aim.text = Some(text);
            }
        } else if let Command::PlaceKeystone { at, storey, .. } = order {
            let mut text = aim.text.take().unwrap_or_default();
            targeting::keystone(&mut aim.overlay, sim, memory, at, storey, &mut text);
            aim.text = Some(text);
        }
        let click = buttons.just_pressed(SELECT);
        if battle.check(grid, order).is_ok()
            && !spare_crowd(asked, aim, sim, memory, order, click)
            && click
        {
            return Some(Some(order));
        } else if let Err(error) = battle.check(grid, order) {
            aim.text = Some(explain(StepError::Battle(error)).to_owned());
        }
        return Some(None);
    }
    if let Some(item) = armed.0
        && let Some(battle) = sim.battle()
        && let Some(unit) = squad_active(sim)
        && let Some(line) = orders::belt_choice(battle, grid, unit, item, cell)
    {
        aim.text = Some(line.into());
        return Some(None);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::results::prototype_faction_names;
    use sim::battle::Unit;
    use sim::prototype_map::{WATER_MAIN_AT, prototype_map};
    use sim::ranged::{CARBINE, shot_preview};

    #[test]
    fn charter_swarm_stops_at_the_next_agent_and_keeps_both_turns() {
        let grid = sim::office::house(&[]);
        let at = |x| GridPos { x, y: 0, z: 2 };
        let b = Battle::new(vec![
            sim::silt::silt(UnitId(20), at(1), 8),
            sim::silt::silt(UnitId(21), at(3), 7),
            Unit::new(UnitId(1), Side::Squad, at(21), 10, 5),
        ]);
        let mut sim = BattleSim::new(SimState::mission(grid, 3, b, 0).with_charter(1, &[]));
        let mut pace = EnemyPace::new(Duration::from_millis(100));
        assert!(in_swarm(&sim));
        run_swarm(&mut sim, &mut pace);
        assert_eq!(sim.battle().unwrap().active(), Some(UnitId(1)));
        assert_eq!(sim.battle().unwrap().round_number(), 1);
        assert!(sim.log().len() >= 2);
    }

    #[test]
    fn a_shot_at_a_gas_tank_waits_for_a_second_click_only_when_civilians_are_seen() {
        use sim::civilians::{Affiliation, Civilian, CivilianId};
        use sim::grid::{Embedded, EmbeddedSystem, MapPart, Material, TileGridBuilder};
        let at = |x| GridPos { x, y: 1, z: 0 };
        let mut grid = TileGridBuilder::new(9, 3, 1);
        let part = MapPart {
            kind: PartKind::Prop,
            material: Material::Metal,
            owner: None,
            hp: 1,
            value: 0,
            embedded: Some(Embedded {
                system: EmbeddedSystem::GasTank,
                owner: None,
                value: 0,
            }),
        };
        for x in 0..9 {
            let floor = MapPart {
                kind: PartKind::Floor,
                embedded: None,
                hp: 10,
                ..part
            };
            grid.place(at(x), floor);
        }
        grid.place(at(5), part);
        let units = vec![
            Unit::new(UnitId(1), Side::Squad, at(1), 10, 10).with_weapon(CARBINE),
            Unit::new(UnitId(2), Side::Enemy, at(8), 10, 1),
        ];
        let crowd = vec![Civilian::new(CivilianId(1), at(6), Affiliation::Public)];
        let battle = Battle::with_civilians(units, crowd);
        let sim = BattleSim::new(SimState::mission(grid.build(), 0, battle, 0));
        let mut memory = FogMemory::default();
        memory.visible.extend((1..=5).map(at));
        let order = Command::TerrainShot {
            unit: UnitId(1),
            at: at(5),
        };
        let mut asked = None;
        let mut waits = |memory: &FogMemory, order, click| {
            let mut aim = ShotHover::default();
            let waits = spare_crowd(&mut asked, &mut aim, &sim, memory, order, click);
            assert_eq!(waits, aim.text.is_some_and(|t| t.contains("1 civilian in")));
            waits
        };
        assert!(
            !waits(&memory, order, true),
            "a hidden civilian stays hidden"
        );
        memory.visible.insert(at(6));
        assert!(!waits(&memory, order, false), "pointing asks nothing");
        assert!(waits(&memory, order, true));
        assert!(waits(&memory, order, false), "the question stays up");
        assert!(!waits(&memory, order, true), "the second click goes ahead");
        // Pointing elsewhere withdraws the question.
        assert!(waits(&memory, order, true));
        let elsewhere = Command::TerrainShot {
            unit: UnitId(1),
            at: at(4),
        };
        assert!(!waits(&memory, elsewhere, false));
        assert!(waits(&memory, order, true));
    }

    #[test]
    fn the_mission_panel_counts_harm() {
        use sim::battle::Unit;
        use sim::grid::TileGridBuilder;
        let grid = || {
            let mut grid = TileGridBuilder::new(6, 3, 1);
            for y in 0..3 {
                for x in 0..6 {
                    let part = sim::grid::MapPart {
                        kind: PartKind::Floor,
                        material: sim::grid::Material::Concrete,
                        owner: None,
                        value: 0,
                        hp: 5,
                        embedded: None,
                    };
                    grid.place(GridPos { x, y, z: 0 }, part);
                }
            }
            grid.build()
        };
        let agent = Unit::new(UnitId(1), Side::Squad, GridPos { x: 1, y: 1, z: 0 }, 10, 9);
        let person = Civilian::new(
            CivilianId(4),
            GridPos { x: 2, y: 1, z: 0 },
            Affiliation::Public,
        );
        let enemy = Unit::new(UnitId(9), Side::Enemy, GridPos { x: 5, y: 1, z: 0 }, 8, 1);
        let battle = Battle::with_civilians(vec![agent, enemy], vec![person]);
        let mut sim = BattleSim::new(SimState::mission(grid(), 1, battle, 0));
        let line = |sim: &BattleSim| {
            let report = mission_report(sim.state(), PROTOTYPE_CONTEXT);
            harm_line(sim.state(), &report)
        };
        assert_eq!(line(&sim), None);
        sim.send(Command::SubdueCivilian {
            unit: UnitId(1),
            civilian: CivilianId(4),
        });
        assert_eq!(sim.refusal(), None);
        let harm = line(&sim).unwrap();
        assert!(
            harm.contains("1 by our hand") && !harm.contains("dead"),
            "{harm}"
        );
    }

    #[test]
    fn an_enemy_charge_is_announced_even_out_of_sight() {
        use sim::battle::Unit;
        use sim::grid::{MapPart, Material, TileGridBuilder};
        let at = |x, y| GridPos { x, y, z: 0 };
        let mut map = TileGridBuilder::new(9, 7, 1);
        for (x, y) in (0..9).flat_map(|x| (0..7).map(move |y| (x, y))) {
            let kind = if x == 5 && (1..6).contains(&y) {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            let part = MapPart {
                kind,
                material: Material::Concrete,
                owner: Some(sim::grid::FactionId(1)),
                value: 10,
                hp: 8,
                embedded: None,
            };
            map.place(at(x, y), part);
        }
        let units = vec![
            Unit::new(UnitId(1), Side::Squad, at(4, 3), 10, 1),
            Unit::new(UnitId(8), Side::Enemy, at(6, 3), 8, 9),
            // Someone who can see the agent, and tells the first.
            Unit::with_facing(
                UnitId(9),
                Side::Enemy,
                at(4, 0),
                8,
                8,
                sim::fog::Facing::All,
            )
            .with_weapon(sim::ranged::PISTOL),
        ];
        let battle = Battle::new(units)
            .with_crew(sim::crews::Crew::OldGarrison)
            .with_charge();
        let mut sim = BattleSim::new(SimState::mission(map.build(), 1, battle, 0));
        assert!(!crate::battle_input::squad_sees(
            sim.state().grid(),
            sim.battle().unwrap(),
            at(6, 3)
        ));
        let turn = |sim: &mut BattleSim| {
            for order in sim::enemy_ai::plan_turn(sim.state().grid(), sim.battle().unwrap()) {
                sim.send(order);
                assert_eq!(sim.refusal(), None);
            }
        };
        turn(&mut sim);
        let b = sim.battle().unwrap();
        let line = charge_line(b, &b.charges()[0]);
        assert_eq!(line, "Enemy charge · get clear · goes off next round");
        let log =
            |sim: &BattleSim, text: &str| sim.combat_log().all().iter().any(|l| l.contains(text));
        assert!(log(&sim, "placed a charge"));
        turn(&mut sim);
        sim.send(Command::Move {
            unit: UnitId(1),
            to: at(3, 3),
        });
        sim.send(Command::EndTurn);
        assert!(sim.battle().unwrap().charges().is_empty());
        assert!(log(&sim, "Charge went off"));
        assert_eq!(
            sabotage_line(sim.state()).as_deref(),
            Some("Damage by the other side · not our bill")
        );
        assert!(sim.state().collateral().is_empty());
    }

    #[test]
    fn usher_hover_matches_the_order_and_preserves_civilian_status_and_fog() {
        use sim::soldiers::{Knacks, Lineup, Roster};
        let mut plan = crate::playtest::sections()
            .find(|(name, _)| *name == "market")
            .unwrap()
            .1;
        let mut agent = Roster::default().members()[0].soldier;
        agent.knacks = Knacks::checked([0, 0, 0, 6, 0, 0, 0]).unwrap();
        plan.lineup = Lineup::checked([Some(agent), None, None, None]);
        let start = plan.start();
        let unit = start.battle().unwrap().unit(UnitId(1)).unwrap().clone();
        let at = GridPos {
            y: unit.pos().y + 1,
            ..unit.pos()
        };
        let battle = Battle::with_civilians(
            vec![
                unit,
                Unit::new(
                    UnitId(10),
                    Side::Enemy,
                    GridPos { x: 20, y: 11, z: 0 },
                    8,
                    1,
                ),
            ],
            vec![
                Civilian::new(CivilianId(1), at, Affiliation::Public),
                Civilian::new(
                    CivilianId(2),
                    GridPos { y: at.y + 1, ..at },
                    Affiliation::Public,
                ),
            ],
        );
        let mut sim = BattleSim::new(SimState::mission(start.grid().clone(), 1, battle, 0));
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let names = prototype_faction_names();
        let before = sim.log().len();
        let mut aim = ShotHover::default();
        inspection::describe(&sim, &memory, &names, at, &mut aim);
        let text = aim.text.unwrap();
        assert!(text.contains("HP"), "{text}");
        assert_eq!(aim.knacks, [sim::soldiers::Knack::Usher]);
        assert_eq!(before, sim.log().len());
        memory.visible.remove(&at);
        let mut hidden = ShotHover::default();
        inspection::describe(&sim, &memory, &names, at, &mut hidden);
        assert!(hidden.text.is_none() && hidden.knacks.is_empty());
        click_cell(&mut sim, at);
        let count = sim
            .battle()
            .unwrap()
            .crowd()
            .present()
            .iter()
            .filter(|c| c.movement() == Movement::Evacuating)
            .count();
        assert!(
            count == 2
                && text.contains(&format!(
                    "Usher · order {count} to evacuate · {} AP",
                    sim::civilians::EVACUATE_AP
                )),
            "{text}"
        );
    }

    #[test]
    fn hover_shows_who_is_armed_and_their_group_but_never_who_pays_or_is_a_window() {
        use sim::civilians::Nature;
        let mut plan = crate::playtest::sections()
            .find(|(name, _)| *name == "patrol")
            .unwrap()
            .1;
        let names = prototype_faction_names();
        let hover = |sim: &BattleSim, at: GridPos| {
            let mut memory = FogMemory::default();
            memory.visible.insert(at);
            let mut aim = ShotHover::default();
            inspection::describe(sim, &memory, &names, at, &mut aim);
            // The patch follows the name, so it gives nothing else away.
            let text = aim.text.unwrap();
            let named = aim.crew.is_some_and(|crew| text.contains(crew.member()));
            assert_eq!(named, aim.crew.is_some());
            assert_eq!(named, text.contains("Old Garrison soldier"));
            text
        };
        let (mut person, mut window) = (false, false);
        for seed in 0..24 {
            plan.seed = seed;
            let sim = BattleSim::new(plan.start());
            let b = sim.battle().unwrap();
            let gunman = b
                .units()
                .find(|u| u.side() == Side::Enemy && u.weapon().is_some())
                .unwrap();
            let text = hover(&sim, gunman.pos());
            let turned = gunman.kind() == UnitKind::Window;
            assert!(
                text.contains("Greaves pistol") && text.contains("Greaves vest"),
                "{text}"
            );
            assert_eq!(text.contains("Aims badly"), turned, "{text}");
            assert_eq!(text.contains("Drilled"), !turned, "{text}");
            assert_eq!(text.contains("Old Garrison soldier"), !turned, "{text}");
            assert!(!text.contains("Pax") && !text.contains("Hired"), "{text}");
            for c in b.crowd().present() {
                let text = hover(&sim, c.pos());
                assert_eq!(text.contains("Carries a pistol"), c.weapon().is_some());
                assert!(!text.contains("Window"), "{text}");
                person |= c.weapon().is_some() && c.nature() == Nature::Human;
                window |= c.weapon().is_some() && c.nature() == Nature::Window;
            }
        }
        assert!(person && window);
    }

    #[test]
    fn a_hired_guard_who_has_had_enough_says_so_and_walks_out() {
        use sim::{crews::Crew, fog::Facing};
        let grid = sim::prototype_map::prototype_map();
        let exit = grid.exits().first().copied().unwrap();
        let beside = |p| sim::path::neighbours(&grid, p).into_iter();
        let squad = beside(exit).next().unwrap();
        let partner = beside(squad).find(|&p| p != exit).unwrap();
        let unit = |id, side, at, hp, initiative| {
            Unit::with_facing(UnitId(id), side, at, hp, initiative, Facing::West)
        };
        let battle = Battle::new(vec![
            unit(1, Side::Squad, squad, 10, 9),
            unit(11, Side::Enemy, exit, 10, 5),
            unit(12, Side::Enemy, partner, 1, 1),
        ])
        .with_crew(Crew::QuietHours);
        let mut sim = BattleSim::new(SimState::mission(grid, 3, battle, 0));
        let hover = |sim: &BattleSim| {
            let mut memory = FogMemory::default();
            memory.visible.insert(exit);
            let mut aim = ShotHover::default();
            inspection::describe(sim, &memory, &prototype_faction_names(), exit, &mut aim);
            aim.text.unwrap()
        };
        assert!(hover(&sim).contains("Holds their ground"));
        while sim.battle().unwrap().unit(UnitId(12)).is_some() {
            sim.send(Command::Attack {
                unit: UnitId(1),
                target: UnitId(12),
            });
            assert_eq!(sim.refusal(), None);
        }
        assert!(hover(&sim).contains("Walking out"));
        // Only someone who sees them go hears about it.
        let step = |a: u16, b: u16| (i32::from(b) - i32::from(a)).signum();
        let facing = Facing::from_step(step(squad.x, exit.x), step(squad.y, exit.y)).unwrap();
        sim.send(Command::Turn {
            unit: UnitId(1),
            facing,
        });
        assert_eq!(sim.refusal(), None);
        sim.pending.callouts.clear();
        sim.send(Command::EndTurn);
        assert_eq!(enemy_active(&sim), Some(UnitId(11)));
        for order in sim::enemy_ai::plan_turn(sim.state().grid(), sim.battle().unwrap()) {
            sim.send(order);
        }
        let b = sim.battle().unwrap();
        assert!(b.unit(UnitId(11)).is_none() && b.body(UnitId(11)).is_none());
        assert!(sim.pending.callouts.iter().any(|c| c.word == "Walked out"));
        let log = sim.combat_log.all().join("\n");
        assert!(
            log.contains("E11 walked out") && !log.contains("extracted"),
            "{log}"
        );
    }

    #[test]
    fn a_vatborn_on_loan_takes_its_own_turn_and_is_named_as_ours() {
        let (mut city, _) = sim::city::Campaign::prototype();
        let mut wards = city.districts().iter().map(|d| d.id);
        let ward = wards.find(|&d| city.incident(d).is_some()).unwrap();
        let mut plan = city.launch(ward).unwrap();
        plan.aid.vatborn = true;
        let mut sim = BattleSim::new(city.start_operation(plan));
        let lent = |sim: &BattleSim| {
            let b = sim.battle().unwrap();
            b.units().find(|u| b.is_lent(u.id())).unwrap().clone()
        };
        let unit = lent(&sim);
        let mut memory = FogMemory::default();
        memory.visible.insert(unit.pos());
        let mut aim = ShotHover::default();
        let names = prototype_faction_names();
        inspection::describe(&sim, &memory, &names, unit.pos(), &mut aim);
        assert!(aim.text.unwrap().contains("Vatborn on loan"));

        let mut pace = EnemyPace::new(Duration::from_millis(1));
        let mut turns = 0;
        for _ in 0..500 {
            let b = sim.battle().unwrap();
            if b.round_number() > 2 {
                break;
            }
            turns += u32::from(enemy_active(&sim) == Some(unit.id()));
            if enemy_active(&sim).is_some() {
                run_enemy_paced(&mut sim, &mut pace, Duration::from_millis(1));
            } else {
                sim.send(Command::EndTurn);
            }
        }
        assert!(sim.battle().unwrap().round_number() > 2, "nobody got stuck");
        assert!(turns > 0);
    }

    #[test]
    fn a_collector_shows_who_they_hold_and_the_panel_warns_out_of_sight() {
        use sim::civilians::{Affiliation, Civilian};
        use sim::{crews::Crew, fog::Facing};
        let grid = sim::prototype_map::prototype_map();
        let exit = grid.exits().first().copied().unwrap();
        let person = sim::path::neighbours(&grid, exit).into_iter().next();
        let person = Civilian::new(CivilianId(4), person.unwrap(), Affiliation::Public);
        let near = |p: GridPos| p.x.abs_diff(exit.x).max(p.y.abs_diff(exit.y));
        let (post, _) = grid
            .iter()
            .find(|(p, part)| {
                part.is_some_and(|m| m.kind == sim::grid::PartKind::Floor)
                    && near(*p) == 3
                    && sim::fog::sees(&grid, *p, exit)
            })
            .unwrap();
        for watching in [true, false] {
            let step = |a: u16, b: u16| (i32::from(b) - i32::from(a)).signum();
            let sign = if watching { 1 } else { -1 };
            let facing =
                Facing::from_step(sign * step(post.x, exit.x), sign * step(post.y, exit.y));
            let unit = |id, side, at, initiative, facing| {
                Unit::with_facing(UnitId(id), side, at, 10, initiative, facing)
            };
            let units = vec![
                unit(1, Side::Squad, post, 1, facing.unwrap()),
                unit(11, Side::Enemy, exit, 9, Facing::All),
            ];
            let battle = Battle::with_civilians(units, vec![person]).with_crew(Crew::Tallymen);
            let mut sim = BattleSim::new(SimState::mission(grid.clone(), 3, battle, 0));
            let panel = |sim: &BattleSim| {
                let report = mission_report(sim.state(), PROTOTYPE_CONTEXT);
                harm_line(sim.state(), &report).unwrap_or_default()
            };
            let orders = sim::enemy_ai::plan_turn(sim.state().grid(), sim.battle().unwrap());
            assert_eq!(orders.len(), 2, "{orders:?}");
            sim.send(orders[0]);
            assert!(panel(&sim).contains("1 being taken away"));
            let mut memory = FogMemory::default();
            memory.visible.insert(exit);
            let mut aim = ShotHover::default();
            inspection::describe(&sim, &memory, &prototype_faction_names(), exit, &mut aim);
            assert!(aim.text.unwrap().contains("Has hold of C4"));
            sim.send(orders[1]);
            assert_eq!(sim.refusal(), None);
            assert!(panel(&sim).contains("1 missing") && !panel(&sim).contains("dead"));
            let standing = mission_report(sim.state(), PROTOTYPE_CONTEXT).standing;
            assert_eq!((standing.from_missing, standing.from_deaths), (-1, 0));
            let log = sim.combat_log.all().join("\n");
            for line in ["E11 took hold of a civilian", "E11 left with a civilian"] {
                assert_eq!(log.contains(line), watching, "{log}");
            }
            for word in ["Took hold", "Taken away"] {
                let said = sim.pending.callouts.iter().any(|c| c.word == word);
                assert_eq!(said, watching, "{word}");
            }
        }
    }

    #[test]
    fn a_sumper_is_seen_at_the_main_and_the_panel_says_who_pays() {
        use sim::prototype_map::WATER_MAIN_AT as MAIN;
        use sim::{crews::Crew, fog::Facing};
        let post = GridPos { y: 12, ..MAIN };
        for watching in [true, false] {
            let facing = if watching { Facing::All } else { Facing::South };
            let unit = |id, side, at, initiative, facing| {
                Unit::with_facing(UnitId(id), side, at, 10, initiative, facing)
            };
            let battle = Battle::new(vec![
                unit(11, Side::Enemy, post, 9, Facing::All),
                unit(1, Side::Squad, GridPos { y: 15, ..MAIN }, 1, facing),
            ])
            .with_crew(Crew::Sumpers);
            let grid = sim::prototype_map::prototype_map();
            let mut sim = BattleSim::new(SimState::mission(grid, 3, battle, 0));
            let hover = |sim: &BattleSim| {
                let mut memory = FogMemory::default();
                memory.visible.insert(post);
                let mut aim = ShotHover::default();
                inspection::describe(sim, &memory, &prototype_faction_names(), post, &mut aim);
                aim.text.unwrap()
            };
            assert!(hover(&sim).contains("Here for the water"));
            assert_eq!(sabotage_line(sim.state()), None);
            for _ in 0..10 {
                if !sim.state().sabotage().is_empty() {
                    break;
                }
                let b = sim.battle().unwrap();
                let hit = Command::AttackPart {
                    unit: UnitId(11),
                    at: MAIN,
                };
                let able = b.check(sim.state().grid(), hit).is_ok();
                sim.send(if able { hit } else { Command::EndTurn });
                assert_eq!(sim.refusal(), None);
            }
            assert!(sabotage_line(sim.state()).unwrap().contains("not our bill"));
            let log = sim.combat_log.all().join("\n");
            for line in ["E11 is breaking the pipes", "E11 burst the pipes"] {
                assert_eq!(log.contains(line), watching, "{log}");
            }
            let said = sim.pending.callouts.iter().any(|c| c.word == "Breaking in");
            assert_eq!(said, watching);
        }
    }

    #[test]
    fn the_turn_order_shows_a_patch_only_for_a_gunman_in_sight() {
        use sim::{crews::Crew, fog::Facing};
        let at = |x| GridPos { x, y: 13, z: 0 };
        let unit = |id, side, x, facing| Unit::with_facing(UnitId(id), side, at(x), 8, 1, facing);
        let battle = |facing, kind| {
            Battle::new(vec![
                unit(1, Side::Squad, 9, facing),
                unit(11, Side::Enemy, 12, Facing::West).with_kind(kind),
            ])
            .with_crew(Crew::Sumpers)
        };
        let grid = sim::prototype_map::prototype_map();
        let shown = |b: &Battle, id| known_crew(b, &grid, b.unit(UnitId(id)).unwrap());
        let facing = battle(Facing::East, UnitKind::Standard);
        assert_eq!(shown(&facing, 11), Some(Crew::Sumpers));
        assert_eq!(shown(&facing, 1), None);
        assert_eq!(shown(&battle(Facing::West, UnitKind::Standard), 11), None);
        assert_eq!(shown(&battle(Facing::East, UnitKind::Silt), 11), None);
    }

    #[test]
    fn pax_hover_only_names_visible_people_and_uses_the_live_plan() {
        let plan = crate::playtest::sections()
            .find(|(name, _)| *name == "pax")
            .unwrap()
            .1;
        let sim = BattleSim::new(plan.start());
        let b = sim.battle().unwrap();
        let officer = b
            .unit(b.responders()[0].members().next().unwrap())
            .unwrap()
            .pos();
        assert!(crate::battle_input::commands_for_click(sim.state().grid(), b, officer).is_empty());
        let id = b.protection().unwrap().occupant.unwrap();
        let target = b.crowd().get(id).unwrap().pos();
        let mut memory = FogMemory::default();
        memory.visible.insert(officer);
        assert!(protection_hint(&sim, &memory, target).is_none());
        assert!(
            !protection_hint(&sim, &memory, officer)
                .unwrap()
                .contains(&format!("C{}", id.0))
        );
        memory.visible.insert(target);
        assert!(
            protection_hint(&sim, &memory, officer)
                .unwrap()
                .contains("contract priority")
        );
        assert!(
            protection_hint(&sim, &memory, target)
                .unwrap()
                .contains("Pax approaching")
        );
    }

    #[test]
    fn oblique_picking_uses_the_deck_height_and_skips_cut_tiles() {
        let grid = prototype_map();
        for storey in crate::view::Storey::ALL {
            let at = GridPos { x: 16, y: 5, z: 1 };
            let target = storey.centre(at).with_y(storey.floor(1));
            let ray = Ray3d::new(
                target + Vec3::new(-7., 10., 0.),
                Dir3::new(Vec3::new(7., -10., 0.)).unwrap(),
            );
            assert_eq!(pick_known(storey, ray, &grid, 1, |_| true), Some(at));
            let ground = pick_known(storey, ray, &grid, 1, |cell| cell != at).unwrap();
            assert_eq!(
                ground,
                GridPos {
                    x: (16.5 + storey.rise() * 0.7) as u16,
                    y: 5,
                    z: 0
                }
            );
        }
    }

    #[test]
    fn two_guard_reactions_use_the_arrival_cell_and_successive_health() {
        let at = |x, y| GridPos { x, y, z: 0 };
        let (first, second, mover) = (UnitId(1), UnitId(2), UnitId(9));
        let battle = Battle::new(vec![
            Unit::new(first, Side::Squad, at(1, 5), 10, 10).with_weapon(CARBINE),
            Unit::new(second, Side::Squad, at(1, 4), 10, 9).with_weapon(CARBINE),
            Unit::new(mover, Side::Enemy, at(6, 5), 12, 5),
        ]);
        // Seed 2 rolls 10 and 26, both below the 60% reaction chance.
        let mut sim = BattleSim::new(SimState::mission(prototype_map(), 2, battle, 0));
        sim.send(Command::Watch { unit: first });
        sim.send(Command::Watch { unit: second });
        let to = at(5, 5);
        sim.send(Command::Move { unit: mover, to });
        let cues = &sim.pending.combat_cues;
        assert_eq!(cues.len(), 2);
        for (cue, (actor, hp)) in cues.iter().zip([(first, 12), (second, 8)]) {
            let shot = cue.shot.unwrap();
            assert_eq!(cue.swing, Some(actor));
            assert_eq!(shot.wait_for, Some(mover));
            assert_eq!(shot.to, to);
            assert_eq!(cue.recoil, Some((mover, hp)));
        }
    }

    #[test]
    fn the_preview_tracer_and_delayed_flood_agree_on_the_wall() {
        let unit = UnitId(1);
        let target = UnitId(13);
        let street = |x: u16| GridPos {
            x,
            y: 11 - x.abs_diff(12),
            z: 0,
        };
        let battle = Battle::new(vec![
            Unit::new(unit, Side::Squad, street(7), 10, 9).with_weapon(CARBINE),
            sim::silt::silt(target, street(12), 1),
        ]);
        let shot = Command::Shoot { unit, target };
        let start = SimState::mission(sim::prototype_map::pump_street_gap(12), 3, battle, 0);
        let state = sim::replay::step(start, &SimCommand::Battle(shot));
        let battle = state.battle().unwrap();
        let preview = shot_preview(
            state.grid(),
            battle.unit(unit).unwrap(),
            battle.unit(target).unwrap(),
        )
        .unwrap();
        let names = prototype_faction_names();
        let hint = shot_hint(preview, state.grid(), &names);
        assert!(hint.contains("35% hit · 2 AP"));
        assert!(hint.contains("wall · 4 HP · Market owner"));
        assert!(hint.contains("water main · Watershed Conservancy"));

        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<CombatPlayback>()
            .insert_resource(MapGrid(state.grid().clone()))
            .insert_resource(BattleSim::new(state))
            .add_systems(Update, (advance_combat_playback, publish_grid).chain());
        app.update();
        app.world_mut().resource_mut::<BattleSim>().send(shot);
        app.update();
        let sim = app.world().resource::<BattleSim>();
        assert_eq!(
            sim.state().grid().get(WATER_MAIN_AT).unwrap().kind,
            PartKind::Rubble
        );
        assert!(
            sim.combat_log()
                .all()
                .last()
                .unwrap()
                .contains("water main ruptured")
        );
        let playback = app.world().resource::<CombatPlayback>();
        let (_, cue, _) = playback.shot().unwrap();
        assert_eq!(Some(cue.to), preview.cover);
        assert_eq!(cue.end, ShotEnd::Cover(PartKind::Wall));
        let advance = |app: &mut App, seconds| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            app.update();
        };
        advance(&mut app, FIRE_SECONDS + SHOT_FLIGHT - 0.01);
        let grid = &app.world().resource::<MapGrid>().0;
        assert_eq!(grid.get(WATER_MAIN_AT).unwrap().kind, PartKind::Wall);
        assert_eq!(grid.surface(WATER_MAIN_AT), None);
        advance(&mut app, 0.02);
        let grid = &app.world().resource::<MapGrid>().0;
        assert_eq!(grid.get(WATER_MAIN_AT).unwrap().kind, PartKind::Rubble);
        assert_eq!(grid.surface(WATER_MAIN_AT), Some(sim::grid::Surface::Water));
    }
}
