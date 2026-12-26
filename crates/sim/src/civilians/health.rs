//! Civilian injuries and recovery use the squad's timers, once per civilian phase.
use super::*;
use crate::{
    battle::{BURN_DAMAGE, BURN_TURNS},
    soldiers::{BLEED_OUT_TURNS, Down, WAKE_HP, WAKE_TURNS},
};

pub const CIVILIAN_HP: u16 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Health {
    Active(u16),
    Down(Down),
    Dead,
    LegacyHurt,
}

impl Civilian {
    pub fn carrier(&self) -> Option<UnitId> {
        self.carrier
    }

    pub fn threatened_by_fire(&self, grid: &TileGrid) -> bool {
        self.fire_turns(grid) > 0
    }

    pub fn hp(&self) -> u16 {
        match self.health {
            Health::Active(hp) => hp,
            Health::LegacyHurt => CIVILIAN_HP,
            _ => 0,
        }
    }

    pub fn down(&self) -> Option<Down> {
        match self.health {
            Health::Down(d) => Some(d),
            _ => None,
        }
    }

    /// Hurt at any time, treated or not. An injury makes news even once it is dressed.
    pub fn is_hurt(&self) -> bool {
        self.treated || self.health != Health::Active(CIVILIAN_HP)
    }

    pub fn burning(&self) -> u8 {
        self.burning
    }

    /// Display the deadline in civilian phases, including current fire exposure.
    /// Each burn consumes one extra bleed tick, up to half the remaining ticks.
    pub fn care_deadline(&self, grid: &TileGrid) -> Option<Down> {
        match self.down()? {
            Down::Bleeding(n) => Some(Down::Bleeding(n - self.fire_turns(grid).min(n / 2))),
            other => Some(other),
        }
    }

    fn fire_turns(&self, grid: &TileGrid) -> u8 {
        if grid.surface(self.pos).is_some_and(Surface::burns) {
            BURN_TURNS
        } else {
            self.burning
        }
    }

    pub(super) fn can_act(&self, grid: &TileGrid) -> bool {
        self.down().is_none()
            && !self.dazed
            && self.carrier.is_none()
            && !matches!(
                grid.surface(self.pos),
                Some(Surface::ElectrifiedWater { .. })
            )
    }

    fn hit(&mut self, damage: u16, source: GridPos, legacy: bool) {
        if legacy {
            self.health = Health::LegacyHurt;
        } else if self.down().is_some() {
            self.health = Health::Dead;
            return;
        } else if damage >= self.hp() {
            self.health = Health::Down(Down::Bleeding(BLEED_OUT_TURNS));
            self.spreading = false;
            return;
        } else {
            self.health = Health::Active(self.hp() - damage);
        }
        self.take_fright(source);
    }

    fn tick_health(&mut self, grid: &TileGrid, supported: bool) {
        self.burning = self.fire_turns(grid);
        let burns = self.burning > 0;
        self.burning = self.burning.saturating_sub(1);
        match self.down() {
            Some(Down::Bleeding(n)) => {
                let elapsed = u8::from(!supported) + u8::from(burns);
                self.health = if n <= elapsed {
                    Health::Dead
                } else {
                    Health::Down(Down::Bleeding(n - elapsed))
                };
            }
            Some(Down::Unconscious(_) | Down::Restrained) if burns => {
                self.health = Health::Down(Down::Bleeding(BLEED_OUT_TURNS));
            }
            // A passenger cannot stand up on the carrier's occupied tile.
            Some(Down::Unconscious(1)) if self.carrier.is_some() => {}
            Some(Down::Unconscious(1)) => {
                self.health = Health::Active(WAKE_HP);
                self.take_fright(self.pos);
            }
            Some(Down::Unconscious(n)) => self.health = Health::Down(Down::Unconscious(n - 1)),
            Some(Down::Restrained) => {}
            None if burns => self.hit(BURN_DAMAGE, self.pos, false),
            None => {}
        }
    }
}

impl Crowd {
    pub fn passenger(&self, unit: UnitId) -> Option<&Civilian> {
        self.present.iter().find(|c| c.carrier == Some(unit))
    }

    pub(crate) fn place_patient(&mut self, id: CivilianId, carrier: Option<UnitId>, pos: GridPos) {
        if let Some(c) = self.present.iter_mut().find(|c| c.id == id) {
            c.carrier = carrier;
            c.pos = pos;
        }
    }

    pub(crate) fn follow(&mut self, unit: UnitId, pos: GridPos) {
        if let Some(c) = self.present.iter_mut().find(|c| c.carrier == Some(unit)) {
            c.pos = pos;
        }
    }

    pub(crate) fn unload(&mut self, unit: UnitId, to: GridPos, evacuate: bool) {
        if let Some(i) = self.present.iter().position(|c| c.carrier == Some(unit)) {
            self.present[i].carrier = None;
            self.present[i].pos = to;
            if evacuate {
                self.evacuated.push(self.present.remove(i));
            }
        }
    }

    pub(crate) fn take(&mut self, unit: UnitId) {
        if let Some(i) = self.present.iter().position(|c| c.carrier == Some(unit)) {
            self.present[i].carrier = None;
            self.taken.push(self.present.remove(i));
        }
    }

    /// People a gang walked off the map.
    pub fn taken(&self) -> &[Civilian] {
        &self.taken
    }

    pub(crate) fn frighten(&mut self, id: CivilianId, from: GridPos) {
        if let Some(c) = self.present.iter_mut().find(|c| c.id == id)
            && c.can_be_frightened()
        {
            c.take_fright(from);
        }
    }

    pub fn dead(&self) -> &[Civilian] {
        &self.dead
    }

    /// Put out everyone on these cells.
    pub(crate) fn douse(&mut self, cells: &[GridPos]) {
        for c in &mut self.present {
            if cells.contains(&c.pos) {
                c.burning = 0;
            }
        }
    }

    pub(crate) fn stabilise(&mut self, id: CivilianId) -> bool {
        let Some(c) = self
            .present
            .iter_mut()
            .find(|c| c.id == id && matches!(c.down(), Some(Down::Bleeding(_))))
        else {
            return false;
        };
        c.health = Health::Down(Down::Unconscious(WAKE_TURNS));
        c.burning = 0;
        true
    }

    /// Give someone who is standing up to `most` hit points back. Returns how many, or
    /// `None` if nothing is wrong with them.
    pub(crate) fn heal(&mut self, id: CivilianId, most: u16) -> Option<u16> {
        let c = self.present.iter_mut().find(|c| c.id == id)?;
        let Health::Active(hp) = c.health else {
            return None;
        };
        let gained = CIVILIAN_HP.saturating_sub(hp).min(most);
        if gained == 0 {
            return None;
        }
        c.health = Health::Active(hp + gained);
        c.treated = true;
        Some(gained)
    }

    /// Put someone out on purpose, or keep them out for longer. Deliberate harm, charged
    /// once a person (ADR 0027, section 6).
    pub(crate) fn knock_out(&mut self, id: CivilianId) {
        if let Some(c) = self.present.iter_mut().find(|c| c.id == id) {
            c.health = Health::Down(Down::Unconscious(WAKE_TURNS));
            c.spreading = false;
            self.deliberate.insert(id);
        }
    }

    /// Keep an unconscious civilian down until the mission ends. They are still released.
    pub(crate) fn restrain(&mut self, id: CivilianId) {
        if let Some(c) = self.present.iter_mut().find(|c| c.id == id) {
            c.health = Health::Down(Down::Restrained);
        }
    }

    fn collect_dead(&mut self) {
        self.present.retain(|c| {
            if c.health != Health::Dead {
                return true;
            }
            self.deliberate.remove(&c.id);
            self.dead.push(Civilian {
                carrier: None,
                ..*c
            });
            false
        });
    }

    pub(crate) fn health_phase(&mut self, grid: &TileGrid, supported: &[CivilianId]) {
        if !self.legacy_injuries {
            for c in &mut self.present {
                c.tick_health(grid, supported.contains(&c.id()));
            }
            self.collect_dead();
        }
    }

    pub(crate) fn injure(&mut self, area: &[GridPos], source: GridPos, damage: u16) {
        if damage == 0 {
            return;
        }
        for c in &mut self.present {
            if area.contains(&c.pos) {
                c.hit(damage, source, self.legacy_injuries);
            }
        }
        self.collect_dead();
    }

    pub(crate) fn impact(
        &mut self,
        at: GridPos,
        from: GridPos,
        shoved: Option<CivilianId>,
        damage: u16,
    ) {
        self.injure(&[at], from, damage);
        if let Some(id) = shoved
            && self.get(id).is_some_and(|c| c.pos == at)
        {
            self.deliberate.insert(id);
        }
    }

    /// Mark a civilian the squad harmed on purpose, if they are still on the map.
    pub(crate) fn mark_deliberate(&mut self, id: CivilianId) {
        if self.get(id).is_some() {
            self.deliberate.insert(id);
        }
    }

    /// People the squad harmed on purpose who are still alive, each counted once.
    pub fn harmed_on_purpose(&self) -> usize {
        self.deliberate.len()
    }

    /// Whether this person is one the squad harmed on purpose.
    pub fn harmed_deliberately(&self, id: CivilianId) -> bool {
        self.deliberate.contains(&id)
    }

    /// Surviving injuries, including evacuees and people who later turned.
    pub fn hurt(&self) -> usize {
        self.present
            .iter()
            .chain(&self.evacuated)
            .filter(|c| c.is_hurt())
            .count()
            + self.injured_before_turning
    }

    fn surviving_weight(&self) -> u32 {
        let press = self
            .present
            .iter()
            .chain(&self.evacuated)
            .filter(|c| c.role == Role::Press)
            .map(|c| usize::from(c.is_hurt()) + usize::from(self.deliberate.contains(&c.id)))
            .sum::<usize>();
        u32::try_from(self.hurt() + self.deliberate.len() + press).unwrap_or(u32::MAX)
    }

    fn death_weight(&self) -> u32 {
        self.dead
            .iter()
            .map(|c| {
                if c.role == Role::Press {
                    PRESS_WEIGHT
                } else {
                    1
                }
            })
            .sum()
    }

    pub(crate) fn harm_scrutiny(&self) -> u32 {
        self.surviving_weight() * crate::scrutiny::INJURY
            + self.death_weight() * crate::scrutiny::DEATH
    }

    pub(crate) fn harm_cost(&self) -> u32 {
        self.surviving_weight() * crate::scrutiny::INJURY_COVER_UP
            + self.death_weight() * crate::scrutiny::DEATH_COVER_UP
    }
}
