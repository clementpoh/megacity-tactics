//! Moving downed civilians. A passenger stays in the crowd, sharing the
//! carrier's position for sight, hazards, objectives and recorded consequences.
use super::*;
use crate::grid::Fixture;

pub const PICK_UP_AP: u16 = 1;
pub const SET_DOWN_AP: u16 = 1;
pub const PULL_EXTRA_AP: u16 = 1;
pub const CARRY_FACTOR: u16 = 2;

impl Battle {
    fn load_factor(&self, unit: UnitId) -> u16 {
        // Muscle grafts carry a person at an ordinary pace (research H6).
        let person = self.crowd.passenger(unit).is_some() || self.agent_passenger(unit).is_some();
        if person && !self.unit(unit).is_some_and(Unit::grafted) {
            CARRY_FACTOR
        } else {
            1
        }
    }

    pub fn movement_cost(
        &self,
        grid: &TileGrid,
        unit: UnitId,
        from: GridPos,
        to: GridPos,
    ) -> Option<u16> {
        let mut cost = step_cost(grid, from, to)?;
        if let Some(actor) = self.unit(unit) {
            if self.bars(actor, to) {
                return None;
            }
            let rubble = grid.get(to).is_some_and(|p| p.kind == PartKind::Rubble);
            // All footfalls are already quiet. Catfoot also crosses rubble
            // at an ordinary pace and slips through doors without stopping.
            let catfoot = actor.has_knack(Knack::Catfoot);
            let quick_step = rubble
                && catfoot
                && !matches!(
                    grid.surface(to),
                    Some(Surface::Oil | Surface::BurningOil { .. })
                );
            if quick_step {
                cost /= crate::path::RUBBLE_FACTOR as u16;
            }
            cost += actor.bulk()
                * if rubble && !quick_step {
                    crate::path::RUBBLE_FACTOR as u16
                } else {
                    1
                };
            if (actor.side() == Side::Enemy || catfoot) && grid.walk_door(to) {
                cost = cost.saturating_sub(crate::grid::DOOR_STEP_UNITS as u16);
            }
            if actor.kind() == UnitKind::Silt
                && self.amphibious_silt
                && !crate::silt::is_water(grid, to)
            {
                cost *= crate::silt::DRY_FACTOR;
            }
            if actor.is_shell() {
                cost *= super::SHELL_FACTOR;
            }
        }
        Some(cost * self.load_factor(unit))
    }

    pub fn interaction_cost(&self, unit: UnitId, fixture: Fixture) -> u16 {
        let factor = if fixture == Fixture::Lift {
            self.load_factor(unit)
        } else {
            1
        };
        INTERACT_AP * UNITS_PER_AP * factor
    }

    pub(super) fn check_hands(&self, grid: &TileGrid, command: Command) -> Result<(), BattleError> {
        let Some(id) = self.active().filter(|&id| self.carrying(id)) else {
            return Ok(());
        };
        match command {
            Command::Move { .. }
            | Command::Turn { .. }
            | Command::Delay { .. }
            | Command::DelayAfter { .. }
            | Command::Shelter { .. }
            | Command::LeadPress { .. }
            | Command::Talent {
                knack: Knack::Relay | Knack::LastOneOut,
                ..
            }
            | Command::EndTurn
            | Command::Ignite { .. }
            | Command::KnockDown { .. }
            | Command::SetDownCivilian { .. }
            | Command::SetDownAgent { .. }
            | Command::LowerGoods { .. }
            | Command::Secure { .. }
            | Command::Abandon { .. }
            | Command::Extract { .. }
            | Command::Trial {
                order: trial::TrialOrder::Extract,
                ..
            } => Ok(()),
            Command::StabiliseCivilian { civilian, .. }
                if self.crowd.passenger(id).is_some_and(|p| p.id() == civilian) =>
            {
                Ok(())
            }
            Command::Stabilise { target, .. }
                if self.agent_passenger(id).is_some_and(|p| p.id() == target) =>
            {
                Ok(())
            }
            Command::Interact { at, .. }
                if matches!(
                    grid.fixture(at),
                    Some(
                        Fixture::Door | Fixture::Lift | Fixture::Device(crate::grid::Device::Door)
                    )
                ) =>
            {
                Ok(())
            }
            _ if self.one_handed(id, command) => Ok(()),
            _ => Err(BattleError::HandsFull),
        }
    }

    fn patient_at(
        &self,
        grid: &TileGrid,
        from: GridPos,
        id: CivilianId,
    ) -> Result<(), BattleError> {
        let c = self.crowd.get(id).ok_or(BattleError::UnknownCivilian)?;
        let at = c.pos();
        if from.z != at.z || !in_melee_reach(grid, from, at) || grid.rail_to(from, at).is_some() {
            return Err(BattleError::NotAdjacent);
        }
        if c.down().is_none()
            || c.carrier().is_some_and(|id| {
                self.unit(id)
                    .is_some_and(|u| u.down().is_none() && !self.is_knocked_down(id))
            })
        {
            return Err(BattleError::Unavailable);
        }
        Ok(())
    }

    /// Pure geometry for a preview that cannot inspect a hidden landing.
    pub fn pull_step(&self, unit: UnitId, civilian: CivilianId) -> Option<GridPos> {
        terrain::beyond(self.crowd.get(civilian)?.pos(), self.unit(unit)?.pos())
    }

    pub fn pull_destination(
        &self,
        grid: &TileGrid,
        unit: UnitId,
        civilian: CivilianId,
    ) -> Result<GridPos, BattleError> {
        let from = self.unit(unit).ok_or(BattleError::UnknownUnit)?.pos;
        self.patient_at(grid, from, civilian)?;
        let to = self
            .pull_step(unit, civilian)
            .filter(|p| grid.in_bounds(*p))
            .ok_or(BattleError::OffMap)?;
        if grid.rail_to(from, to).is_some()
            || Self::surface_status(grid, from).is_some()
            || Self::surface_status(grid, to).is_some()
        {
            return Err(BattleError::Blocked);
        }
        Ok(to)
    }

    pub(super) fn pull(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        unit: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        let (from, _) = self.terrain_actor(unit, 0)?;
        let to = self.pull_destination(grid, unit, civilian)?;
        self.move_unit(grid, unit, to, PULL_EXTRA_AP * UNITS_PER_AP)?;
        // Step backwards, keeping the patient in view for immediate aid.
        face_target(&mut self.units, unit, to, from);
        self.crowd.place_patient(civilian, None, from);
        effects.events.push(Event::Moved { unit, to });
        Ok(())
    }

    pub(super) fn pick_up(
        &mut self,
        grid: &TileGrid,
        unit: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        self.pick_civilian(grid, unit, civilian, PICK_UP_AP)
    }

    pub(super) fn pick_civilian(
        &mut self,
        grid: &TileGrid,
        unit: UnitId,
        civilian: CivilianId,
        cost: u16,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(unit, cost * UNITS_PER_AP)?;
        self.patient_at(grid, from, civilian)?;
        if Self::surface_status(grid, from).is_some() {
            return Err(BattleError::Blocked);
        }
        self.crowd.place_patient(civilian, Some(unit), from);
        self.set_watch(unit, 0);
        self.set_ap(unit, left);
        Ok(())
    }

    pub(super) fn deliver_passenger(&mut self, unit: UnitId, at: GridPos) {
        if self.crowd.passenger(unit).is_some() {
            let previous = self.crowd.evacuated().len();
            self.crowd.unload(unit, at, true);
            self.credit_transport(unit, Knack::Relay);
            if self.extraction_enabled() {
                self.credit_evacuations(previous);
            }
            self.tram_departures();
        }
    }

    pub(super) fn set_down(
        &mut self,
        grid: &TileGrid,
        unit: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let (from, _) = self.terrain_actor(unit, 0)?;
        if self.crowd.passenger(unit).is_none() {
            return Err(BattleError::Unavailable);
        }
        if from == to && grid.is_exit(from) {
            self.deliver_passenger(unit, from);
            return Ok(());
        }
        self.safe_landing(grid, from, to)?;
        let left = self
            .ap_of(unit)
            .spend(SET_DOWN_AP * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.crowd.unload(unit, to, false);
        face_target(&mut self.units, unit, from, to);
        self.set_ap(unit, left);
        Ok(())
    }
    pub(super) fn safe_landing(
        &self,
        grid: &TileGrid,
        from: GridPos,
        to: GridPos,
    ) -> Result<(), BattleError> {
        if !grid.in_bounds(to) || from.z != to.z || !in_melee_reach(grid, from, to) {
            return Err(BattleError::NotAdjacent);
        }
        if self.occupied(to) {
            return Err(BattleError::Occupied);
        }
        if !crate::path::is_standable(grid, to)
            || grid.rail_to(from, to).is_some()
            || Self::surface_status(grid, to).is_some()
        {
            return Err(BattleError::Blocked);
        }
        Ok(())
    }
}
