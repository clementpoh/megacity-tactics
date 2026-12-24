//! The Bureau's own office as a tactical map (ADR 0017): the nine rooms of the cutaway on
//! three floors, furnished as far as they have been restored. Raiders come in off the street.
use crate::{
    battle::{
        Battle, Side, Unit,
        raid::{Prize, Raid},
    },
    civilians::{Affiliation, Civilian, CivilianId},
    fog::Facing,
    grid::{GridPos, Material, PartKind, TileGrid, TileGridBuilder},
    headquarters::Room,
    prototype_map::part,
    ranged::{CARBINE, PISTOL},
    replay::SimState,
    soldiers::{Lineup, Soldier},
    turn::UnitId,
};

pub const SEED: u64 = 17;
pub const WIDTH: u16 = 24;
pub const DEPTH: u16 = 12;
/// Local level 2 is the street, and the two basements are below it.
pub const STREET: u8 = 2;
/// Where raiders leave with what they came for.
pub const WAY_OUT: GridPos = at(12, 0, STREET);
const STREET_ENDS: [GridPos; 2] = [at(0, 0, STREET), at(23, 0, STREET)];

const fn at(x: u16, y: u16, z: u8) -> GridPos {
    GridPos { x, y, z }
}

/// A place in the house. The basement wings start out boarded up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bay {
    Dispatch,
    Briefing,
    Caretaker,
    Infirmary,
    Evidence,
    Wing(Room),
}

type Rows = [&'static [u8]; 5];
const BARE: Rows = [b".......", b".ww....", b"....ww.", b".w.....", b"ww...ww"];

impl Bay {
    /// Level by level from the lower basement, left to right.
    const PLAN: [[Self; 3]; 3] = [
        [
            Self::Wing(Room::Laboratory),
            Self::Evidence,
            Self::Wing(Room::Containment),
        ],
        [
            Self::Wing(Room::Quarters),
            Self::Infirmary,
            Self::Wing(Room::Workshop),
        ],
        [Self::Dispatch, Self::Briefing, Self::Caretaker],
    ];

    /// The bay at a cell, if it is inside a room and not in the corridor.
    pub fn of(p: GridPos) -> Option<Self> {
        let column = match p.x {
            1..=7 => 0,
            9..=15 => 1,
            17..=22 => 2,
            _ => return None,
        };
        let level = Self::PLAN.get(usize::from(p.z))?;
        (6..DEPTH - 1).contains(&p.y).then(|| level[column])
    }

    fn rows(self) -> Rows {
        match self {
            Self::Dispatch => [b".......", b"..www..", b".......", b".w...w.", b"oo...oo"],
            Self::Briefing => [b".......", b"..www..", b"..www..", b".......", b"o.....o"],
            Self::Caretaker => [b"......", b"w..ww.", b"......", b"w.....", b"w..www"],
            Self::Infirmary => [b".......", b"g.....g", b".......", b"g.....g", b"oo...gg"],
            Self::Evidence => [b".......", b"o.o.o.o", b"o.o.o.o", b".......", b"oo...oo"],
            Self::Wing(Room::Quarters) => {
                [b".......", b"ww...ww", b".......", b"ww...ww", b"ww...oo"]
            }
            Self::Wing(Room::Workshop) => [b"......", b".oo...", b".oo.o.", b"......", b"oooo.o"],
            Self::Wing(Room::Laboratory) => {
                [b".......", b".gg.gg.", b".......", b".gg.gg.", b"oo...oo"]
            }
            Self::Wing(Room::Containment) => {
                [b"......", b"GG..GG", b"......", b"GG..GG", b"oo..oo"]
            }
        }
    }
}

const FACADE: &[u8] = b"###########..########.##";
const FRONTS: &[u8] = b"#WWW..WW#WWW..WW#WW..WW#";

/// What stands in a cell, or `None` where there is only earth.
fn mark(p: GridPos, restored: &[Room]) -> Option<u8> {
    let (x, y) = (usize::from(p.x), usize::from(p.y));
    Some(match p.y {
        0 | 1 if p.z != STREET => return None,
        1 if matches!(p.x, 3 | 8 | 15 | 19) => b'w',
        0 | 1 => b'.',
        2 if p.z == STREET => FACADE[x],
        2 | 11 => b'#',
        _ if matches!(p.x, 0 | 23) => b'#',
        4 if stairs(p) => b'S',
        3 | 4 => b'.',
        5 => FRONTS[x],
        _ => {
            let Some(bay) = Bay::of(p) else {
                return Some(b'#');
            };
            let column = x - usize::from(p.x / 8) * 8 - 1;
            let boarded = matches!(bay, Bay::Wing(room) if !restored.contains(&room));
            let rows = if boarded { BARE } else { bay.rows() };
            rows[y - 6][column]
        }
    })
}

/// Two flights on each level, set apart so nobody falls straight from the street to the cells.
fn stairs(p: GridPos) -> bool {
    p.y == 4
        && match p.z {
            0 => matches!(p.x, 1 | 22),
            1 => matches!(p.x, 4 | 18),
            _ => false,
        }
}

/// The house with these wings restored.
pub fn house(restored: &[Room]) -> TileGrid {
    let mut map = TileGridBuilder::new(WIDTH, DEPTH, STREET + 1);
    for z in 0..=STREET {
        for y in 0..DEPTH {
            for x in 0..WIDTH {
                let p = at(x, y, z);
                let Some(mark) = mark(p, restored) else {
                    continue;
                };
                let (kind, material) = match mark {
                    b'#' => (PartKind::Wall, Material::Concrete),
                    b'W' => (PartKind::Wall, Material::Wood),
                    b'G' => (PartKind::Wall, Material::Glass),
                    b'w' => (PartKind::Prop, Material::Wood),
                    b'g' => (PartKind::Prop, Material::Glass),
                    b'o' => (PartKind::Prop, Material::Metal),
                    b'S' => (PartKind::Stairs, Material::Concrete),
                    _ => (PartKind::Floor, Material::Concrete),
                };
                // Nobody outside the Bureau owns any of it, so breaking it costs no standing.
                map.place(p, part(kind, material, None, 0));
            }
        }
    }
    for p in STREET_ENDS {
        map.exit(p);
    }
    map.build()
}

/// Whether the room around this cell was in use when `house` built the map. Only a boarded
/// wing has timber stacked at this spot.
pub fn restored(grid: &TileGrid, p: GridPos) -> bool {
    !matches!(Bay::of(p), Some(Bay::Wing(_)))
        || grid
            .get(at(p.x / 8 * 8 + 5, 8, p.z))
            .is_none_or(|part| (part.kind, part.material) != (PartKind::Prop, Material::Wood))
}

/// Where the raiders have to stand to take what they came for.
pub fn shelf(prize: Prize) -> GridPos {
    match prize {
        Prize::Captive => at(20, 8, 0),
        Prize::Papers => at(12, 9, 0),
    }
}

/// A raid on a fully restored house, for playing on its own.
pub fn mission(seed: u64) -> SimState {
    let grid = house(&Room::ALL);
    let mut units: Vec<_> = [
        (4, 6, 2, Facing::North),
        (13, 6, 2, Facing::North),
        (12, 6, 1, Facing::North),
        (19, 6, 1, Facing::North),
    ]
    .into_iter()
    .zip(1_u8..)
    .map(|((x, y, z, facing), i)| {
        Unit::with_facing(
            UnitId(i.into()),
            Side::Squad,
            at(x, y, z),
            10,
            12 - i,
            facing,
        )
        .with_weapon(CARBINE)
    })
    .collect();
    let raiders = [(12, 8), (11, 7), (13, 6), (10, 5), (14, 4)];
    for (i, (x, initiative)) in (0_u16..).zip(raiders) {
        let raider = Unit::with_facing(
            UnitId(10 + i),
            Side::Enemy,
            at(x, 0, STREET),
            8,
            initiative,
            Facing::South,
        );
        units.push(if i < 2 {
            raider.with_weapon(PISTOL)
        } else {
            raider
        });
    }
    let staff = [at(18, 8, 1), at(4, 8, 0), at(12, 8, 1)]
        .into_iter()
        .zip(20..)
        .map(|(p, id)| Civilian::with_home(CivilianId(id), p, Affiliation::Public, p))
        .collect();
    let mut battle = Battle::with_civilians(units, staff);
    let squad = [1, 2, 3, 4].map(|id| Some(Soldier::green(id)));
    if let Some(squad) = Lineup::checked(squad) {
        battle.deploy(squad);
    }
    battle.begin_raid(Raid::new(Prize::Captive, shelf(Prize::Captive), WAY_OUT));
    SimState::mission(grid, seed, battle, 0)
}
