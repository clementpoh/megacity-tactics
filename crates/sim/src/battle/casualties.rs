//! A downed agent keeps a tile and an initiative entry until death or recovery.
#[cfg(test)]
mod tests;
use super::*;
use crate::soldiers::{BLEED_OUT_TURNS, Down, Lineup, STABILISE_AP, Soldier, WAKE_HP, WAKE_TURNS};

impl Unit {
    pub fn endurance(&self) -> Endurance {
        self.soldier
            .map_or_else(Endurance::default, |s| s.endurance)
    }

    pub fn trained_endurance(&self) -> bool {
        self.trained_endurance
    }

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
    pub(crate) fn reflexes(&self) -> u8 {
        self.reflexes
    }
    pub fn was_downed(&self) -> bool {
        self.wounded
    }
}

impl Battle {
    pub fn lineup(&self) -> Option<Lineup> {
        self.lineup
    }
    /// Put these people in the squad's places before the battle starts.
    pub fn with_lineup(mut self, lineup: Lineup) -> Self {
        self.deploy(lineup);
        self
    }

    pub(crate) fn deploy(&mut self, lineup: Lineup) {
        self.lineup = Some(lineup);
        let opening = self.active();
        // All campaign sections reserve two floor cells just north of S1/S2.
        // S3/S4 face into the site, including where S2 watches the entrance.
        for (seat, column, initiative) in [(5, 1, 5), (6, 2, 4)] {
            let id = UnitId(seat);
            if self.unit(id).is_some() {
                continue;
            }
            if lineup.at(id).is_none() {
                break;
            }
            if let (Some(entry), Some(front)) =
                (self.unit(UnitId(column)), self.unit(UnitId(column + 2)))
            {
                let pos = GridPos {
                    y: entry.pos.y - 1,
                    ..entry.pos
                };
                debug_assert!(self.grid_free(pos));
                let agent = crate::prototype_map::field_agent(id, pos, initiative, front.facing);
                self.units
                    .insert(usize::from(seat - 1), (agent, Ap::empty()));
            }
        }
        self.units.retain_mut(|(unit, _)| {
            if unit.side != Side::Squad {
                return true;
            }
            let Some(mut soldier) = lineup.at(unit.id) else {
                return false;
            };
            if !lineup.tracks_veterans() {
                // Earlier attempts capped every agent at one uncanny knack.
                soldier.knacks.veteran = false;
            }
            unit.hp += u16::from(soldier.toughness);
            unit.full_hp = unit.hp;
            unit.initiative = unit.initiative.saturating_add(soldier.reflex);
            unit.soldier = Some(soldier);
            unit.briefing = lineup.briefing();
            if let Some(loadout) = lineup.loadout(unit.id) {
                unit.equip(loadout);
            }
            unit.deeds = lineup.tracks_knacks().then_some(soldier.knacks);
            true
        });
        // Deployment happens after the anonymous map has granted its opening AP.
        debug_assert_eq!(
            self.units().filter(|u| u.side == Side::Squad).count(),
            lineup.members().count()
        );
        self.round = Round::new(self.units.iter().map(|(u, _)| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
        if opening != self.active()
            && let Some(old) = opening
        {
            self.start_pool(old, Ap::empty());
        }
        if let Some(first) = self.active() {
            self.start_pool(first, Ap::empty().begin_turn_for(self.endurance(first)));
        }
    }

    /// Count one quick reaction towards an agent's Reflex.
    pub(super) fn react(&mut self, id: UnitId) {
        if !self.lineup.is_some_and(Lineup::tracks_reflexes) {
            return;
        }
        let agents = self.units.iter_mut().map(|(u, _)| u);
        for agent in agents.filter(|u| u.id == id && u.soldier.is_some()) {
            agent.reflexes = agent.reflexes.saturating_add(1);
        }
    }

    pub(super) fn lethal(&mut self, id: UnitId, effects: &mut ActionEffects) {
        if self.walks_on(id, effects) || self.stands(id, effects) {
            return;
        }
        self.fall(id, effects);
    }

    /// Put an agent on the ground, or take anyone else off the map.
    pub(super) fn fall(&mut self, id: UnitId, effects: &mut ActionEffects) {
        self.drop_agent(id);
        let anonymous = self.extraction_enabled();
        if let Some((u, ap)) = self.units.iter_mut().find(|(u, _)| {
            u.id == id
                && (u.soldier.is_some() || (anonymous && u.side == Side::Squad))
                && u.down.is_none()
        }) {
            *ap = Ap::empty();
            u.hp = 0;
            u.reactions = 0;
            u.wounded = true;
            // Burning is the only condition that outlasts standing.
            u.conditions.retain(|c| c.status == Status::Burning);
            u.down = Some(Down::Bleeding(BLEED_OUT_TURNS));
            effects.events.push(Event::Bleeding { unit: id });
            if self.active() == Some(id) {
                self.round.finish_turn();
            }
        } else {
            self.remove(id, effects)
        }
    }

    /// A burn costs a downed agent an extra turn of bleeding, or restarts the bleeding
    /// of one who was stable, exactly as it does a civilian (ADR 0028, section 5).
    /// Returns false for everyone a burn still kills.
    pub(super) fn burn_down_agent(&mut self, id: UnitId, effects: &mut ActionEffects) -> bool {
        if !self.even_rescue {
            return false;
        }
        let Some((u, _)) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id && u.side == Side::Squad)
        else {
            return false;
        };
        match u.down {
            None => return false,
            // `skip_down` takes the ordinary turn, and the last one is fatal there.
            Some(Down::Bleeding(n)) => u.down = Some(Down::Bleeding(n.saturating_sub(1).max(1))),
            Some(Down::Unconscious(_) | Down::Restrained) => {
                u.down = Some(Down::Bleeding(BLEED_OUT_TURNS));
                effects.events.push(Event::Bleeding { unit: id });
                self.round.finish_turn();
            }
        }
        true
    }

    /// Turns of burning ahead of a unit, counting the fire it lies in.
    fn fire_turns(&self, grid: &TileGrid, id: UnitId) -> u8 {
        if self.unit(id).and_then(|u| u.floor_status(grid)) == Some(Status::Burning) {
            BURN_TURNS
        } else {
            self.status_turns(id, Status::Burning).unwrap_or(0)
        }
    }

    pub fn threatened_by_fire(&self, grid: &TileGrid, id: UnitId) -> bool {
        self.fire_turns(grid, id) > 0
    }

    /// The countdown to show for someone down, with the turns a fire will take off it.
    pub fn care_deadline(&self, grid: &TileGrid, id: UnitId) -> Option<Down> {
        let unit = self.unit(id)?;
        let fire = self.fire_turns(grid, id);
        Some(match unit.down? {
            Down::Bleeding(n) if unit.side == Side::Squad && fire > 0 => {
                Down::Bleeding(if self.even_rescue {
                    n - fire.min(n / 2)
                } else {
                    1
                })
            }
            other => other,
        })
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
        let at = patient.pos();
        let urgent = patient.care_deadline(grid) == Some(Down::Bleeding(1));
        if !self.crowd.stabilise(civilian) {
            return Err(BattleError::Unavailable);
        }
        self.assisted_recovery(grid, unit, at, urgent);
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
        if patient.carrier != Some(unit) && !in_melee_reach(grid, actor.pos, patient.pos) {
            return Err(BattleError::NotAdjacent);
        }
        let at = patient.pos;
        let urgent = self.care_deadline(grid, target) == Some(Down::Bleeding(1));
        let medic = self.medic_revives(unit, target);
        let ap = self
            .ap_of(unit)
            .spend(STABILISE_AP * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(unit, ap);
        self.assisted_recovery(grid, unit, at, urgent);
        self.credit_guardian(grid, unit, target);
        self.credit_save(unit, target);
        effects.events.push(Event::Stabilised { unit, target });
        let douse = self.even_rescue;
        if let Some((p, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            if douse {
                p.conditions.retain(|c| c.status != Status::Burning);
            }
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

    pub(super) fn credit_save(&mut self, unit: UnitId, target: UnitId) {
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == unit) {
            u.record_deed(Knack::Medic);
        }
        // One shared memory per pair and case, independent of Medic progress.
        if !self.stabilisations.contains(&(unit, target)) {
            self.stabilisations.push((unit, target));
        }
    }

    pub fn medic_revives(&self, unit: UnitId, target: UnitId) -> bool {
        self.unit(unit).is_some_and(|u| u.has_knack(Knack::Medic))
            && self.unit(target).is_some_and(|p| {
                !self
                    .units()
                    .any(|other| other.id != target && other.occupies(p.pos))
            })
    }

    pub(super) fn skip_down(
        &mut self,
        grid: &TileGrid,
        id: UnitId,
        effects: &mut ActionEffects,
    ) -> bool {
        let supported = self.unit(id).is_some_and(|p| {
            p.side == Side::Squad
                && matches!(p.down, Some(Down::Bleeding(_)))
                && self.keeping_alive(grid, p.pos)
        });
        let blocked = self.unit(id).is_some_and(|p| {
            p.down == Some(Down::Unconscious(1))
                && self.units().any(|other| {
                    other.id != id
                        && other.occupies(p.pos)
                        && (other.down.is_none() || other.id < id)
                })
        });
        let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) else {
            return false;
        };
        match u.down {
            None => return false,
            // A captive's turns no longer count, so a restrained Silt stops drying.
            Some(Down::Restrained) => {
                self.round.finish_turn();
                return true;
            }
            Some(Down::Bleeding(_)) if supported => {}
            Some(Down::Bleeding(1)) => {
                self.remove(id, effects);
                return true;
            }
            Some(Down::Unconscious(1)) if blocked || u.carrier.is_some() => {}
            Some(Down::Unconscious(1)) => {
                u.down = None;
                u.hp = WAKE_HP;
                effects.events.push(Event::Woke { unit: id });
            }
            Some(Down::Bleeding(n)) => u.down = Some(Down::Bleeding(n - 1)),
            Some(Down::Unconscious(n)) => u.down = Some(Down::Unconscious(n - 1)),
        }
        self.finish_activation(grid, effects);
        true
    }
}
