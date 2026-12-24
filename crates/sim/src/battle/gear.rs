//! What a unit's equipment does in a fight (ADR 0024). A unit with no loadout is an enemy,
//! or an agent from before loadouts: it has the basic melee attack, and an agent also has
//! the baton. An enemy's gun and suit come from its employer (`patrol`).
use super::*;
use crate::equipment::{Armour, Loadout, Secondary, UNARMED_DAMAGE};
use crate::projects::Briefing;
use crate::ranged::Weapon;

impl Unit {
    pub fn with_loadout(mut self, loadout: Loadout) -> Self {
        self.equip(loadout);
        self
    }

    pub(super) fn equip(&mut self, loadout: Loadout) {
        self.weapon = Some(loadout.main.weapon());
        self.armour = loadout.armour.points();
        self.belt = loadout.belt;
        self.heavy_armour = loadout.armour.is_heavy();
        self.loadout = Some(loadout);
    }

    pub fn loadout(&self) -> Option<Loadout> {
        self.loadout
    }

    /// Armour points left. They come off before hit points and never return in a mission.
    pub fn armour(&self) -> u16 {
        self.armour
    }

    /// The gun that `mode` fires.
    pub fn gun(&self, mode: ShotMode) -> Option<Weapon> {
        match mode {
            ShotMode::Sidearm => self.loadout?.secondary.sidearm(),
            ShotMode::Quick | ShotMode::Standard | ShotMode::Aimed => self.weapon,
        }
    }

    /// An agent without a knife strikes unarmed. It knocks out and never kills (ADR 0027).
    pub fn unarmed(&self) -> bool {
        self.loadout
            .is_some_and(|l| l.secondary != Secondary::Knife)
    }

    pub fn melee_damage(&self) -> u16 {
        if self.unarmed() {
            UNARMED_DAMAGE
        } else {
            ATTACK_DAMAGE
        }
    }

    pub fn has_baton(&self) -> bool {
        self.loadout.is_none_or(|l| l.secondary == Secondary::Baton)
    }

    /// The suit this unit has on, however worn down it is.
    pub fn suit(&self) -> Armour {
        self.loadout.map_or(self.worn, |l| l.armour)
    }

    pub(super) fn bulk(&self) -> u16 {
        self.suit().bulk()
    }

    /// Live water does not knock this unit down (research H9).
    pub fn is_insulated(&self) -> bool {
        self.suit().is_sealed()
    }

    pub fn with_briefing(mut self, briefing: Briefing) -> Self {
        self.briefing = briefing;
        self
    }

    /// Finished research this agent was taught before the mission.
    pub fn briefing(&self) -> Briefing {
        self.briefing
    }

    /// What a blow, shot or blast of `damage` would take off hit points, after armour.
    pub fn past_armour(&self, damage: u16) -> u16 {
        damage.saturating_sub(self.armour)
    }

    /// Take `damage` on the armour first. Returns what is left for hit points.
    pub(super) fn soak(&mut self, damage: u16, effects: &mut ActionEffects) -> u16 {
        let left = self.past_armour(damage);
        let soaked = damage - left;
        if soaked > 0 {
            self.armour -= soaked;
            effects.events.push(Event::ArmourHit {
                unit: self.id,
                soaked,
                left: self.armour,
            });
        }
        left
    }
}

impl Battle {
    pub(super) fn soak(&mut self, id: UnitId, damage: u16, effects: &mut ActionEffects) -> u16 {
        match self.units.iter_mut().find(|(u, _)| u.id == id) {
            Some((u, _)) => u.soak(damage, effects),
            None => damage,
        }
    }
}
