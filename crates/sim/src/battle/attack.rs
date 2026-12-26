//! Blows and shots: the chance, the roll and what it hits.
use super::*;

/// Replay decides the roll and carries the selected cover into resolution (ADR 0023).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AttackRoll {
    Hit,
    Miss { cover: Option<GridPos> },
    Stray(crate::ranged::Stray),
}

/// Ranged misses may stray. A reaction in melee never hits a bystander.
#[derive(Clone, Copy)]
pub(crate) enum Reaction {
    Melee(u8),
    Shot(ShotPreview),
}

impl Reaction {
    pub(crate) fn chance(self) -> u8 {
        match self {
            Self::Melee(chance) => chance,
            Self::Shot(preview) => preview.chance,
        }
    }
    pub(crate) fn cover(self) -> Option<GridPos> {
        match self {
            Self::Melee(_) => None,
            Self::Shot(preview) => preview.cover,
        }
    }
}

pub(super) enum PartHit {
    Cover,
    Direct,
    Stray,
}

#[derive(Clone, Copy)]
pub(super) enum Contact {
    Direct(Option<ShotMode>),
    Stray,
}

/// The chance, out of 100, that a melee attack from `attacker` lands on a target at
/// `target` facing `facing` and seeing `arc`. A front attack gets the base; a flank adds `FLANK_HIT_BONUS`.
/// A target with no facing (`All`) has no front, so it cannot be flanked.
pub fn hit_chance(
    attacker: GridPos,
    target: GridPos,
    facing: crate::fog::Facing,
    arc: crate::fog::Arc,
) -> u8 {
    if crate::fog::in_arc(target, attacker, facing, arc) {
        BASE_HIT_CHANCE
    } else {
        BASE_HIT_CHANCE.saturating_add(FLANK_HIT_BONUS).min(100)
    }
}

impl Battle {
    /// Chance and possible cover impact for a legal attack. Melee never hits cover.
    pub(crate) fn attack_preview(
        &self,
        grid: &TileGrid,
        command: Command,
    ) -> Option<(u8, Option<GridPos>)> {
        match command {
            Command::Shove { unit, at } | Command::Judo { unit, at, .. } => {
                let actor = self.unit(unit)?;
                if let Some(u) = self.occupant(at) {
                    Some((
                        hit_chance(actor.pos(), at, u.facing(), u.helmet().arc()),
                        None,
                    ))
                } else {
                    self.crowd.occupies(at).then_some((BASE_HIT_CHANCE, None))
                }
            }
            Command::ShootRail { unit, deck: at, .. } | Command::TerrainShot { unit, at } => {
                Some((crate::ranged::terrain_chance(self.unit(unit)?, at)?, None))
            }
            Command::ShootDrone { unit, owner } => {
                let at = *self.drones.get(&owner)?;
                Some((crate::ranged::terrain_chance(self.unit(unit)?, at)?, None))
            }
            Command::Attack { unit, target } | Command::Subdue { unit, target } => {
                let victim = self.unit(target)?;
                let (from, at) = self.unit(unit)?.contact(grid, victim)?;
                Some((victim.melee_chance(from, at), None))
            }
            Command::SubdueCivilian { .. } => Some((BASE_HIT_CHANCE, None)),
            Command::LegacyShoot { unit, target } => {
                crate::ranged::legacy_shot(grid, self.unit(unit)?, self.unit(target)?)
            }
            _ => {
                let (unit, target, mode) = command.unit_shot()?;
                let (preview, _) =
                    crate::ranged::shot_details(grid, self.unit(unit)?, self.unit(target)?, mode)?;
                Some((preview.chance, preview.cover))
            }
        }
    }

    pub(super) fn attack(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        target: UnitId,
        hits: bool,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        let attacker = self.unit(id).ok_or(BattleError::UnknownUnit)?.clone();
        let victim = self.unit(target).ok_or(BattleError::UnknownUnit)?.clone();
        if !attacker.side.hostile_to(victim.side) {
            return Err(BattleError::FriendlyFire);
        }
        if attacker.unarmed() && victim.down == Some(crate::soldiers::Down::Restrained) {
            return Err(BattleError::Unavailable);
        }
        let (from, at) = attacker
            .contact(grid, &victim)
            .ok_or(BattleError::OutOfRange)?;
        if attacker.haymaker.is_some_and(|cell| !victim.occupies(cell)) {
            return Err(BattleError::OutOfRange);
        }
        self.pay(id, u16::from(ATTACK_AP) * UNITS_PER_AP)?;
        self.face(id, from, at);
        // The cloned attacker retains the charge for this hit only.
        if attacker.haymaker.is_some() {
            self.set_haymaker(id, None);
        }
        // Melee is quiet, but seen, hit or miss (ADR 0025).
        effects.acts.push(Act {
            at,
            noise: Noise::Quiet,
            seen: vec![from, at],
        });
        // A miss spends the AP and deals nothing (ADR 0019): the roll is made by the caller.
        if !hits {
            if attacker.side == Side::Enemy && victim.side == Side::Squad && victim.down.is_none() {
                self.react(target);
                self.practise(target, Knack::Sidestep);
                if attacker.kind.is_horror()
                    && self.lineup.is_some_and(|l| l.tracks_uncanny_deeds())
                {
                    self.practise(target, Knack::Matador);
                }
                if victim.has_knack(Knack::Sidestep) {
                    self.field_skills.dodge.insert(target);
                }
            }
            effects.events.push(Event::Missed {
                attacker: id,
                target,
            });
            return Ok(());
        }
        if attacker.side == Side::Squad
            && victim.side == Side::Enemy
            && victim.down.is_none()
            && !victim.faces(at, from)
        {
            self.practise(id, Knack::Opportunist);
        }
        self.melee_hit(grid, effects, &attacker, &victim, from);
        Ok(())
    }

    pub(super) fn melee_hit(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        attacker: &Unit,
        victim: &Unit,
        from: GridPos,
    ) {
        let id = attacker.id;
        let target = victim.id;
        if attacker.unarmed() && victim.down.is_some() {
            self.knock_out(target, effects);
            return;
        }
        let impact = victim.impact_damage(from, self.blow_damage(attacker));
        if impact > 0 && attacker.side == Side::Squad && victim.hp > 0 {
            self.assist(id, target);
            if victim.side == Side::Enemy && attacker.has_blade() {
                self.practise(id, Knack::Knifework);
            }
        }
        let damage = if attacker.finds_gaps() {
            impact
        } else {
            self.soak(target, impact, effects)
        };
        let remaining = victim.hp.saturating_sub(damage);
        effects.events.push(Event::Hit {
            attacker: id,
            target,
            damage: victim.hp - remaining,
        });
        if remaining == 0 && attacker.unarmed() {
            self.knock_out(target, effects);
        } else if remaining == 0 {
            self.lethal(target, effects);
        } else if let Some(u) = self.unit_mut(target) {
            u.hp = remaining;
            // Armour stops the bruise, not the shove.
            if attacker.kind == UnitKind::Vatborn && impact > 0 {
                let tiles = self.punch_distance(attacker, victim);
                if tiles > 0 {
                    self.fling(grid, effects, from, target, tiles);
                }
            }
        }
    }

    /// What a melee hit by `attacker` does before armour.
    pub(super) fn blow_damage(&self, attacker: &Unit) -> u16 {
        let person = attacker.side == Side::Enemy && attacker.kind == UnitKind::Standard;
        if self.lighter_blows && person {
            PERSON_DAMAGE
        } else {
            attacker.melee_damage()
        }
    }

    /// Project an adjacent Vatborn hit without spending AP or drawing a roll.
    /// Like blast_motion, the view must filter the result through squad sight.
    pub fn vatborn_impact(
        &self,
        grid: &TileGrid,
        attacker: UnitId,
        target: UnitId,
    ) -> Option<Vec<Event>> {
        let a = self.unit(attacker)?;
        let victim = self.unit(target)?;
        if self.impact_rules == ImpactRules::Original
            || a.kind != UnitKind::Vatborn
            || a.haymaker.is_some_and(|cell| !victim.occupies(cell))
            || !a.side.hostile_to(victim.side)
            || a.down.is_some()
            || victim.down.is_some()
        {
            return None;
        }
        let (from, _) = a.contact(grid, victim)?;
        let mut projected = self.clone();
        let mut board = grid.clone();
        let mut effects = ActionEffects::default();
        projected.melee_hit(&mut board, &mut effects, a, victim, from);
        projected.resolve_hazards(&mut board, &mut effects);
        Some(effects.events)
    }

    pub(super) fn attack_part(
        &mut self,
        grid: &mut TileGrid,
        id: UnitId,
        at: GridPos,
    ) -> Result<Damage, BattleError> {
        self.require_active(id)?;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        let down = self.unit(id).is_some_and(|u| u.digs_down(grid, at));
        let from = self
            .unit(id)
            .and_then(|u| u.cells().find(|&p| down || in_melee_reach(grid, p, at)))
            .ok_or(BattleError::OutOfRange)?;
        if !grid.targetable(at) && !down {
            return Err(BattleError::NotTargetable);
        }
        self.pay(id, u16::from(ATTACK_AP) * UNITS_PER_AP)?;
        self.face(id, from, at);
        if down {
            // It lands on its back with nothing left to get up with.
            self.set_ap(id, Ap::empty());
        }
        let damage = self.unit(id).map_or(ATTACK_DAMAGE, Unit::part_damage);
        Ok(grid.damage_chain(at, damage))
    }

    /// `attack_part`, recording the damage and the noise it made.
    pub(super) fn attack_part_recording(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let by = self.unit(id).map(Unit::pos);
        let pipe = Self::worth_breaking(grid, at) && self.wrecking(id);
        let digging = self.unit(id).is_some_and(|u| u.kind == UnitKind::Borer);
        let damage = self.attack_part(grid, id, at)?;
        if digging {
            let through = damage
                .outcomes
                .first()
                .is_some_and(|(_, o)| matches!(o, DamageOutcome::Destroyed { .. }));
            effects.events.push(Event::Dug { at, through });
        }
        if pipe {
            effects.events.push(Event::Sabotage {
                unit: id,
                at,
                burst: !Self::worth_breaking(grid, at),
            });
        }
        effects.record(self.round_number, by, damage);
        Ok(())
    }

    pub(super) fn resolve_shot(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        victim: &Unit,
        roll: AttackRoll,
        mode: Option<ShotMode>,
    ) -> Result<(), BattleError> {
        let target = victim.id;
        let at = crate::ranged::target_cell(
            grid,
            self.unit(id).ok_or(BattleError::UnknownUnit)?,
            victim,
        );
        let (from, damage) = self.fire(grid, effects, id, at, mode, Some(victim))?;
        if roll != AttackRoll::Hit {
            effects.events.push(Event::Missed {
                attacker: id,
                target,
            });
        }
        let gun = self.unit(id).and_then(|u| u.gun(mode.unwrap_or_default()));
        if gun.is_some_and(|g| g.sedative) {
            if roll == AttackRoll::Hit {
                self.dart(effects, id, victim);
            }
            return Ok(());
        }
        use crate::ranged::Stray;
        if self.carries_current(id, mode) {
            let struck = self.earths(roll, victim);
            Self::discharge(grid, effects, &struck);
        }
        match roll {
            AttackRoll::Hit => {
                let push = self
                    .unit(id)
                    .and_then(|u| u.gun(mode.unwrap_or_default()))
                    .map_or(0, |gun| gun.push_at(crate::ranged::distance(from, at)));
                self.hit_unit(effects, id, victim, damage, Contact::Direct(mode));
                self.drive_back(grid, effects, from, target, push);
            }
            AttackRoll::Miss { cover: Some(at) } => {
                self.impact(grid, effects, from, at, damage, PartHit::Cover)
            }
            AttackRoll::Stray(Stray::Part(at)) => {
                self.impact(grid, effects, from, at, damage, PartHit::Stray)
            }
            AttackRoll::Stray(Stray::Civilian(at)) => {
                self.crowd.injure(&[at], from, damage);
                effects.events.push(Event::StrayCivilian { at });
            }
            AttackRoll::Stray(Stray::Combatant(_, other)) => {
                if let Some(other) = self.unit(other).cloned() {
                    self.hit_unit(effects, id, &other, damage, Contact::Stray);
                }
            }
            AttackRoll::Miss { cover: None } | AttackRoll::Stray(Stray::Lost) => {}
        }
        Ok(())
    }

    /// Watch has already paid the standard cost when the turn ended.
    pub(super) fn fire(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
        mode: Option<ShotMode>,
        victim: Option<&Unit>,
    ) -> Result<(GridPos, u16), BattleError> {
        let actor = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        let from = actor.pos;
        // A teammate's eyes help with a chosen shot, never with a reaction.
        let weapon = match (mode, victim) {
            (Some(mode), Some(victim)) => crate::ranged::aim_at(grid, self, actor, victim, mode),
            _ => crate::ranged::sight_with(grid, actor, to, mode.unwrap_or_default()),
        }
        .map_err(|_| BattleError::OutOfRange)?;
        if let Some(mode) = mode {
            let ap = self.price(id, mode.cost_for(weapon, actor))?;
            if mode == ShotMode::Quick
                && actor.quickdraw_ready()
                && let Some(u) = self.unit_mut(id)
            {
                u.quickdraw_used = true;
            }
            self.set_ap(id, ap);
        }
        if let Some(u) = self.unit_mut(id) {
            if mode == Some(ShotMode::Sidearm) && u.charter_kit {
                u.reserve_shots = u.reserve_shots.saturating_sub(1);
            } else if mode != Some(ShotMode::Sidearm) {
                u.charge = u.charge.map(|shots| shots.saturating_sub(1));
            }
        }
        self.face(id, from, to);
        effects.acts.push(Act {
            at: from,
            noise: weapon.noise(),
            seen: vec![from, to],
        });
        effects.gunfire = effects.gunfire.max(weapon.scrutiny());
        Ok((from, weapon.damage_at(crate::ranged::distance(from, to))))
    }

    pub(super) fn impact(
        &self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        from: GridPos,
        at: GridPos,
        amount: u16,
        cause: PartHit,
    ) {
        let Some(part) = grid.get(at) else { return };
        let kind = part.kind;
        let damage = part.hp.min(amount);
        let chain = grid.damage_chain(at, amount);
        let first = chain.outcomes.first().map(|(_, o)| o);
        let released = match first {
            Some(DamageOutcome::Destroyed { released, .. }) => released.map(|e| e.system),
            _ => None,
        };
        let impact = CoverImpact {
            at,
            kind,
            damage,
            destroyed: matches!(first, Some(DamageOutcome::Destroyed { .. })),
            released,
        };
        effects.events.push(match cause {
            PartHit::Cover => Event::HitCover(impact),
            PartHit::Direct => Event::ShotPart(impact),
            PartHit::Stray => Event::StrayPart(impact),
        });
        effects.record(self.round_number, Some(from), chain);
    }

    pub(super) fn hit_unit(
        &mut self,
        effects: &mut ActionEffects,
        attacker: UnitId,
        victim: &Unit,
        amount: u16,
        contact: Contact,
    ) {
        let target = victim.id;
        let impact = self.unit(attacker).map_or(amount, |actor| match contact {
            Contact::Direct(Some(mode)) => victim.shot_damage(actor, mode, amount),
            _ => victim.impact_damage(actor.pos, amount),
        });
        let damage = victim.hp.min(self.soak(target, impact, effects));
        // A shot that armour stops still landed.
        let landed = impact > 0 && victim.hp > 0;
        let organ_hit = landed
            && matches!(contact, Contact::Direct(Some(mode))
            if self.unit(attacker).is_some_and(|u| u.targets_heat_organ(victim, mode)));
        if landed {
            self.credit_shot(attacker, victim, contact, organ_hit);
        }
        effects.events.push(if matches!(contact, Contact::Stray) {
            Event::StrayUnit {
                at: victim.pos,
                target,
                damage,
                friendly: self
                    .unit(attacker)
                    .is_some_and(|u| !u.side.hostile_to(victim.side)),
            }
        } else {
            Event::Hit {
                attacker,
                target,
                damage,
            }
        });
        if victim.hp == damage {
            let lead = self.unit(attacker).is_some_and(|actor| {
                matches!(contact, Contact::Direct(Some(mode)) if victim.leads_flock(actor, mode))
            });
            if lead {
                effects.events.push(Event::Scattered {
                    unit: target,
                    cause: crate::events::Scatter::Lead,
                });
            }
            self.lethal(target, effects);
        } else if let Some(unit) = self.unit_mut(target) {
            unit.hp -= damage;
            if organ_hit {
                unit.kind = UnitKind::Stoker(HeatOrgan::Disabled);
            }
        }
    }

    /// What an agent learns from a shot that landed, armour or not.
    pub(super) fn credit_shot(
        &mut self,
        id: UnitId,
        victim: &Unit,
        contact: Contact,
        organ_hit: bool,
    ) {
        if victim.side == Side::Enemy {
            let learns = self.lineup.is_some_and(|l| l.tracks_proficiency());
            let specialises = self.lineup.is_some_and(|l| l.tracks_specialists());
            if let Some(shooter) = self.unit_mut(id).filter(|u| u.soldier.is_some()) {
                shooter.hits = shooter.hits.saturating_add(1);
                if let Contact::Direct(mode) = contact
                    && learns
                {
                    shooter.practice.record(mode);
                    match mode {
                        Some(ShotMode::Aimed) if specialises => {
                            // Give the rarer deed priority if both complete the last slot.
                            if organ_hit {
                                shooter.record_deed(Knack::Anatomist);
                            }
                            shooter.record_deed(Knack::Deadeye);
                        }
                        Some(ShotMode::Quick) => shooter.record_deed(Knack::Quickdraw),
                        None => shooter.record_deed(Knack::Sentinel),
                        _ => {}
                    }
                }
            }
            if let Contact::Direct(mode) = contact {
                if self.unit(id).is_some_and(Unit::kneeling) {
                    self.practise(id, Knack::Steady);
                }
                if mode.is_none() {
                    self.react(id);
                }
            }
        }
        if self.unit(id).is_some_and(|u| u.side == Side::Squad) {
            self.assist(id, victim.id);
        }
    }

    /// Whether a shot from `id` came from a cell carbine. Its last shot counts too.
    pub(super) fn carries_current(&self, id: UnitId, mode: Option<ShotMode>) -> bool {
        let gun = self.unit(id).and_then(Unit::weapon);
        mode != Some(ShotMode::Sidearm) && gun.is_some_and(|w| w.electric)
    }

    pub(super) fn discharge(grid: &mut TileGrid, effects: &mut ActionEffects, struck: &[GridPos]) {
        let pools = struck.iter().map(|&p| (p, grid.discharge(p)));
        if let Some((at, cells)) = pools.max_by_key(|&(_, cells)| cells)
            && cells > 0
        {
            effects.events.push(Event::WaterLive { at, cells });
        }
    }

    /// The cells that whatever this shot strikes stands on. Current from a cell carbine
    /// reaches the water there.
    pub(super) fn earths(&self, roll: AttackRoll, victim: &Unit) -> Vec<GridPos> {
        use crate::ranged::Stray;
        match roll {
            AttackRoll::Hit => victim.cells().collect(),
            AttackRoll::Stray(Stray::Combatant(at, other)) => self
                .unit(other)
                .map_or_else(|| vec![at], |u| u.cells().collect()),
            AttackRoll::Miss { cover: Some(at) }
            | AttackRoll::Stray(Stray::Part(at) | Stray::Civilian(at)) => vec![at],
            AttackRoll::Miss { cover: None } | AttackRoll::Stray(Stray::Lost) => Vec::new(),
        }
    }

    /// The water that a hit on whatever stands on `cells` would make live, for a forecast.
    /// Empty unless the gun that `mode` fires runs on a cell.
    pub fn live_water(
        &self,
        grid: &TileGrid,
        shooter: UnitId,
        mode: ShotMode,
        cells: impl IntoIterator<Item = GridPos>,
    ) -> Vec<GridPos> {
        let gun = self.unit(shooter).and_then(|u| u.gun(mode));
        if !gun.is_some_and(|g| g.electric) {
            return Vec::new();
        }
        let mut pool: Vec<_> = cells.into_iter().flat_map(|p| grid.pool_at(p)).collect();
        pool.sort_unstable();
        pool.dedup();
        pool
    }
}
