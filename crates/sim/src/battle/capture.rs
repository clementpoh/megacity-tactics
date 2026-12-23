//! Taking an enemy alive (ADR 0027): a non-lethal last hit leaves it unconscious, and
//! restraining it keeps it down until the mission ends.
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

impl Battle {
    /// Everyone still down when the squad holds the field comes in with it, restrained or
    /// not. A squad that leaves standing enemies behind leaves its captives too.
    pub fn captives(&self) -> Vec<Captive> {
        if self.outcome().is_none() || !self.holds_field() {
            return Vec::new();
        }
        self.units()
            .filter(|u| u.side == Side::Enemy && u.down.is_some())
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
        if victim.down == Some(Down::Restrained) {
            return Err(BattleError::Unavailable);
        }
        let (from, at) = actor.contact(grid, victim).ok_or(BattleError::OutOfRange)?;
        let hp = victim.hp;
        let impact = victim.impact_damage(from, SUBDUE_DAMAGE);
        let already_down = victim.down.is_some();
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
        if !already_down {
            if impact > 0 {
                self.assist(id, target);
            }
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

    /// Put an enemy out, or restart the count of one that is already out.
    pub(super) fn knock_out(&mut self, id: UnitId, effects: &mut ActionEffects) {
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
        Ok(())
    }
}
