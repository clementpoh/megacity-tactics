//! Four mirrored slots around a public spine. All templates face the spine
//! on the left. The outer door at the right leads back to the service aisle.
use crate::{
    grid::{GridPos, PartKind, RoomKind},
    replay::{Rng, SimState},
    sites::{Area, Location, Wing},
    turn::UnitId,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Port {
    Hall,
    Lane,
    Clinic,
    Line,
    Office,
    Plant,
}
impl Port {
    fn for_site(site: Location) -> Option<Self> {
        Some(match site.area() {
            Area::Residence => Self::Hall,
            Area::Shop => Self::Lane,
            Area::Market if site.wing() == Wing::Service => Self::Lane,
            Area::Hospital => Self::Clinic,
            Area::Factory => Self::Line,
            Area::Offices => Self::Office,
            Area::Control | Area::Substation => Self::Plant,
            _ => return None,
        })
    }
}
#[derive(Debug)]
struct Piece {
    kind: RoomKind,
    rows: [&'static [u8; 6]; 7],
}

// Each port accepts exactly three double-fronted pieces. The two doors
// stay aligned when the room is reflected. Paths may bend around furniture.
impl Port {
    fn kit(self) -> &'static [Piece; 3] {
        use RoomKind::*;
        match self {
            Self::Hall => &[
                Piece {
                    kind: Studio,
                    rows: [
                        b"WWWWWW", b"W..w.W", b"W....W", b"......", b"W.WW.W", b"W.+..W", b"WWWWWW",
                    ],
                },
                Piece {
                    kind: Maisonette,
                    rows: [
                        b"WWWWWW", b"W..+.W", b"W.W..W", b"..W...", b"W...wW", b"W.w..W", b"WWWWWW",
                    ],
                },
                Piece {
                    kind: Shared,
                    rows: [
                        b"WWWWWW", b"W+...W", b"WWW..W", b"......", b"W..WWW", b"W...wW", b"WWWWWW",
                    ],
                },
            ],
            Self::Lane => &[
                Piece {
                    kind: Produce,
                    rows: [
                        b"..ww..", b".w..+.", b"....w.", b"......", b".w....", b".www..", b"......",
                    ],
                },
                Piece {
                    kind: Bakery,
                    rows: [
                        b".WWWW.", b".W..+.", b".W....", b"...w..", b"....w.", b".ww...", b"......",
                    ],
                },
                Piece {
                    kind: Textiles,
                    rows: [
                        b"......", b"..ww..", b"...W..", b"......", b".W..+.", b".W..w.", b".W....",
                    ],
                },
            ],
            Self::Clinic => &[
                Piece {
                    kind: Ward,
                    rows: [
                        b"GGGGGG", b"G.g..G", b"G..g..", b"......", b"..g..G", b"G..+.G", b"GGGGGG",
                    ],
                },
                Piece {
                    kind: Pharmacy,
                    rows: [
                        b"GG.GGG", b"G.g+.G", b"G....G", b"......", b"G..gg.", b"G....G", b"GGGGGG",
                    ],
                },
                Piece {
                    kind: Theatre,
                    rows: [
                        b"GGGGGG", b"G..g.G", b"..+..G", b"......", b"G.g.g.", b"G....G", b"GGGGGG",
                    ],
                },
            ],
            Self::Line => &[
                Piece {
                    kind: Winding,
                    rows: [
                        b"#....#", b".oo...", b"....+.", b"......", b".ooo..", b"......", b"#....#",
                    ],
                },
                Piece {
                    kind: Stamping,
                    rows: [
                        b"..##..", b".o..o.", b"..+...", b"......", b"...o..", b".o.o..", b"..##..",
                    ],
                },
                Piece {
                    kind: Packing,
                    rows: [
                        b"#...##", b"..oo..", b".o....", b"......", b"....o.", b"..o.+.", b"##...#",
                    ],
                },
            ],
            Self::Office => &[
                Piece {
                    kind: Records,
                    rows: [
                        b"GGGGGG", b"G.oo.G", b"..+..G", b"......", b"G.oo..", b"G....G", b"GGGGGG",
                    ],
                },
                Piece {
                    kind: Clerks,
                    rows: [
                        b".GGGG.", b".o.o..", b"....+.", b"......", b"..o.o.", b"G....G", b"GG.GGG",
                    ],
                },
                Piece {
                    kind: Registry,
                    rows: [
                        b"GGG.GG", b"G..o.G", b"..o..G", b"......", b"G..+..", b"G.oo.G", b"GGGGGG",
                    ],
                },
            ],
            Self::Plant => &[
                Piece {
                    kind: Switchgear,
                    rows: [
                        b"#...##", b"..o.o.", b".+....", b"......", b"...oo.", b".o....", b"##...#",
                    ],
                },
                Piece {
                    kind: Metering,
                    rows: [
                        b"..##..", b"..o.o.", b".+....", b"......", b"....o.", b"..o...", b"..##..",
                    ],
                },
                Piece {
                    kind: Distribution,
                    rows: [
                        b"#.#.#.", b".o..o.", b"...+..", b"......", b"..o...", b"..o.o.", b".#.#.#",
                    ],
                },
            ],
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Room {
    piece: &'static Piece,
    flip: bool,
    socket: u8,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Assembly {
    rooms: [Room; 4],
}

impl Assembly {
    fn draw(rng: &mut Rng, port: Port) -> Self {
        let options = port.kit();
        // Keep the original draw order for recorded flats and shops. A workplace
        // needs all three stages of its work, with one repeated bay.
        let mut first = 0;
        Self {
            rooms: std::array::from_fn(|slot| {
                let bits = rng.next_u64();
                let mut choice = (bits % 3) as usize;
                if slot == 0 {
                    first = choice;
                }
                if !matches!(port, Port::Hall | Port::Lane) && slot < 3 {
                    choice = (first + slot) % 3;
                }
                Room {
                    piece: &options[choice],
                    flip: bits & 8 != 0,
                    socket: match port {
                        Port::Clinic => b'g',
                        Port::Line | Port::Plant => b'o',
                        _ if bits & 16 == 0 => b'w',
                        _ => b'o',
                    },
                }
            }),
        }
    }
    fn connected_doors(self) -> bool {
        self.rooms
            .iter()
            .all(|room| room.piece.rows[3][0] == b'.' && room.piece.rows[3][5] == b'.')
    }
    fn slot(self, x: i32, y: i32) -> Option<Room> {
        if x.abs() < 2 || y == 0 {
            return None;
        }
        Some(self.rooms[usize::from(x > 0) + 2 * usize::from(y > 0)])
    }

    pub(crate) fn kind(self, x: i32, y: i32) -> Option<RoomKind> {
        self.slot(x, y).map(|room| room.piece.kind)
    }

    pub(crate) fn mark(self, x: i32, y: i32) -> char {
        let Some(room) = self.slot(x, y) else {
            return '.';
        };
        let row = y.unsigned_abs() as usize - 1;
        let tile =
            room.piece.rows[if room.flip { 6 - row } else { row }][x.unsigned_abs() as usize - 2];
        char::from(if tile == b'+' { room.socket } else { tile })
    }
    pub(crate) fn manifest(self) -> [String; 4] {
        self.rooms.map(|room| {
            format!(
                "{}-{}-{}",
                match room.piece.kind {
                    RoomKind::Studio => "studio",
                    RoomKind::Maisonette => "maisonette",
                    RoomKind::Shared => "shared",
                    RoomKind::Produce => "produce",
                    RoomKind::Bakery => "bakery",
                    RoomKind::Textiles => "textiles",
                    RoomKind::Ward => "ward",
                    RoomKind::Pharmacy => "pharmacy",
                    RoomKind::Theatre => "theatre",
                    RoomKind::Winding => "winding",
                    RoomKind::Stamping => "stamping",
                    RoomKind::Packing => "packing",
                    RoomKind::Records => "records",
                    RoomKind::Clerks => "clerks",
                    RoomKind::Registry => "registry",
                    RoomKind::Switchgear => "switchgear",
                    RoomKind::Metering => "metering",
                    RoomKind::Distribution => "distribution",
                },
                if room.flip { "reverse" } else { "forward" },
                char::from(room.socket)
            )
        })
    }
}

const TRIES: usize = 8;
pub(crate) fn assemble(
    site: Location,
    seed: u64,
    build: impl Fn(Option<Assembly>) -> SimState,
) -> SimState {
    let Some(port) = Port::for_site(site) else {
        return build(None);
    };
    let address = site
        .key()
        .bytes()
        .fold(seed, |n, b| (n ^ u64::from(b)).wrapping_mul(0x100000001b3));
    let mut rng = Rng::new(address);
    for _ in 0..TRIES {
        let layout = Assembly::draw(&mut rng, port);
        if layout.connected_doors() {
            let state = build(Some(layout));
            if connected(&state, site) {
                return state;
            }
        }
    }
    // These are the original fixed plans. Exhaustively exercised in tests.
    build(None)
}

fn connected(state: &SimState, site: Location) -> bool {
    let Some(b) = state.battle() else {
        return false;
    };
    let Some(leader) = b.unit(UnitId(1)) else {
        return false;
    };
    let start = leader.pos();
    let grid = state.grid();
    let paths = crate::path::reachable(grid, start, 10000, |_| false);
    // reachable excludes the search origin.
    let linked = |p: GridPos| p == start || paths.contains_key(&p);
    // The visiting pair must be able to enter from the west before
    // encountering the perimeter patrol. Silt in public water may be seen.
    for pos in crate::factions::ARRIVAL {
        if !linked(pos)
            || b.patrols().any(|patrol| {
                patrol
                    .beat()
                    .first()
                    .is_some_and(|&p| crate::fog::sees(grid, pos, p))
            })
        {
            return false;
        }
    }
    let mut used = std::collections::BTreeSet::new();
    let people = b
        .unit_ids()
        .into_iter()
        .filter_map(|id| b.unit(id))
        .map(|u| u.pos())
        .chain(b.crowd().present().iter().map(|c| c.pos()));
    for p in people {
        if !crate::path::is_standable(grid, p) || !linked(p) || !used.insert(p) {
            return false;
        }
    }
    // Civilian routes cannot use water, even when agents can wade through it.
    // The four exits are on a single dry perimeter in these plans.
    let Some(&exit) = grid.exits().first() else {
        return false;
    };
    let dry = crate::path::reachable(grid, exit, 10000, |p| grid.surface(p).is_some());
    if !b
        .crowd()
        .present()
        .iter()
        .all(|c| c.pos() == exit || dry.contains_key(&c.pos()))
    {
        return false;
    }
    use crate::objectives::{STAFF, Task};
    let markers = b.objective().markers(b);
    let contract = match b.objective().task() {
        Task::Rescue => b.crowd().get(STAFF).is_some(),
        Task::Investigation => matches!(&markers[..],[a,b] if a.z==0 && b.z==site.levels()-1),
        Task::Containment => markers.len() == 1,
        Task::Infiltration => markers.len() == 1 && linked(crate::objectives::EXIT),
        Task::Evacuation => {
            b.crowd()
                .present()
                .iter()
                .filter(|c| c.role() == crate::civilians::Role::Bystander)
                .count()
                >= 3
        }
        Task::Combat => b.living(crate::battle::Side::Enemy) > 0,
    };
    if !contract || !markers.into_iter().all(linked) {
        return false;
    }
    // Reserve both doorways of each slot. The centre line must remain clear.
    if grid.has_rooms() {
        for x in [-7, -2, 2, 7] {
            for y in [-4, 4] {
                let (x, y) = if site.wing() == Wing::Service {
                    (-y, x)
                } else {
                    (x, y)
                };
                if !linked(GridPos {
                    x: (12 + x) as u16,
                    y: (12 + y) as u16,
                    z: 0,
                }) {
                    return false;
                }
            }
        }
    }
    grid.exits().iter().copied().all(linked)
        && grid
            .iter()
            .filter(|(_, part)| part.is_some_and(|a| a.kind == PartKind::Stairs))
            .all(|(p, _)| linked(p) && linked(GridPos { z: p.z + 1, ..p }))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use crate::{
        grid::FactionId,
        objectives::Task,
        sites::{Building, CAISSON},
    };
    fn generated() -> impl Iterator<Item = Location> {
        Building::all()
            .flat_map(Building::locations)
            .filter(|site| Port::for_site(*site).is_some())
    }
    #[test]
    fn apartments_and_shops_keep_the_original_draw_order() {
        for (port, names) in [
            (Port::Hall, ["studio", "maisonette", "shared"]),
            (Port::Lane, ["produce", "bakery", "textiles"]),
        ] {
            let mut rng = Rng::new(1);
            let mut original = Rng::new(1);
            for _ in 0..64 {
                let expected: [String; 4] = std::array::from_fn(|_| {
                    let n = original.next_u64();
                    format!(
                        "{}-{}-{}",
                        names[(n % 3) as usize],
                        if n & 8 == 0 { "forward" } else { "reverse" },
                        if n & 16 == 0 { 'w' } else { 'o' }
                    )
                });
                assert_eq!(Assembly::draw(&mut rng, port).manifest(), expected);
            }
        }
    }

    #[test]
    fn every_assembled_section_and_fixed_fallback_serves_all_contracts() {
        for site in generated() {
            let owner = site.building().owner(FactionId(1));
            let original = site.mission(owner, 0, 4);
            assert!(original.grid().rooms().is_some(), "{}", site.key());
            let port = Port::for_site(site).expect("site has a kit");
            for piece in port.kit() {
                assert_eq!((piece.rows[3][0], piece.rows[3][5]), (b'.', b'.'));
                assert_eq!(
                    piece
                        .rows
                        .iter()
                        .flat_map(|r| r.iter())
                        .filter(|&&c| c == b'+')
                        .count(),
                    1
                );
            }
            for task in Task::ALL {
                let fixed = site.build_section(None, owner, 0, 4, task, Some(CAISSON));
                // Legacy plans have different doorway locations.
                assert!(connected(&fixed, site), "{} {task:?}", site.key());
                let selected = site.operation(owner, 0, 71, task, Some(CAISSON));
                assert_eq!(selected.grid().rooms(), original.grid().rooms());
                assert_eq!(selected.rng_position(), 71);
            }
        }
    }
    #[test]
    fn room_lookup_matches_the_recorded_slots_in_both_wings() {
        for site in generated() {
            let state = site.mission(FactionId(1), 0, 4);
            let grid = state.grid();
            let names = grid.rooms().expect("generated");
            let points = match site.wing() {
                Wing::Front => [(7, 7), (17, 7), (7, 17), (17, 17)],
                Wing::Service => [(17, 7), (17, 17), (7, 7), (7, 17)],
            };
            for ((x, y), name) in points.into_iter().zip(names) {
                let kind = grid.room_at(site, GridPos { x, y, z: 0 }).expect("room");
                assert_eq!(
                    name.split('-').next(),
                    Some(format!("{kind:?}").to_lowercase().as_str())
                );
                assert_eq!(grid.room_at(site, GridPos { x, y, z: 1 }), None);
            }
            for (x, y) in [(12, 12), (1, 1), (20, 7), (7, 20)] {
                assert_eq!(grid.room_at(site, GridPos { x, y, z: 0 }), None);
            }
        }
    }

    #[test]
    fn retries_are_bounded_and_then_use_the_original_plan() {
        let site = generated().next().expect("generated site");
        let count = std::cell::Cell::new(0);
        let result = assemble(site, 9, |layout| {
            if layout.is_some() {
                count.set(count.get() + 1);
                SimState::new(crate::grid::TileGrid::new(1, 1, 1), 0)
            } else {
                site.build_section(None, FactionId(1), 0, 4, Task::Rescue, None)
            }
        });
        assert_eq!(count.get(), 8);
        assert!(result.battle().is_some() && result.grid().rooms().is_none());
    }
    #[test]
    fn campaign_seed_changes_structure_for_every_room_family() {
        for area in [
            Area::Residence,
            Area::Market,
            Area::Shop,
            Area::Hospital,
            Area::Factory,
            Area::Offices,
            Area::Control,
            Area::Substation,
        ] {
            let site = generated().find(|site| site.area() == area);
            assert!(site.is_some());
            if let Some(site) = site {
                let mut layouts = std::collections::BTreeSet::new();
                let mut structures = std::collections::BTreeSet::new();
                for seed in 1..=24 {
                    let state =
                        site.operation_in(seed, FactionId(1), 0, 7, Task::Investigation, None);
                    assert!(connected(&state, site));
                    layouts.insert(state.grid().rooms());
                    structures.insert(
                        state
                            .grid()
                            .iter()
                            .map(|(_, part)| part.map(|p| (p.kind as u8, p.material as u8)))
                            .collect::<Vec<_>>(),
                    );
                }
                assert!(
                    structures.len() > 12,
                    "{area:?} {} structures",
                    structures.len()
                );
                assert!(layouts.len() > 12, "{area:?} {}", layouts.len());
            }
        }
    }
}
