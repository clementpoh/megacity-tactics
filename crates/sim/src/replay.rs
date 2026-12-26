//! Deterministic replay skeleton (AGENTS.md, "Testing").
//!
//! A mission is a seed plus a command log. `step` is a pure function of the state
//! and one command, so replaying the same log from the same seed must reproduce the
//! same state, and `state_hash` gives a single value to compare.
//!
//! Nothing here reads the clock or an OS random source. The hash uses a fixed
//! algorithm (FNV-1a) with a fixed byte encoding, so it is stable across runs and
//! does not depend on `std`'s randomly-seeded hasher.

use std::collections::BTreeMap;

use crate::battle::{ActionEffects, AttackRoll, Battle, BattleError, Command as BattleCommand};
use crate::grid::{DamageOutcome, FactionId, GridPos, TileGrid};
use crate::scrutiny;

/// SplitMix64: a small seeded generator. Same seed, same sequence, on every platform.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The generator's internal position, for hashing. Two generators with equal
    /// positions produce identical sequences from then on.
    pub fn position(&self) -> u64 {
        self.state
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// One player or system action. More variants arrive with the prototype mission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Damage {
        at: GridPos,
        amount: u16,
    },
    /// A tactical command for the battle in progress. Ignored if no battle is running.
    Battle(BattleCommand),
}

/// The full simulation state. Everything that affects the future must live here,
/// so that `state_hash` covers it.
#[derive(Clone, Debug)]
pub struct SimState {
    grid: TileGrid,
    rng: Rng,
    tick: u64,
    /// Collateral tallied per owning faction, in a fixed order.
    collateral: BTreeMap<FactionId, u32>,
    /// What hired gunmen broke on purpose, per owner. The Bureau is not charged (ADR 0053).
    sabotage: BTreeMap<FactionId, u32>,
    /// The tactical battle, when one is running. Hashed with everything else.
    battle: Option<Battle>,
    /// Scrutiny drawn by events so far: bursts and rounds of fire (ADR 0012). The
    /// mission's total adds its length and the district's heat; see `scrutiny::total`.
    scrutiny: u32,
    /// The heat of the mission's district when the mission began (ADR 0012, `heat`).
    /// It counts toward the mission's scrutiny and never changes during the mission.
    district_heat: u32,
    /// The round on which the dispatched news crew reaches the map (ADR 0012). `None`
    /// until scrutiny reaches `press_threshold()`. Set by `apply`, never cleared.
    press_due: Option<u32>,
    pub(crate) legacy_prices: bool,
    /// The last round in which gunfire drew scrutiny (ADR 0023, section 6) and the
    /// loudest level already counted for it, so a round counts once, at its loudest.
    /// `None` until the first shot or explosion.
    gunfire: Option<(u32, u32)>,
}

impl SimState {
    pub fn charter_rules(&self) -> u16 {
        self.battle.as_ref().map_or(0, |b| b.charter)
    }
    pub fn breaches(&self) -> Vec<GridPos> {
        self.grid
            .iter()
            .filter_map(|(p, m)| {
                m.is_some_and(|part| part.kind == crate::grid::PartKind::Rubble)
                    .then_some(p)
            })
            .collect()
    }
    pub fn with_charter(mut self, rules: u16, holes: &[GridPos]) -> Self {
        if rules == 0 || self.tick != 0 || self.charter_rules() != 0 {
            return self;
        }
        for &p in holes {
            self.grid.old_breach(p);
        }
        if let Some(b) = &mut self.battle {
            b.start_charter(rules, &self.grid);
        }
        self
    }

    pub fn amphibious_silt(&self) -> bool {
        self.battle.as_ref().is_none_or(|b| b.amphibious_silt)
    }

    /// Only a recording's initial layout selects the historical movement rule.
    pub fn with_amphibious_silt(mut self, enabled: bool) -> Self {
        if let Some(battle) = self.battle.as_mut().filter(|_| self.tick == 0) {
            battle.amphibious_silt = enabled;
        }
        self
    }

    /// Select historical impact rules only when restoring an initial state.
    pub fn with_impact_rules(mut self, rules: crate::battle::ImpactRules) -> Self {
        if let Some(battle) = self.battle.as_mut().filter(|_| self.tick == 0) {
            battle.impact_rules = rules;
        }
        self
    }
    /// Fixed dispatch, separate from campaign case generation and journal replay.
    pub fn east_ward() -> Option<(crate::city::MissionPlan, Self)> {
        Self::trial(crate::battle::trial::TrialKind::EastWard)
    }
    pub fn trial(
        kind: crate::battle::trial::TrialKind,
    ) -> Option<(crate::city::MissionPlan, Self)> {
        use crate::battle::trial::TrialKind;
        let plan = kind.plan()?;
        let mut state = plan.start();
        let b = state.battle.as_mut()?;
        match kind {
            TrialKind::EastWard => b.start_ward(&mut state.grid)?,
            TrialKind::LastTram => b.start_tram(),
            TrialKind::DryLedger => b.start_ledger()?,
        }
        Some((plan, state))
    }

    pub(crate) fn legacy_terrain(&mut self) {
        self.grid.legacy_terrain();
    }
    pub(crate) fn furnish(&mut self, site: crate::sites::Location, routed: bool) {
        self.grid.furnish(site, routed);
        if routed {
            self.grid.plumb(site);
        }
        self.set_persistent_exits(routed);
    }
    pub(crate) fn set_persistent_exits(&mut self, enabled: bool) {
        if let Some(b) = &mut self.battle {
            b.set_persistent_exits(enabled);
        }
    }
    /// Restore a dispatch from before people committed to one exit (ADR 0025). Only a
    /// starting state can select old rules.
    pub fn without_persistent_exits(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.forget_exits();
        }
        self
    }
    /// Restore a dispatch from before people used cover on their own. Only a starting
    /// state can select old rules.
    pub fn without_cover_seeking(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.forget_cover();
        }
        self
    }
    /// Restore a dispatch from before people ran out through a hazard and a fleeing crowd
    /// made news (ADR 0028). Only a starting state can select old rules.
    pub fn without_unrest(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.forget_unrest();
        }
        self
    }
    /// Restore a map from before furniture and glass broke easily and floors could fall
    /// (ADR 0055). Only a starting state can select old rules.
    pub fn without_collapse(mut self) -> Self {
        if self.tick == 0 {
            self.grid.forget_collapse();
        }
        self
    }
    /// Restore a map from before oil, gas leaks and sprinklers (ADR 0010, 0026). Only a
    /// starting state can select old rules.
    pub fn without_spills(mut self) -> Self {
        if self.tick == 0 {
            self.grid.forget_spills();
        }
        self
    }
    /// Restore a dispatch from before people waited their turn at an exit (ADR 0025). Only a
    /// starting state can select old rules.
    pub fn without_exit_queues(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.forget_queues();
        }
        self
    }
    /// Restore a dispatch from before agents and civilians shared the fire rule and
    /// evacuation orders worked diagonally (ADR 0028). Only a starting state can select
    /// old rules.
    pub fn without_even_rescue(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.even_rescue = false;
        }
        self
    }
    /// Restore a dispatch from before people on a patrol struck more than once a turn, and
    /// more lightly (ADR 0003). Only a starting state can select old rules.
    pub fn without_lighter_blows(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.lighter_blows = false;
        }
        self
    }
    /// Restore a dispatch from before confirmed area harm counted as deliberate (ADR 0028).
    /// Only a starting state can select old rules.
    pub fn without_deliberate_area(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.deliberate_area = false;
        }
        self
    }
    /// `issue` is `None` for a dispatch from before employers equipped their patrols.
    pub(crate) fn arm_patrol(&mut self, issue: Option<crate::issue::Issue>, seed: u64) {
        if let Some(b) = &mut self.battle {
            b.arm_patrol(issue);
            if let (Some(issue), Some(conditions)) = (issue, b.pressure) {
                b.field_turned(&self.grid, issue, conditions, seed);
            }
        }
    }
    /// Raiders carry their employer's kit. Nobody among them has turned.
    pub(crate) fn arm_raiders(&mut self, issue: Option<crate::issue::Issue>) {
        if let Some(b) = &mut self.battle {
            b.arm_patrol(issue);
        }
    }
    pub(crate) fn name_patrol(&mut self, crew: Option<crate::crews::Crew>) {
        if let Some(b) = &mut self.battle {
            b.name_patrol(&self.grid, crew);
        }
    }
    pub(crate) fn place_goods(&mut self) {
        if let Some(b) = &mut self.battle {
            b.place_goods(&self.grid);
        }
    }
    pub(crate) fn issue_charge(&mut self) {
        if let Some(b) = &mut self.battle {
            b.issue_charge();
        }
    }
    pub(crate) fn count_gear(&mut self) {
        if let Some(b) = &mut self.battle {
            b.count_gear();
        }
    }
    /// Restore a pre-HP dispatch. Only a starting state can select old rules.
    pub fn with_legacy_injuries(mut self) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.use_legacy_injuries();
        }
        self
    }
    /// Select individual extraction at deployment only. Old journals keep automatic endings.
    pub fn with_extraction(mut self, survivor: Option<crate::soldiers::SoldierId>) -> Self {
        if self.tick == 0
            && let Some(b) = &mut self.battle
        {
            b.enable_extraction(&self.grid, survivor);
        }
        self
    }
    pub fn civilian_health(&self) -> bool {
        self.battle().is_some_and(|b| !b.crowd().legacy_injuries)
    }
    pub fn persistent_exits(&self) -> bool {
        self.battle().is_some_and(|b| b.crowd().persistent_exits)
    }
    pub(crate) fn protect(&mut self, site: crate::sites::Location, seed: u64) {
        if let Some(b) = &mut self.battle {
            let cover = crate::policing::Protection::for_site(site, b.crowd(), seed);
            b.install_protection(cover);
        }
    }
    pub(crate) fn deploy_teams(
        &mut self,
        site: crate::sites::Location,
        owner: crate::grid::FactionId,
        visitor: crate::factions::Cooperation,
        host: crate::factions::Cooperation,
    ) {
        if let Some(b) = &mut self.battle {
            b.deploy_teams(&self.grid, site, owner, visitor, host);
        }
    }

    pub(crate) fn shut_mains(&mut self) {
        self.grid.shut_mains();
        if let Some(b) = &mut self.battle {
            b.drive_out_silt();
        }
    }
    pub(crate) fn send_home(&mut self) {
        if let Some(b) = &mut self.battle {
            b.send_home();
        }
    }
    /// Who and what an ally sends once everyone else is in place (ADR 0057).
    pub(crate) fn reinforce(&mut self, aid: crate::city::Aid) {
        if let Some(b) = &mut self.battle {
            if aid.marked {
                b.mark_windows();
            }
            if aid.officers {
                b.post_officers(&self.grid);
            }
            if aid.vatborn {
                b.field_lent_vatborn(&self.grid);
            }
        }
    }

    pub(crate) fn deploy(&mut self, lineup: crate::soldiers::Lineup) {
        self.deploy_as(lineup, false);
    }
    /// `spread` stands the squad in pairs by turn order instead of the map's packed block.
    pub(crate) fn deploy_as(&mut self, lineup: crate::soldiers::Lineup, spread: bool) {
        if let Some(b) = &mut self.battle {
            b.deploy(lineup);
            if spread {
                b.spread_squad(&self.grid);
            }
            // City missions install their roster after the map's anonymous battle.
            b.scout(&self.grid, None);
        }
    }
    pub fn grid(&self) -> &TileGrid {
        &self.grid
    }

    pub fn battle(&self) -> Option<&Battle> {
        self.battle.as_ref()
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn rng_position(&self) -> u64 {
        self.rng.position()
    }

    fn tally_isolated(&mut self, systems: &[crate::grid::Embedded]) {
        for line in systems {
            if let Some(owner) = line.owner {
                let cost = self.collateral.entry(owner).or_default();
                *cost = cost.saturating_add(line.value);
            }
        }
    }
    pub fn collateral(&self) -> &BTreeMap<FactionId, u32> {
        &self.collateral
    }
    pub fn sabotage(&self) -> &BTreeMap<FactionId, u32> {
        &self.sabotage
    }

    /// Scrutiny drawn by events, before adding mission length and starting district heat.
    pub fn event_scrutiny(&self) -> u32 {
        self.scrutiny
    }

    /// Additional noise alone, before any secondary consequences of an impact.
    pub fn shot_scrutiny(&self) -> u32 {
        self.shot_scrutiny_of(crate::ranged::CARBINE)
    }

    /// `shot_scrutiny` for one weapon. A suppressed shot draws none.
    pub fn shot_scrutiny_of(&self, weapon: crate::ranged::Weapon) -> u32 {
        self.battle()
            .map_or(0, |b| self.noise_delta(b.round_number(), weapon.scrutiny()))
    }

    /// Extra scrutiny beyond the `shot` itself, for a forecast made on observed terrain.
    pub fn impact_scrutiny(&self, damage: &crate::grid::Damage, shot: u32) -> u32 {
        let bursts = damage.outcomes.iter().fold(0u32, |sum, (_, outcome)| {
            sum.saturating_add(scrutiny::from_damage(outcome))
        });
        let Some(battle) = self.battle().filter(|_| !damage.blasts.is_empty()) else {
            return bursts;
        };
        let mut crowd = battle.crowd().clone();
        let seen = crate::fog::squad_view(self.grid(), battle);
        for (index, blast) in damage.blasts.iter().enumerate() {
            crowd.injure(&blast.area, blast.source, blast.profile.unit_damage);
            if index == 0 && battle.deliberate_area() {
                let ids: Vec<_> = battle
                    .crowd()
                    .present()
                    .iter()
                    .filter(|c| blast.area.contains(&c.pos()) && seen.contains(&c.pos()))
                    .map(|c| c.id())
                    .collect();
                for id in ids {
                    crowd.mark_deliberate(id);
                }
            }
        }
        let injuries = crowd
            .harm_scrutiny()
            .saturating_sub(battle.crowd().harm_scrutiny());
        let noise = self.noise_delta(battle.round_number(), scrutiny::EXPLOSION_ROUND);
        bursts
            .saturating_add(injuries)
            .saturating_add(noise.saturating_sub(shot))
    }

    fn noise_delta(&self, round: u32, level: u32) -> u32 {
        let counted = match self.gunfire {
            Some((r, amount)) if r == round => amount,
            _ => 0,
        };
        level.saturating_sub(counted)
    }

    fn record_noise(&mut self, round: u32, level: u32) {
        let delta = self.noise_delta(round, level);
        if delta > 0 {
            self.gunfire = Some((round, level));
            self.scrutiny = self.scrutiny.saturating_add(delta);
        }
    }

    pub fn district_heat(&self) -> u32 {
        self.district_heat
    }

    pub fn press_threshold(&self) -> u32 {
        self.battle().and_then(|b| b.pressure).map_or(
            scrutiny::PRESS_ARRIVES,
            crate::pressure::Conditions::press_at,
        )
    }

    pub(crate) fn field_graft(&mut self, kind: crate::city::Graft) {
        if let Some(battle) = &mut self.battle {
            match kind {
                crate::city::Graft::Vatborn => battle.field_vatborn(),
                crate::city::Graft::Bulwark => battle.field_bulwark(&self.grid),
            }
        }
    }

    pub(crate) fn field_husk(&mut self) {
        if let Some(battle) = &mut self.battle {
            battle.field_husk();
        }
    }

    pub(crate) fn field_murmuration(&mut self) {
        if let Some(battle) = &mut self.battle {
            battle.field_murmuration();
        }
    }

    pub(crate) fn field_borer(&mut self) {
        if let Some(battle) = &mut self.battle {
            battle.field_borer();
        }
    }

    pub(crate) fn prepare(
        &mut self,
        conditions: Option<crate::pressure::Conditions>,
        stoker: Option<(crate::city::StokerIntel, bool)>,
    ) {
        let Some(c) = conditions else {
            self.legacy_prices = true;
            return;
        };
        if let Some(b) = &mut self.battle {
            if let Some((intel, large)) = stoker {
                b.field_stoker(intel);
                if large {
                    b.expand_stoker(&self.grid);
                }
            }
            b.prepare(&mut self.grid, c);
            b.observe_organ(&self.grid);
            // District flooding can add a new contact before the first order.
            b.scout(&self.grid, None);
            if self.district_heat >= c.press_at() {
                self.press_due = Some(b.round_number())
            }
        }
        call_press(self);
    }
    pub(crate) fn restart_encounters(&mut self) {
        if let Some(b) = &mut self.battle {
            b.restart_encounters(&self.grid);
        }
    }
    pub fn press_due(&self) -> Option<u32> {
        self.press_due
    }

    pub fn new(grid: TileGrid, seed: u64) -> Self {
        Self {
            grid,
            rng: Rng::new(seed),
            tick: 0,
            collateral: BTreeMap::new(),
            sabotage: BTreeMap::new(),
            battle: None,
            scrutiny: 0,
            district_heat: 0,
            press_due: None,
            legacy_prices: false,
            gunfire: None,
        }
    }

    /// The start of a mission: the map, the seed, the battle, and the heat of the
    /// district it is in. A district already hot enough has the press on site from the
    /// first turn.
    pub fn mission(grid: TileGrid, seed: u64, battle: Battle, district_heat: u32) -> Self {
        let mut state = Self::new(grid, seed);
        let mut battle = battle;
        battle.notice_horrors(&state.grid);
        battle.scout(&state.grid, None);
        battle.observe_organ(&state.grid);
        battle.record_sightings(&state.grid);
        battle.put_on_headsets();
        state.battle = Some(battle);
        state.district_heat = district_heat;
        // A district already past the threshold has the press waiting: no travel.
        if district_heat >= scrutiny::PRESS_ARRIVES {
            state.press_due = state.battle.as_ref().map(Battle::round_number);
        }
        call_press(&mut state);
        state
    }
}

/// Why a command was refused. A refused command changes nothing but the tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepError {
    /// A battle command arrived when no battle is running.
    NoBattle,
    /// The battle refused the command.
    Battle(BattleError),
}

/// Apply one command and advance the tick. Pure: the same input always gives the
/// same output.
pub fn step(mut state: SimState, command: &Command) -> SimState {
    // A refused command changes nothing, and the tick still advances, so a replay log
    // stays aligned with the ticks it was recorded at.
    let _ = apply(&mut state, command);
    state
}

/// Apply one command in place and advance the tick, reporting whether it was refused.
/// `step` is this with the result dropped; the game uses this one so it can tell the
/// player why a click did nothing. Either way the tick advances.
pub fn apply(state: &mut SimState, command: &Command) -> Result<(), StepError> {
    apply_reporting_roll(state, command).map(|_| ())
}

/// `apply`, also returning the decided hit for an attack (`Some(true)` landed,
/// `Some(false)` missed), or `None` for any other command. The roll is made once, here; the
/// event list reads it rather than inferring a miss from hit points (ADR 0006, 0019).
pub fn apply_reporting_roll(
    state: &mut SimState,
    command: &Command,
) -> Result<Option<bool>, StepError> {
    apply_with_roll(state, command, None)
}

/// The one path a command takes through replay. `roll` is the decided hit for an attack;
/// `None` rolls it on the seeded RNG as usual. Tests use `Some` to force a miss, and the event
/// list reads the decided value, so the state and the events always agree.
pub fn apply_with_roll(
    state: &mut SimState,
    command: &Command,
    roll: Option<bool>,
) -> Result<Option<bool>, StepError> {
    apply_recording_effects(state, command, roll).map(|(decided, _)| decided)
}

fn resolve_roll(
    rng: &mut Rng,
    grid: &TileGrid,
    battle: &Battle,
    hits: bool,
    cover: Option<GridPos>,
    path: Option<(Option<crate::ranged::Weapon>, GridPos, GridPos)>,
) -> AttackRoll {
    if hits {
        AttackRoll::Hit
    } else if cover.is_none()
        && let Some((gun, from, to)) = path
    {
        let paths = crate::ranged::misses(grid, battle, gun, from, to, |_| true);
        AttackRoll::Stray(paths[(rng.next_u64() % 8) as usize])
    } else {
        AttackRoll::Miss { cover }
    }
}

pub(crate) fn apply_recording_effects(
    state: &mut SimState,
    command: &Command,
    roll: Option<bool>,
) -> Result<(Option<bool>, ActionEffects), StepError> {
    let mut decided = None;
    let mut recorded = ActionEffects::default();
    let result = match command {
        Command::Damage { at, amount } => {
            // A raw map command: it reports every part a chain broke, but touches no units.
            let damage = state.grid.damage_chain(*at, *amount);
            state.tally_isolated(&damage.isolated);
            for (_, outcome) in damage.outcomes {
                tally(&mut state.collateral, &outcome);
                state.scrutiny = state
                    .scrutiny
                    .saturating_add(scrutiny::from_damage(&outcome));
            }
            Ok(())
        }
        Command::Battle(battle_command) => match state.battle.as_mut() {
            Some(battle) => {
                let round_before = battle.round_number();
                let injury_before = battle.crowd().harm_scrutiny();
                let fled_before = scrutiny::from_fled(battle.crowd().fled());
                // Only a legal, uncovered miss under the new rules consumes
                // the extra draw. Legacy map shots consume neither draw.
                let resolution = if let Some((chance, cover)) =
                    battle.attack_preview(&state.grid, *battle_command)
                    && battle.check(&state.grid, *battle_command).is_ok()
                {
                    let hits =
                        roll.unwrap_or_else(|| state.rng.next_u64() % 100 < u64::from(chance));
                    decided = Some(hits);
                    let path = battle_command.unit_shot().and_then(|(id, target, mode)| {
                        let actor = battle.unit(id)?;
                        Some((
                            actor.gun(mode),
                            actor.pos(),
                            crate::ranged::target_cell(&state.grid, actor, battle.unit(target)?),
                        ))
                    });
                    resolve_roll(&mut state.rng, &state.grid, battle, hits, cover, path)
                } else {
                    AttackRoll::Hit
                };
                let sabotage = battle.sabotage(*battle_command);
                let result = battle.apply_recording_effects(
                    &mut state.grid,
                    *battle_command,
                    resolution,
                    |battle, grid, actor, mover, preview| {
                        let hits = roll.unwrap_or_else(|| {
                            state.rng.next_u64() % 100 < u64::from(preview.chance())
                        });
                        resolve_roll(
                            &mut state.rng,
                            grid,
                            battle,
                            hits,
                            preview.cover(),
                            matches!(preview, crate::battle::Reaction::Shot(_)).then(|| {
                                let to = crate::ranged::target_cell(grid, actor, mover);
                                (actor.weapon(), actor.pos(), to)
                            }),
                        )
                    },
                );
                if let Ok(effects) = &result {
                    state.scrutiny = state.scrutiny.saturating_add(
                        effects.burning_rounds.saturating_mul(scrutiny::FIRE_ROUND),
                    );
                }
                let injuries = battle.crowd().harm_scrutiny().saturating_sub(injury_before);
                let fled = scrutiny::from_fled(battle.crowd().fled()).saturating_sub(fled_before);
                result
                    .map(|effects| {
                        state.scrutiny = state.scrutiny.saturating_add(injuries);
                        state.scrutiny = state.scrutiny.saturating_add(fled);
                        state.record_noise(round_before, effects.gunfire);
                        state.scrutiny = state.scrutiny.saturating_add(effects.outages);
                        for &round in &effects.explosion_rounds {
                            state.record_noise(round, scrutiny::EXPLOSION_ROUND);
                        }
                        state.tally_isolated(&effects.isolated);
                        if effects.amarant_loss > 0 {
                            let loss = state
                                .collateral
                                .entry(crate::prototype_map::BIOTECH_HOUSE)
                                .or_default();
                            *loss = loss.saturating_add(effects.amarant_loss);
                        }
                        let billed = effects.damage.iter().map(|o| (sabotage, o));
                        let theirs = effects.sabotage.iter().map(|o| (true, o));
                        for (sabotage, outcome) in billed.chain(theirs) {
                            tally(
                                if sabotage {
                                    &mut state.sabotage
                                } else {
                                    &mut state.collateral
                                },
                                outcome,
                            );
                            state.scrutiny = state
                                .scrutiny
                                .saturating_add(scrutiny::from_damage(outcome));
                        }
                        recorded = effects;
                    })
                    .map_err(StepError::Battle)
            }
            None => Err(StepError::NoBattle),
        },
    };
    if result.is_ok() {
        call_press(state);
    }
    state.tick = state.tick.saturating_add(1);
    #[cfg(debug_assertions)]
    {
        if let Some(battle) = state.battle() {
            battle.assert_invariants();
        }
        debug_assert!(
            state.press_due.is_none()
                || (state.battle.is_some() && scrutiny::total(state) >= state.press_threshold()),
            "only a battle past the scrutiny threshold can have a press arrival scheduled"
        );
    }
    result.map(|()| (decided, recorded))
}

/// Once the mission's scrutiny reaches `SimState::press_threshold`, a news crew is
/// dispatched, and it arrives `scrutiny::press_travel` rounds later (ADR 0012, review).
/// Checked after every accepted command, so the clock starts the moment the
/// threshold is reached and the crew arrives as its round begins; a crew that found
/// every exit taken tries again after the next command.
fn call_press(state: &mut SimState) {
    // Nobody outside hears about a raid on the office.
    let public = state.battle.as_ref().filter(|b| b.raid().is_none());
    let Some(round) = public.map(Battle::round_number) else {
        return;
    };
    if state.press_due.is_none() && scrutiny::total(state) >= state.press_threshold() {
        let travel = scrutiny::press_travel(state.district_heat);
        state.press_due = Some(round.saturating_add(travel));
    }
    if state.press_due.is_some_and(|due| round >= due)
        && let Some(battle) = state.battle.as_mut()
    {
        battle.admit_press(&state.grid);
    }
}

/// Add a destroyed part to the collateral tally: its value to its owner, and the value
/// of any city system that broke with it to the system's owner. Every path that damages
/// the map goes through here, so a part is counted once, when it is destroyed.
fn tally(collateral: &mut BTreeMap<FactionId, u32>, outcome: &DamageOutcome) {
    let DamageOutcome::Destroyed {
        owner,
        value,
        released,
    } = outcome
    else {
        return;
    };
    let losses = [(*owner, *value)]
        .into_iter()
        .chain(released.map(|e| (e.owner, e.value)));
    for (faction, value) in losses {
        if let Some(faction) = faction {
            let total = collateral.entry(faction).or_insert(0);
            *total = total.saturating_add(value);
        }
    }
}

/// Replay a whole command log from a starting state.
pub fn replay(start: SimState, log: &[Command]) -> SimState {
    log.iter().fold(start, step)
}

#[cfg(test)]
mod price_hash {
    use super::*;
    use crate::grid::TileGridBuilder;

    #[test]
    fn historical_witness_prices_change_the_state_hash() {
        let mut state = SimState::new(TileGridBuilder::new(2, 2, 1).build(), 1);
        assert_eq!(state_hash(&state), pre_price_state_hash(&state));
        state.legacy_prices = true;
        assert_ne!(state_hash(&state), pre_price_state_hash(&state));
        assert_eq!(
            pre_price_state_hash(&state),
            pre_price_state_hash(&SimState::new(TileGridBuilder::new(2, 2, 1).build(), 1))
        );
    }
}

/// FNV-1a 64-bit over a fixed byte encoding of the state. Covers map dimensions,
/// every cell with its part and surface, the RNG position, the tick and the collateral tally.
pub fn state_hash(state: &SimState) -> u64 {
    let mut h = encode_state(state, false, true);
    if let Some(battle) = &state.battle {
        battle.encode_assistance(&mut h);
    }
    h.finish()
}

/// Hash used by journals through v83 and recordings through v65, before
/// `legacy_prices` entered the encoding.
pub fn pre_price_state_hash(state: &SimState) -> u64 {
    let mut h = encode_state(state, false, false);
    if let Some(battle) = &state.battle {
        battle.encode_assistance(&mut h);
    }
    h.finish()
}

/// Validate campaign journals from versions 3–14 before upgrading their hashes.
pub fn pre_assistance_state_hash(state: &SimState) -> u64 {
    encode_state(state, false, false).finish()
}

/// Only for validating existing version 2 campaigns and pre-v5 recordings.
/// New files always use the complete state encoding.
pub fn legacy_state_hash(state: &SimState) -> u64 {
    encode_state(state, true, false).finish()
}

fn encode_state(state: &SimState, legacy: bool, prices: bool) -> Fnv1a {
    let mut h = Fnv1a::new();
    state.grid.encode(&mut h);
    h.write_u64(state.rng.position());
    h.write_u64(state.tick);
    h.write_u64(state.collateral.len() as u64);
    for (faction, total) in &state.collateral {
        h.write_u64(u64::from(faction.0));
        h.write_u64(u64::from(*total));
    }
    // Written only once it is non-zero, so states without chaos hash as they did
    // before scrutiny existed.
    // The tag keeps it apart from the battle's 0 or 1 that follows.
    if state.scrutiny > 0 {
        h.write_u64(SCRUTINY_TAG);
        h.write_u64(u64::from(state.scrutiny));
    }
    // The same for what the other side broke.
    if !state.sabotage.is_empty() {
        h.write_u64(SABOTAGE_TAG);
        h.write_u64(state.sabotage.len() as u64);
        for (faction, total) in &state.sabotage {
            h.write_u64(u64::from(faction.0));
            h.write_u64(u64::from(*total));
        }
    }
    // The same for the district's heat.
    if state.district_heat > 0 {
        h.write_u64(HEAT_TAG);
        h.write_u64(u64::from(state.district_heat));
    }
    // And for the press's arrival round, once a crew is dispatched.
    if let Some(due) = state.press_due {
        h.write_u64(PRESS_DUE_TAG);
        h.write_u64(u64::from(due));
    }
    // And for the last round gunfire was counted.
    if let Some((round, level)) = state.gunfire {
        h.write_u64(GUNFIRE_TAG);
        h.write_u64(u64::from(round));
        h.write_u64(u64::from(level));
    }
    // Debrief prices from before district conditions. Written only when set,
    // so current missions keep the hashes they already recorded.
    if prices && state.legacy_prices {
        h.write_u64(LEGACY_PRICES_TAG);
    }
    match &state.battle {
        None => h.write_u64(0),
        Some(b) => {
            h.write_u64(1);
            b.encode(&mut h, legacy);
        }
    }
    h
}

/// Marks the scrutiny field in the hash encoding.
const SCRUTINY_TAG: u64 = 0x5C;
/// Marks what hired gunmen broke in the hash encoding.
const SABOTAGE_TAG: u64 = 0x5AB0;
/// Marks the district heat field in the hash encoding.
const HEAT_TAG: u64 = 0x4EA7;
/// Marks the press's arrival round in the hash.
const PRESS_DUE_TAG: u64 = 0xD0E;
/// Marks the last round gunfire drew scrutiny in the hash.
const GUNFIRE_TAG: u64 = 0x6F1E;
/// Marks historical witness prices in the hash.
const LEGACY_PRICES_TAG: u64 = 0xB11;
pub(crate) struct Fnv1a(u64);

impl Fnv1a {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    pub(crate) fn new() -> Self {
        Self(Self::OFFSET)
    }

    pub(crate) fn write_u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(Self::PRIME);
        }
    }

    pub(crate) fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_press_arrival_round_is_part_of_the_state_hash() {
        let cold = SimState::mission(TileGrid::new(1, 1, 1), 1, Battle::new(Vec::new()), 0);
        let mut dispatched = cold.clone();
        dispatched.press_due = Some(99);
        assert_ne!(state_hash(&cold), state_hash(&dispatched));
    }
}
