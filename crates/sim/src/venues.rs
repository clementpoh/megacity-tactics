//! District missions. The central 15 by 15 plan sits between a public approach,
//! a service gallery and an outer circulation aisle. All parts are ordinary grid
//! cells, so destruction, sight, movement and replays share the same layout.
use crate::{
    battle::{Battle, Side, Unit},
    civilians::{Affiliation, Civilian, CivilianId, Nature},
    fog::Facing,
    grid::{EmbeddedSystem, FactionId, GridPos, Material, PartKind, TileGridBuilder},
    prototype_map::{self as pump, POWER_UTILITY, WATER_MONOPOLY, part, wall},
    replay::SimState,
    sites::{Architecture, Area, Building, Location, RESERVE, SENATE},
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
        Some(if self.wing() == crate::sites::Wing::Service {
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
        let area = self.area();
        let architecture = area.architecture();
        let service = self.wing() == crate::sites::Wing::Service;
        if area == Market && !service {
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
        let ward = self.building().district().0;
        let mut grid = TileGridBuilder::new(24, 24, self.levels());
        grid.rooms(rooms);
        let interior = |x, y| rooms.map_or_else(|| plan(area, x, y), |a| a.mark(x, y));
        let mut pools = Vec::new();
        for y in 0..24 {
            for x in 0..24 {
                let p = pos(x, y);
                let dx = i32::from(x) - 12;
                let local = self.plan_position(p);
                // Reception furniture flanks the entrance without blocking the lift
                // or the public aisle. Keep the ward service lines accessible.
                let jamb = x == self.entrance() - 1 || x == self.entrance() + 2;
                let mark = if jamb && y == 2 && x != 12 {
                    match architecture {
                        Garden => 'g',
                        Residential | Arcade => 'w',
                        Civic | Works => 'o',
                    }
                } else if x != 12 && x.abs_diff(self.entrance()) == 3 && y == 1 {
                    match architecture {
                        Civic | Works => '#',
                        Garden => 'G',
                        Residential => 'W',
                        Arcade => 'w',
                    }
                } else if service && y == 20 && matches!(x, 2..=4 | 18..=19) {
                    '#'
                } else if service && y == 21 && matches!(x, 2 | 17 | 19) {
                    'o'
                } else if x != 12
                    && ((y == 1
                        && matches!(x, 1 | 6 | 11 | 16 | 21)
                        && x.abs_diff(self.entrance()) > 3)
                        || (y == 20 && matches!(x, 16 | 17))
                        || (x == 21 && matches!(y, 4 | 5 | 8 | 9)))
                {
                    match architecture {
                        Civic | Works => 'o',
                        Garden => 'g',
                        Residential | Arcade => 'w',
                    }
                } else if x == 1 && matches!(y, 3 | 4 | 6 | 13 | 14 | 19 | 20) {
                    match architecture {
                        Civic | Works => '#',
                        Garden => 'G',
                        Residential => 'W',
                        Arcade => 'w',
                    }
                } else if let Some((a, b)) = local {
                    interior(a, b)
                } else {
                    '.'
                };
                let landlord = if area == Plaza && dx.abs() > 3 {
                    if dx < 0 { SENATE } else { RESERVE }
                } else {
                    owner
                };
                let (kind, material, value) = match mark {
                    '#' => (PartKind::Wall, Material::Concrete, 60),
                    'G' => (PartKind::Wall, Material::Glass, 45),
                    'W' => (PartKind::Wall, Material::Wood, 30),
                    'o' => (PartKind::Prop, Material::Metal, 35),
                    'g' => (PartKind::Prop, Material::Glass, 55),
                    'w' => (PartKind::Prop, Material::Wood, 30),
                    _ => (
                        PartKind::Floor,
                        if local.is_some()
                            && matches!(area, Archives | Nave | Residence | Shop | Beds | Studio)
                        {
                            Material::Wood
                        } else {
                            Material::Concrete
                        },
                        5,
                    ),
                };
                let mut cell = part(kind, material, Some(landlord), value);
                if material == Material::Wood {
                    cell.hp = pump::WOOD_HP;
                }
                grid.place(p, cell);
                if mark == '~' {
                    grid.water(p);
                    pools.push(p);
                }
            }
        }
        // Boulevard setbacks determine
        // the side entrance. Each block and plot has its own pair of service bays.
        // Leave the cross-shaped aisle to the four public exits clear.
        if let Building::Street(lot) = self.building() {
            let ring = lot.ring() as u16;
            let plot = lot.plot() as u16;
            let off_axis = |n| if n >= 12 { n + 1 } else { n };
            let side = off_axis(6 + ring);
            let loading = off_axis(3 + plot % 12);
            let store = off_axis(6 + plot / 12);
            for y in [side - 2, side + 2] {
                if y != 12 {
                    grid.place(
                        pos(2, y),
                        part(PartKind::Wall, Material::Concrete, Some(owner), 60),
                    );
                }
            }
            let (material, hp) = match area {
                Factory => (Material::Metal, pump::PART_HP),
                Hospital => (Material::Glass, pump::PART_HP),
                _ => (Material::Wood, pump::WOOD_HP),
            };
            for (x, y) in [(2, side), (loading, 21), (store, 20)] {
                grid.place(
                    pos(x, y),
                    crate::grid::MapPart {
                        hp,
                        ..part(PartKind::Prop, material, Some(owner), 30)
                    },
                );
            }
        }
        // Two stairs from the lobby and a third at the far end. Leave the
        // centre open to the room below. The service return uses the other side.
        let back = 3;
        let (left, right): (u16, u16) = match architecture {
            Civic => (5, 18),
            Garden => (6, 15),
            Works => (10, 19),
            Residential => (5, 14),
            Arcade => (9, 18),
        };
        let far = if service { 4 } else { 19 };
        if self.levels() > 1 {
            let mut deck = |x, y| {
                grid.place(
                    GridPos { x, y, z: 1 },
                    part(PartKind::Floor, Material::Metal, Some(owner), 8),
                );
            };
            for y in back..=4 {
                for x in left.min(far)..=right.max(far) {
                    if y == 4
                        || match architecture {
                            Civic => x >= right - 4,
                            Works => x > left + 3,
                            Residential => x < left + 5,
                            Garden => x >= right - 3 || x == left,
                            Arcade => x < left + 3 || x > right - 3,
                        }
                    {
                        deck(x, y);
                    }
                }
            }
            for y in 5..=17 {
                let (inner, outer) = match architecture {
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
                    deck(if service { 23 - x } else { x }, y);
                }
            }
            // The meter booth shields the duty worker from the patrol below.
            if area == Tunnels {
                for x in 12..=14 {
                    for y in 8..=10 {
                        deck(if service { 23 - x } else { x }, y);
                    }
                }
                for x in 11..=14 {
                    for y in 7..=11 {
                        if y == 7 || y == 11 || x == 11 {
                            grid.place(
                                GridPos {
                                    x: if service { 23 - x } else { x },
                                    y,
                                    z: 1,
                                },
                                wall(Some(owner), 50, None),
                            );
                        }
                    }
                }
            }
            for (x, y) in [(left, 4), (right, 4), (far, 17)] {
                grid.place(
                    pos(x, y),
                    part(PartKind::Stairs, Material::Metal, Some(owner), 20),
                );
            }
            if area == Tunnels {
                grid.place(
                    pos(if service { 11 } else { 12 }, 8),
                    part(PartKind::Stairs, Material::Metal, Some(owner), 20),
                );
            }
            galleries::build(self, &mut grid, owner);
        }
        use crate::grid::Fixture;
        let door = pos(17, 4);
        grid.place(door, part(PartKind::Wall, Material::Metal, Some(owner), 40));
        grid.install(door, Fixture::Door);
        let terminal = pos(self.entrance() + 2, 2);
        let machine = pos(if architecture == Arcade { 6 } else { 9 }, 4);
        for (p, f) in [
            (terminal, Fixture::Console { door }),
            (machine, Fixture::Vent),
        ] {
            grid.place(p, part(PartKind::Prop, Material::Metal, Some(owner), 35));
            grid.install(p, f);
        }
        if self.levels() > 1 {
            for z in [0, 1] {
                grid.install(GridPos { x: 13, y: 4, z }, Fixture::Lift);
            }
        }
        for p in pump::EXITS {
            grid.exit(p);
        }
        // District service runs. The shell belongs to the site, the line to its utility.
        use EmbeddedSystem::*;
        let services = match ward {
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
            grid.place(
                pos(x, 4),
                wall(Some(owner), 50, Some((system, utility, value))),
            );
        }
        match ward {
            0 => {
                grid.water(pos(8, 3));
            }
            1 => {
                for x in 5..=17 {
                    grid.water(pos(x, 3));
                }
                pools.push(pos(11, 3));
            }
            2 | 3 => {
                for x in 6..11 {
                    grid.place(
                        pos(x, 3),
                        crate::grid::MapPart {
                            hp: pump::WOOD_HP,
                            ..part(PartKind::Floor, Material::Wood, Some(owner), 5)
                        },
                    );
                }
            }
            _ => {}
        }
        let entrance = self.entrance();
        let facing = match entrance {
            0..=6 => Facing::SouthEast,
            7..=13 => Facing::South,
            _ => Facing::SouthWest,
        };
        let mut units = pump::squad_units(entrance, 1, [facing, Facing::North, facing, facing]);
        let mut beats = Vec::new();
        // Patrols turn along the rear and side aisles. A service team
        // approaches from the opposite end of its route.
        let lanes = match architecture {
            Civic => [(20, 11), (21, 16), (14, 22)],
            Garden => [(21, 13), (20, 18), (8, 22)],
            Works => [(20, 15), (21, 11), (6, 22)],
            Residential => [(21, 17), (20, 12), (16, 22)],
            Arcade => [(21, 14), (20, 18), (10, 22)],
        };
        for (i, ((x, y), initiative)) in lanes.into_iter().zip([8, 5, 4]).enumerate() {
            let id = UnitId(10 + i as u16);
            let mut beat = if y >= 21 {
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
            if service {
                beat.reverse();
            }
            units.push(Unit::with_facing(
                id,
                Side::Enemy,
                beat[0],
                8,
                initiative,
                if y >= 21 { Facing::North } else { Facing::West },
            ));
            beats.push((id, beat));
        }
        if let Some(&water) = pools.last() {
            units.push(crate::silt::silt(UnitId(13), water, 3));
        }
        let mut people = Vec::new();
        let locals = match ward {
            0 => 3,
            1 => 2,
            2 => 5,
            _ => 7,
        };
        for i in 0..locals {
            let (x, y) = [(4, 6), (3, 11), (4, 14), (4, 18), (3, 15), (1, 17), (3, 7)]
                [(usize::from(i) + usize::from(entrance)) % 7];
            let p = if i == 0 && architecture == Residential {
                pos(12, 10)
            } else if i == 0 && architecture == Civic {
                pos(12, 1)
            } else if i == 2 && architecture == Arcade {
                pos(12, 20)
            } else {
                pos(x, y)
            };
            let id = CivilianId(1 + i);
            let c = if ward >= 2 {
                Civilian::with_home(id, p, Affiliation::Public, p)
            } else {
                Civilian::new(id, p, Affiliation::Public)
            };
            people.push(if i == 1 && !pools.is_empty() {
                c.with_nature(Nature::Window)
            } else {
                c
            });
        }
        let staff_start = match architecture {
            Civic | Garden | Works => right - 3,
            Residential | Arcade => left,
        };
        for i in 0..if ward == 1 { 4 } else { 2 } {
            let p = if self.levels() == 1 {
                pos(22, 5 + i)
            } else if area == Tunnels && i == 0 {
                GridPos {
                    x: if service { 11 } else { 12 },
                    y: 9,
                    z: 1,
                }
            } else {
                GridPos {
                    x: if i == 0 { far } else { staff_start + i - 1 },
                    y: if i == 0 { 14 } else { back },
                    z: 1,
                }
            };
            people.push(Civilian::new(
                CivilianId(20 + i),
                p,
                Affiliation::Faction(owner),
            ));
        }
        let mut battle = Battle::with_civilians(units, people);
        for (id, beat) in beats {
            let _ = battle.set_beat(id, beat);
        }
        grid.soften(|p| self.upholstered(rooms, p));
        dispatch(self, grid.build(), battle, heat, seed, task, team)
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
