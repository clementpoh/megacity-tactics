//! What a helmet does to its wearer's senses (ADR 0024). Every question about what one agent
//! sees goes through here. Nobody without a loadout has a helmet, so enemies and civilians see
//! as they always did.
use super::*;
use crate::civilians::{GUNFIRE_RADIUS, noise_distance};
use crate::crews::Crew;
use crate::equipment::Helmet;
use crate::los::Obstruction;
use std::collections::BTreeMap;

/// How far a thermal visor finds people in steam, in steps.
pub const HEAT_RADIUS: u16 = 4;
/// How far a listening headset picks up footsteps. A level counts as `LEVEL_NOISE` steps.
pub const FOOTSTEP_RADIUS: u16 = 6;
/// How near a shot, a flash or an explosion has to be to drown them.
pub const DROWN_RADIUS: u16 = GUNFIRE_RADIUS;
/// AP that a flash or an explosion that near takes from the wearer's next turn.
pub const RINGING_AP: u16 = 1;

/// Someone whose steps can be heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Walker {
    Unit(UnitId),
    Civilian(CivilianId),
}

/// What reached one listening headset since its wearer's last turn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Ears {
    /// Where everyone stood at the start of that turn.
    stood: BTreeMap<Walker, GridPos>,
    drowned: bool,
    rung: bool,
    /// The footsteps marked this turn.
    marks: Vec<GridPos>,
}

impl Unit {
    pub fn helmet(&self) -> Helmet {
        self.loadout.map_or(Helmet::Standard, |kit| kit.helmet)
    }

    /// Whether `to` is on a side that this unit sees from `from`. Whoever attacks from any other
    /// side flanks it.
    pub fn faces(&self, from: GridPos, to: GridPos) -> bool {
        crate::fog::in_arc(from, to, self.facing, self.helmet().arc())
    }

    pub fn sees_cell(&self, grid: &TileGrid, at: GridPos) -> bool {
        self.sees_cell_from(grid, self.pos, at)
    }

    /// `sees_cell` as if it stood at `from`.
    pub fn sees_cell_from(&self, grid: &TileGrid, from: GridPos, at: GridPos) -> bool {
        self.faces(from, at) && crate::fog::sees_within(grid, from, at, self.helmet().sight())
    }

    /// Whether a thermal visor would show somebody warm at `at` through any steam between them.
    pub fn feels_heat(&self, grid: &TileGrid, at: GridPos) -> bool {
        self.helmet() == Helmet::ThermalVisor
            && self.faces(self.pos, at)
            && crate::ranged::distance(self.pos, at) <= HEAT_RADIUS
            && crate::los::trace_through(grid, self.pos, at, |o| matches!(o, Obstruction::Steam(_)))
                .is_ok()
    }

    /// Whether this unit would see a civilian or any other person at `at`.
    pub fn sees_person(&self, grid: &TileGrid, at: GridPos) -> bool {
        self.sees_cell(grid, at) || self.feels_heat(grid, at)
    }

    /// Silt are as cold as their water, so a thermal visor misses them.
    pub(crate) fn can_make_out(&self, other: &Unit) -> bool {
        self.helmet() != Helmet::ThermalVisor || other.kind != UnitKind::Silt
    }

    /// Whether this unit sees the part of `other` that is at `at`.
    pub(super) fn sees_part(&self, grid: &TileGrid, other: &Unit, at: GridPos) -> bool {
        self.can_make_out(other)
            && (self.cells().any(|p| self.sees_cell_from(grid, p, at)) || self.feels_heat(grid, at))
    }

    /// `sees_unit` without the heat that a thermal visor finds in steam.
    pub fn sees_plainly(&self, grid: &TileGrid, other: &Unit) -> bool {
        self.can_make_out(other) && other.cells().any(|at| self.sees_cell(grid, at))
    }
}

impl Battle {
    /// Every cell with somebody warm in it. A hidden Window is as warm as anyone.
    pub(crate) fn warm_cells(&self) -> impl Iterator<Item = GridPos> {
        let units = self.units().filter(|u| u.kind != UnitKind::Silt);
        let people = self.crowd.present().iter().map(Civilian::pos);
        units.flat_map(Unit::cells).chain(people)
    }

    /// The cells of everyone outside the squad whom only a thermal visor shows.
    pub fn heat_marks(&self, grid: &TileGrid) -> Vec<GridPos> {
        let agents = || {
            self.units()
                .filter(|u| u.side == Side::Squad && u.down.is_none())
        };
        if !agents().any(|u| u.helmet() == Helmet::ThermalVisor) {
            return Vec::new();
        }
        self.warm_cells()
            .filter(|&at| {
                !agents().any(|u| u.occupies(at))
                    && agents().any(|u| u.feels_heat(grid, at))
                    && !agents().any(|u| u.sees_cell(grid, at))
                    && !self
                        .drones()
                        .any(|(_, from)| crate::fog::sees(grid, from, at))
            })
            .collect()
    }

    /// Where the active agent's headset heard somebody the squad cannot see. A mark never says
    /// who it is, and nobody can aim at it.
    pub fn footsteps(&self) -> &[GridPos] {
        self.active()
            .and_then(|id| self.ears.get(&id))
            .map_or(&[], |ears| &ears.marks)
    }

    /// Whether noise has already spoiled what this agent's headset picks up next turn.
    pub fn is_drowned_out(&self, id: UnitId) -> bool {
        self.ears.get(&id).is_some_and(|ears| ears.drowned)
    }

    /// Whether this agent will have less to do next turn because of a flash or an explosion.
    pub fn has_ringing_ears(&self, id: UnitId) -> bool {
        self.ears.get(&id).is_some_and(|ears| ears.rung)
    }

    fn listeners(&self, at: GridPos) -> Vec<UnitId> {
        self.units()
            .filter(|u| u.helmet() == Helmet::ListeningHeadset && u.down.is_none())
            .filter(|u| noise_distance(u.pos, at) <= DROWN_RADIUS)
            .map(Unit::id)
            .collect()
    }

    /// Gunfire at `at`, or something as loud.
    pub(super) fn drown(&mut self, at: GridPos) {
        for id in self.listeners(at) {
            self.ears.entry(id).or_default().drowned = true;
        }
    }

    /// A flash or an explosion at `at`.
    pub(super) fn ring_ears(&mut self, e: &mut ActionEffects, at: GridPos) {
        for id in self.listeners(at) {
            let ears = self.ears.entry(id).or_default();
            ears.drowned = true;
            if !std::mem::replace(&mut ears.rung, true) {
                e.events.push(Event::EarsRung { unit: id });
            }
        }
    }

    /// Everything loud that has happened since the last call.
    pub(super) fn ring(&mut self, e: &mut ActionEffects) {
        let fresh: Vec<_> = e
            .acts
            .iter()
            .skip(e.acts_rung)
            .map(|a| (a.at, a.noise))
            .collect();
        e.acts_rung = e.acts.len();
        for (at, noise) in fresh {
            match noise {
                Noise::Explosion => self.ring_ears(e, at),
                Noise::Gunfire => self.drown(at),
                Noise::Quiet | Noise::Muffled | Noise::Crash => {}
            }
        }
    }

    /// Where everyone who could be heard stands. The Quiet Hours never make a sound.
    fn walkers(&self) -> BTreeMap<Walker, GridPos> {
        let silent = self.crew == Some(Crew::QuietHours);
        let units = self
            .units()
            .filter(|u| u.side != Side::Squad && u.down.is_none())
            .filter(|u| !(silent && u.side == Side::Enemy && u.kind == UnitKind::Standard))
            .map(|u| (Walker::Unit(u.id), u.pos));
        let people = self.crowd.present().iter().filter(|c| c.down().is_none());
        units
            .chain(people.map(|c| (Walker::Civilian(c.id()), c.pos())))
            .collect()
    }

    /// The start of a mission, so that a headset already works on its wearer's next turn.
    pub(crate) fn put_on_headsets(&mut self) {
        let wearers: Vec<_> = self
            .units()
            .filter(|u| u.helmet() == Helmet::ListeningHeadset)
            .map(Unit::id)
            .collect();
        for id in wearers {
            self.ears.entry(id).or_default().stood = self.walkers();
        }
    }

    /// The start of a turn: what a headset picked up, and the AP its wearer has left of `ap`.
    pub(super) fn listen_in(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        ap: Ap,
    ) -> Ap {
        self.ring(e);
        let heard = self.ears.remove(&id).unwrap_or_default();
        let ap = if heard.rung {
            ap.lose(RINGING_AP * UNITS_PER_AP)
        } else {
            ap
        };
        let Some(wearer) = self
            .unit(id)
            .filter(|u| u.helmet() == Helmet::ListeningHeadset)
        else {
            return ap;
        };
        let stood = self.walkers();
        let mut marks: Vec<_> = stood
            .iter()
            .filter(|(who, at)| heard.stood.get(who).is_some_and(|before| before != *at))
            .map(|(_, &at)| at)
            .filter(|&at| !heard.drowned && noise_distance(wearer.pos, at) <= FOOTSTEP_RADIUS)
            .collect();
        if !marks.is_empty() {
            let view = crate::fog::squad_view(grid, self);
            marks.retain(|at| !view.contains(at));
        }
        marks.sort_unstable();
        self.ears.insert(
            id,
            Ears {
                stood,
                marks,
                ..Ears::default()
            },
        );
        ap
    }

    /// Written only once somebody has worn a headset, so earlier missions hash as they did.
    pub(super) fn encode_ears(&self, h: &mut crate::replay::Fnv1a) {
        if self.ears.is_empty() {
            return;
        }
        let pos = |p: GridPos| u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.z) << 32;
        h.write_u64(0x4541_5253);
        h.write_u64(self.ears.len() as u64);
        for (id, ears) in &self.ears {
            h.write_u64(id.0.into());
            h.write_u64(u64::from(ears.drowned) | u64::from(ears.rung) << 1);
            h.write_u64(ears.stood.len() as u64);
            for (who, &at) in &ears.stood {
                h.write_u64(match *who {
                    Walker::Unit(id) => id.0.into(),
                    Walker::Civilian(id) => 1 << 32 | u64::from(id.0),
                });
                h.write_u64(pos(at));
            }
            h.write_u64(ears.marks.len() as u64);
            for &at in &ears.marks {
                h.write_u64(pos(at));
            }
        }
    }
}
