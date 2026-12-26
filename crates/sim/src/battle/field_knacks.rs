//! Personal movement, rescue and close-contact techniques (ADR 0037).
//! Free steps are explicit orders. A reacting agent never moves without consent.
use super::*;
use crate::grid::{Device, Fixture};
use std::collections::{BTreeMap, BTreeSet};

/// A follower gets one chance at the square the leader left, through their
/// next activation. A delayed turn is still the same activation.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(super) struct FieldSkills {
    follow: BTreeMap<UnitId, GridPos>,
    pub(super) dodge: BTreeSet<UnitId>,
    pub(super) advance: BTreeMap<UnitId, GridPos>,
    helped: BTreeMap<UnitId, u32>,
    followed: BTreeMap<UnitId, u32>,
    reacted: BTreeMap<UnitId, u32>,
    holds: BTreeMap<UnitId, UnitId>,
    doors: BTreeMap<GridPos, (UnitId, u32)>,
    crossed: BTreeSet<(UnitId, GridPos)>,
}

impl Battle {
    pub(super) fn credit_transport(&mut self, id: UnitId, patient: Knack) {
        self.practise(id, Knack::Bearer);
        self.practise(id, patient);
    }
    pub(super) fn encode_field_skills(&self, h: &mut crate::replay::Fnv1a) {
        let state = &self.field_skills;
        let tile = |p: GridPos| u64::from(p.x) | (u64::from(p.y) << 16) | (u64::from(p.z) << 32);
        for steps in [&state.follow, &state.advance] {
            h.write_u64(steps.len() as u64);
            for (id, at) in steps {
                h.write_u64(id.0.into());
                h.write_u64(tile(*at));
            }
        }
        h.write_u64(state.dodge.len() as u64);
        for id in &state.dodge {
            h.write_u64(id.0.into());
        }
        for turns in [&state.helped, &state.followed, &state.reacted] {
            h.write_u64(turns.len() as u64);
            for (id, round) in turns {
                h.write_u64(id.0.into());
                h.write_u64((*round).into());
            }
        }
        h.write_u64(state.holds.len() as u64);
        for (id, target) in &state.holds {
            h.write_u64(id.0.into());
            h.write_u64(target.0.into());
        }
        h.write_u64(state.doors.len() as u64);
        for (at, (id, round)) in &state.doors {
            h.write_u64(tile(*at));
            h.write_u64(id.0.into());
            h.write_u64((*round).into());
        }
        h.write_u64(state.crossed.len() as u64);
        for (id, at) in &state.crossed {
            h.write_u64(id.0.into());
            h.write_u64(tile(*at));
        }
    }

    pub(super) fn finish_field_steps(&mut self, id: UnitId) {
        self.field_skills.dodge.remove(&id);
        self.field_skills.advance.remove(&id);
        self.field_skills.follow.remove(&id);
    }

    pub(super) fn grappling(&self, id: UnitId) -> Option<UnitId> {
        self.field_skills.holds.get(&id).copied()
    }

    pub(super) fn grappled(&self, id: UnitId) -> bool {
        self.grappling(id).is_some() || self.field_skills.holds.values().any(|v| *v == id)
    }

    /// No voluntary departure while held. A fall, blast or forced move
    /// still works and breaks the hold, as does either party going down.
    pub(super) fn check_grapple(
        &self,
        grid: &TileGrid,
        command: Command,
    ) -> Result<(), BattleError> {
        if self.field_skills.holds.is_empty() {
            return Ok(());
        }
        let moving = match command {
            Command::Move { unit, .. }
            | Command::Extract { unit }
            | Command::Drop { unit, .. }
            | Command::Climb { unit, .. }
            | Command::PullCivilian { unit, .. }
            | Command::Talent {
                unit,
                knack:
                    Knack::Slipstream
                    | Knack::Sidestep
                    | Knack::FollowThrough
                    | Knack::FiremansLift
                    | Knack::LastOneOut
                    | Knack::FurnitureMover
                    | Knack::Leapfrog
                    | Knack::Matador,
                ..
            } => self.grappled(unit),
            Command::Interact { unit, at } if grid.fixture(at) == Some(Fixture::Lift) => {
                self.grappled(unit)
            }
            Command::Swap { unit, target } => self.grappled(unit) || self.grappled(target),
            Command::Trial {
                unit,
                order: trial::TrialOrder::Extract,
            } => self.grappled(unit),
            _ => false,
        };
        if moving {
            Err(BattleError::Unavailable)
        } else {
            Ok(())
        }
    }

    pub(super) fn field_order(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        knack: Knack,
        at: GridPos,
        choice: u8,
    ) -> Result<(), BattleError> {
        let (from, _) = self.terrain_actor(id, 0)?;
        if at.z != from.z || !in_melee_reach(grid, from, at) || grid.rail_to(from, at).is_some() {
            return Err(BattleError::NotAdjacent);
        }
        if knack == Knack::Wrestler
            && choice == 1
            && let Some(target) = self.grappling(id)
            && self.unit(target).is_some_and(|u| u.pos == at)
        {
            self.field_skills.holds.remove(&id);
            return Ok(());
        }
        if choice != 0 || self.carrying(id) && knack != Knack::Relay {
            return Err(BattleError::Unavailable);
        }
        if self.unit(id).is_some_and(Unit::kneeling) {
            return Err(BattleError::Kneeling);
        }
        match knack {
            Knack::Sidestep if self.field_skills.dodge.contains(&id) => {
                self.safe_landing(grid, from, at)?;
                self.field_skills.dodge.remove(&id);
            }
            Knack::Slipstream
                if self.field_skills.follow.get(&id) == Some(&at)
                    && self.field_skills.followed.get(&id) != Some(&self.round_number) =>
            {
                self.safe_landing(grid, from, at)?;
                self.field_skills.follow.remove(&id);
                self.field_skills.followed.insert(id, self.round_number);
            }
            Knack::FollowThrough if self.field_skills.advance.get(&id) == Some(&at) => {
                self.safe_landing(grid, from, at)?;
                self.field_skills.advance.remove(&id);
            }
            Knack::FiremansLift | Knack::LastOneOut => {
                let exit = knack == Knack::LastOneOut;
                if exit
                    && (!self.extraction_enabled() || self.trial.is_some() || !grid.is_exit(from))
                {
                    return Err(BattleError::Unavailable);
                }
                if !exit
                    && (!crate::path::is_standable(grid, at)
                        || Self::surface_status(grid, at).is_some())
                {
                    return Err(BattleError::Blocked);
                }
                if let Some(patient) = self.occupant(at).map(Unit::id) {
                    self.pick_agent(grid, id, patient, 0)?;
                    if exit {
                        return self.extract(grid, effects, id);
                    }
                } else if !exit
                    && let Some(patient) = self
                        .crowd
                        .present()
                        .iter()
                        .find(|c| c.pos() == at)
                        .map(Civilian::id)
                {
                    self.pick_civilian(grid, id, patient, 0)?;
                } else {
                    return Err(BattleError::Unavailable);
                }
            }
            Knack::Relay | Knack::SecondPairOfHands => {
                return self.partner_help(grid, id, knack, at);
            }
            Knack::Wrestler => {
                let foe = self
                    .occupant(at)
                    .filter(|u| {
                        u.side == Side::Enemy
                            && u.down.is_none()
                            && u.footprint == Footprint::Single
                            && !self.grappled(u.id)
                    })
                    .map(Unit::id)
                    .ok_or(BattleError::Unavailable)?;
                if self.grappled(id) {
                    return Err(BattleError::Unavailable);
                }
                let (_, ap) = self.terrain_actor(id, SHOVE_AP * UNITS_PER_AP)?;
                self.set_ap(id, ap);
                self.field_skills.holds.insert(id, foe);
                face_target(&mut self.units, id, from, at);
                return Ok(());
            }
            _ => return Err(BattleError::Unavailable),
        }
        if let Some((agent, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            agent.pos = at;
        }
        face_target(&mut self.units, id, from, at);
        self.follow_passengers(id, at);
        effects.events.push(Event::Moved { unit: id, to: at });
        self.step_onto_surface(grid, effects, id);
        Ok(())
    }

    fn partner_help(
        &mut self,
        grid: &TileGrid,
        id: UnitId,
        knack: Knack,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let partner = self
            .occupant(at)
            .filter(|u| u.side == Side::Squad && u.down.is_none() && !self.is_knocked_down(u.id))
            .ok_or(BattleError::Unavailable)?;
        let other = partner.id;
        let (_, left) = self.terrain_actor(id, UNITS_PER_AP)?;
        if knack == Knack::Relay {
            if self.carrying(other)
                || partner.kneeling()
                || Self::surface_status(grid, at).is_some()
            {
                return Err(BattleError::Unavailable);
            }
            if let Some(c) = self.crowd.passenger(id) {
                self.crowd.place_patient(c.id(), Some(other), at);
            } else if let Some((patient, _)) =
                self.units.iter_mut().find(|(u, _)| u.carrier == Some(id))
            {
                patient.carrier = Some(other);
                patient.pos = at;
            } else {
                return Err(BattleError::Unavailable);
            }
            self.set_watch(other, 0);
        } else {
            if self.field_skills.helped.get(&id) == Some(&self.round_number) {
                return Err(BattleError::Unavailable);
            }
            let increased = self
                .ap_of(other)
                .assisted(self.endurance(other))
                .ok_or(BattleError::Unavailable)?;
            self.set_ap(other, increased);
            self.field_skills.helped.insert(id, self.round_number);
        }
        self.set_ap(id, left);
        Ok(())
    }

    /// A voluntary step is the only movement that sets up Slipstream or
    /// provokes an Opportunist. Guard and other hazards resolve afterwards.
    pub(super) fn field_step(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        from: GridPos,
        to: GridPos,
        mut reaction: impl FnMut(&Battle, &TileGrid, &Unit, &Unit, Reaction) -> AttackRoll,
    ) {
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return;
        }
        let Some(mover) = self.unit(id) else { return };
        if mover.side == Side::Enemy {
            let mut prior = mover.clone();
            prior.pos = from;
            let ready: Vec<_> = self
                .units()
                .filter(|u| {
                    u.side == Side::Squad
                        && u.down.is_none()
                        && !self.is_knocked_down(u.id)
                        && !self.carrying(u.id)
                        && u.has_knack(Knack::Opportunist)
                        && self.field_skills.reacted.get(&u.id) != Some(&self.round_number)
                        && u.contact(grid, mover).is_none()
                })
                .filter_map(|u| Some((u.clone(), u.contact(grid, &prior)?)))
                .collect();
            for (agent, (origin, at)) in ready {
                if self.unit(id).is_none_or(|u| u.down.is_some()) {
                    break;
                }
                let chance = prior.melee_chance(origin, at);
                let preview = Reaction::Melee(chance);
                self.field_skills
                    .reacted
                    .insert(agent.id, self.round_number);
                effects.events.push(Event::Reaction {
                    unit: agent.id,
                    target: id,
                    at,
                    chance,
                });
                effects.acts.push(Act {
                    at,
                    noise: Noise::Quiet,
                    seen: vec![origin, at],
                });
                if reaction(self, grid, &agent, &prior, preview) == AttackRoll::Hit {
                    let victim = self.unit(id).cloned();
                    if let Some(mut victim) = victim {
                        victim.pos = from;
                        self.melee_hit(grid, effects, &agent, &victim, origin);
                    }
                    if self.unit(id).is_some_and(|u| u.down.is_some()) && self.active() == Some(id)
                    {
                        self.finish_activation(grid, effects);
                    }
                } else {
                    effects.events.push(Event::Missed {
                        attacker: agent.id,
                        target: id,
                    });
                }
            }
        } else if mover.side == Side::Squad {
            let followers: Vec<_> = self
                .units()
                .filter(|u| {
                    u.side == Side::Squad
                        && u.id != id
                        && u.down.is_none()
                        && u.has_knack(Knack::Slipstream)
                        && in_melee_reach(grid, u.pos, from)
                })
                .map(Unit::id)
                .collect();
            for who in followers {
                self.field_skills.follow.insert(who, from);
            }
            if matches!(grid.device(to), Some(Device::Door | Device::Locked)) {
                if self.field_skills.doors.get(&to).is_some_and(|&(other, r)| {
                    other != id && r.saturating_add(1) >= self.round_number
                }) && self.under_watch(grid, [from, to])
                    && self.field_skills.crossed.insert((id, to))
                {
                    self.practise(id, Knack::Slipstream);
                }
                self.field_skills.doors.insert(to, (id, self.round_number));
            }
        }
    }

    pub(super) fn credit_field_skills(
        &mut self,
        grid: &TileGrid,
        effects: &ActionEffects,
        command: Command,
    ) {
        for event in &effects.events {
            if let Event::Restrained { unit, .. } = *event {
                self.practise(unit, Knack::Wrestler);
            }
        }
        if self.objective.task() == crate::objectives::Task::Infiltration
            && self.outcome() == Some(Outcome::SquadWon)
            && let Some(courier) = self.objective.courier()
        {
            self.practise(courier, Knack::Catfoot);
        }
        if let Command::Extract { unit }
        | Command::Talent {
            unit,
            knack: Knack::LastOneOut,
            ..
        }
        | Command::Trial {
            unit,
            order: trial::TrialOrder::Extract,
        } = command
            && self.living(Side::Squad) == 0
            && self.outcome() == Some(Outcome::SquadWon)
            && self.safe_agent(unit).is_some()
        {
            self.practise(unit, Knack::LastOneOut);
        }
        if !self.field_skills.holds.is_empty() {
            let holds = std::mem::take(&mut self.field_skills.holds);
            for (id, other) in holds {
                let moved = effects
                    .events
                    .iter()
                    .any(|e| matches!(*e,Event::Moved{unit,..} if unit==id || unit==other));
                if !moved
                    && let (Some(a), Some(b)) = (self.unit(id), self.unit(other))
                    && a.down.is_none()
                    && b.down.is_none()
                    && !self.is_knocked_down(id)
                    && !self.is_knocked_down(other)
                    && in_melee_reach(grid, a.pos, b.pos)
                {
                    self.field_skills.holds.insert(id, other);
                }
            }
        }
    }

    pub(super) fn braced(&self, g: &TileGrid, at: GridPos) -> bool {
        self.occupant(at).is_some_and(|u| {
            u.has_knack(Knack::Counterweight) && u.down.is_none() && !self.is_knocked_down(u.id)
        }) && step_cells(at).iter().any(|&p| {
            p.z == at.z
                && manhattan(at, p) == 1
                && g.get(p).is_some_and(|part| part.kind == PartKind::Wall)
        })
    }

    pub(super) fn keeping_alive(&self, grid: &TileGrid, pos: GridPos) -> bool {
        self.units().any(|u| {
            u.side == Side::Squad
                && u.down.is_none()
                && !self.is_knocked_down(u.id)
                && u.has_knack(Knack::StayWithMe)
                && in_melee_reach(grid, u.pos, pos)
        })
    }

    pub(super) fn assisted_recovery(
        &mut self,
        grid: &TileGrid,
        id: UnitId,
        at: GridPos,
        urgent: bool,
    ) {
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return;
        }
        if urgent {
            self.practise(id, Knack::StayWithMe);
        }
        let helpers: Vec<_> = self
            .units()
            .filter(|u| {
                u.id != id
                    && u.side == Side::Squad
                    && u.down.is_none()
                    && !self.is_knocked_down(u.id)
                    && in_melee_reach(grid, u.pos, at)
            })
            .map(Unit::id)
            .collect();
        for helper in helpers {
            self.practise(helper, Knack::SecondPairOfHands);
        }
    }
}

#[cfg(test)]
mod tests;
