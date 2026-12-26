//! Field impressions are never target locks. Only Matador changes a position.
use super::*;
use crate::civilians::{Awareness, Nature};
use crate::grid::{Cloud, Device};
use crate::projects::Project;
use crate::replay::Fnv1a;
use crate::silt::is_water;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct UncannyState {
    ripples: BTreeSet<(u32, GridPos)>,
    // A fresh vent cannot be inferred from cloud duration. Old ordinary steam
    // also has one round left, and must continue to block Heat Sense.
    pub(super) vents: Vec<(UnitId, GridPos)>,
    echoes: BTreeMap<CivilianId, (GridPos, u32)>,
    stranded: BTreeSet<UnitId>,
    windups: BTreeMap<UnitId, (UnitId, GridPos, GridPos)>,
    dodges: BTreeMap<UnitId, [GridPos; 2]>,
}

impl Battle {
    pub(super) fn encode_uncanny(&self, h: &mut Fnv1a) {
        let pos = |p: GridPos| u64::from(p.x) | (u64::from(p.y) << 16) | (u64::from(p.z) << 32);
        let u = &self.uncanny;
        h.write_u64(u.ripples.len() as u64);
        for &(r, p) in &u.ripples {
            h.write_u64(pos(p));
            h.write_u64(r.into());
        }
        h.write_u64(u.vents.len() as u64);
        for &(id, p) in &u.vents {
            h.write_u64(id.0.into());
            h.write_u64(pos(p));
        }
        h.write_u64(u.echoes.len() as u64);
        for (&id, &(p, r)) in &u.echoes {
            h.write_u64(id.0.into());
            h.write_u64(pos(p));
            h.write_u64(r.into());
        }
        h.write_u64(u.stranded.len() as u64);
        for id in &u.stranded {
            h.write_u64(id.0.into());
        }
        h.write_u64(u.windups.len() as u64);
        for (&id, &(target, p, q)) in &u.windups {
            h.write_u64(id.0.into());
            h.write_u64(target.0.into());
            h.write_u64(pos(p));
            h.write_u64(pos(q));
        }
        h.write_u64(u.dodges.len() as u64);
        for (&id, &[p, q]) in &u.dodges {
            h.write_u64(id.0.into());
            h.write_u64(pos(p));
            h.write_u64(pos(q));
        }
    }

    fn observers(&self) -> impl Iterator<Item = &Unit> {
        self.units()
            .filter(|u| u.side == Side::Squad && u.down.is_none())
    }

    fn first_this_case(&self, id: UnitId, k: Knack) -> bool {
        self.unit(id).is_some_and(|u| {
            u.soldier.is_some_and(|s| {
                s.knacks.has_room(k) && s.knacks.count(k) == u.pending_knacks().count(k)
            })
        })
    }

    // Fire at a creature on the first command or intercept it with Guard:
    // the personal sighting still counts, at most once per species per case.
    pub(super) fn practise_sightings(&mut self, grid: &TileGrid) {
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return;
        }
        let expanded = self.lineup.is_some_and(|l| l.tracks_uncanny_deeds());
        let mut sightings = Vec::new();
        for monster in self.units().filter(|u| u.down.is_none()) {
            let k = match monster.kind {
                // A witnessed turn already counts. Only a first sighting
                // without that credit can add the extra deed this case.
                UnitKind::Window if expanded => Knack::ColdReader,
                UnitKind::Silt => Knack::WaterReader,
                UnitKind::Stoker(_) => Knack::HeatSense,
                _ => continue,
            };
            for a in self.observers() {
                if self.first_this_case(a.id, k) && a.sees_unit(grid, monster) {
                    sightings.push((a.id, k));
                }
            }
        }
        for (id, k) in sightings {
            if self.first_this_case(id, k) {
                self.practise(id, k);
            }
        }
    }

    pub(super) fn see_window_turn(&mut self, grid: &TileGrid, window: &Unit) {
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return;
        }
        let saw: Vec<_> = self
            .observers()
            .filter(|a| a.sees_unit(grid, window))
            .map(Unit::id)
            .collect();
        for id in saw {
            self.practise(id, Knack::ColdReader);
        }
    }

    // Witness sites stand in for Afterimages until they have their own actors.
    // Record where the witness was, not where the fleeing person is now.
    pub(super) fn remember_witnesses(&mut self, grid: &TileGrid) {
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return;
        }
        let mut fresh = Vec::new();
        for c in self.crowd.present() {
            if c.nature() == Nature::Human
                && c.awareness() == Awareness::Witness
                && let std::collections::btree_map::Entry::Vacant(e) =
                    self.uncanny.echoes.entry(c.id())
            {
                e.insert((c.pos(), self.round_number));
                fresh.push(c.pos());
            }
        }
        if fresh.is_empty() {
            return;
        }
        let k = Knack::DejaVu;
        let saw: Vec<_> = self
            .observers()
            .filter(|a| {
                self.first_this_case(a.id, k) && fresh.iter().any(|&p| a.sees_person(grid, p))
            })
            .map(Unit::id)
            .collect();
        for id in saw {
            self.practise(id, k);
        }
    }

    pub(super) fn swimmers(&self, grid: &TileGrid, d: Device) -> Vec<(UnitId, GridPos)> {
        if d != Device::Drain || !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return vec![];
        }
        self.units()
            .filter(|u| u.kind == UnitKind::Silt && u.down.is_none() && is_water(grid, u.pos))
            .map(|u| (u.id, u.pos))
            .collect()
    }

    pub(super) fn credit_stranded(
        &mut self,
        grid: &TileGrid,
        id: UnitId,
        swimmers: Vec<(UnitId, GridPos)>,
    ) {
        for (silt, p) in swimmers {
            if !is_water(grid, p) && self.uncanny.stranded.insert(silt) {
                self.practise(id, Knack::Undertow);
            }
        }
    }

    pub(super) fn credit_uncanny(
        &mut self,
        grid: &TileGrid,
        effects: &ActionEffects,
        command: Command,
    ) {
        // A landed punch, a forced move or a knockdown cancels the wind-up
        // without creating a dodge. A later wind-up may name someone else.
        self.uncanny.windups.retain(|brute, (_, mark, _)| {
            self.units
                .iter()
                .any(|(u, _)| u.id == *brute && u.haymaker == Some(*mark))
        });
        self.uncanny
            .ripples
            .retain(|(r, _)| r.saturating_add(1) >= self.round_number);
        // Only a real crawl counts. A drain under a stationary Silt still
        // belongs to its operator, and forced movement is not a crawl.
        if self.lineup.is_some_and(|l| l.tracks_uncanny_deeds())
            && let Command::Move { unit, to } = command
            && !is_water(grid, to)
            && let Some(silt) = self.unit(unit)
            && silt.kind == UnitKind::Silt
            && silt.down.is_none()
            && silt.pos == to
        {
            let observers: Vec<_> = self
                .observers()
                .filter(|a| self.first_this_case(a.id, Knack::Undertow) && a.sees_unit(grid, silt))
                .map(Unit::id)
                .collect();
            for id in observers {
                self.practise(id, Knack::Undertow);
            }
        }
        for event in &effects.events {
            if let Event::Moved { unit, to } = *event
                && is_water(grid, to)
                && self.unit(unit).is_some_and(|u| {
                    u.kind == UnitKind::Silt && !self.observers().any(|a| a.sees_unit(grid, u))
                })
            {
                self.uncanny.ripples.insert((self.round_number, to));
            }
        }
    }

    pub(super) fn finish_uncanny_turn(&mut self, grid: &TileGrid, id: UnitId) {
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return;
        }
        self.uncanny.dodges.remove(&id);
        // Close contact on the agent's own turn is our field measure of exposure.
        if self.first_this_case(id, Knack::BadFeeling)
            && let Some(a) = self.unit(id)
            && a.down.is_none()
            && self.units().any(|u| {
                u.side == Side::Enemy
                    && u.kind.is_horror()
                    && u.down.is_none()
                    && u.cells()
                        .any(|p| in_melee_reach(grid, a.pos, p) && a.sees_part(grid, u, p))
            })
        {
            self.practise(id, Knack::BadFeeling);
        }
    }

    pub(super) fn mark_dodge(&mut self, brute: UnitId, id: UnitId, at: GridPos, from: GridPos) {
        if self.lineup.is_some_and(|l| l.tracks_talents())
            && self.unit(id).is_some_and(|u| u.side == Side::Squad)
        {
            self.uncanny.windups.insert(brute, (id, at, from));
        }
    }
    pub(super) fn resolve_dodge(&mut self, brute: UnitId) {
        if let Some((id, at, from)) = self.uncanny.windups.remove(&brute)
            && self
                .unit(id)
                .is_some_and(|a| a.down.is_none() && a.pos != at)
        {
            self.practise(id, Knack::Matador);
            if self.trained(id, Knack::Matador) {
                self.uncanny.dodges.insert(id, [at, from]);
            }
        }
    }
    pub(super) fn matador(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let (from, _) = self.terrain_actor(id, 0)?;
        if !self
            .uncanny
            .dodges
            .get(&id)
            .is_some_and(|open| open.contains(&to))
            || self.grappled(id)
            || grid.rail_to(from, to).is_some()
            || self.unit(id).is_some_and(Unit::kneeling)
            || to.z != from.z
            || !in_melee_reach(grid, from, to)
            || !crate::path::is_standable(grid, to)
            || !self.grid_free(to)
        {
            return Err(BattleError::Unavailable);
        }
        let (u, _) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id)
            .ok_or(BattleError::UnknownUnit)?;
        u.pos = to;
        self.uncanny.dodges.remove(&id);
        self.follow_passengers(id, to);
        face_target(&mut self.units, id, from, to);
        e.events.push(Event::Moved { unit: id, to });
        self.step_onto_surface(grid, e, id);
        Ok(())
    }
}

/// A wall, a closed curtain or a floor ends the warning. A hidden creature
/// behind the agent or in steam is near enough to set it off.
const UNEASE_RADIUS: u16 = 5;
impl Battle {
    /// Per-agent hints. Never extend the squad view, provide visibility for
    /// targeting or expose a creature's identity through Bad Feeling.
    pub fn uncanny_marks(&self, grid: &TileGrid, id: UnitId) -> Vec<(Knack, GridPos)> {
        let Some(agent) = self.observers().find(|u| u.id == id) else {
            return vec![];
        };
        let sees = |p| agent.sees_cell(grid, p);
        let unseen = |u: &Unit| !self.observers().any(|a| a.sees_unit(grid, u));
        let mut marks = Vec::new();
        if agent.has_knack(Knack::ColdReader) && agent.briefing.has(Project::WindowAutopsy) {
            for c in self.crowd.present() {
                if c.nature() == Nature::Window
                    && c.awareness() == Awareness::Witness
                    && c.down().is_none()
                    && sees(c.pos())
                {
                    marks.push((Knack::ColdReader, c.pos()));
                }
            }
        }
        if agent.has_knack(Knack::HeatSense) {
            for u in self
                .units()
                .filter(|u| matches!(u.kind, UnitKind::Stoker(_)) && u.down.is_none() && unseen(u))
            {
                let vent = |obstruction| {
                    let crate::los::Obstruction::Steam(at) = obstruction else {
                        return false;
                    };
                    self.uncanny.vents.contains(&(u.id, at))
                        && grid.cloud(at)
                            == Some(Cloud::Steam {
                                rounds: crate::grid::VENT_STEAM_ROUNDS,
                            })
                };
                for p in u.cells() {
                    let distance = agent.pos.x.abs_diff(p.x).max(agent.pos.y.abs_diff(p.y));
                    if distance <= agent.helmet().sight()
                        && agent.faces(agent.pos, p)
                        && crate::los::trace_through(grid, agent.pos, p, vent).is_ok()
                    {
                        marks.push((Knack::HeatSense, p));
                    }
                }
            }
        }
        if agent.has_knack(Knack::Undertow) {
            let mut route = BTreeSet::new();
            for u in self.units().filter(|u| {
                u.kind == UnitKind::Silt
                    && u.down.is_none()
                    && !is_water(grid, u.pos)
                    && agent.sees_unit(grid, u)
            }) {
                if let Some(path) =
                    crate::enemy_ai::silt_route(grid, self, u, |p| is_water(grid, p))
                {
                    route.extend(path.steps.into_iter().take_while(|&p| sees(p)));
                }
            }
            marks.extend(route.into_iter().map(|p| (Knack::Undertow, p)));
        }
        if agent.has_knack(Knack::BadFeeling)
            && self.units().any(|u| {
                u.side == Side::Enemy
                    && u.kind.is_horror()
                    && u.down.is_none()
                    && unseen(u)
                    && u.cells().any(|p| {
                        p.z == agent.pos.z
                            && p.x.abs_diff(agent.pos.x).max(p.y.abs_diff(agent.pos.y))
                                <= UNEASE_RADIUS
                            && crate::los::trace_shot(grid, agent.pos, p).is_ok()
                    })
            })
        {
            marks.push((Knack::BadFeeling, agent.pos));
        }
        if agent.has_knack(Knack::WaterReader) {
            for &(r, p) in &self.uncanny.ripples {
                if r.saturating_add(1) == self.round_number && is_water(grid, p) {
                    marks.push((Knack::WaterReader, p));
                }
            }
        }
        if agent.has_knack(Knack::DejaVu) {
            for (&witness, &(p, r)) in &self.uncanny.echoes {
                if self.round_number <= r.saturating_add(1) && self.crowd.get(witness).is_some() {
                    marks.push((Knack::DejaVu, p));
                }
            }
        }
        if let Some(open) = self.uncanny.dodges.get(&id) {
            for &p in open {
                if sees(p)
                    && self.grid_free(p)
                    && in_melee_reach(grid, agent.pos, p)
                    && crate::path::is_standable(grid, p)
                {
                    marks.push((Knack::Matador, p));
                }
            }
        }
        marks
    }
}

#[cfg(test)]
mod tests;
