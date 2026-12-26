//! Kneeling (ADR 0052): steadier and a smaller target, but slow to leave and easy to hit
//! up close. The posture is a condition, so a battle where nobody kneels hashes as before.
use super::*;

/// What going down on one knee costs, in AP.
pub const KNEEL_AP: u16 = 1;
/// What standing up again costs, in quarter-points: half an AP. A walk includes it.
pub const RISE_UNITS: u16 = UNITS_PER_AP / 2;

impl Unit {
    pub fn kneeling(&self) -> bool {
        self.conditions.iter().any(|c| c.status == Status::Kneeling)
    }

    pub(super) fn clear_kneel(&mut self) {
        self.conditions.retain(|c| c.status != Status::Kneeling);
    }
}

impl Battle {
    /// What a unit pays to stand before it walks: nothing unless it is
    /// kneeling, and nothing for a Steady agent.
    pub fn rise_units(&self, id: UnitId) -> u16 {
        if self
            .unit(id)
            .is_some_and(|u| u.kneeling() && !u.has_knack(Knack::Steady))
        {
            RISE_UNITS
        } else {
            0
        }
    }

    /// What going down on one knee costs `id`: nothing for a Steady agent.
    pub fn kneel_units(&self, id: UnitId) -> u16 {
        if self.unit(id).is_some_and(|u| u.has_knack(Knack::Steady)) {
            0
        } else {
            KNEEL_AP * UNITS_PER_AP
        }
    }

    pub(super) fn clear_kneel(&mut self, id: UnitId) {
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.clear_kneel();
        }
    }

    /// Orders that need both feet. A walk stands the agent up as part of its cost.
    pub(super) fn check_posture(&self, command: Command) -> Result<(), BattleError> {
        let (Command::Shove { unit, .. }
        | Command::Judo { unit, .. }
        | Command::Swap { unit, .. }
        | Command::Climb { unit, .. }
        | Command::Leap { unit, .. }
        | Command::Drop { unit, .. }
        | Command::PullCivilian { unit, .. }
        | Command::CarryCivilian { unit, .. }
        | Command::CarryAgent { unit, .. }
        | Command::LiftGoods { unit }) = command
        else {
            return Ok(());
        };
        if self.unit(unit).is_some_and(Unit::kneeling) {
            Err(BattleError::Kneeling)
        } else {
            Ok(())
        }
    }

    pub(super) fn kneel(&mut self, e: &mut ActionEffects, id: UnitId) -> Result<(), BattleError> {
        let (_, left) = self.terrain_actor(id, self.kneel_units(id))?;
        if self.unit(id).is_some_and(Unit::kneeling) {
            return Err(BattleError::Unavailable);
        }
        self.set_ap(id, left);
        self.add_condition(id, Status::Kneeling, 1)?;
        e.events.push(Event::Knelt { unit: id });
        Ok(())
    }

    pub(super) fn rise(&mut self, e: &mut ActionEffects, id: UnitId) -> Result<(), BattleError> {
        let (_, left) = self.terrain_actor(id, self.rise_units(id))?;
        if !self.unit(id).is_some_and(Unit::kneeling) {
            return Err(BattleError::Unavailable);
        }
        self.set_ap(id, left);
        self.clear_kneel(id);
        e.events.push(Event::Rose { unit: id });
        Ok(())
    }
}
