//! District missions. The central 15 by 15 plan sits between a public approach,
//! a service gallery and an outer circulation aisle. All parts are ordinary grid
//! cells, so destruction, sight, movement and replays share the same layout.
use crate::{
    battle::{Battle, Side, Unit},
    civilians::{Affiliation, Civilian, CivilianId, Nature},
    fog::Facing,
    grid::{
        EmbeddedSystem, FactionId, Fixture, GridPos, MapPart, Material, PartKind, TileGridBuilder,
    },
    prototype_map::{self as pump, POWER_UTILITY, WATER_MONOPOLY, part, wall},
    replay::SimState,
    sites::{Architecture, Area, Building, Location, RESERVE, SENATE, Wing},
    turn::UnitId,
};
mod galleries;
use Architecture::*;
use Area::*;
fn pos(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

// Coordinates relative to the centre. Preserve the axial doors even where
// several walls or rings cross. The four approaches stay open to the exits.
fn plan(area: Area, x: i32, y: i32) -> char {
    let (a, b) = (x.abs(), y.abs());
    let r = a * a + b * b;
    let rail = x % 3 == 0 && x != 0;
    let row = y % 3 == 0 && y != 0;
    let axial = a.min(b) == 0;
    match area {
        Assembly if (34..=41).contains(&r) && !axial => '#',
        Assembly if matches!(r, 4..=5 | 16..=19) && !axial && y >= -2 => 'o',
        Concourse if a == 5 && y % 2 == 0 => '#',
        Concourse if b == 3 && (1..=3).contains(&a) => 'o',
        Archives if rail && b != 3 && b < 7 && b != 0 => 'W',
        Archives if a == 1 && b == 5 => 'o',
        Observatory if (19..=26).contains(&r) && !axial => 'G',
        Observatory if r < 3 => 'o',
        Control if b == 5 && (2..=6).contains(&a) => 'G',
        Control if (a == 2 || a == 4) && b <= 3 && y != 1 => 'o',
        Substation if b == 4 && a != 2 && a <= 6 => '#',
        Substation if rail && b < 3 => 'o',
        Banking if (a == 5 && row) || (b == 6 && a == 2) => '#',
        Banking if a == 3 && b <= 4 && y != 0 => 'o',
        Offices if (rail && !row && b < 7) || (b == 5 && a % 3 == 1) => 'G',
        Offices if b == 2 && a % 3 == 2 => 'o',
        Vault if (a == 6 && b < 6 || b == 6 && a < 7) && !(b == 6 && a <= 1) => '#',
        Vault if a == 3 && b <= 3 && y != 1 => '#',
        Vault if b == 2 && a == 1 => 'o',
        Reservoir if (9..=36).contains(&r) && !axial => '~',
        Reservoir if (37..=43).contains(&r) && !axial => '#',
        Treatment if rail && row => '#',
        Treatment if a % 3 != 0 && b % 3 != 0 && b < 6 => '~',
        Aqueduct if a == 3 && b != 3 => '~',
        Aqueduct if a == 4 && row => '#',
        Glasshouse if (a == 6 && b != 3 || b == 6 && a > 2) && !axial => 'G',
        Glasshouse if matches!(a, 2 | 4) && b < 5 && y != -1 => 'g',
        Glasshouse if a == 1 && (2..5).contains(&b) => '~',
        Laboratory if b == 4 && a != 3 && a < 7 => 'G',
        Laboratory if rail && b <= 2 && y != 0 => 'g',
        Beds if row && a != 2 && a < 7 => 'w',
        Beds if (b == 2 || b == 5) && a < 6 => '~',
        Security if a + b == 7 && !axial => '#',
        Security if b == 2 && a < 4 => 'o',
        Detention if a == 3 && b % 3 != 1 || a > 3 && row => '#',
        Detention if a == 1 && b == 4 => 'o',
        Studio if b == 5 && a <= 5 && a != 3 => 'W',
        Studio if a == 5 && b < 4 || a + b == 2 => 'g',
        Transmission if a == b && a >= 2 => '#',
        Transmission if a == 4 && b == 1 => 'o',
        Nave if (a == 3 || a == 6) && row => '#',
        Nave if (1..=2).contains(&a) && y % 2 == 0 && b <= 4 => 'w',
        Access if (b == 2 || b == 6) && a != 4 && a != 0 => 'G',
        Access if rail && b == 4 => '#',
        Halls if rail && row => '#',
        Halls if a == 1 && y % 2 == 0 && b <= 5 => 'w',
        Tunnels if (b == 2 || b == 5) && a != 3 && a <= 6 => '#',
        Tunnels if y == 1 || y == 6 => '~',
        Tunnels if a == 4 && (b == 3 || b == 0) => 'o',
        Excavation if (a.max(b) == 6 || a.max(b) == 3) && !axial && a != b => 'o',
        Excavation if r < 6 => '~',
        Plaza if (23..=29).contains(&r) && !axial => '#',
        Plaza if r <= 5 => '~',
        // Four flats with a common hall and recessed doors.
        Residence if (a == 2 && b != 4 && b != 0) || (a > 2 && b == 1) => 'W',
        Residence if (a == 6 && b == 3) || (a == 4 && b == 6) => 'w',
        Factory if a == 5 && b < 6 || a == 2 && row => '#',
        Factory if a < 2 && b % 3 == 1 => 'o',
        Hospital if a == 4 && b != 3 && b != 0 || row && a > 4 => 'G',
        Hospital if a == 2 && b % 3 == 1 => 'g',
        Market if a == 5 && b % 3 != 0 => 'W',
        Market if b == 3 && a % 3 != 0 => 'w',
        Shop if a == 3 && b != 0 && b != 4 || a == 5 && b == 6 => 'w',
        Shop if a == 6 && b % 3 == 1 => 'W',
        _ => '.',
    }
}

impl Location {
    /// Coordinates in the authored plan, including the service wing rotation.
    pub fn plan_position(self, p: GridPos) -> Option<(i32, i32)> {
        let (x, y) = (i32::from(p.x) - 12, i32::from(p.y) - 12);
        if p.z != 0 || x.abs().max(y.abs()) > 7 {
            return None;
        }
        Some(if self.wing() == Wing::Service {
            (y, -x)
        } else {
            (x, y)
        })
    }

    /// Whether the furniture at `p` is a bed or a sofa: wood and cloth, whatever the room's
    /// other fittings are made of. Follows what the game draws there.
    fn upholstered(self, rooms: Option<crate::assembly::Assembly>, p: GridPos) -> bool {
        match (self.area(), self.plan_position(p)) {
            (Residence | Detention, _) => true,
            (Hospital, None) => p.z == 0 && p.y == 1,
            (Hospital, Some((x, y))) => match rooms {
                Some(rooms) => rooms.kind(x, y) == Some(crate::grid::RoomKind::Ward),
                None => y >= 2,
            },
            _ => false,
        }
    }

    pub fn mission(self, owner: FactionId, heat: u32, seed: u64) -> SimState {
        self.operation(owner, heat, seed, crate::objectives::Task::Combat, None)
    }

    pub fn operation(
        self,
        owner: FactionId,
        heat: u32,
        seed: u64,
        task: crate::objectives::Task,
        team: Option<FactionId>,
    ) -> SimState {
        self.operation_in(crate::city::PROTOTYPE_SEED, owner, heat, seed, task, team)
    }
    pub fn operation_in(
        self,
        city_seed: u64,
        owner: FactionId,
        heat: u32,
        seed: u64,
        task: crate::objectives::Task,
        team: Option<FactionId>,
    ) -> SimState {
        let mut state = self.fitted(city_seed, owner, heat, seed, task, team);
        state.protect(self, seed);
        state
    }
    pub(crate) fn fitted(
        self,
        city_seed: u64,
        owner: FactionId,
        heat: u32,
        seed: u64,
        task: crate::objectives::Task,
        team: Option<FactionId>,
    ) -> SimState {
        let mut state = self.unfitted(city_seed, owner, heat, seed, task, team);
        state.furnish(self, true);
        state
    }
    pub(crate) fn unfitted(
        self,
        city_seed: u64,
        owner: FactionId,
        heat: u32,
        seed: u64,
        task: crate::objectives::Task,
        team: Option<FactionId>,
    ) -> SimState {
        crate::assembly::assemble(self, city_seed, |rooms| {
            self.build_section(rooms, owner, heat, seed, task, team)
        })
    }
    pub(crate) fn build_section(
        self,
        rooms: Option<crate::assembly::Assembly>,
        owner: FactionId,
        heat: u32,
        seed: u64,
        task: crate::objectives::Task,
        team: Option<FactionId>,
    ) -> SimState {
        if self.area() == Market && self.wing() != Wing::Service {
            return dispatch(
                self,
                pump::prototype_map_owned_by(owner),
                pump::prototype_battle(),
                heat,
                seed,
                task,
                team,
            );
        }
        let mut section = Section::new(self, owner);
        section.lay_ground(rooms);
        if let Building::Street(lot) = self.building() {
            section.add_street_bays(lot);
        }
        if self.levels() > 1 {
            section.add_upper_floor();
        }
        section.install_fixtures();
        section.run_services();
        let (units, beats) = section.squad_and_patrols();
        let mut battle = Battle::with_civilians(units, section.people());
        for (id, beat) in beats {
            let _ = battle.set_beat(id, beat);
        }
        let mut grid = section.grid;
        grid.soften(|p| self.upholstered(rooms, p));
        dispatch(self, grid.build(), battle, heat, seed, task, team)
    }
}

impl Architecture {
    /// The plan mark for a dividing wall in this style.
    fn screen(self) -> char {
        match self {
            Civic | Works => '#',
            Garden => 'G',
            Residential => 'W',
            Arcade => 'w',
        }
    }

    /// The plan mark for low furniture in this style.
    fn furniture(self) -> char {
        match self {
            Civic | Works => 'o',
            Garden => 'g',
            Residential | Arcade => 'w',
        }
    }
}

/// Columns of the two lobby stairs and of the third at the far end.
struct Stairs {
    left: u16,
    right: u16,
    far: u16,
}

/// The lobby stairs stand in this row.
const STAIR_ROW: u16 = 4;

/// A section while it is being laid out.
struct Section {
    site: Location,
    owner: FactionId,
    area: Area,
    architecture: Architecture,
    /// The service wing runs back to front, with its upper floor on the other side.
    service: bool,
    stairs: Stairs,
    grid: TileGridBuilder,
    pools: Vec<GridPos>,
}

impl Section {
    fn new(site: Location, owner: FactionId) -> Self {
        let area = site.area();
        let architecture = area.architecture();
        let service = site.wing() == Wing::Service;
        let (left, right) = match architecture {
            Civic => (5, 18),
            Garden => (6, 15),
            Works => (10, 19),
            Residential => (5, 14),
            Arcade => (9, 18),
        };
        Self {
            site,
            owner,
            area,
            architecture,
            service,
            stairs: Stairs {
                left,
                right,
                far: if service { 4 } else { 19 },
            },
            grid: TileGridBuilder::new(24, 24, site.levels()),
            pools: Vec::new(),
        }
    }

    /// The column on the upper floor, which the service wing mirrors.
    fn upper(&self, x: u16) -> u16 {
        if self.service { 23 - x } else { x }
    }

    /// Place something of the owner's.
    fn furnish(&mut self, at: GridPos, kind: PartKind, material: Material, value: u32) {
        self.grid
            .place(at, part(kind, material, Some(self.owner), value));
    }

    fn deck(&mut self, x: u16, y: u16) {
        self.furnish(GridPos { x, y, z: 1 }, PartKind::Floor, Material::Metal, 8);
    }

    /// What the plan puts on the ground at `p`.
    fn mark(&self, rooms: Option<crate::assembly::Assembly>, p: GridPos) -> char {
        let GridPos { x, y, .. } = p;
        let entrance = self.site.entrance();
        // Reception furniture flanks the entrance without blocking the lift
        // or the public aisle. Keep the ward service lines accessible.
        let jamb = x == entrance - 1 || x == entrance + 2;
        let beside_entrance = x.abs_diff(entrance);
        let edge_furniture = (y == 1 && matches!(x, 1 | 6 | 11 | 16 | 21) && beside_entrance > 3)
            || (y == 20 && matches!(x, 16 | 17))
            || (x == 21 && matches!(y, 4 | 5 | 8 | 9));
        if jamb && y == 2 && x != 12 {
            self.architecture.furniture()
        } else if x != 12 && beside_entrance == 3 && y == 1 {
            self.architecture.screen()
        } else if self.service && y == 20 && matches!(x, 2..=4 | 18..=19) {
            '#'
        } else if self.service && y == 21 && matches!(x, 2 | 17 | 19) {
            'o'
        } else if x != 12 && edge_furniture {
            self.architecture.furniture()
        } else if x == 1 && matches!(y, 3 | 4 | 6 | 13 | 14 | 19 | 20) {
            self.architecture.screen()
        } else if let Some((a, b)) = self.site.plan_position(p) {
            rooms.map_or_else(|| plan(self.area, a, b), |r| r.mark(a, b))
        } else {
            '.'
        }
    }

    fn lay_ground(&mut self, rooms: Option<crate::assembly::Assembly>) {
        self.grid.rooms(rooms);
        let boarded = matches!(
            self.area,
            Archives | Nave | Residence | Shop | Beds | Studio
        );
        for y in 0..24 {
            for x in 0..24 {
                let p = pos(x, y);
                let mark = self.mark(rooms, p);
                let landlord = match x {
                    0..=8 if self.area == Plaza => SENATE,
                    16.. if self.area == Plaza => RESERVE,
                    _ => self.owner,
                };
                let (kind, material, value) = match mark {
                    '#' => (PartKind::Wall, Material::Concrete, 60),
                    'G' => (PartKind::Wall, Material::Glass, 45),
                    'W' => (PartKind::Wall, Material::Wood, 30),
                    'o' => (PartKind::Prop, Material::Metal, 35),
                    'g' => (PartKind::Prop, Material::Glass, 55),
                    'w' => (PartKind::Prop, Material::Wood, 30),
                    _ if boarded && self.site.plan_position(p).is_some() => {
                        (PartKind::Floor, Material::Wood, 5)
                    }
                    _ => (PartKind::Floor, Material::Concrete, 5),
                };
                let mut cell = part(kind, material, Some(landlord), value);
                if material == Material::Wood {
                    cell.hp = pump::WOOD_HP;
                }
                self.grid.place(p, cell);
                if mark == '~' {
                    self.grid.water(p);
                    self.pools.push(p);
                }
            }
        }
    }

    /// Boulevard setbacks determine the side entrance. Each block and plot has its own pair
    /// of service bays. Leave the cross-shaped aisle to the four public exits clear.
    fn add_street_bays(&mut self, lot: crate::sites::Lot) {
        let ring = lot.ring() as u16;
        let plot = lot.plot() as u16;
        let off_axis = |n| if n >= 12 { n + 1 } else { n };
        let side = off_axis(6 + ring);
        let loading = off_axis(3 + plot % 12);
        let store = off_axis(6 + plot / 12);
        for y in [side - 2, side + 2] {
            if y != 12 {
                self.furnish(pos(2, y), PartKind::Wall, Material::Concrete, 60);
            }
        }
        let (material, hp) = match self.area {
            Factory => (Material::Metal, pump::PART_HP),
            Hospital => (Material::Glass, pump::PART_HP),
            _ => (Material::Wood, pump::WOOD_HP),
        };
        for (x, y) in [(2, side), (loading, 21), (store, 20)] {
            self.grid.place(
                pos(x, y),
                MapPart {
                    hp,
                    ..part(PartKind::Prop, material, Some(self.owner), 30)
                },
            );
        }
    }

    /// Two stairs from the lobby and a third at the far end. Leave the
    /// centre open to the room below. The service return uses the other side.
    fn add_upper_floor(&mut self) {
        let Stairs { left, right, far } = self.stairs;
        for y in [STAIR_ROW - 1, STAIR_ROW] {
            for x in left.min(far)..=right.max(far) {
                let landing = match self.architecture {
                    Civic => x >= right - 4,
                    Works => x > left + 3,
                    Residential => x < left + 5,
                    Garden => x >= right - 3 || x == left,
                    Arcade => x < left + 3 || x > right - 3,
                };
                if y == STAIR_ROW || landing {
                    self.deck(x, y);
                }
            }
        }
        for y in 5..=17 {
            let (inner, outer) = match self.architecture {
                // A private box, hanging paths, a narrow gantry, shared
                // landings, or a bridge over the trading floor.
                Civic if (9..=14).contains(&y) => (14, 19),
                Garden if y == 10 || y == 11 => (8, 19),
                Works if y == 9 => (12, 19),
                Residential if matches!(y, 7..=9 | 15..=17) => (15, 19),
                Arcade if y == 13 || y == 14 => (4, 19),
                Works | Garden => (19, 19),
                _ => (18, 19),
            };
            for x in inner..=outer {
                self.deck(self.upper(x), y);
            }
        }
        if self.area == Tunnels {
            self.add_meter_booth();
        }
        for (x, y) in [(left, STAIR_ROW), (right, STAIR_ROW), (far, 17)] {
            self.furnish(pos(x, y), PartKind::Stairs, Material::Metal, 20);
        }
        if self.area == Tunnels {
            let foot = pos(self.upper(12), 8);
            self.furnish(foot, PartKind::Stairs, Material::Metal, 20);
        }
        galleries::build(self.site, &mut self.grid, self.owner);
    }

    /// The meter booth shields the duty worker from the patrol below.
    fn add_meter_booth(&mut self) {
        for x in 12..=14 {
            for y in 8..=10 {
                self.deck(self.upper(x), y);
            }
        }
        for x in 11..=14 {
            for y in 7..=11 {
                if y == 7 || y == 11 || x == 11 {
                    let x = self.upper(x);
                    self.grid
                        .place(GridPos { x, y, z: 1 }, wall(Some(self.owner), 50, None));
                }
            }
        }
    }

    fn install_fixtures(&mut self) {
        let door = pos(17, 4);
        self.furnish(door, PartKind::Wall, Material::Metal, 40);
        self.grid.install(door, Fixture::Door);
        let terminal = pos(self.site.entrance() + 2, 2);
        let machine = pos(if self.architecture == Arcade { 6 } else { 9 }, 4);
        for (p, f) in [
            (terminal, Fixture::Console { door }),
            (machine, Fixture::Vent),
        ] {
            self.furnish(p, PartKind::Prop, Material::Metal, 35);
            self.grid.install(p, f);
        }
        if self.site.levels() > 1 {
            for z in [0, 1] {
                self.grid.install(GridPos { x: 13, y: 4, z }, Fixture::Lift);
            }
        }
        for p in pump::EXITS {
            self.grid.exit(p);
        }
    }

    fn ward(&self) -> u8 {
        self.site.building().district().0
    }

    /// District service runs. The shell belongs to the site, the line to its utility.
    fn run_services(&mut self) {
        use EmbeddedSystem::*;
        let services = match self.ward() {
            0 => [PowerConduit, PowerConduit, WaterMain],
            1 => [WaterMain, PowerConduit, WaterMain],
            2 => [WaterMain, GasLine, WaterMain],
            _ => [GasLine, GasLine, PowerConduit],
        };
        for (x, system) in [7, 8, 16].into_iter().zip(services) {
            let (utility, value) = match system {
                WaterMain | WaterTank | Sprinkler => (WATER_MONOPOLY, 200),
                PowerConduit => (POWER_UTILITY, 150),
                GasLine | GasTank => (POWER_UTILITY, 120),
                OilLine | OilBarrel => (crate::sites::CAISSON, 100),
            };
            self.grid.place(
                pos(x, 4),
                wall(Some(self.owner), 50, Some((system, utility, value))),
            );
        }
        match self.ward() {
            0 => {
                self.grid.water(pos(8, 3));
            }
            1 => {
                for x in 5..=17 {
                    self.grid.water(pos(x, 3));
                }
                self.pools.push(pos(11, 3));
            }
            2 | 3 => {
                for x in 6..11 {
                    self.grid.place(
                        pos(x, 3),
                        MapPart {
                            hp: pump::WOOD_HP,
                            ..part(PartKind::Floor, Material::Wood, Some(self.owner), 5)
                        },
                    );
                }
            }
            _ => {}
        }
    }

    /// Everyone who takes turns, and the route each patrol walks.
    fn squad_and_patrols(&self) -> (Vec<Unit>, Vec<(UnitId, Vec<GridPos>)>) {
        let entrance = self.site.entrance();
        let facing = match entrance {
            0..=6 => Facing::SouthEast,
            7..=13 => Facing::South,
            _ => Facing::SouthWest,
        };
        let mut units = pump::squad_units(entrance, 1, [facing, Facing::North, facing, facing]);
        let mut beats = Vec::new();
        // Patrols turn along the rear and side aisles. A service team
        // approaches from the opposite end of its route.
        let lanes = match self.architecture {
            Civic => [(20, 11), (21, 16), (14, 22)],
            Garden => [(21, 13), (20, 18), (8, 22)],
            Works => [(20, 15), (21, 11), (6, 22)],
            Residential => [(21, 17), (20, 12), (16, 22)],
            Arcade => [(21, 14), (20, 18), (10, 22)],
        };
        for (i, ((x, y), initiative)) in lanes.into_iter().zip([8, 5, 4]).enumerate() {
            let id = UnitId(10 + i as u16);
            let rear = y >= 21;
            let mut beat = if rear {
                (x..=x + 3).map(|u| pos(u, 22)).collect::<Vec<_>>()
            } else {
                vec![
                    pos(x, y),
                    pos(x + 1, y),
                    pos(x + 1, y + 1),
                    pos(x + 1, y + 2),
                    pos(x, y + 2),
                ]
            };
            if self.service {
                beat.reverse();
            }
            units.push(Unit::with_facing(
                id,
                Side::Enemy,
                beat[0],
                8,
                initiative,
                if rear { Facing::North } else { Facing::West },
            ));
            beats.push((id, beat));
        }
        if let Some(&water) = self.pools.last() {
            units.push(crate::silt::silt(UnitId(13), water, 3));
        }
        (units, beats)
    }

    /// The locals on the ground floor and the owner's staff.
    fn people(&self) -> Vec<Civilian> {
        let ward = self.ward();
        let locals = match ward {
            0 => 3,
            1 => 2,
            2 => 5,
            _ => 7,
        };
        let staff = if ward == 1 { 4 } else { 2 };
        (0..locals)
            .map(|i| self.local(i))
            .chain((0..staff).map(|i| {
                Civilian::new(
                    CivilianId(20 + i),
                    self.staff_post(i),
                    Affiliation::Faction(self.owner),
                )
            }))
            .collect()
    }

    fn local(&self, i: u16) -> Civilian {
        let spots = [(4, 6), (3, 11), (4, 14), (4, 18), (3, 15), (1, 17), (3, 7)];
        let (x, y) = match (i, self.architecture) {
            (0, Residential) => (12, 10),
            (0, Civic) => (12, 1),
            (2, Arcade) => (12, 20),
            _ => spots[usize::from(i + self.site.entrance()) % spots.len()],
        };
        let p = pos(x, y);
        let id = CivilianId(1 + i);
        let person = if self.ward() >= 2 {
            Civilian::with_home(id, p, Affiliation::Public, p)
        } else {
            Civilian::new(id, p, Affiliation::Public)
        };
        if i == 1 && !self.pools.is_empty() {
            person.with_nature(Nature::Window)
        } else {
            person
        }
    }

    fn staff_post(&self, i: u16) -> GridPos {
        let Stairs { left, right, far } = self.stairs;
        if self.site.levels() == 1 {
            return pos(22, 5 + i);
        }
        let (x, y) = match i {
            0 if self.area == Tunnels => (self.upper(12), 9),
            0 => (far, 14),
            _ => {
                let start = match self.architecture {
                    Civic | Garden | Works => right - 3,
                    Residential | Arcade => left,
                };
                (start + i - 1, STAIR_ROW - 1)
            }
        };
        GridPos { x, y, z: 1 }
    }
}

fn dispatch(
    location: Location,
    grid: crate::grid::TileGrid,
    mut battle: Battle,
    heat: u32,
    seed: u64,
    task: crate::objectives::Task,
    team: Option<FactionId>,
) -> SimState {
    if let Some(faction) = team {
        battle.welcome_team(faction);
    }
    battle.set_objective(&grid, task, Some(location));
    SimState::mission(grid, seed, battle, heat)
}
