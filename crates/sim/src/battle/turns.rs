//! Whose turn it is, what a turn starts and ends with, and the civilian and environment phase
//! between rounds.
use super::*;

fn on_fire(grid: &TileGrid) -> bool {
    grid.iter()
        .any(|(p, _)| grid.surface(p).is_some_and(Surface::burns))
}

impl Battle {
    pub(super) fn delay(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        self.round.delay(id).map_err(|_| BattleError::CannotDelay)?;
        // The next unit in the queue now has its turn, so it receives its AP.
        self.advance_turn(grid, effects);
        Ok(())
    }

    pub(super) fn end_turn(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        self.note_press_contact(grid);
        self.prepare_haymaker(grid, effects);
        self.finish_activation(grid, effects);
        self.advance_turn(grid, effects);
    }

    // Delaying only suspends a turn. Knockdown actually spends it. Pop the
    // actor before resolving death so the next actor keeps its place.
    pub(super) fn finish_activation(&mut self, grid: &TileGrid, effects: &mut ActionEffects) {
        let Some(id) = self.round.finish_turn() else {
            return;
        };
        self.wear_off(id, effects);
        self.end_stand(id, effects);
        self.finish_uncanny_turn(grid, id);
        self.finish_field_steps(id);
        if self.amphibious_silt
            && let Some(unit) = self.unit_mut(id)
            && unit.kind == UnitKind::Silt
            && !crate::silt::is_water(grid, unit.pos)
        {
            unit.dry_turns += 1;
            effects.events.push(Event::Drying {
                unit: id,
                remaining: crate::silt::DRY_LIMIT.saturating_sub(unit.dry_turns),
            });
            if unit.dry_turns >= crate::silt::DRY_LIMIT {
                self.lethal(id, effects);
            }
        }
    }

    /// Enter the next playable turn after a finish, delay, skip or removal.
    /// A delayed unit resumes its original activation, including its AP budget.
    pub(super) fn advance_turn(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        while self.outcome().is_none() {
            if self.round.is_over() {
                self.set_off_charges(grid, effects, None);
                if self.outcome().is_some() {
                    return;
                }
                self.start_new_round(grid, effects);
                if self.outcome().is_some() {
                    return;
                }
            }
            let Some(id) = self.active() else { return };
            self.set_watch(id, 0);
            let resume = self.round.has_delayed(id);
            if !resume {
                self.set_off_charges(grid, effects, Some(id));
                if self.outcome().is_some() || self.active() != Some(id) {
                    continue;
                }
                self.expire_marks(id);
                self.drones.remove(&id);
                self.lasting.expire(id);
                if let Some(unit) = self.unit_mut(id) {
                    unit.quickdraw_used = false;
                }
                self.listen(id);
                match self.unit(id).and_then(|u| u.floor_status(grid)) {
                    Some(Status::Burning) => {
                        let _ = self.add_condition(id, Status::Burning, BURN_TURNS);
                    }
                    Some(Status::KnockedDown) => {
                        let _ = self.record_knockdown(effects, id);
                    }
                    Some(Status::Prone | Status::Kneeling | Status::Dazzled | Status::Tonic)
                    | None => {}
                }
                self.tick_burn(id, effects);
                if self.active() != Some(id) {
                    continue;
                }
            }
            if self.skip_down(grid, id, effects) {
                continue;
            }
            if self.is_knocked_down(id) {
                self.tick_knockdown(id);
                self.finish_activation(grid, effects);
                continue;
            }
            if !resume {
                let fresh = self.ap_of(id).begin_turn_for(self.endurance(id));
                let ap = self.dazzled(id, fresh);
                let ap = self.listen_in(grid, effects, id, ap);
                let ap = self.service_kit(id, ap);
                self.start_pool(id, ap);
            }
            self.stand_if_ready(id, effects);
            if let Some(Side::Faction(_)) = self.unit(id).map(Unit::side)
                && !self.is_lent(id)
            {
                self.respond(grid, id, effects);
                if self.active() == Some(id) {
                    self.round.finish_turn();
                }
                continue;
            }
            return;
        }
    }

    /// The end of a round. Civilians and the environment act together once per round
    /// (ADR 0003): civilians move, then surfaces tick (ADR 0010). Then the next round
    /// starts. Every round ends here, including one that ends on a skipped turn.
    pub(super) fn start_new_round(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        self.charter_round(grid);
        self.advance_shift(grid);
        self.advance_passage();
        let supported: Vec<_> = self
            .crowd
            .present()
            .iter()
            .filter(|c| c.down().is_some() && self.keeping_alive(grid, c.pos()))
            .map(Civilian::id)
            .collect();
        self.crowd.health_phase(grid, &supported);
        self.turn_windows(grid);
        // Civilians react to this turn's violence before they move (ADR 0025).
        self.alarm(grid, effects);
        let units: Vec<GridPos> = self.units().flat_map(Unit::cells).collect();
        let previous_exits = self.crowd.evacuated().len();
        let guide = self.press_guide();
        let escorts = self.escorts(grid);
        self.crowd.civilian_phase(
            grid,
            (&units, guide),
            &escorts,
            self.reserved_exit(),
            self.pressure
                .is_some_and(|c| c.secrecy <= crate::pressure::PANIC_LEVEL),
        );
        if self.charter & charter::SUPPLIED != 0 {
            self.crowd.cross_street(grid, &units, self.round_number);
        }
        self.ward_procession(grid, &units);
        self.tram_departures();
        self.credit_evacuations(previous_exits);
        self.expire_seals(grid);
        self.open_walked_doors(grid);
        self.work_team(grid, effects, &units);
        let burning = on_fire(grid);
        effects.record(self.round_number, None, grid.tick_surfaces());
        self.chalk.fade();
        self.lasting.fade();
        self.pulse(grid, &mut effects.events);
        if burning || on_fire(grid) {
            effects.burning_rounds += 1;
        }
        self.area_intent = None;
        self.resolve_hazards(grid, effects);
        self.hold_containment();
        if self.outcome().is_some() {
            return;
        }
        self.crowd.rise();
        self.round_number += 1;
        self.round = Round::new(
            self.units
                .iter()
                .filter(|(u, _)| {
                    self.survivor().is_none()
                        || u.id != withdrawal::SURVIVOR
                        || u.side == Side::Enemy
                })
                .map(|(u, _)| Entry {
                    unit: u.id,
                    initiative: u.initiative,
                }),
        );
    }

    /// A closed door that someone walked into opens.
    fn open_walked_doors(&self, grid: &mut TileGrid) {
        let entered: Vec<_> = self
            .crowd
            .present()
            .iter()
            .map(Civilian::pos)
            .filter(|p| grid.walk_door(*p))
            .collect();
        for p in entered {
            grid.change_door(p);
        }
    }

    fn work_team(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects, units: &[GridPos]) {
        if let Some(team) = &mut self.team
            && let Some((lead, _)) = self
                .units
                .iter()
                .find(|(u, _)| u.side == Side::Squad && u.down.is_none())
        {
            let before = *team;
            team.act(grid, &mut self.crowd, units, lead.pos, self.protection);
            if *team != before {
                effects.events.push(Event::Visitors(*team));
            }
        }
    }

    /// Someone in the squad has to stand on the containment point as each round ends.
    fn hold_containment(&mut self) {
        if self.objective.task() != crate::objectives::Task::Containment {
            return;
        }
        let point = self.objective.points[0];
        let occupied = self
            .units()
            .any(|u| u.side == Side::Squad && u.down.is_none() && Some(u.pos) == point);
        self.objective.progress = if self.extraction_enabled() && self.objective.progress >= 2 {
            2
        } else if occupied {
            self.objective.progress.saturating_add(1)
        } else {
            0
        };
    }

    /// Windows that have witnessed a horror turn into enemies before civilians move, so a
    /// fleeing Window cannot slip out first (ADR 0021). They join the next round. A Window
    /// whose unit id is already taken stays a civilian.
    pub(super) fn turn_windows(&mut self, grid: &TileGrid) {
        for c in self.crowd.take_turning_windows() {
            let unit = crate::windows::turned(&c);
            if self.unit(unit.id).is_some() {
                self.crowd.return_civilian(c);
                continue;
            }
            self.see_window_turn(grid, &unit);
            self.units.push((unit, Ap::empty()));
        }
    }

    // A fresh grant (including any flash penalty) starts a new tally. A
    // delayed turn resumes without another grant or resetting the tally.
    pub(super) fn start_pool(&mut self, id: UnitId, ap: Ap) {
        if let Some((unit, slot)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            unit.turn_spending = 0;
            *slot = ap;
        }
    }

    /// The active unit's turn ends without it acting: the round moves on, and the next
    /// unit's turn starts (which may itself be skipped).
    pub(super) fn skip_active_turn(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        // The skipped turn is spent: count the knockdown off now, so the unit stands up
        // at the end of the turn it lost (ADR 0009) and acts on its next turn.
        if let Some(id) = self.active() {
            self.tick_knockdown(id);
        }
        self.finish_activation(grid, effects);
        self.advance_turn(grid, effects);
    }

    pub(super) fn add_condition(
        &mut self,
        id: UnitId,
        status: Status,
        turns: u8,
    ) -> Result<(), BattleError> {
        let unit = self.unit_mut(id).ok_or(BattleError::UnknownUnit)?;
        if status == Status::Burning && unit.kind == UnitKind::Borer {
            return Ok(());
        }
        match unit.conditions.iter_mut().find(|c| c.status == status) {
            Some(existing) => existing.turns = turns,
            None => unit.conditions.push(Condition { status, turns }),
        }
        Ok(())
    }

    /// Knock a unit down. If it is the active unit, its turn is skipped straight away
    /// (ADR 0009): the knockdown takes effect now, not at its next turn start.
    pub(super) fn knock_down(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        let was_active = self.active() == Some(id);
        self.record_knockdown(effects, id)?;
        if was_active {
            self.skip_active_turn(grid, effects);
        }
        Ok(())
    }

    pub(super) fn record_knockdown(
        &mut self,
        effects: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        if self.unit(id).is_some_and(Unit::flies) {
            return Ok(());
        }
        self.drop_agent(id);
        self.set_watch(id, 0);
        self.clear_prone(id);
        self.clear_kneel(id);
        self.set_haymaker(id, None);
        let was_down = self.is_knocked_down(id);
        self.add_condition(id, Status::KnockedDown, KNOCKDOWN_TURNS)?;
        if !was_down {
            effects.events.push(Event::KnockedDown { unit: id });
            self.practise(id, Knack::Breakfall);
        }
        Ok(())
    }

    pub(super) fn is_knocked_down(&self, id: UnitId) -> bool {
        self.has_status(id, Status::KnockedDown)
    }

    /// Burn damage at the start of the unit's turn, counting the burn down. A burn that
    /// kills removes the unit, which can decide the battle. An agent who is already down
    /// loses time instead (`burn_down_agent`).
    pub(super) fn tick_burn(&mut self, id: UnitId, effects: &mut ActionEffects) {
        let Some(turns) = self.status_turns(id, Status::Burning) else {
            return;
        };
        let Some(hp) = self.unit(id).map(Unit::hp) else {
            return;
        };
        let remaining = hp.saturating_sub(BURN_DAMAGE);
        // Fire is what a Husk does not get up from (ADR 0060).
        let husk = matches!(self.unit(id).map(Unit::kind), Some(UnitKind::Husk(_)));
        if let Some(u) = self.unit_mut(id) {
            u.hp = remaining;
            u.conditions.retain(|c| c.status != Status::Burning);
            if turns > 1 {
                u.conditions.push(Condition {
                    status: Status::Burning,
                    turns: turns - 1,
                });
            }
        }
        if remaining == 0 && husk {
            self.remove(id, effects);
        } else if remaining == 0 && !self.burn_down_agent(id, effects) {
            self.lethal(id, effects);
        }
    }

    /// Count one skipped turn off a knockdown; the unit stands up at zero.
    pub(super) fn tick_knockdown(&mut self, id: UnitId) {
        let Some(turns) = self.status_turns(id, Status::KnockedDown) else {
            return;
        };
        if let Some(u) = self.unit_mut(id) {
            u.conditions.retain(|c| c.status != Status::KnockedDown);
            if turns > 1 {
                u.conditions.push(Condition {
                    status: Status::KnockedDown,
                    turns: turns - 1,
                });
            }
        }
    }
}
