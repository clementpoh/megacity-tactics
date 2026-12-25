//! Field repairs, controls and crowd orders. Only successful operations count.
//! Everything here is confined to a single deployment.
use super::*;
use crate::civilians::{Movement, Role};
use crate::grid::{Device, Fixture};
use std::collections::{BTreeMap, BTreeSet};

const SEAL_ROUNDS: u32 = 2;

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(super) struct CivicState {
    ruptures: BTreeMap<GridPos, EmbeddedSystem>,
    sealed: BTreeMap<GridPos, u32>,
    spent: BTreeSet<GridPos>,
    picked: BTreeMap<UnitId, (GridPos, GridPos, u32, u16)>,
    door: Option<(UnitId, GridPos)>,
    guided: BTreeMap<CivilianId, (UnitId, bool)>,
    escorts: BTreeMap<CivilianId, UnitId>,
    exits: BTreeSet<(UnitId, GridPos)>,
    controls: BTreeSet<UnitId>,
    credited: BTreeSet<(UnitId, GridPos)>,
}

impl Battle {
    pub(super) fn encode_civic(&self, h: &mut crate::replay::Fnv1a) {
        let p = |p: GridPos| u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.z) << 32;
        let c = &self.civic;
        h.write_u64(c.ruptures.len() as u64);
        for (&at, &line) in &c.ruptures {
            h.write_u64(p(at));
            h.write_u64(u64::from(line == EmbeddedSystem::WaterMain));
        }
        h.write_u64(c.sealed.len() as u64);
        for (&at, &round) in &c.sealed {
            h.write_u64(p(at));
            h.write_u64(round.into());
        }
        h.write_u64(c.spent.len() as u64);
        for &at in &c.spent {
            h.write_u64(p(at));
        }
        h.write_u64(c.picked.len() as u64);
        for (id, &(at, from, round, hp)) in &c.picked {
            h.write_u64(id.0.into());
            h.write_u64(p(at));
            h.write_u64(p(from));
            h.write_u64(round.into());
            h.write_u64(hp.into());
        }
        h.write_u64(u64::from(c.door.is_some()));
        if let Some((id, at)) = c.door {
            h.write_u64(id.0.into());
            h.write_u64(p(at));
        }
        h.write_u64(c.guided.len() as u64);
        for (person, (id, panic)) in &c.guided {
            h.write_u64(person.0.into());
            h.write_u64(id.0.into());
            h.write_u64(u64::from(*panic));
        }
        h.write_u64(c.escorts.len() as u64);
        for (person, id) in &c.escorts {
            h.write_u64(person.0.into());
            h.write_u64(id.0.into());
        }
        h.write_u64(c.controls.len() as u64);
        for id in &c.controls {
            h.write_u64(id.0.into());
        }
        for set in [&c.exits, &c.credited] {
            h.write_u64(set.len() as u64);
            for &(id, at) in set {
                h.write_u64(id.0.into());
                h.write_u64(p(at));
            }
        }
    }

    pub(super) fn guide(&mut self, id: UnitId, person: CivilianId, panicked: bool) {
        if self.lineup.is_some_and(|l| l.tracks_talents()) {
            self.civic.guided.insert(person, (id, panicked));
        }
    }

    pub(super) fn escorts(&self, g: &TileGrid) -> Vec<(CivilianId, GridPos)> {
        self.civic
            .escorts
            .iter()
            .filter_map(|(&person, &id)| {
                let leader = self.unit(id)?;
                (leader.down.is_none() && !g.is_exit(leader.pos)).then_some((person, leader.pos))
            })
            .collect()
    }

    // A main normally floods just once. Sealing it buys two civilian phases
    // of dry passage, after which it floods again unless isolated at the valve.
    pub(super) fn expire_seals(&mut self, g: &mut TileGrid) {
        self.civic.sealed.retain(|&at, until| {
            if *until > self.round_number {
                return true;
            }
            if !g.switched(at) && g.get(at).is_some_and(|p| p.kind == PartKind::Rubble) {
                g.flood(at, crate::grid::FLOOD_RADIUS);
            }
            false
        });
    }

    pub(super) fn credit_civic(&mut self, g: &TileGrid, e: &ActionEffects, _command: Command) {
        self.civic.ruptures.extend(e.ruptures.iter().copied());
        self.civic.door = e
            .left_door
            .filter(|&(id, _)| self.trained(id, Knack::Doorman));
        let units = &self.units;
        self.civic.picked.retain(|id, (at, from, round, hp)| {
            self.round_number <= round.saturating_add(1)
                && g.get(*at).is_some_and(|d| d.kind == PartKind::Wall)
                && units.iter().any(|(u, _)| {
                    u.id == *id
                        && u.pos == *from
                        && u.down.is_none()
                        && u.hp == *hp
                        && !u
                            .conditions
                            .iter()
                            .any(|c| matches!(c.status, Status::KnockedDown | Status::Prone))
                })
        });
        if !self.civic.guided.is_empty() {
            let mut arrived = Vec::new();
            for c in self.crowd.evacuated() {
                if let Some((id, panicked)) = self.civic.guided.remove(&c.id()) {
                    self.civic.escorts.remove(&c.id());
                    arrived.push((id, panicked, c.pos()));
                }
            }
            for (id, panicked, exit) in arrived {
                if panicked {
                    self.practise(id, Knack::SteadyVoice);
                }
                if self.civic.exits.insert((id, exit)) {
                    self.practise(id, Knack::TrafficWarden);
                }
                self.practise(id, Knack::FamiliarFace);
            }
        }
        if !self.civic.controls.is_empty() && self.primary_complete() {
            for id in std::mem::take(&mut self.civic.controls) {
                self.practise(id, Knack::Improviser);
            }
        }
    }

    pub(super) fn moved_cover(&mut self, id: UnitId) {
        if self.unit(id).is_some_and(|u| {
            u.soldier.is_some_and(|s| {
                s.knacks.count(Knack::FurnitureMover)
                    == u.pending_knacks().count(Knack::FurnitureMover)
            })
        }) {
            self.practise(id, Knack::FurnitureMover);
        }
    }

    fn power_line(&self, g: &TileGrid, at: GridPos) -> bool {
        g.get(at)
            .and_then(|p| p.embedded)
            .is_some_and(|e| e.system == EmbeddedSystem::PowerConduit)
            || self.civic.ruptures.get(&at) == Some(&EmbeddedSystem::PowerConduit)
    }

    // Evaluate the effect against the working device before it changes.
    pub(super) fn control_deed(
        &self,
        g: &TileGrid,
        id: UnitId,
        at: GridPos,
        d: Device,
    ) -> Option<Knack> {
        use Device::*;
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return None;
        }
        match d {
            Drain
                if std::iter::once(at)
                    .chain(crate::grid::neighbours_on_level(at))
                    .flat_map(|p| g.pool_at(p))
                    .any(|q| !g.permanent_pool(q)) =>
            {
                Some(Knack::Plumber)
            }
            Shutoff(q) if !g.switched(q) && self.power_line(g, q) => Some(Knack::LiveWire),
            Keypad(q) if g.get(q).is_some_and(|p| p.kind == PartKind::Wall) => {
                Some(Knack::Locksmith)
            }
            Shelf(_) => Some(Knack::FurnitureMover),
            Door if !g.walk_door(at) => {
                let mut closed = g.clone();
                closed.change_door(at);
                let cut = self
                    .units()
                    .filter(|u| u.side == Side::Enemy && u.down.is_none())
                    .any(|foe| {
                        self.units()
                            .filter(|u| u.id != id && u.side == Side::Squad && u.down.is_none())
                            .any(|ally| {
                                let seen = |grid: &TileGrid| {
                                    foe.cells().any(|p| {
                                        crate::fog::sees_from_facing(grid, p, ally.pos, foe.facing)
                                    })
                                };
                                seen(g) && !seen(&closed)
                            })
                    });
                cut.then_some(Knack::Doorman)
            }
            _ => None,
        }
    }

    pub(super) fn credit_control(
        &mut self,
        g: &TileGrid,
        id: UnitId,
        at: GridPos,
        credit: Option<Knack>,
    ) {
        if !self.lineup.is_some_and(|l| l.tracks_talents()) {
            return;
        }
        if !self.primary_complete() {
            self.civic.controls.insert(id);
        }
        if let Some(k) = credit {
            if k == Knack::FurnitureMover {
                self.moved_cover(id);
            } else if k == Knack::Doorman
                || self
                    .civic
                    .credited
                    .insert((id, g.device(at).and_then(Device::link).unwrap_or(at)))
            {
                self.practise(id, k);
            }
        }
    }

    pub(super) fn civic_order(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        k: Knack,
        at: GridPos,
        choice: u8,
    ) -> Result<(), BattleError> {
        use BattleError::{Blocked, Unavailable};
        let agent = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        let (from, hp) = (agent.pos, agent.hp);
        if from.z != at.z || (from != at && !in_melee_reach(g, from, at)) {
            return Err(BattleError::NotAdjacent);
        }
        if choice != 0 && k != Knack::TrafficWarden {
            return Err(Unavailable);
        }
        let cost = match k {
            Knack::Doorman => 0,
            Knack::FurnitureMover => SHOVE_AP,
            _ => INTERACT_AP,
        };
        let pay = || {
            self.terrain_actor(id, cost * UNITS_PER_AP)
                .map(|(_, ap)| ap)
        };
        let ap = match k {
            Knack::Plumber
                if self.civic.ruptures.get(&at) == Some(&EmbeddedSystem::WaterMain)
                    && g.get(at).is_some_and(|p| p.kind == PartKind::Rubble)
                    && !g.switched(at)
                    && !self.civic.sealed.contains_key(&at)
                    && crate::silt::is_water(g, at) =>
            {
                let ap = pay()?;
                g.drain(at);
                self.civic
                    .sealed
                    .insert(at, self.round_number.saturating_add(SEAL_ROUNDS - 1));
                ap
            }
            Knack::LiveWire if g.switched(at) && self.power_line(g, at) => {
                let ap = pay()?;
                g.switch_line(at);
                ap
            }
            Knack::Doorman if self.civic.door == Some((id, at)) && !g.walk_door(at) => {
                let ap = pay()?;
                self.operate(g, e, at, Device::Door)?;
                e.events.push(Event::Operated {
                    unit: id,
                    fixture: Fixture::Device(Device::Door),
                });
                ap
            }
            Knack::Locksmith
                if g.device(at) == Some(Device::Locked)
                    && g.get(at).is_some_and(|d| d.kind == PartKind::Wall) =>
            {
                let ap = pay()?;
                match self.civic.picked.get(&id) {
                    Some(&(door, _, round, _)) if door == at => {
                        if round == self.round_number || self.occupied(at) || !g.change_door(at) {
                            return Err(Unavailable);
                        }
                        self.civic.picked.remove(&id);
                        e.events.push(Event::Operated {
                            unit: id,
                            fixture: Fixture::Device(Device::Locked),
                        });
                    }
                    _ => {
                        self.civic
                            .picked
                            .insert(id, (at, from, self.round_number, hp));
                    }
                }
                ap
            }
            Knack::Improviser
                if g.get(at).is_some_and(|d| d.kind == PartKind::Rubble)
                    && !self.civic.spent.contains(&at) =>
            {
                let fixture = g
                    .fixtures()
                    .iter()
                    .find(|(p, _)| *p == at)
                    .map(|(_, f)| *f)
                    .ok_or(Unavailable)?;
                let ap = pay()?;
                match fixture {
                    Fixture::Device(
                        d @ (Device::Keypad(_)
                        | Device::Shutoff(_)
                        | Device::Hydrant
                        | Device::Hatch(_)
                        | Device::Bridge(_)
                        | Device::Drain
                        | Device::Address
                        | Device::Sprinkler(_)),
                    ) => self.operate(g, e, at, d)?,
                    Fixture::Console { door } if g.open_door(door) => {}
                    Fixture::Vent => g.vent(at),
                    _ => return Err(Unavailable),
                }
                self.civic.spent.insert(at);
                e.events.push(Event::Operated { unit: id, fixture });
                ap
            }
            Knack::FurnitureMover
                if matches!(g.device(at), Some(Device::Cart | Device::Barrel)) =>
            {
                let to = beyond(at, from).ok_or(Blocked)?;
                if agent.kneeling()
                    || self.carrying(id)
                    || !g.can_hold_prop(from)
                    || !crate::path::is_standable(g, to)
                    || self.occupied(to)
                    || crate::path::corner_blocked(g, from, to)
                {
                    return Err(Blocked);
                }
                let ap = pay()?;
                if !g.slide(at, from) {
                    return Err(Blocked);
                }
                if let Some((agent, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
                    agent.pos = to;
                }
                e.events.push(Event::Displaced {
                    from: at,
                    to: from,
                    damage: 0,
                });
                e.events.push(Event::Moved { unit: id, to });
                self.set_ap(id, ap);
                self.step_onto_surface(g, e, id);
                return Ok(());
            }
            Knack::SteadyVoice | Knack::FamiliarFace | Knack::TrafficWarden => {
                let c = self
                    .crowd
                    .present()
                    .iter()
                    .find(|c| {
                        c.pos() == at
                            && c.role() == Role::Bystander
                            && c.down().is_none()
                            && c.carrier().is_none()
                    })
                    .ok_or(Unavailable)?;
                let person = c.id();
                if k == Knack::TrafficWarden {
                    let exit = *g.exits().get(usize::from(choice)).ok_or(Unavailable)?;
                    if c.movement() != Movement::Evacuating {
                        self.evacuate(g, e, id, person)?;
                    } else {
                        self.set_ap(id, pay()?);
                    }
                    self.civic.escorts.remove(&person);
                    self.crowd.direct_to(person, exit);
                    return Ok(());
                }
                if c.movement() != Movement::Fleeing {
                    return Err(Unavailable);
                }
                if k == Knack::FamiliarFace {
                    self.evacuate(g, e, id, person)?;
                    self.civic.escorts.insert(person, id);
                    return Ok(());
                }
                let ap = pay()?;
                self.crowd.calm(g, from);
                ap
            }
            _ => return Err(Unavailable),
        };
        self.set_ap(id, ap);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
