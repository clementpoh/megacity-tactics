//! At 06:42 three patients leave their beds. What they do in the corridor
//! is observable. Only a later laboratory report distinguishes their cases.
use super::*;
use crate::{
    civilians::{Affiliation, Civilian, CivilianId},
    fog::Facing,
    grid::{Material, TileGridBuilder},
    objectives::Task,
    prototype_map::{BIOTECH_HOUSE, part, squad_units},
    replay::SimState,
};

const fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}
pub const ENTRANCE: GridPos = at(13, 5);
pub const DESK: GridPos = at(3, 1);
pub const PATIENTS: [CivilianId; 3] = [CivilianId(20), CivilianId(21), CivilianId(22)];
pub const NURSE: CivilianId = CivilianId(23);
pub const TRANSFER_STANDING: i32 = 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Returnee {
    Das,
    Okoro,
    Porter,
}
impl Returnee {
    pub fn name(self) -> &'static str {
        match self {
            Self::Das => "P. Das",
            Self::Okoro => "J. Okoro",
            Self::Porter => "Night porter",
        }
    }
    pub fn code(self) -> u8 {
        match self {
            Self::Das => 0,
            Self::Okoro => 1,
            Self::Porter => 2,
        }
    }
    pub fn decode(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Das),
            1 => Some(Self::Okoro),
            2 => Some(Self::Porter),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ward {
    pub returnee: Returnee,
    pub checked: bool,
    pub transfer: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Disposition {
    Evacuated,
    LeftBehind,
    Died,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Report {
    pub ward: Ward,
    pub patients: [Disposition; 3],
    pub nurse: Disposition,
}
impl Report {
    pub fn recovered(self) -> usize {
        self.patients
            .iter()
            .filter(|&&d| d == Disposition::Evacuated)
            .count()
    }
    pub fn standing(self) -> i32 {
        if self.ward.transfer && self.recovered() > 0 {
            TRANSFER_STANDING
        } else {
            0
        }
    }
}
impl Ward {
    pub(crate) fn markers(self, b: &Battle) -> Vec<GridPos> {
        let mut points = Vec::new();
        if !self.checked {
            points.push(ENTRANCE);
        }
        if !self.transfer {
            points.push(DESK);
        }
        points.extend_from_slice(&b.evacuation_exits);
        points
    }
}

impl Battle {
    pub fn early_ward(&self) -> Option<Ward> {
        self.early_ward
    }
    pub(super) fn ward_report(&self) -> Option<Report> {
        let fate = |id| {
            if self.crowd.evacuated().iter().any(|c| c.id() == id) {
                Disposition::Evacuated
            } else if self.crowd.dead().iter().any(|c| c.id() == id) {
                Disposition::Died
            } else {
                Disposition::LeftBehind
            }
        };
        Some(Report {
            ward: self.early_ward?,
            patients: PATIENTS.map(fate),
            nurse: fate(NURSE),
        })
    }
    pub(super) fn visit_ward(&mut self, p: GridPos) {
        if let Some(w) = &mut self.early_ward {
            w.checked |= p == ENTRANCE;
            w.transfer |= p == DESK;
        }
    }
    pub(super) fn ward_procession(&mut self, grid: &TileGrid, units: &[GridPos]) {
        if self.early_ward.is_some() {
            for (id, y) in PATIENTS.into_iter().zip([4, 5, 6]) {
                self.crowd.approach(grid, units, id, at(12, y));
            }
        }
    }
}

pub(crate) fn hospital(returnee: Returnee, seed: u64, heat: u32) -> SimState {
    let mut map = TileGridBuilder::new(16, 12, 1);
    for x in 0..16 {
        for y in 0..12 {
            let p = at(x, y);
            let kind = match (x, y) {
                // The partition hides the Silt until it comes around the corner.
                // A clear sightline here would break the procession before round one.
                (11..=15, 8) | (14..=15, 0..=7) | (2 | 4, 0..=1) | (9, 0..=2 | 8..=9) => {
                    PartKind::Wall
                }
                (5 | 7, 2 | 8) | (10, 2 | 8) | (2 | 5, 10) | (12, 1) => PartKind::Prop,
                _ => PartKind::Floor,
            };
            map.place(
                p,
                part(
                    kind,
                    Material::Concrete,
                    Some(BIOTECH_HOUSE),
                    if kind == PartKind::Floor { 0 } else { 6 },
                ),
            );
            if x >= 11 && y >= 9 {
                map.pool(p);
            }
        }
    }
    for exit in [at(0, 4), at(0, 9), at(8, 0)] {
        map.exit(exit);
    }
    // Beds and chairs, apart from the medicine cabinet and the desk.
    map.soften(|p| !matches!((p.x, p.y), (10, _) | (12, 1)));
    let grid = map.build();
    let mut units = squad_units(2, 4, [Facing::East; 4]);
    units.push(crate::silt::silt(UnitId(13), at(14, 10), 3));
    let mut people = Vec::new();
    for (id, pos) in PATIENTS
        .into_iter()
        .zip([at(5, 4), at(7, 5), at(6, 7)])
        .chain([(NURSE, at(4, 9))])
    {
        people.push(Civilian::new(id, pos, Affiliation::Faction(BIOTECH_HOUSE)));
    }
    let mut b = Battle::with_civilians(units, people);
    b.set_persistent_exits(true);
    b.set_objective(&grid, Task::Evacuation, None);
    b.early_ward = Some(Ward {
        returnee,
        checked: false,
        transfer: false,
    });
    SimState::mission(grid, seed, b, heat)
}
