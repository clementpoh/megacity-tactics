//! The Morning Shift and the standalone evacuation at Orchard Row, Garden District.
//! Only the concourse and the irrigation gallery directly beneath it are playable.
use crate::{
    battle::{Battle, Side, Unit},
    civilians::{Affiliation, Civilian, CivilianId, Nature},
    fog::Facing,
    grid::{Device, Fixture, GridPos, Material, PartKind, TileGrid, TileGridBuilder},
    objectives::Task,
    prototype_map::{BIOTECH_HOUSE, WATER_MONOPOLY, part},
    replay::SimState,
    sites::CAISSON,
    soldiers::{CASS, FIELD_SIZE, IMANI, REN, SERA, SoldierId, TOMAS, VALE},
    turn::UnitId,
};

pub const SEED: u64 = 642;
pub const WIDTH: u16 = 18;
pub const DEPTH: u16 = 14;
pub const SUPERVISOR: GridPos = at(4, 2, 1);
pub const REGISTER: GridPos = at(7, 4, 1);
pub const LIFT: GridPos = at(8, 5, 1);
pub const RADIO: GridPos = at(3, 8, 0);
const SILT: UnitId = UnitId(13);
const POOL: GridPos = at(10, 9, 0);
pub const VENT: GridPos = at(11, 10, 0);
pub const STAIRS: [GridPos; 2] = [at(1, 7, 0), at(16, 7, 0)];
pub const EXITS: [GridPos; 3] = [at(0, 4, 1), at(17, 4, 1), at(17, 11, 0)];

const fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

pub fn grille(p: GridPos) -> bool {
    p.z == 1 && p.y == 6 && (9..=11).contains(&p.x)
}

/// Fixed fittings use this single plan for placement, ownership and drawing.
/// A moving or destroyed prop must still be checked against the live grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fitting {
    Pier,
    Tree,
    Trolley,
    Stall,
    Register,
    Radio,
    Pump,
    Valve,
}

pub fn fitting(p: GridPos) -> Option<Fitting> {
    use Fitting::*;
    Some(match (p.x, p.y, p.z) {
        (1 | 6 | 12 | 16, 1, 1) | (5 | 13, 6, 0) | (1 | 16, 4, 0) => Pier,
        (14 | 16, 2 | 6, 1) | (6, 2, 1) => Tree,
        (5, 5, 1) => Trolley,
        (9 | 10 | 12 | 13, 2, 1) | (13, 6, 1) => Stall,
        _ if p == REGISTER => Register,
        _ if p == RADIO => Radio,
        (12, 10, 0) | (12, 11, 0) | (5, 10, 0) => Pump,
        _ if p == VENT => Valve,
        _ => return None,
    })
}

/// Only the post-lift checkpoint has an investigation before evacuation.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Search {
    pub contact: bool,
    pub radio: bool,
}

impl Search {
    pub(crate) fn visit(&mut self, grid: &TileGrid, pos: GridPos) {
        if pos.z == RADIO.z
            && pos.x.abs_diff(RADIO.x).max(pos.y.abs_diff(RADIO.y)) == 1
            && grid
                .get(RADIO)
                .is_some_and(|part| part.kind == PartKind::Prop)
        {
            self.radio = true;
        }
    }

    pub(crate) fn observe(&mut self, grid: &TileGrid, battle: &Battle) {
        if self.contact {
            return;
        }
        let silt = battle.unit(SILT);
        // If the pool was cleared out of sight, inspecting it still resolves the search.
        self.contact = battle.units().any(|u| {
            u.side() == Side::Squad
                && u.down().is_none()
                && match silt {
                    Some(target) => u.sees_unit(grid, target),
                    None => crate::fog::sees_from_facing(grid, u.pos(), POOL, u.facing()),
                }
        });
    }

    pub(crate) fn markers(battle: &Battle) -> Vec<GridPos> {
        if battle
            .units()
            .any(|u| u.side() == Side::Squad && u.down().is_none() && u.pos().z == 0)
        {
            vec![POOL]
        } else {
            STAIRS.map(|p| GridPos { z: 1, ..p }).to_vec()
        }
    }
}

/// The inspection lift. Its shaft is one cell on each level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shaft {
    /// An open-sided platform that can be ridden.
    Running,
    /// Out of service. The shutters are down, so both cells are walls.
    Shuttered,
    /// Out of service with bare floor in its place, only for recordings made
    /// before the shutters stopped movement and sight.
    Unguarded,
}

/// Who the Bureau sends to Orchard Row (ADR 0054).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Party {
    /// Four founders. All of them can come home.
    Four,
    /// Six arrive and Tomas vanishes in the lift, so five search. Only for campaigns and
    /// recordings begun before ADR 0054.
    Six,
}

impl Party {
    /// The badges on this case in seat order. An empty seat is a badge the lift took.
    pub fn seats(self, searching: bool) -> [Option<SoldierId>; FIELD_SIZE] {
        match self {
            Self::Four => [Some(SERA), Some(TOMAS), Some(IMANI), Some(VALE), None, None],
            Self::Six => [SERA, TOMAS, IMANI, REN, CASS, VALE]
                .map(|id| (!searching || id != TOMAS).then_some(id)),
        }
    }
}

pub fn mission(party: Party) -> SimState {
    build(party, None, Shaft::Running)
}

pub fn campaign_search(party: Party) -> SimState {
    founders(party, search(party))
}

pub fn search(party: Party) -> SimState {
    build(party, Some(Search::default()), Shaft::Shuttered)
}

/// Replay a search recorded before the lift shutters were solid. Six always arrived then.
pub fn unguarded_search() -> SimState {
    build(Party::Six, Some(Search::default()), Shaft::Unguarded)
}

/// Replay a campaign search recorded before the lift shutters were solid.
pub fn unguarded_campaign_search() -> SimState {
    founders(Party::Six, unguarded_search())
}

fn founders(party: Party, mut state: SimState) -> SimState {
    state.deploy(crate::soldiers::Lineup::founders(party));
    state
}

/// Whether the lift on this Orchard Row map is closed off by its shutters.
pub fn shuttered(grid: &TileGrid) -> bool {
    grid.get(LIFT)
        .is_some_and(|part| part.kind == PartKind::Wall)
}

fn build(party: Party, search: Option<Search>, shaft: Shaft) -> SimState {
    use Fitting::*;
    let mut map = TileGridBuilder::new(WIDTH, DEPTH, 2);
    map.railings();
    for z in 0..2 {
        let rows = if z == 1 { 0..8 } else { 3..DEPTH };
        for y in rows {
            for x in 0..WIDTH {
                // An open light well beside the queue. The grille is vertical
                // on the lip, so this is a real gap, with no walkable slab.
                if y == 7 && grille(at(x, y - 1, z)) {
                    continue;
                }
                let p = at(x, y, z);
                let piece = match fitting(p) {
                    Some(Pier) => part(PartKind::Wall, Material::Concrete, Some(BIOTECH_HOUSE), 10),
                    Some(Tree | Stall) => {
                        part(PartKind::Prop, Material::Wood, Some(BIOTECH_HOUSE), 5)
                    }
                    Some(Trolley | Radio) => {
                        part(PartKind::Prop, Material::Metal, Some(CAISSON), 5)
                    }
                    Some(Register) => {
                        part(PartKind::Prop, Material::Metal, Some(BIOTECH_HOUSE), 10)
                    }
                    Some(Pump | Valve) => {
                        part(PartKind::Prop, Material::Metal, Some(WATER_MONOPOLY), 10)
                    }
                    None if shaft == Shaft::Shuttered && p.x == LIFT.x && p.y == LIFT.y => {
                        part(PartKind::Wall, Material::Metal, Some(CAISSON), 10)
                    }
                    None if STAIRS.contains(&p) => {
                        part(PartKind::Stairs, Material::Concrete, None, 0)
                    }
                    None => part(PartKind::Floor, Material::Concrete, None, 0),
                };
                map.place(p, piece);
                if z == 0 && (6..=10).contains(&x) && (9..=11).contains(&y) {
                    map.pool(p);
                }
            }
        }
        if shaft == Shaft::Running {
            map.install(GridPos { z, ..LIFT }, Fixture::Lift);
        }
    }
    map.install(VENT, Fixture::Vent);
    map.device(at(14, 4, 1), Device::Address);
    for p in EXITS {
        map.exit(p);
    }
    map.soften(|_| false);
    let mut grid = map.build();
    // The early shift left the steam on. The same vent can renew the
    // screen later, using the ordinary two-round cloud lifetime.
    grid.vent(VENT);
    let mut agents = [
        if search.is_some() {
            (7, 5, Facing::North)
        } else {
            (4, 3, Facing::East)
        },
        if search.is_some() && party == Party::Four {
            // Tomas called the lift, and is still beside it. Facing the grille would end
            // the search as soon as the steam clears.
            (6, 5, Facing::North)
        } else {
            (3, 3, Facing::North)
        },
        (3, 5, Facing::SouthEast),
        (2, 4, Facing::East),
        (2, 3, Facing::NorthWest),
        (2, 5, Facing::SouthWest),
    ]
    .into_iter()
    .zip(1_u8..)
    .zip(party.seats(search.is_some()))
    // A badge the lift took leaves its seat empty, and the others keep theirs.
    .filter_map(|(seat, badge)| badge.map(|_| seat))
    .map(|((x, y, facing), i)| {
        Unit::with_facing(
            UnitId(u16::from(i)),
            Side::Squad,
            at(x, y, 1),
            10,
            12 - i,
            facing,
        )
        .with_weapon(crate::ranged::CARBINE)
    })
    .collect::<Vec<_>>();
    agents.push(crate::silt::silt(SILT, POOL, 3));
    let mut people = [
        (8, 3),
        (11, 3),
        (9, 5),
        (5, 4),
        (10, 5),
        (6, 6),
        (15, 4),
        (13, 3),
    ]
    .into_iter()
    .zip(1..)
    .map(|((x, y), i)| {
        let p = at(x, y, 1);
        let c = Civilian::with_home(CivilianId(i), p, Affiliation::Public, p);
        if i == 1 {
            c.with_nature(Nature::Window)
        } else {
            c
        }
    })
    .collect::<Vec<_>>();
    people.push(Civilian::new(
        CivilianId(21),
        SUPERVISOR,
        Affiliation::Faction(CAISSON),
    ));
    let mut battle = Battle::with_civilians(agents, people);
    // The first mission's crowd follows the same rules as every later one (ADR 0025, 0028).
    battle.set_persistent_exits(true);
    battle.set_objective(&grid, Task::Evacuation, None);
    if let Some(search) = search {
        battle.begin_search(search);
    }
    SimState::mission(grid, SEED, battle, 0)
}
