//! B42. The public rescue, west time desk and original roll have separate outcomes.
use super::taps::{Encounter, LAST, LIFT, Ledger, Passage, bay};
use super::*;
use crate::{
    city::Changed,
    civilians::{Affiliation, Civilian},
    fog::Facing,
    grid::{Fixture, Material, TileGridBuilder},
    objectives::{Objective, STAFF, Task},
    prototype_map::{part, squad_units},
    replay::{Fnv1a, SimState},
    sites::CAISSON,
};

const fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
pub const DESK: GridPos = at(3, 7);
pub const CLOCK: GridPos = bay(LAST);
pub const POST: GridPos = at(15, 4);
pub const ENTRY: GridPos = at(5, 2);
pub const GATE: GridPos = at(12, 4);
pub const RELEASE: u32 = 3;
pub const TAKE_ROLL: u32 = (LAST - LIFT + 1) as u32;

/// Where the changed worker was last known to be (ADR 0054).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worker {
    Unseen,
    Free,
    InCustody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brief {
    traced: bool,
    ledger: bool,
    worker: Worker,
}
impl Brief {
    pub const PURSUIT: Self = Self {
        traced: false,
        ledger: false,
        worker: Worker::Free,
    };
    pub fn traced(self) -> bool {
        self.traced
    }
    pub fn ledger(self) -> bool {
        self.ledger
    }
    pub fn worker(self) -> Worker {
        self.worker
    }
    pub fn from_case(case: Option<Encounter>) -> Self {
        let sighting = case.filter(|e| e.identified.is_some());
        Self {
            traced: sighting.is_some_and(|e| e.traced),
            ledger: sighting.is_some_and(|e| e.ledger == Ledger::Secured),
            worker: match sighting.map(|e| e.passage) {
                None => Worker::Unseen,
                Some(Passage::Custody) => Worker::InCustody,
                _ => Worker::Free,
            },
        }
    }
    // Stable wire values. Custody at the far lift also secured the ledger.
    pub fn code(self) -> u8 {
        match self.worker {
            Worker::Unseen => 0,
            Worker::Free => 1 + u8::from(self.traced) + 2 * u8::from(self.ledger),
            Worker::InCustody => 5 + u8::from(self.traced),
        }
    }
    pub fn decode(code: u8) -> Option<Self> {
        Some(Self {
            traced: matches!(code, 2 | 4 | 6),
            ledger: code >= 3,
            worker: match code {
                0 => Worker::Unseen,
                1..=4 => Worker::Free,
                5 | 6 => Worker::InCustody,
                _ => return None,
            },
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roll {
    AtClock,
    Bureau,
    /// The changed worker left with it.
    Taken,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Das {
    Missing,
    Rescued,
    Dead,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shift {
    /// Whose badge opens the gate.
    pub who: Changed,
    pub brief: Brief,
    pub read: bool,
    pub roll: Roll,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub shift: Shift,
    pub das: Das,
}
impl Shift {
    pub fn knows_post(self) -> bool {
        self.brief.ledger || self.read
    }
    pub fn gallery(self, round: u32) -> Option<u16> {
        (self.brief.worker == Worker::Free && (1..=TAKE_ROLL).contains(&round))
            .then(|| LIFT + (round - 1) as u16)
    }
    pub(crate) fn markers(self, b: &Battle) -> Vec<GridPos> {
        let mut points = Vec::new();
        // The assignment is an address, never a live track through fog.
        if self.knows_post() && b.crowd().get(STAFF).is_some() {
            points.push(POST);
        }
        if !self.read {
            points.push(DESK);
        }
        if self.roll == Roll::AtClock {
            points.push(CLOCK);
        }
        if self.brief.traced {
            points.push(ENTRY);
        }
        points.extend_from_slice(&b.evacuation_exits);
        points
    }
    pub(super) fn encode(self, h: &mut Fnv1a) {
        h.write_u64(0x423432);
        h.write_u64(self.brief.code().into());
        h.write_u64(self.read.into());
        h.write_u64(self.roll as u64);
        // Hashes recorded before ADR 0054 are all of Tomas.
        if let Some(code) = self.who.code() {
            h.write_u64(code.into());
        }
    }
}
impl Battle {
    pub fn third_shift(&self) -> Option<Shift> {
        self.shift
    }
    pub(super) fn shift_report(&self) -> Option<Report> {
        Some(Report {
            shift: self.shift?,
            das: if self.primary_complete() {
                Das::Rescued
            } else if Objective::staff_dead(self) {
                Das::Dead
            } else {
                Das::Missing
            },
        })
    }
    pub(super) fn visit_clock(&mut self, p: GridPos) {
        let Some(s) = &mut self.shift else { return };
        if p == DESK {
            s.read = true;
        }
        if p == CLOCK && s.roll == Roll::AtClock {
            s.read = true;
            s.roll = Roll::Bureau;
        }
    }
    pub(super) fn advance_shift(&mut self, grid: &mut TileGrid) {
        let Some(s) = &mut self.shift else { return };
        if s.brief.worker != Worker::Free {
            return;
        }
        if self.round_number == RELEASE {
            grid.open_door(GATE);
        }
        if self.round_number == TAKE_ROLL && s.roll == Roll::AtClock {
            s.roll = Roll::Taken;
        }
    }
}
pub(crate) fn excavation(who: Changed, brief: Brief, seed: u64, heat: u32) -> SimState {
    let mut map = TileGridBuilder::new(18, 12, 1);
    for x in 0..18 {
        for y in 0..12 {
            let p = at(x, y);
            let kind = match (x, y) {
                (5, 0..=7) if p != ENTRY || !brief.traced => PartKind::Wall,
                (12, 0..=8) | (13..=17, 1) => PartKind::Wall,
                (2, 7) | (4, 7) | (7 | 10, 3 | 6) | (14 | 16, 6) | (14, 3) | (15, 8) | (3, 10) => {
                    PartKind::Prop
                }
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
            if (7..=10).contains(&x) && (7..=9).contains(&y) {
                map.pool(p);
            }
        }
    }
    map.install(GATE, Fixture::Door);
    for exit in [at(0, 4), at(0, 10), at(11, 4)] {
        map.exit(exit);
    }
    map.soften(|_| false);
    let mut grid = map.build();
    if brief.worker == Worker::InCustody {
        grid.open_door(GATE);
    }
    let mut units = squad_units(2, 4, [Facing::SouthEast; 4]);
    units.push(crate::silt::silt(UnitId(13), at(9, 8), 3));
    let das = Civilian::new(STAFF, POST, Affiliation::Faction(CAISSON));
    let mut b = Battle::with_civilians(units, vec![das]);
    b.set_persistent_exits(true);
    b.set_objective(&grid, Task::Rescue, None);
    b.shift = Some(Shift {
        who,
        brief,
        read: false,
        roll: Roll::AtClock,
    });
    SimState::mission(grid, seed, b, heat)
}
