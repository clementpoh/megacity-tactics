//! What a unit's equipment does in a fight (ADR 0024). A unit with no loadout is an enemy,
//! or an agent from before loadouts: it has the basic melee attack, and an agent also has
//! the baton.
use super::*;
use crate::equipment::{Armour, BULK_STEP, Loadout, Secondary, UNARMED_DAMAGE};
use crate::ranged::Weapon;

impl Unit {
    pub fn with_loadout(mut self, loadout: Loadout) -> Self {
        self.equip(loadout);
        self
    }

    pub(super) fn equip(&mut self, loadout: Loadout) {
        self.weapon = Some(loadout.main.weapon());
        self.armour = loadout.armour.points();
        self.heavy_armour = loadout.armour == Armour::Plate;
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

    pub(super) fn bulk(&self) -> u16 {
        match self.loadout {
            Some(l) if l.armour == Armour::Plate => BULK_STEP,
            _ => 0,
        }
    }

    /// Take `damage` on the armour first. Returns what is left for hit points.
    pub(super) fn soak(&mut self, damage: u16, effects: &mut ActionEffects) -> u16 {
        let soaked = self.armour.min(damage);
        if soaked > 0 {
            self.armour -= soaked;
            effects.events.push(Event::ArmourHit {
                unit: self.id,
                soaked,
                left: self.armour,
            });
        }
        damage - soaked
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
