//! A downed agent keeps a tile and an initiative entry until death or recovery.
#[cfg(test)]
mod tests;
use super::*;
use crate::soldiers::{BLEED_OUT_TURNS, Down, Lineup, STABILISE_AP, Soldier, WAKE_HP, WAKE_TURNS};

impl Unit {
    pub fn soldier(&self) -> Option<Soldier> {
        self.soldier
    }
    pub fn down(&self) -> Option<Down> {
        self.down
    }
    pub fn hits(&self) -> u8 {
        self.hits
    }
    pub(crate) fn practice(&self) -> crate::soldiers::Proficiency {
        self.practice
    }
    pub fn was_downed(&self) -> bool {
        self.wounded
    }
}

impl Battle {
    pub fn lineup(&self) -> Option<Lineup> {
        self.lineup
    }
    pub(crate) fn deploy(&mut self, lineup: Lineup) {
        self.lineup = Some(lineup);
        // The lead slot always exists and starts first. Keep the map's spawn order.
        self.units.retain_mut(|(unit, _)| {
            if unit.side != Side::Squad {
                return true;
            }
            let Some(soldier) = lineup.at(unit.id) else {
                self.round.remove(unit.id);
                return false;
            };
            unit.hp += u16::from(soldier.toughness);
            unit.soldier = Some(soldier);
            unit.deeds = lineup.tracks_knacks().then_some(soldier.knacks);
            true
        });
    }

    pub(super) fn lethal(&mut self, id: UnitId, effects: &mut ActionEffects) {
        if let Some((u, ap)) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id && u.soldier.is_some() && u.down.is_none())
        {
            *ap = Ap::empty();
            u.hp = 0;
            u.reactions = 0;
            u.wounded = true;
            u.conditions.retain(|c| c.status != Status::KnockedDown);
            u.down = Some(Down::Bleeding(BLEED_OUT_TURNS));
            effects.events.push(Event::Bleeding { unit: id });
            if self.active() == Some(id) {
                self.round.finish_turn();
            }
        } else {
            self.remove(id, effects)
        }
    }

    pub(super) fn stabilise_civilian(
        &mut self,
        grid: &TileGrid,
        unit: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        self.require_active(unit)?;
        let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
        if actor.side != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        let patient = self
            .crowd
            .get(civilian)
            .ok_or(BattleError::UnknownCivilian)?;
        if patient.carrier() != Some(unit) && !in_melee_reach(grid, actor.pos, patient.pos()) {
            return Err(BattleError::NotAdjacent);
        }
        let ap = self
            .ap_of(unit)
            .spend(STABILISE_AP * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        if !self.crowd.stabilise(civilian) {
            return Err(BattleError::Unavailable);
        }
        self.set_ap(unit, ap);
        Ok(())
    }

    pub(super) fn stabilise(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        target: UnitId,
    ) -> Result<(), BattleError> {
        self.require_active(unit)?;
        let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
        let patient = self.unit(target).ok_or(BattleError::UnknownUnit)?;
        if actor.side != Side::Squad || patient.side != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        if !matches!(patient.down, Some(Down::Bleeding(_))) {
            return Err(BattleError::Unavailable);
        }
        if !in_melee_reach(grid, actor.pos, patient.pos) {
            return Err(BattleError::NotAdjacent);
        }
        let medic = actor.has_knack(Knack::Medic);
        let ap = self
            .ap_of(unit)
            .spend(STABILISE_AP * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(unit, ap);
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == unit) {
            u.record_deed(Knack::Medic);
        }
        effects.events.push(Event::Stabilised { unit, target });
        if let Some((p, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            if medic {
                p.down = None;
                p.hp = WAKE_HP;
                effects.events.push(Event::Woke { unit: target });
            } else {
                p.down = Some(Down::Unconscious(WAKE_TURNS));
            }
        }
        Ok(())
    }

    pub(super) fn skip_down(&mut self, id: UnitId, effects: &mut ActionEffects) -> bool {
        let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) else {
            return false;
        };
        match u.down {
            None => return false,
            Some(Down::Bleeding(1)) => {
                self.remove(id, effects);
                return true;
            }
            Some(Down::Unconscious(1)) => {
                u.down = None;
                u.hp = WAKE_HP;
                effects.events.push(Event::Woke { unit: id });
            }
            Some(Down::Bleeding(n)) => u.down = Some(Down::Bleeding(n - 1)),
            Some(Down::Unconscious(n)) => u.down = Some(Down::Unconscious(n - 1)),
        }
        self.round.finish_turn();
        true
    }
}
