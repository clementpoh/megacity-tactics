//! The Bureau's own office as a tactical map (ADR 0017): the nine rooms of the cutaway on
//! three floors, furnished as far as they have been restored. Raiders come in off the street.
use crate::{
    battle::{
        Battle, Side, Unit,
        raid::{Custody, Prize, Raid},
    },
    civilians::{Affiliation, Civilian, CivilianId},
    equipment::Loadout,
    fog::Facing,
    grid::{GridPos, Material, PartKind, TileGrid, TileGridBuilder},
    headquarters::Room,
    issue::{Gifts, Grade, Issue},
    prototype_map::part,
    ranged::CARBINE,
    replay::SimState,
    soldiers::{FIELD_SIZE, Lineup, Soldier, SoldierId},
    staff::{Employee, Profession},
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
    map.soften(|p| Bay::of(p) == Some(Bay::Infirmary) && p.y < 10);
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

/// The house's own floors. The street is at the top.
pub fn floor_name(level: u8) -> String {
    match STREET.checked_sub(level) {
        Some(depth @ 1..) => format!("Basement {depth}"),
        _ => "Street floor".into(),
    }
}

/// Staff who can be in the building at once. Any others are out when the raiders come.
pub const HOUSE_STAFF: usize = 6;
/// Raiders in a raid, as many as an ordinary patrol.
const RAIDERS: u16 = 4;
/// One staff member's civilian id is this plus their place in `Defence::staff`.
pub(crate) const FIRST_STAFF: u16 = 20;
/// A room is wrecked once this fraction of its furniture and partitions is gone.
const WRECKED_SHARE: usize = 3;

/// The office as a raid finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defence {
    pub prize: Prize,
    /// Which of `Room::ALL` are open.
    pub rooms: [bool; 4],
    pub staff: [Option<Employee>; HOUSE_STAFF],
}

impl Defence {
    fn restored(self) -> Vec<Room> {
        let rooms = Room::ALL.into_iter().zip(self.rooms);
        rooms.filter(|(_, open)| *open).map(|(r, _)| r).collect()
    }

    /// The building with its people at their posts and the raiders on the doorstep. The caller
    /// deploys the squad, which leaves only the posts it has agents for.
    pub(crate) fn start(self, seed: u64) -> SimState {
        let grid = house(&self.restored());
        let mut units: Vec<_> = POSTS
            .into_iter()
            .zip(1_u8..)
            .map(|(post, i)| {
                let id = UnitId(i.into());
                Unit::with_facing(id, Side::Squad, post, 10, 12 - i, Facing::North)
                    .with_weapon(CARBINE)
            })
            .collect();
        units.extend((0..RAIDERS).map(|i| {
            let x = 10 + i;
            Unit::with_facing(
                UnitId(10 + i),
                Side::Enemy,
                at(x, 0, STREET),
                8,
                u8::try_from(8 - i).unwrap_or(1),
                Facing::South,
            )
        }));
        let staff = (FIRST_STAFF..)
            .zip(self.staff)
            .zip(DESKS)
            .filter_map(|((id, employee), desk)| {
                let desk = match employee?.profession {
                    Profession::Medic => desk[0],
                    Profession::Engineer => desk[1],
                    Profession::Scientist => desk[2],
                };
                let id = CivilianId(id);
                Some(Civilian::with_home(id, desk, Affiliation::Public, desk))
            })
            .collect();
        let mut battle = Battle::with_civilians(units, staff);
        battle.begin_raid(Raid::new(self.prize, shelf(self.prize), WAY_OUT));
        let mut state = SimState::mission(grid, seed, battle, 0);
        state.set_persistent_exits(true);
        state
    }
}

/// Where the squad waits: two at the street, two on the stairs and two by the cells and papers.
pub(crate) const POSTS: [GridPos; 6] = [
    at(4, 6, 2),
    at(13, 6, 2),
    at(12, 6, 1),
    at(19, 6, 1),
    at(12, 6, 0),
    at(5, 6, 0),
];
/// For each place in the building: where a medic, an engineer or a scientist would be.
const DESKS: [[GridPos; 3]; HOUSE_STAFF] = [
    [at(12, 8, 1), at(18, 6, 1), at(4, 8, 0)],
    [at(11, 8, 1), at(22, 6, 1), at(2, 8, 0)],
    [at(13, 8, 1), at(18, 9, 1), at(6, 8, 0)],
    [at(10, 8, 1), at(20, 9, 1), at(1, 8, 0)],
    [at(14, 8, 1), at(22, 9, 1), at(3, 8, 0)],
    [at(12, 6, 1), at(19, 9, 1), at(5, 8, 0)],
];

/// What a raid left behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Aftermath {
    pub custody: Option<Custody>,
    /// Places in `Defence::staff` whose people were killed.
    pub dead: Vec<usize>,
    pub hurt: Vec<usize>,
    /// Rooms with a third or more of their fittings destroyed.
    pub wrecked: Vec<Room>,
}

pub(crate) fn aftermath(state: &SimState) -> Option<Aftermath> {
    let battle = state.battle()?;
    let raid = battle.raid()?;
    let crowd = battle.crowd();
    let place = |c: &Civilian| c.id().0.checked_sub(FIRST_STAFF).map(usize::from);
    let whole = house(&Room::ALL);
    let wrecked = |room: &Room| {
        let fittings: Vec<_> = whole
            .iter()
            .filter(|(p, part)| {
                Bay::of(*p) == Some(Bay::Wing(*room)) && part.is_some_and(|part| part.blocks())
            })
            .map(|(p, _)| p)
            .collect();
        let gone = |p: &&GridPos| {
            let part = state.grid().get(**p);
            part.is_none_or(|part| part.kind == PartKind::Rubble)
        };
        fittings.iter().filter(gone).count() * WRECKED_SHARE >= fittings.len()
    };
    let living = crowd.present().iter().chain(crowd.evacuated());
    Some(Aftermath {
        custody: Some(raid.custody()),
        dead: crowd.dead().iter().filter_map(place).collect(),
        hurt: living.filter(|c| c.is_hurt()).filter_map(place).collect(),
        wrecked: Room::ALL.into_iter().filter(wrecked).collect(),
    })
}

/// A raid on a fully restored house, for playing on its own. The raiders have the kit of the
/// first days on which a campaign can send any.
pub fn mission(seed: u64) -> SimState {
    raid(seed, Grade::on(crate::city::RAID_DAY))
}

/// `mission`, with raiders in another grade of kit.
pub fn raid(seed: u64, grade: Grade) -> SimState {
    let hire = |round, profession| {
        Some(Employee {
            id: SoldierId::professional(round, profession),
            profession,
        })
    };
    let defence = Defence {
        prize: Prize::Captive,
        rooms: [true; 4],
        staff: [
            hire(0, Profession::Engineer),
            hire(0, Profession::Scientist),
            hire(0, Profession::Medic),
            None,
            None,
            None,
        ],
    };
    let mut state = defence.start(seed);
    let squad = [1, 2, 3, 4].map(|id| Some(Soldier::green(id)));
    if let Some(squad) = Lineup::checked(squad) {
        state.deploy(squad.with_loadouts([Loadout::default(); FIELD_SIZE]));
    }
    state.arm_raiders(Some(Issue {
        employer: crate::sites::CAISSON,
        grade,
        gifts: Gifts::default(),
        signature: None,
    }));
    state
}
