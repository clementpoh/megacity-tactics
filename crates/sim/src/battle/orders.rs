//! Carrying out a command, and everything that follows from one.
use super::*;

/// Decides a reaction: who shoots or strikes at whom, and how it goes.
type Roller<'a> = dyn FnMut(&Battle, &TileGrid, &Unit, &Unit, Reaction) -> AttackRoll + 'a;

impl Battle {
    /// Whether `command` would succeed, without applying it. For the view and the enemy
    /// AI, which need to ask before they act.
    pub fn check(&self, grid: &TileGrid, command: Command) -> Result<(), BattleError> {
        self.clone().apply(&mut grid.clone(), command).map(|_| ())
    }

    /// Apply a command. The map belongs to the caller (`SimState`). A battle reads it to
    /// check moves and what civilians can see, and changes it only through `TileGrid`'s
    /// rule-checked methods (ADR 0006, amended): `damage` when a unit attacks a part, and
    /// `tick_surfaces` in the environment phase at the end of each round. Every damage
    /// dealt is returned, in order, so the caller can tally collateral.
    ///
    /// Mission deployment resolves opening sightings. Only accepted orders
    /// can produce further sightings.
    pub fn apply(
        &mut self,
        grid: &mut TileGrid,
        command: Command,
    ) -> Result<Vec<DamageOutcome>, BattleError> {
        self.apply_with_hit(grid, command, true)
    }

    /// `apply`, with the attack's hit or miss already decided by the caller (ADR 0019).
    /// Every command goes through the same horror checks and game-over check; `hits` only
    /// matters to an attack, and `apply` passes `true`.
    pub fn apply_with_hit(
        &mut self,
        grid: &mut TileGrid,
        command: Command,
        hits: bool,
    ) -> Result<Vec<DamageOutcome>, BattleError> {
        let roll = if hits {
            AttackRoll::Hit
        } else {
            let cover = self
                .attack_preview(grid, command)
                .and_then(|(_, cover)| cover);
            AttackRoll::Miss { cover }
        };
        self.apply_recording_effects(grid, command, roll, |_, _, _, _, preview| {
            if hits {
                AttackRoll::Hit
            } else {
                AttackRoll::Miss {
                    cover: preview.cover(),
                }
            }
        })
        .map(|effects| effects.damage)
    }

    pub(crate) fn apply_recording_effects(
        &mut self,
        grid: &mut TileGrid,
        command: Command,
        roll: AttackRoll,
        mut reaction: impl FnMut(&Battle, &TileGrid, &Unit, &Unit, Reaction) -> AttackRoll,
    ) -> Result<ActionEffects, BattleError> {
        if let Command::FileTrial(choice) = command {
            self.file_trial(choice)?;
            return Ok(ActionEffects::default());
        }
        if self.outcome().is_some() {
            return Err(BattleError::BattleOver);
        }
        // Where everyone stood, or last stood before they fell.
        let mut before: Vec<(UnitId, GridPos)> = self.units().map(|u| (u.id, u.pos)).collect();
        let mut effects = ActionEffects::default();
        // A deliberate drop can itself incapacitate its actor before the
        // hazard queue runs. Ordinary end-turn commands have already advanced.
        let initial = self.active();
        let ferrymen = self.ferry_state(command);
        let start = self.before();
        self.check_hands(grid, command)?;
        self.check_posture(command)?;
        self.check_grapple(grid, command)?;
        let calm = self.before_blow(command);
        self.apply_command(grid, &mut effects, command, roll)?;
        if matches!(command, Command::Secure { .. } | Command::Abandon { .. }) {
            if self.lineup.is_some_and(|l| l.tracks_talents()) {
                self.credit_field_skills(grid, &effects, command);
            }
            return Ok(effects);
        }
        let actor = if command.can_fell_its_actor() {
            initial
        } else {
            self.active()
        };
        if let Command::Move { unit, to } = command
            && let Some(&(_, from)) = before.iter().find(|&&(id, _)| id == unit)
        {
            self.field_step(grid, &mut effects, unit, from, to, &mut reaction);
        }
        self.area_intent = self.intent_for(command);
        self.resolve_hazards(grid, &mut effects);
        self.area_intent = None;
        // A reaction may remove the creature the moment it enters view.
        self.observe_search(grid);
        self.answer_moves(grid, &mut effects, &mut before, initial, &mut reaction)?;
        if self.outcome().is_none() {
            if let Some(id) = self.active()
                && self.is_knocked_down(id)
            {
                self.skip_active_turn(grid, &mut effects);
            } else if actor != self.active() {
                self.advance_turn(grid, &mut effects);
            } else if let Some(id) = self.active() {
                // A drop or a reaction can put the acting unit on the ground.
                self.stand_if_ready(id, &mut effects);
            }
        }
        self.rouse(&effects.events, calm);
        self.arrive(grid, command);
        let finished = initial.filter(|_| command == Command::EndTurn);
        self.advance_raid(grid, finished, &mut effects);
        self.free_the_held(grid, &mut effects);
        self.land_drones();
        self.end_lasting();
        self.settle_goods(grid, initial, ferrymen, &mut effects);
        self.show_deaths(&before, &mut effects);
        self.alarm(grid, &mut effects);
        self.notice_horrors(grid);
        self.tram_casualties();
        self.observe(grid);
        self.scout(grid, initial);
        self.observe_organ(grid);
        self.record_sightings(grid);
        self.credit_streetcraft(grid, &effects, &start, command != Command::EndTurn);
        if self.lineup.is_some_and(|l| l.tracks_talents()) {
            self.credit_civic(grid, &effects, command);
            self.credit_field_skills(grid, &effects, command);
            self.credit_uncanny(grid, &effects, command);
            self.credit_pairs(grid, &effects, command, initial);
        }
        Ok(effects)
    }

    /// Let the watchers answer every move this command caused.
    fn answer_moves(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        before: &mut [(UnitId, GridPos)],
        initial: Option<UnitId>,
        reaction: &mut Roller,
    ) -> Result<(), BattleError> {
        // New arrivals from a chain reaction join the tail of this queue.
        // Each reaction spends a charge, so the queue is finite.
        let mut cursor = 0;
        while let Some(event) = effects.events.get(cursor).copied() {
            cursor += 1;
            if let Event::Bleeding { unit } = event {
                self.help_fallen_partner(grid, effects, unit);
            }
            let Event::Moved { unit, to } = event else {
                continue;
            };
            if self
                .unit(unit)
                .is_none_or(|u| u.pos != to || u.down.is_some())
            {
                continue;
            }
            if let Some((_, at)) = before.iter_mut().find(|(id, _)| *id == unit) {
                *at = to;
            }
            self.scout(grid, initial);
            // A creature shot on the way in was still seen.
            self.record_sightings(grid);
            self.fire_on_mover(grid, effects, unit, reaction)?;
        }
        Ok(())
    }

    /// Every watcher who can shoot at `unit` where it now stands does, the quickest first.
    fn fire_on_mover(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        reaction: &mut Roller,
    ) -> Result<(), BattleError> {
        // Resolve each watcher against the terrain left by the previous shot.
        // Defer advancing a killed mover's turn until damage has settled.
        let mut watchers: Vec<_> = self
            .units()
            .filter(|u| u.watching())
            .map(|u| (std::cmp::Reverse(u.initiative()), u.id()))
            .collect();
        watchers.sort_unstable();
        for (_, id) in watchers {
            let Some(mover) = self.unit(unit) else { break };
            if self.outcome().is_some() {
                break;
            }
            let Some(watcher) = self.unit(id) else {
                continue;
            };
            let Some(preview) = crate::ranged::reaction(grid, watcher, mover) else {
                continue;
            };
            let roll = reaction(self, grid, watcher, mover, Reaction::Shot(preview));
            let impact_cell = crate::ranged::target_cell(grid, watcher, mover);
            let victim = mover.clone();
            let remaining = watcher.reactions.saturating_sub(1);
            self.set_watch(id, remaining);
            effects.events.push(Event::Reaction {
                unit: id,
                target: unit,
                at: impact_cell,
                chance: preview.chance,
            });
            self.resolve_shot(grid, effects, id, &victim, roll, None)?;
            self.resolve_hazards(grid, effects);
        }
        Ok(())
    }

    /// An agent who got somewhere counts as having been there.
    fn arrive(&mut self, grid: &mut TileGrid, command: Command) {
        for unit in command.arrivals().into_iter().flatten() {
            let Some(actor) = self
                .unit(unit)
                .filter(|u| u.side() == Side::Squad && u.down.is_none())
            else {
                continue;
            };
            let at = actor.pos();
            self.objective.visit(unit, at);
            if let Some(search) = &mut self.objective.search {
                search.visit(grid, at);
            }
            self.visit_ward(at);
            self.visit_clock(at);
            self.visit_lift(grid, at);
            self.visit_reception(at);
        }
    }

    /// A unit dying is violence to anyone who sees where it fell (ADR 0025).
    fn show_deaths(&self, before: &[(UnitId, GridPos)], effects: &mut ActionEffects) {
        for &(id, pos) in before {
            if self.unit(id).is_none()
                && self.safe_agent(id).is_none()
                && !self.walked_out.contains(&id)
                && !self.trial().is_some_and(|w| w.escaped().contains(&id))
            {
                effects.acts.push(Act {
                    at: pos,
                    noise: Noise::Quiet,
                    seen: vec![pos],
                });
            }
        }
    }

    pub(super) fn apply_command(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        command: Command,
        roll: AttackRoll,
    ) -> Result<(), BattleError> {
        if let Some((unit, target, mode)) = command.aimed_at()
            && let Some(copy) = self.stand_in(target)
        {
            return self.strike_stand_in(grid, effects, unit, copy, mode);
        }
        let hit = roll == AttackRoll::Hit;
        match command {
            Command::Passage { unit, order } => self.tap_order(unit, order),
            Command::Trial { unit, order } => self.trial_order(grid, unit, order),
            Command::FileTrial(_) => Err(BattleError::Unavailable),
            Command::CarryAgent { unit, target } => self.carry_agent(grid, unit, target),
            Command::SetDownAgent { unit, to } => self.lower_agent(grid, unit, to),
            Command::Extract { unit } => self.extract(grid, effects, unit),
            Command::Secure { unit } => self.close_operation(unit, true),
            Command::Abandon { unit } => self.close_operation(unit, false),
            Command::Shove { unit, at } => self.shove(grid, effects, unit, (at, None), hit),
            Command::Judo { unit, at, to } => self.judo(grid, effects, unit, (at, to), hit),
            Command::Drop { unit, to } => self.drop_from(grid, effects, unit, to),
            Command::BreakRail { unit, deck, to } => self.break_rail(grid, effects, unit, deck, to),
            Command::ShootRail { unit, deck, to } => {
                self.shoot_rail(grid, effects, unit, (deck, to), hit)
            }
            Command::Interact { unit, at } => self.interact(grid, effects, unit, at),
            Command::Move { unit, to } => self.walk(grid, effects, unit, to),
            Command::Attack { unit, target } => self
                .require_up(unit)
                .and_then(|()| self.attack(grid, effects, unit, target, hit)),
            Command::Subdue { unit, target } => self.subdue(grid, effects, unit, target, hit),
            Command::Restrain { unit, target } => self.restrain(grid, effects, unit, target),
            Command::SubdueCivilian { unit, civilian } => {
                self.subdue_civilian(grid, effects, unit, civilian, hit)
            }
            Command::RestrainCivilian { unit, civilian } => {
                self.restrain_civilian(grid, effects, unit, civilian)
            }
            Command::Shoot { unit, target }
            | Command::QuickShot { unit, target }
            | Command::AimedShot { unit, target }
            | Command::SidearmShot { unit, target }
            | Command::LegacyShoot { unit, target } => {
                let mode = command
                    .unit_shot()
                    .map_or(ShotMode::Standard, |(_, _, mode)| mode);
                self.shoot(grid, effects, unit, target, mode, roll)
            }
            Command::Throw { unit, at } => self.throw(grid, effects, unit, at),
            Command::PlaceCharge { unit, at } => {
                self.place(grid, effects, unit, at, Belt::BreachingCharge)
            }
            Command::PlaceShaped { unit, at } => {
                self.place(grid, effects, unit, at, Belt::ShapedCharge)
            }
            Command::Gag { unit, civilian } => self.gag(grid, effects, unit, civilian),
            Command::Fly { unit, to } => self.fly(grid, effects, unit, to),
            Command::ShootDrone { unit, owner } => {
                self.shoot_drone(grid, effects, unit, owner, roll)
            }
            Command::Chalk { unit, at } => self.mark_doorway(grid, effects, unit, at),
            Command::Stun { unit } => self.stun(grid, effects, unit),
            Command::Seal { unit, at } => self.seal(grid, effects, unit, at),
            Command::Project { unit, at } => self.project(grid, effects, unit, at),
            Command::PlayLitany { unit } => self.play_litany(effects, unit),
            Command::PlaceHomeCharge { unit, at } => {
                self.place(grid, effects, unit, at, Belt::HomeCharge)
            }
            Command::Cut { unit, at } => self.cut(grid, effects, unit, at),
            Command::Leap { unit, to } => self.leap(grid, effects, unit, to),
            Command::TurnKey { unit, at, flow } => self.turn_key(grid, effects, unit, at, flow),
            Command::PlaceKeystone { unit, at, storey } => {
                self.place_keystone(grid, effects, unit, at, storey)
            }
            Command::Stim { unit, target } => self.stim(grid, effects, unit, target),
            Command::Take { unit, at, item } => self.take(grid, effects, unit, at, item),
            Command::Heal { unit, target } => self.heal(grid, effects, unit, target),
            Command::HealCivilian { unit, civilian } => {
                self.heal_civilian(grid, effects, unit, civilian)
            }
            Command::Toss { unit, at, item } => self.toss(grid, effects, unit, at, item),
            Command::Hail { unit } => self.hail(effects, unit),
            Command::Reload { unit } => self.reload(effects, unit),
            Command::Dose { unit } => self.dose(effects, unit),
            Command::LiftGoods { unit } => self.lift_goods(grid, effects, unit),
            Command::LowerGoods { unit } => self.lower_goods(effects, unit),
            Command::Kneel { unit } => self.kneel(effects, unit),
            Command::Stand { unit } => self.rise(effects, unit),
            Command::Watch { unit } => self.go_on_guard(grid, effects, unit),
            Command::ShootPart { unit, at } | Command::TerrainShot { unit, at } => {
                // Older recordings hold shots that could not miss a part.
                let lands = hit || matches!(command, Command::ShootPart { .. });
                self.shoot_part(grid, effects, unit, at, (hit, lands))
            }
            Command::AttackPart { unit, at } => {
                self.require_up(unit)?;
                self.attack_part_recording(grid, effects, unit, at)
            }
            Command::Delay { unit } => self.delay(grid, effects, unit),
            Command::Talent {
                unit,
                knack,
                at,
                choice,
            } => self.talent(grid, effects, unit, (knack, at, choice)),
            Command::DelayAfter { unit, after } => self.delay_after(grid, effects, unit, after),
            Command::Swap { unit, target } => self.swap(grid, effects, unit, target),
            Command::Climb { unit, to } => self.climb(grid, effects, unit, to),
            Command::Swoop { unit, to } => self.swoop(grid, effects, unit, to),
            Command::Shelter { unit, civilian } => self.shelter(grid, effects, unit, civilian),
            Command::LeadPress { unit, civilian } => self.lead_press(grid, effects, unit, civilian),
            Command::Turn { unit, facing } => self.turn(unit, facing),
            Command::PullCivilian { unit, civilian } => self.pull(grid, effects, unit, civilian),
            Command::CarryCivilian { unit, civilian } => {
                if self.unit(unit).is_some_and(|u| u.side == Side::Enemy) {
                    self.take_hold(grid, effects, unit, civilian)
                } else {
                    self.pick_up(grid, unit, civilian)
                }
            }
            Command::SetDownCivilian { unit, to } => self.set_down(grid, unit, to),
            Command::StabiliseCivilian { unit, civilian } => {
                self.stabilise_civilian(grid, unit, civilian)
            }
            Command::Stabilise { unit, target } => self.stabilise(grid, effects, unit, target),
            Command::Evacuate { unit, civilian } => self.evacuate(grid, effects, unit, civilian),
            Command::Ignite { unit } => self.add_condition(unit, Status::Burning, BURN_TURNS),
            Command::KnockDown { unit } => self.knock_down(grid, effects, unit),
            Command::EndTurn => {
                self.end_turn(grid, effects);
                Ok(())
            }
        }
    }

    fn shoot_rail(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        (deck, to): (GridPos, GridPos),
        hit: bool,
    ) -> Result<(), BattleError> {
        self.terrain_actor(unit, 0)?;
        if grid.rail_hp(deck, to) == 0 {
            return Err(BattleError::Unavailable);
        }
        let (from, damage) =
            self.fire(grid, effects, unit, deck, Some(ShotMode::Standard), None)?;
        if hit {
            effects.part_damage(deck, Some(from), grid.strike_rail(deck, to, damage));
            effects.events.push(Event::Rail { at: deck });
        } else {
            effects.events.push(Event::TerrainMiss { unit, at: deck });
        }
        Ok(())
    }

    fn walk(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        self.require_up(unit)?;
        let knelt = self.unit(unit).is_some_and(Unit::kneeling);
        let from = self.unit(unit).map(Unit::pos);
        self.move_unit(grid, unit, to, 0)?;
        let to = self.unfold(grid, unit, to);
        if let Some(at) = from.filter(|&p| grid.device(p) == Some(crate::grid::Device::Door)) {
            effects.left_door = Some((unit, at));
        }
        if knelt {
            effects.events.push(Event::Rose { unit });
        }
        effects.events.push(Event::Moved { unit, to });
        self.step_onto_surface(grid, effects, unit);
        Ok(())
    }

    /// In a Fold, an agent who walks into one door comes out at another (ADR 0062). Returns
    /// where they stand.
    fn unfold(&mut self, grid: &mut TileGrid, unit: UnitId, at: GridPos) -> GridPos {
        if self.unit(unit).is_none_or(|u| u.side != Side::Squad) {
            return at;
        }
        let Some(exit) = self.folded_exit(grid, at) else {
            return at;
        };
        if grid.walk_door(exit) {
            grid.change_door(exit);
        }
        if let Some(u) = self.unit_mut(unit) {
            u.pos = exit;
        }
        self.follow_passengers(unit, exit);
        exit
    }

    /// Pay for a shot now and spend the rest of the turn waiting for something to shoot at.
    fn go_on_guard(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
    ) -> Result<(), BattleError> {
        self.require_up(unit)?;
        self.require_active(unit)?;
        let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
        let weapon = actor.weapon().ok_or(BattleError::Unavailable)?;
        if actor.gun(ShotMode::Standard).is_none() {
            return Err(BattleError::EmptyCell);
        }
        let capacity = actor.guard_capacity();
        self.pay(unit, ShotMode::Standard.ap_units(weapon))?;
        self.set_watch(unit, capacity);
        effects.events.push(Event::Watching { unit });
        self.end_turn(grid, effects);
        Ok(())
    }

    fn shoot(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        target: UnitId,
        mode: ShotMode,
        roll: AttackRoll,
    ) -> Result<(), BattleError> {
        self.require_up(unit)?;
        self.require_active(unit)?;
        let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
        let victim = self.unit(target).ok_or(BattleError::UnknownUnit)?.clone();
        if !actor.side.hostile_to(victim.side) {
            return Err(BattleError::FriendlyFire);
        }
        // Nothing to add to someone already tied up.
        if victim.down == Some(crate::soldiers::Down::Restrained)
            && self
                .unit(unit)
                .and_then(|u| u.gun(mode))
                .is_some_and(|g| g.sedative)
        {
            return Err(BattleError::Unavailable);
        }
        self.resolve_shot(grid, effects, unit, &victim, roll, Some(mode))
    }

    fn shoot_part(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        at: GridPos,
        (hit, lands): (bool, bool),
    ) -> Result<(), BattleError> {
        self.require_up(unit)?;
        self.require_active(unit)?;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        if !grid.targetable(at) {
            return Err(BattleError::NotTargetable);
        }
        let (from, damage) = self.fire(grid, effects, unit, at, Some(ShotMode::Standard), None)?;
        if hit && self.carries_current(unit, None) {
            Self::discharge(grid, effects, &[at]);
        }
        if lands {
            self.impact(grid, effects, from, at, damage, PartHit::Direct);
        } else {
            effects.events.push(Event::TerrainMiss { unit, at });
        }
        Ok(())
    }

    fn talent(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        (knack, at, choice): (Knack, GridPos, u8),
    ) -> Result<(), BattleError> {
        self.require_active(unit)?;
        self.require_up(unit)?;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        if knack.shared() {
            return self.pair_order(grid, effects, unit, knack, at, choice);
        }
        if !self.trained(unit, knack) {
            return Err(BattleError::Untrained);
        }
        match knack {
            Knack::Plumber
            | Knack::LiveWire
            | Knack::Doorman
            | Knack::FurnitureMover
            | Knack::Locksmith
            | Knack::Improviser
            | Knack::FamiliarFace
            | Knack::TrafficWarden
            | Knack::SteadyVoice => self.civic_order(grid, effects, unit, knack, at, choice),
            Knack::Matador if choice == 0 => self.matador(grid, effects, unit, at),
            _ => self.field_order(grid, effects, unit, knack, at, choice),
        }
    }
}
