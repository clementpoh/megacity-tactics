//! Borrowed secrets that go on working after they are used (ADR 0057): Wellspring's daylight
//! lamp, Panorama's stand-in projector and Skyward's litany.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Steps around a daylight lamp that the squad sees, through walls, on the lamp's level.
pub const LAMP_RADIUS: u16 = 3;
/// Ends of rounds that a lamp burns for.
pub const LAMP_ROUNDS: u8 = 3;
/// What a lamp adds to the spread in its district.
pub const LAMP_SPREAD: u8 = 3;
pub const PROJECT_AP: u16 = 2;
/// Steps from the agent that a stand-in can appear at.
pub const PROJECT_RANGE: u16 = 6;
pub const LITANY_AP: u16 = 1;
/// Steps around its carrier that the litany reaches.
pub const LITANY_RADIUS: u16 = 6;
/// What the litany adds to the spread in its district.
pub const LITANY_SPREAD: u8 = 5;
/// A stand-in answers to its owner's id plus this, which no unit has.
const STAND_IN_BASE: u16 = 40_000;

/// Horrors near `bearer` leave the squad alone, except for those that were attacked.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Litany {
    bearer: UnitId,
    roused: BTreeSet<UnitId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lasting {
    /// Burning lamps, with the rounds each has left.
    lamps: BTreeMap<GridPos, u8>,
    /// The copy each agent projects. It is light, so it fills no tile and nothing can hurt it.
    stand_ins: BTreeMap<UnitId, GridPos>,
    litany: Option<Litany>,
    /// What this mission's secrets add to the spread.
    spread: u8,
}

impl Lasting {
    /// The end of a round.
    pub(super) fn fade(&mut self) {
        self.lamps.retain(|_, rounds| {
            *rounds = rounds.saturating_sub(1);
            *rounds > 0
        });
    }

    /// `id` starts a turn, so what it projected or played a round ago ends.
    pub(super) fn expire(&mut self, id: UnitId) {
        self.stand_ins.remove(&id);
        self.litany = self.litany.take().filter(|l| l.bearer != id);
    }
}

/// Whom an order is aimed at, and the hit points of every horror before it.
#[derive(Default)]
pub(super) struct Calm {
    aimed: Option<UnitId>,
    health: Vec<(UnitId, u16)>,
}

fn stand_in(owner: UnitId) -> UnitId {
    UnitId(owner.0.saturating_add(STAND_IN_BASE))
}

impl Battle {
    /// Burning lamps, with the rounds each has left.
    pub fn lamps(&self) -> impl Iterator<Item = (GridPos, u8)> + '_ {
        self.lasting.lamps.iter().map(|(&at, &rounds)| (at, rounds))
    }

    /// Whether a lamp shows the squad `at`.
    pub fn lit(&self, at: GridPos) -> bool {
        self.lasting
            .lamps
            .keys()
            .any(|&lamp| lamp.z == at.z && crate::ranged::distance(lamp, at) <= LAMP_RADIUS)
    }

    /// Whether a drone or a lamp shows the squad `at`. It gives nobody a line of fire.
    pub(crate) fn sees_remotely(&self, grid: &TileGrid, at: GridPos) -> bool {
        self.lit(at)
            || self
                .drones()
                .any(|(_, from)| crate::fog::sees(grid, from, at))
    }

    /// Each agent with a stand-in, and where it is.
    pub fn stand_ins(&self) -> impl Iterator<Item = (UnitId, GridPos)> + '_ {
        self.lasting.stand_ins.iter().map(|(&id, &at)| (id, at))
    }

    /// The agent whose stand-in `target` is, and where that is.
    pub fn stand_in(&self, target: UnitId) -> Option<(UnitId, GridPos)> {
        self.stand_ins()
            .find(|&(owner, _)| stand_in(owner) == target)
    }

    /// Who carries the litany that is playing.
    pub fn litany(&self) -> Option<UnitId> {
        self.lasting.litany.as_ref().map(|l| l.bearer)
    }

    pub fn secret_spread(&self) -> u8 {
        self.lasting.spread
    }

    /// Whether the litany makes `unit` leave the squad alone.
    pub fn is_lulled(&self, unit: &Unit) -> bool {
        unit.side == Side::Enemy
            && unit.kind.is_horror()
            && self.lasting.litany.as_ref().is_some_and(|l| {
                !l.roused.contains(&unit.id)
                    && self
                        .unit(l.bearer)
                        .is_some_and(|bearer| in_litany(bearer.pos, unit))
            })
    }

    /// Every cell that `id` could put a stand-in on. AP is not checked.
    pub fn stand_in_reach(&self, grid: &TileGrid, id: UnitId) -> Vec<GridPos> {
        let Some(unit) = self.unit(id).filter(|u| u.holds(Belt::StandInProjector)) else {
            return Vec::new();
        };
        grid.iter()
            .map(|(p, _)| p)
            .filter(|&p| self.stand_in_fits(grid, unit, p).is_ok())
            .collect()
    }

    fn stand_in_fits(&self, grid: &TileGrid, unit: &Unit, at: GridPos) -> Result<(), BattleError> {
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        if !crate::path::is_standable(grid, at) {
            return Err(BattleError::NotTargetable);
        }
        if self.occupied(at) {
            return Err(BattleError::Occupied);
        }
        if crate::ranged::distance(unit.pos, at) > PROJECT_RANGE {
            return Err(BattleError::OutOfRange);
        }
        if !unit.sees_cell(grid, at) {
            return Err(BattleError::Blocked);
        }
        Ok(())
    }

    pub(super) fn project(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let item = Belt::StandInProjector;
        let (unit, left) = self.belt_actor(id, item, PROJECT_AP)?;
        let from = unit.pos;
        self.stand_in_fits(grid, unit, at)?;
        self.use_up(id, item, left);
        face_target(&mut self.units, id, from, at);
        self.lasting.stand_ins.insert(id, at);
        e.events.push(Event::Projected { unit: id, at });
        Ok(())
    }

    pub(super) fn play_litany(
        &mut self,
        e: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        let item = Belt::Litany;
        let (_, left) = self.belt_actor(id, item, LITANY_AP)?;
        self.use_up(id, item, left);
        self.lasting.litany = Some(Litany {
            bearer: id,
            roused: BTreeSet::new(),
        });
        self.lasting.spread = self.lasting.spread.saturating_add(LITANY_SPREAD);
        e.events.push(Event::PlayedLitany { unit: id });
        Ok(())
    }

    pub(super) fn light_lamp(&mut self, at: GridPos) {
        self.lasting.lamps.insert(at, LAMP_ROUNDS);
        self.lasting.spread = self.lasting.spread.saturating_add(LAMP_SPREAD);
    }

    /// The battle as `id` believes it to be: a person takes every stand-in for the agent it
    /// copies. `None` if there is nothing to be fooled by, or `id` is a horror.
    pub(crate) fn as_believed_by(&self, id: UnitId) -> Option<Battle> {
        let fooled = self
            .unit(id)
            .is_some_and(|u| u.side == Side::Enemy && !u.kind.is_horror());
        if !fooled || self.lasting.stand_ins.is_empty() {
            return None;
        }
        let mut belief = self.clone();
        belief.lasting.stand_ins.clear();
        for (owner, at) in self.stand_ins() {
            if let Some(agent) = self.unit(owner) {
                let mut copy = agent.clone();
                copy.id = stand_in(owner);
                copy.pos = at;
                copy.reactions = 0;
                belief.units.push((copy, Ap::empty()));
            }
        }
        Some(belief)
    }

    /// An enemy shoots or swings at a stand-in. It costs what the real thing would, and goes
    /// straight through. The stand-in stays up for the next one.
    pub(super) fn strike_stand_in(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        (owner, at): (UnitId, GridPos),
        mode: Option<ShotMode>,
    ) -> Result<(), BattleError> {
        self.require_up(id)?;
        self.require_active(id)?;
        let actor = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if actor.side != Side::Enemy {
            return Err(BattleError::FriendlyFire);
        }
        let from = actor.pos;
        if mode.is_some() {
            self.fire(grid, e, id, at, mode, None)?;
        } else {
            if !in_melee_reach(grid, from, at) {
                return Err(BattleError::NotAdjacent);
            }
            let ap = self
                .ap_of(id)
                .spend(u16::from(ATTACK_AP) * UNITS_PER_AP)
                .ok_or(BattleError::NotEnoughAp)?;
            self.set_ap(id, ap);
            face_target(&mut self.units, id, from, at);
        }
        e.events.push(Event::StruckStandIn {
            attacker: id,
            owner,
            at,
        });
        Ok(())
    }

    /// A stand-in and the litany stop when the agent who started them goes down.
    pub(super) fn end_lasting(&mut self) {
        let mut lasting = std::mem::take(&mut self.lasting);
        let up = |id| self.unit(id).is_some_and(|u| u.down.is_none());
        lasting.stand_ins.retain(|&id, _| up(id));
        lasting.litany = lasting.litany.take().filter(|l| up(l.bearer));
        self.lasting = lasting;
    }

    /// What `rouse` has to know from before `command` is carried out.
    pub(super) fn before_blow(&self, command: Command) -> Calm {
        let squad = |id| self.unit(id).is_some_and(|u| u.side == Side::Squad);
        if self.lasting.litany.is_none() {
            return Calm::default();
        }
        let aimed = match command {
            Command::Shove { unit, at } | Command::Judo { unit, at, .. } => {
                self.occupant(at).map(|u| (unit, u.id))
            }
            _ => command.aimed_at().map(|(unit, target, _)| (unit, target)),
        };
        let health = if self.active().is_some_and(squad) {
            self.units()
                .filter(|u| u.kind.is_horror())
                .map(|u| (u.id, u.hp))
                .collect()
        } else {
            Vec::new()
        };
        Calm {
            aimed: aimed.filter(|&(by, _)| squad(by)).map(|(_, target)| target),
            health,
        }
    }

    /// Whoever the squad has aimed at or hurt no longer listens to the litany.
    pub(super) fn rouse(&mut self, events: &[Event], calm: Calm) {
        let squad = |id| self.unit(id).is_some_and(|u| u.side == Side::Squad);
        let shot = events.iter().filter_map(|event| match event {
            Event::Reaction { unit, target, .. } if squad(*unit) => Some(*target),
            _ => None,
        });
        let hurt = calm
            .health
            .iter()
            .filter(|&&(id, hp)| self.unit(id).is_some_and(|u| u.hp < hp))
            .map(|&(id, _)| id);
        let roused: Vec<UnitId> = calm.aimed.into_iter().chain(shot).chain(hurt).collect();
        if let Some(litany) = &mut self.lasting.litany {
            litany.roused.extend(roused);
        }
    }

    pub(super) fn encode_lasting(&self, h: &mut crate::replay::Fnv1a) {
        let Lasting {
            lamps,
            stand_ins,
            litany,
            spread,
        } = &self.lasting;
        if self.lasting == Lasting::default() {
            return;
        }
        h.write_u64(0x4C41_5354);
        h.write_u64((*spread).into());
        let mut cell = |at: &GridPos, value: u64| {
            for v in [at.x.into(), at.y.into(), at.z.into(), value] {
                h.write_u64(v);
            }
        };
        for (at, rounds) in lamps {
            cell(at, (*rounds).into());
        }
        for (id, at) in stand_ins {
            cell(at, u64::from(id.0) << 8);
        }
        if let Some(l) = litany {
            h.write_u64(0x004C_4954);
            h.write_u64(l.bearer.0.into());
            for id in &l.roused {
                h.write_u64(id.0.into());
            }
        }
    }
}

/// Whether the litany reaches any part of `unit` from an agent at `from`.
pub fn in_litany(from: GridPos, unit: &Unit) -> bool {
    unit.cells()
        .any(|p| crate::civilians::noise_distance(from, p) <= LITANY_RADIUS)
}
