//! Taking an enemy alive (ADR 0027): a non-lethal last hit leaves it unconscious, and
//! restraining it keeps it down until the mission ends. Civilians can be knocked out and
//! restrained too, but they are always released and never become captives.
use super::*;
use crate::catalogue::Encounters;
use crate::soldiers::{Down, RESTRAIN_AP, WAKE_TURNS};

/// The stun baton (ADR 0024). An agent without a loadout has one too.
pub const SUBDUE_AP: u16 = 2;
pub const SUBDUE_DAMAGE: u16 = 3;

/// An enemy the squad brought in alive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Captive {
    pub unit: UnitId,
    pub kind: UnitKind,
    /// A 2×2 body.
    pub large: bool,
}

impl Unit {
    /// Whether a sedative dart would put this unit to sleep.
    pub fn can_be_sedated(&self) -> bool {
        self.armour == 0
            && self.down != Some(Down::Restrained)
            && matches!(self.kind, UnitKind::Standard | UnitKind::Vatborn)
    }
}

impl Battle {
    /// Everyone still down when the squad holds the field comes in with it, restrained or
    /// not. A squad that leaves standing enemies behind leaves its captives too.
    pub fn captives(&self) -> Vec<Captive> {
        if self.outcome().is_none() || !self.holds_field() {
            return Vec::new();
        }
        self.units()
            .filter(|u| {
                u.side == Side::Enemy
                    && u.down.is_some()
                    && !(u.id == withdrawal::SURVIVOR && self.survivor().is_some())
            })
            .map(|u| Captive {
                unit: u.id,
                kind: u.kind,
                large: u.footprint == Footprint::Square,
            })
            .collect()
    }

    /// Counted at the end, because an unconscious enemy can still wake or be killed.
    pub(crate) fn reported_encounters(&self) -> Encounters {
        let mut encounters = self.encounters.clone();
        for captive in self.captives() {
            encounters.defeat(captive.kind);
        }
        encounters
    }

    pub(super) fn subdue(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        target: UnitId,
        hits: bool,
    ) -> Result<(), BattleError> {
        let (_, left) = self.terrain_actor(id, SUBDUE_AP * UNITS_PER_AP)?;
        let actor = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if !actor.has_baton() {
            return Err(BattleError::Unavailable);
        }
        let victim = self.unit(target).ok_or(BattleError::UnknownUnit)?;
        if victim.side != Side::Enemy {
            return Err(BattleError::FriendlyFire);
        }
        if victim.down == Some(Down::Restrained) || victim.is_shell() {
            return Err(BattleError::Unavailable);
        }
        let (from, at) = actor.contact(grid, victim).ok_or(BattleError::OutOfRange)?;
        let hp = victim.hp;
        let impact = victim.impact_damage(from, SUBDUE_DAMAGE);
        let already_down = victim.down.is_some();
        let takedown = self.takedown(grid, id, target);
        self.set_ap(id, left);
        face_target(&mut self.units, id, from, at);
        // As quiet and as visible as any other blow (ADR 0025).
        effects.acts.push(Act {
            at,
            noise: Noise::Quiet,
            seen: vec![from, at],
        });
        if !hits {
            effects.events.push(Event::Missed {
                attacker: id,
                target,
            });
            return Ok(());
        }
        if !already_down && (impact > 0 || takedown) {
            self.assist(id, target);
        }
        if !already_down && !takedown {
            let damage = hp.min(self.soak(target, impact, effects));
            effects.events.push(Event::Hit {
                attacker: id,
                target,
                damage,
            });
            if damage < hp {
                if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
                    u.hp -= damage;
                }
                return Ok(());
            }
        }
        self.knock_out(target, effects);
        Ok(())
    }

    /// A sedative dart that hit. It puts out a person or a Vatborn, and any armour left stops
    /// it (ADR 0058).
    pub(super) fn dart(&mut self, effects: &mut ActionEffects, id: UnitId, victim: &Unit) {
        let asleep = victim.can_be_sedated();
        effects.events.push(Event::Darted {
            attacker: id,
            target: victim.id,
            asleep,
        });
        if !asleep {
            return;
        }
        if victim.down.is_none() {
            self.assist(id, victim.id);
            if let Some((shooter, _)) = self
                .units
                .iter_mut()
                .find(|(u, _)| u.id == id && u.soldier.is_some())
            {
                shooter.hits = shooter.hits.saturating_add(1);
            }
        }
        self.knock_out(victim.id, effects);
    }

    /// Put an enemy out, or restart the count of one that is already out.
    pub(super) fn knock_out(&mut self, id: UnitId, effects: &mut ActionEffects) {
        if self.unit(id).is_some_and(Unit::is_shell) {
            return;
        }
        self.forget(id);
        if let Some((u, ap)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            *ap = Ap::empty();
            u.hp = 0;
            u.reactions = 0;
            u.haymaker = None;
            u.conditions
                .retain(|c| !matches!(c.status, Status::KnockedDown | Status::Prone));
            u.down = Some(Down::Unconscious(WAKE_TURNS));
            effects.events.push(Event::KnockedOut { unit: id });
        }
    }

    pub(super) fn restrain(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        target: UnitId,
    ) -> Result<(), BattleError> {
        let (_, left) = self.terrain_actor(id, RESTRAIN_AP * UNITS_PER_AP)?;
        let actor = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        let captive = self.unit(target).ok_or(BattleError::UnknownUnit)?;
        if captive.side != Side::Enemy || !matches!(captive.down, Some(Down::Unconscious(_))) {
            return Err(BattleError::Unavailable);
        }
        let (from, at) = actor
            .contact(grid, captive)
            .ok_or(BattleError::OutOfRange)?;
        self.set_ap(id, left);
        face_target(&mut self.units, id, from, at);
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            u.down = Some(Down::Restrained);
        }
        effects.events.push(Event::Restrained { unit: id, target });
        self.practise(id, Knack::QuietHands);
        Ok(())
    }

    /// Someone next to the agent on the same floor, and in nobody's arms.
    pub(super) fn civilian_in_reach(
        &self,
        grid: &TileGrid,
        from: GridPos,
        id: CivilianId,
    ) -> Result<&Civilian, BattleError> {
        let person = self.crowd.get(id).ok_or(BattleError::UnknownCivilian)?;
        if !in_melee_reach(grid, from, person.pos()) {
            return Err(BattleError::NotAdjacent);
        }
        if person.carrier().is_some() {
            return Err(BattleError::Unavailable);
        }
        Ok(person)
    }

    /// The baton on a member of the public. They see nothing while they are down, and it
    /// is an assault whoever they turn out to be.
    pub(super) fn subdue_civilian(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
        hits: bool,
    ) -> Result<(), BattleError> {
        const { assert!(SUBDUE_DAMAGE >= crate::civilians::CIVILIAN_HP) };
        let (from, left) = self.terrain_actor(id, SUBDUE_AP * UNITS_PER_AP)?;
        if !self.unit(id).is_some_and(Unit::has_baton) || self.crowd.legacy_injuries {
            return Err(BattleError::Unavailable);
        }
        let person = self.civilian_in_reach(grid, from, civilian)?;
        if matches!(person.down(), Some(Down::Bleeding(_) | Down::Restrained)) {
            return Err(BattleError::Unavailable);
        }
        let at = person.pos();
        self.set_ap(id, left);
        face_target(&mut self.units, id, from, at);
        effects.acts.push(Act {
            at,
            noise: Noise::Quiet,
            seen: vec![from, at],
        });
        effects.events.push(if hits {
            self.crowd.knock_out(civilian);
            Event::CivilianKnockedOut { at }
        } else {
            Event::CivilianMissed { unit: id, at }
        });
        Ok(())
    }

    pub(super) fn restrain_civilian(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(id, RESTRAIN_AP * UNITS_PER_AP)?;
        let person = self.civilian_in_reach(grid, from, civilian)?;
        if !matches!(person.down(), Some(Down::Unconscious(_))) {
            return Err(BattleError::Unavailable);
        }
        let at = person.pos();
        self.set_ap(id, left);
        face_target(&mut self.units, id, from, at);
        self.crowd.restrain(civilian);
        effects
            .events
            .push(Event::CivilianRestrained { unit: id, at });
        Ok(())
    }
}
