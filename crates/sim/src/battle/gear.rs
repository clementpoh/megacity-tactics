//! What a unit's equipment does in a fight (ADR 0024). A unit with no loadout is an enemy,
//! or an agent from before loadouts: it has the basic melee attack, and an agent also has
//! the baton. An enemy's gun and suit come from its employer (`patrol`).
use super::*;
use crate::equipment::{Armour, COAT_HIDES, HAMMER_DAMAGE, Loadout, Secondary, UNARMED_DAMAGE};
use crate::fog::SIGHT_RADIUS;
use crate::projects::{Briefing, Project};
use crate::ranged::Weapon;

impl Unit {
    pub fn with_loadout(mut self, loadout: Loadout) -> Self {
        self.equip(loadout);
        self
    }

    pub(super) fn equip(&mut self, loadout: Loadout) {
        let gun = loadout.main.weapon();
        self.hold(gun, gun.shots().unwrap_or(0));
        self.armour = loadout.armour.points();
        self.belt = loadout.belt;
        self.pack_uses = loadout.backpack.uses();
        self.heavy_armour = loadout.armour.is_heavy();
        self.loadout = Some(loadout);
    }

    /// Take up a gun with `shots` left in it. A heat cell never runs out (research H4).
    pub(super) fn hold(&mut self, weapon: Weapon, shots: u8) {
        let endless = weapon.electric && self.briefing.has(Project::HeatCell);
        let limited = (weapon.shots().is_some() || self.charter_kit) && !endless;
        self.weapon = Some(weapon);
        self.charge = limited.then_some(shots);
    }

    /// Shots left in the main weapon, or `None` if it never runs dry.
    pub fn charge(&self) -> Option<u8> {
        self.charge
    }

    pub fn loadout(&self) -> Option<Loadout> {
        self.loadout
    }

    /// Armour points left. They come off before hit points and never return in a mission.
    pub fn armour(&self) -> u16 {
        self.armour
    }

    /// The gun that `mode` fires, or `None` if it has no shots left.
    pub fn gun(&self, mode: ShotMode) -> Option<Weapon> {
        match mode {
            ShotMode::Sidearm if self.charter_kit && self.reserve_shots == 0 => None,
            ShotMode::Sidearm => self.loadout?.secondary.sidearm(),
            ShotMode::Quick | ShotMode::Standard | ShotMode::Aimed => {
                self.weapon.filter(|_| self.charge != Some(0))
            }
        }
    }

    /// An agent without a knife or a hammer strikes unarmed. It knocks out and never kills
    /// (ADR 0027).
    pub fn unarmed(&self) -> bool {
        self.loadout
            .is_some_and(|l| !matches!(l.secondary, Secondary::Knife | Secondary::Hammer))
    }

    pub fn has_blade(&self) -> bool {
        self.loadout.is_none_or(|l| l.secondary == Secondary::Knife)
    }

    /// What one blow does to a wall, door or prop.
    pub fn part_damage(&self) -> u16 {
        if self.kind == UnitKind::Borer {
            DIG_DAMAGE
        } else if self.has_hammer() {
            HAMMER_DAMAGE
        } else {
            self.melee_damage()
        }
    }

    pub fn has_hammer(&self) -> bool {
        self.hammer
            || self
                .loadout
                .is_some_and(|l| l.secondary == Secondary::Hammer)
    }

    pub fn has_shield(&self) -> bool {
        self.loadout
            .is_some_and(|l| l.secondary == Secondary::RiotShield)
    }

    /// Whether a riot shield is between this unit and a shooter at `from`: full cover, at any
    /// range, as long as its bearer stands and faces that way (ADR 0058).
    pub fn shielded_from(&self, from: GridPos) -> bool {
        let fallen = self
            .conditions
            .iter()
            .any(|c| matches!(c.status, Status::KnockedDown | Status::Prone));
        self.has_shield()
            && self.down.is_none()
            && !fallen
            && crate::fog::in_front_arc(self.pos, from, self.facing)
    }

    /// How close a horror has to be to notice this unit, in tiles (ADR 0058).
    pub fn notice_radius(&self) -> u16 {
        if self.suit() == Armour::WatchersCoat {
            SIGHT_RADIUS - COAT_HIDES
        } else {
            SIGHT_RADIUS
        }
    }

    pub fn melee_damage(&self) -> u16 {
        if let Some(damage) = self.pecks() {
            damage
        } else if self.unarmed() {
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

    /// Muscle grafts carry the weight of a bulky suit or gun (research H6).
    pub(super) fn bulk(&self) -> u16 {
        if self.grafted() {
            0
        } else {
            (self.suit().bulk() + self.loadout.map_or(0, |l| l.main.bulk())).saturating_sub(
                u16::from(self.charter_kit && self.soldier.is_some_and(|s| s.toughness >= 4)),
            )
        }
    }

    pub fn grafted(&self) -> bool {
        self.soldier.is_some_and(|s| s.grafted)
    }

    /// Live water does not knock this unit down (research H9).
    pub fn is_insulated(&self) -> bool {
        self.suit().is_sealed()
    }

    pub fn with_briefing(mut self, briefing: Briefing) -> Self {
        self.briefing = briefing;
        if briefing.has(Project::HeatCell) && self.weapon.is_some_and(|w| w.electric) {
            self.charge = None;
        }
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
