//! Two Taps. The staff gallery runs behind glass along the north edge.
//! Actions are taken at its public bays. Whoever walks it never occupies a squad seat.
use super::*;
use crate::{
    city::Changed,
    civilians::{Affiliation, Civilian},
    fog::Facing,
    grid::{Fixture, Material, TileGridBuilder},
    objectives::Task,
    prototype_map::{part, squad_units},
    replay::{Fnv1a, SimState},
    sites::CAISSON,
};

pub const LIFT: u16 = 5;
pub const ARCHIVE: u16 = 8;
pub const LAST: u16 = 11;
pub const ACTION_AP: u16 = 1;
pub const fn bay(x: u16) -> GridPos {
    GridPos { x, y: 0, z: 0 }
}
pub const GATE: GridPos = GridPos { x: 12, y: 4, z: 0 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    Manifest,
    Okoro,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Identification {
    Ren,
    LiftLog,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passage {
    Waiting,
    Walking(u16),
    Custody,
    Departed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ledger {
    Archive,
    /// Whoever walked the gallery has it.
    Taken,
    Secured,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Follow,
    Copy,
    Hold,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Encounter {
    /// Who the badge belongs to. Squads learn it once `identified` is set.
    pub who: Changed,
    pub lead: Lead,
    pub identified: Option<Identification>,
    pub passage: Passage,
    pub ledger: Ledger,
    pub traced: bool,
}

impl Encounter {
    pub fn actions(self, at: GridPos) -> impl Iterator<Item = Order> {
        [Order::Follow, Order::Copy, Order::Hold]
            .into_iter()
            .filter(move |o| match o {
                Order::Follow => {
                    !self.traced && matches!(self.passage,Passage::Walking(x) if at==bay(x))
                }
                Order::Copy => {
                    at == bay(ARCHIVE)
                        && self.identified.is_some()
                        && self.ledger == Ledger::Archive
                }
                Order::Hold => at == bay(LAST) && self.passage == Passage::Walking(LAST),
            })
    }
    pub(crate) fn markers(self) -> Vec<GridPos> {
        if self.passage == Passage::Waiting {
            return vec![bay(LIFT)];
        }
        let mut points = Vec::new();
        if let Passage::Walking(x) = self.passage {
            points.push(bay(x));
            if x != LAST {
                points.push(bay(LAST));
            }
        }
        if self.ledger == Ledger::Archive {
            points.push(bay(ARCHIVE));
        }
        points
    }
    pub(super) fn encode(self, h: &mut Fnv1a) {
        h.write_u64(0x54415053);
        h.write_u64(self.lead as u64);
        h.write_u64(self.identified.map_or(0, |id| 1 + id as u64));
        h.write_u64(match self.passage {
            Passage::Waiting => 0,
            Passage::Custody => 1,
            Passage::Departed => 2,
            Passage::Walking(x) => 3 + u64::from(x),
        });
        h.write_u64(self.ledger as u64);
        h.write_u64(self.traced.into());
        // Hashes recorded before ADR 0054 are all of Tomas.
        if let Some(code) = self.who.code() {
            h.write_u64(code.into());
        }
    }
}

impl Battle {
    pub fn two_taps(&self) -> Option<Encounter> {
        self.taps
    }
    pub(super) fn visit_lift(&mut self, grid: &mut TileGrid, at: GridPos) {
        if at != bay(LIFT) || !self.taps.is_some_and(|t| t.passage == Passage::Waiting) {
            return;
        }
        // Ren only knows the habit from riding with Tomas.
        let ren = self.taps.is_some_and(|t| t.who == Changed::Tomas)
            && self.units().any(|u| {
                u.down().is_none() && u.soldier().is_some_and(|s| s.id == crate::soldiers::REN)
            });
        if let Some(t) = &mut self.taps {
            t.identified = Some(if ren {
                Identification::Ren
            } else {
                Identification::LiftLog
            });
            t.passage = Passage::Walking(LIFT);
            grid.open_door(GATE);
        }
    }
    pub(super) fn advance_passage(&mut self) {
        let Some(t) = &mut self.taps else { return };
        if let Passage::Walking(x) = t.passage {
            if x == LAST {
                t.passage = Passage::Departed;
                return;
            }
            t.passage = Passage::Walking(x + 1);
            if x + 1 == ARCHIVE && t.ledger == Ledger::Archive {
                t.ledger = Ledger::Taken;
            }
        }
    }
    pub(super) fn tap_order(&mut self, unit: UnitId, order: Order) -> Result<(), BattleError> {
        let (at, left) = self.terrain_actor(unit, ACTION_AP * UNITS_PER_AP)?;
        let t = self.taps.as_mut().ok_or(BattleError::Unavailable)?;
        if !t.actions(at).any(|o| o == order) {
            return Err(BattleError::Unavailable);
        }
        match order {
            Order::Follow => t.traced = true,
            Order::Copy => t.ledger = Ledger::Secured,
            Order::Hold => {
                t.passage = Passage::Custody;
                if t.ledger == Ledger::Taken {
                    t.ledger = Ledger::Secured;
                }
            }
        }
        self.set_watch(unit, 0);
        self.set_ap(unit, left);
        Ok(())
    }
}

pub(crate) fn concourse(who: Changed, lead: Lead, seed: u64, heat: u32) -> SimState {
    let at = |x, y| GridPos { x, y, z: 0 };
    let mut map = TileGridBuilder::new(17, 10, 1);
    // The long southern detour remains available even if the lift is ignored.
    for x in 0..17 {
        for y in 0..10 {
            let p = at(x, y);
            let kind = match (x, y) {
                // The screen blocks sight into the pool when the gate opens.
                // Otherwise panic evacuates the entire queue without the squad.
                (10, 2..=7) | (12, 1..=7) | (13..=16, 1) => PartKind::Wall,
                (4 | 8, 3 | 6) | (6, 8) | (14, 6) | (2, 1) => PartKind::Prop,
                _ => PartKind::Floor,
            };
            map.place(
                p,
                part(
                    kind,
                    Material::Concrete,
                    Some(CAISSON),
                    if kind == PartKind::Floor { 0 } else { 6 },
                ),
            );
            if (6..=9).contains(&x) && (4..=5).contains(&y) {
                map.pool(p);
            }
        }
    }
    map.install(GATE, Fixture::Door);
    for exit in [at(0, 4), at(11, 4), at(0, 8)] {
        map.exit(exit);
    }
    map.soften(|_| false);
    let grid = map.build();
    let mut units = squad_units(2, 4, [Facing::NorthEast; 4]);
    units.push(crate::silt::silt(UnitId(13), at(8, 5), 3));
    let people = [(13, 4), (14, 3), (15, 5), (14, 7), (15, 3)]
        .into_iter()
        .zip(1..)
        .map(|((x, y), id)| {
            Civilian::new(
                crate::civilians::CivilianId(id),
                at(x, y),
                Affiliation::Public,
            )
        })
        .collect();
    let mut b = Battle::with_civilians(units, people);
    b.set_persistent_exits(true);
    b.set_objective(&grid, Task::Evacuation, None);
    b.taps = Some(Encounter {
        who,
        lead,
        identified: None,
        passage: Passage::Waiting,
        ledger: Ledger::Archive,
        traced: false,
    });
    SimState::mission(grid, seed, b, heat)
}
