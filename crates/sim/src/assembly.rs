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
}
struct Piece {
    kind: RoomKind,
    port: Port,
    rows: [&'static [u8; 6]; 7],
}
// The socket + accepts one tenant fitting. W is a partition and w a counter.
// Only these double-fronted pieces allow the secondary entrance to swap ends.
const KIT: [Piece; 6] = [
    Piece {
        kind: RoomKind::Studio,
        port: Port::Hall,
        rows: [
            b"WWWWWW", b"W..w.W", b"W....W", b"......", b"W.WW.W", b"W.+..W", b"WWWWWW",
        ],
    },
    Piece {
        kind: RoomKind::Maisonette,
        port: Port::Hall,
        rows: [
            b"WWWWWW", b"W..+.W", b"W.W..W", b"..W...", b"W...wW", b"W.w..W", b"WWWWWW",
        ],
    },
    Piece {
        kind: RoomKind::Shared,
        port: Port::Hall,
        rows: [
            b"WWWWWW", b"W+...W", b"WWW..W", b"......", b"W..WWW", b"W...wW", b"WWWWWW",
        ],
    },
    Piece {
        kind: RoomKind::Produce,
        port: Port::Lane,
        rows: [
            b"..ww..", b".w..+.", b"....w.", b"......", b".w....", b".www..", b"......",
        ],
    },
    Piece {
        kind: RoomKind::Bakery,
        port: Port::Lane,
        rows: [
            b".WWWW.", b".W..+.", b".W....", b"...w..", b"....w.", b".ww...", b"......",
        ],
    },
    Piece {
        kind: RoomKind::Textiles,
        port: Port::Lane,
        rows: [
            b"......", b"..ww..", b"...W..", b"......", b".W..+.", b".W..w.", b".W....",
        ],
    },
];
#[derive(Clone, Copy, Debug)]
struct Room {
    id: usize,
    flip: bool,
    socket: u8,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Assembly {
    rooms: [Room; 4],
}

impl Assembly {
    fn draw(rng: &mut Rng, port: Port) -> Self {
        let offset = if port == Port::Hall { 0 } else { 3 };
        Self {
            rooms: std::array::from_fn(|_| {
                let bits = rng.next_u64();
                Room {
                    id: offset + (bits % 3) as usize,
                    flip: bits & 8 != 0,
                    socket: if bits & 16 == 0 { b'w' } else { b'o' },
                }
            }),
        }
    }
    fn fits(self, port: Port) -> bool {
        self.rooms.iter().all(|room| {
            let piece = &KIT[room.id];
            piece.port == port && piece.rows[3][0] == b'.' && piece.rows[3][5] == b'.'
        })
    }
    fn slot(self, x: i32, y: i32) -> Option<Room> {
        if x.abs() < 2 || y == 0 {
            return None;
        }
        Some(self.rooms[usize::from(x > 0) + 2 * usize::from(y > 0)])
    }

    pub(crate) fn kind(self, x: i32, y: i32) -> Option<RoomKind> {
        self.slot(x, y).map(|room| KIT[room.id].kind)
    }

    pub(crate) fn mark(self, x: i32, y: i32) -> char {
        let Some(room) = self.slot(x, y) else {
            return '.';
        };
        let row = y.unsigned_abs() as usize - 1;
        let tile =
            KIT[room.id].rows[if room.flip { 6 - row } else { row }][x.unsigned_abs() as usize - 2];
        char::from(if tile == b'+' { room.socket } else { tile })
    }
    pub(crate) fn manifest(self) -> [String; 4] {
        self.rooms.map(|room| {
            format!(
                "{}-{}-{}",
                match KIT[room.id].kind {
                    RoomKind::Studio => "studio",
                    RoomKind::Maisonette => "maisonette",
                    RoomKind::Shared => "shared",
                    RoomKind::Produce => "produce",
                    RoomKind::Bakery => "bakery",
                    RoomKind::Textiles => "textiles",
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
    let port = match site.area() {
        Area::Residence => Port::Hall,
        Area::Shop => Port::Lane,
        Area::Market if site.wing() == Wing::Service => Port::Lane,
        _ => return build(None),
    };
    let address = site
        .key()
        .bytes()
        .fold(seed, |n, b| (n ^ u64::from(b)).wrapping_mul(0x100000001b3));
    let mut rng = Rng::new(address);
    for _ in 0..TRIES {
        let layout = Assembly::draw(&mut rng, port);
        if layout.fits(port) {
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
        Task::Investigation => matches!(&markers[..],[a,b] if a.z==0 && b.z==1),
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
            .all(|(p, _)| linked(p) && linked(GridPos { z: 1, ..p }))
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
            .filter(|site| {
                matches!(site.area(), Area::Residence | Area::Shop)
                    || (site.area() == Area::Market && site.wing() == Wing::Service)
            })
    }
    #[test]
    fn every_assembled_section_and_fixed_fallback_serves_all_contracts() {
        for site in generated() {
            let owner = site.building().owner(FactionId(1));
            let original = site.mission(owner, 0, 4);
            assert!(original.grid().rooms().is_some(), "{}", site.key());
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
    fn campaign_seed_changes_structure_for_flats_and_market_lanes() {
        for area in [Area::Residence, Area::Market, Area::Shop] {
            let site = generated().find(|site| site.area() == area);
            assert!(site.is_some());
            if let Some(site) = site {
                let mut layouts = std::collections::BTreeSet::new();
                for seed in 1..=24 {
                    let state =
                        site.operation_in(seed, FactionId(1), 0, 7, Task::Investigation, None);
                    assert!(connected(&state, site));
                    layouts.insert(state.grid().rooms());
                }
                assert!(layouts.len() > 12);
            }
        }
    }
}
