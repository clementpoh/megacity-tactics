//! The prototype mission map (AGENTS.md, "Current milestone"). Grey-box layout, built to
//! put every prototype system in reach of one short mission, so a playtest can judge
//! whether the political consequences are fun. Ground level, x east and y south:
//!
//! ```text
//!    0         1         2
//!    012345678901234567890123
//!  0 ............X...........   X exits (street ends, ADR 0008 amended)
//!  1 .....c..................
//!  2 ..SS..........dddddddd..   S squad start
//!  3 ..SS..........ddddddfd..   d level 1 overhead: the office deck, and the
//!  4 ..............dddddddd..     pump station's roof
//!  5 ..............dddddddd..   f Watershed staff on the deck (level 1)
//!  6 ..............dddddddf..   c public civilians
//!  7 ..............dddddddd..
//!  8 ..............^ddddddd..   ^ stairs up to the deck
//!  9 ...........~............   ~ standing water; a Silt starts beside the main
//! 10 ...........E~...........
//! 11 .......###GWP###........   utility spine: G gas, W water main, P power conduit
//! 12 X......................X
//! 13 ...........c.........c..
//! 14 .#G##...................   kitchen wall with the market's gas line
//! 15 .wwgwwww................   w wooden market floor, s wooden stalls, g gas tank
//! 16 .wswwsww.t.......#d####.   t water tank; # pump station walls (Watershed), with
//! 17 .wwcwwww.........#dddd#.     doors at (18,16) and (22,19), under a roof
//! 18 .wwwwwcw.........#ddEd#.
//! 19 .wswwsww.........#dEddd.   E enemies inside the derelict pump station
//! 20 .wwwcwww.........#ddEd#.
//! 21 .wwwwwww.........#dddd#.
//! 22 .................######.
//! 23 ............X...........
//! ```
//!
//! The utility spine is where the systems meet: a burst water main floods both sides of
//! it, cutting the conduit next to it electrifies that water, and cutting the gas line
//! next to the flood turns it to steam, which blocks sight (and so witnessing). The
//! market's gas line sets fire to wooden floors that spread it. Enemies start out of
//! every civilian's sight, so who witnesses them depends on where the squad fights.
//! The solid utility spine hides the Silt from the street south of it until a breach.
//! System walls are weaker than plain walls so that two hits break one.
//! The market's gas tank stands beside the kitchen wall, so its blast reaches the gas line,
//! and a Watershed water tank in the street can douse the market's east end (ADR 0026).

use crate::battle::{Battle, Side, Unit};
use crate::civilians::{Affiliation, Civilian, CivilianId, Nature};
use crate::fog::Facing;
use crate::grid::{
    Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, TileGrid,
    TileGridBuilder,
};
use crate::replay::SimState;
use crate::turn::UnitId;

/// Placeholder faction ids until the roster lives in data files.
/// The faction whose district this is. It owns the streets, walls and market.
pub const DISTRICT_OWNER: FactionId = FactionId(1);
/// The Watershed Conservancy: water mains, the pump station and the office deck staff.
pub const WATER_MONOPOLY: FactionId = FactionId(2);
/// The Wellspring Authority: power conduits and, in the prototype, gas lines too.
pub const POWER_UTILITY: FactionId = FactionId(3);
/// House Amarant, the biotech house. Owns a district in the city layer's placeholder
/// roster (`city::prototype_districts`); nothing on the prototype map is theirs.
pub const BIOTECH_HOUSE: FactionId = FactionId(4);

/// The utility spine: a concrete wall along y = 11, x 7..16, carrying three systems.
pub const SPINE_Y: u16 = 11;
pub const SPINE_X: std::ops::Range<u16> = 7..16;
pub const SPINE_GAS_AT: GridPos = GridPos { x: 10, y: 11, z: 0 };
pub const WATER_MAIN_AT: GridPos = GridPos { x: 11, y: 11, z: 0 };
pub const CONDUIT_AT: GridPos = GridPos { x: 12, y: 11, z: 0 };
const SILT_START: GridPos = GridPos { x: 11, y: 10, z: 0 };
const SILT_ID: UnitId = UnitId(13);
const WINDOW_CIVILIAN: CivilianId = CivilianId(5);
/// The market's kitchen wall, along y = 14, x 1..5, with a gas line in it.
pub const KITCHEN_Y: u16 = 14;
pub const KITCHEN_X: std::ops::Range<u16> = 1..5;
pub const MARKET_GAS_AT: GridPos = GridPos { x: 2, y: 14, z: 0 };
/// The wooden market floor: x 1..8, y 15..22.
pub const MARKET_X: std::ops::Range<u16> = 1..8;
pub const MARKET_Y: std::ops::Range<u16> = 15..22;
/// The market's gas tank (ADR 0026), two steps from the kitchen's gas line.
pub const GAS_TANK_AT: GridPos = GridPos { x: 3, y: 15, z: 0 };
/// A Watershed water tank in the street east of the market (ADR 0026).
pub const WATER_TANK_AT: GridPos = GridPos { x: 9, y: 16, z: 0 };
/// Wooden stalls (props) on the market floor.
pub const STALLS: [(u16, u16); 4] = [(2, 16), (5, 16), (2, 19), (5, 19)];
/// The pump station's outer cells, x 17..23, y 16..23; its walls are the border.
pub const STATION_X: std::ops::Range<u16> = 17..23;
pub const STATION_Y: std::ops::Range<u16> = 16..23;
/// Gaps in the station's walls. Its roof (level 1) hides it from the office deck.
pub const STATION_DOORS: [(u16, u16); 2] = [(18, 16), (22, 19)];
/// The office deck on level 1: x 14..22, y 2..9, reached by stairs at (14, 8).
pub const DECK_X: std::ops::Range<u16> = 14..22;
pub const DECK_Y: std::ops::Range<u16> = 2..9;
pub const STAIRS_AT: GridPos = GridPos { x: 14, y: 8, z: 0 };

/// Hit points of a plain part, and of a part carrying a city system.
pub const PART_HP: u16 = 20;
pub const SYSTEM_HP: u16 = 8;
/// Wood burns through: a fire does `FIRE_PART_DAMAGE` a round.
pub const WOOD_HP: u16 = 10;

/// Where civilians leave the map (ADR 0008, amended): the middle of each ground-level
/// edge, standing in for street ends. Placeholders until maps are authored.
pub const EXITS: [GridPos; 4] = [
    GridPos { x: 12, y: 0, z: 0 },
    GridPos { x: 0, y: 12, z: 0 },
    GridPos { x: 23, y: 12, z: 0 },
    GridPos { x: 12, y: 23, z: 0 },
];

/// Prototype map size: width, depth, levels.
pub const PROTOTYPE_SIZE: (u16, u16, u8) = (24, 24, 2);

/// Build the prototype map. Pure: the same call always returns the same map.
pub fn prototype_map() -> TileGrid {
    prototype_map_owned_by(DISTRICT_OWNER)
}

/// The prototype map in a district owned by `owner`: the streets, walls and market that
/// `DISTRICT_OWNER` owns in `prototype_map` belong to `owner` instead. The utilities keep
/// their own owners. The city layer reuses this one map for every district until maps
/// are assembled per district (design, "Maps and destruction").
pub fn prototype_map_owned_by(owner: FactionId) -> TileGrid {
    pump_street(owner, None)
}

/// Pump Street playtest variant. A flooded gap in the utility spine gives
/// the covered target a real sight line past a corner (ADR 0040).
pub fn pump_street_gap(x: u16) -> TileGrid {
    pump_street(DISTRICT_OWNER, Some(x))
}

fn pump_street(owner: FactionId, gap: Option<u16>) -> TileGrid {
    let (w, d, _) = PROTOTYPE_SIZE;
    let mut grid = TileGridBuilder::new(w, d, PROTOTYPE_SIZE.2);
    for y in 0..d {
        for x in 0..w {
            let p = GridPos { x, y, z: 0 };
            let floor = if MARKET_X.contains(&x) && MARKET_Y.contains(&y) {
                MapPart {
                    hp: WOOD_HP,
                    ..part(PartKind::Floor, Material::Wood, Some(owner), 5)
                }
            } else {
                part(PartKind::Floor, Material::Concrete, None, 0)
            };
            grid.place(p, floor);
        }
    }
    for x in SPINE_X {
        let p = GridPos {
            x,
            y: SPINE_Y,
            z: 0,
        };
        if gap == Some(x) {
            grid.water(p);
            continue;
        }
        let system = match p {
            SPINE_GAS_AT => Some((EmbeddedSystem::GasLine, POWER_UTILITY, 120)),
            WATER_MAIN_AT => Some((EmbeddedSystem::WaterMain, WATER_MONOPOLY, 200)),
            CONDUIT_AT => Some((EmbeddedSystem::PowerConduit, POWER_UTILITY, 150)),
            _ => None,
        };
        grid.place(p, wall(Some(owner), 50, system));
    }
    for x in KITCHEN_X {
        let p = GridPos {
            x,
            y: KITCHEN_Y,
            z: 0,
        };
        let system = (p == MARKET_GAS_AT).then_some((EmbeddedSystem::GasLine, POWER_UTILITY, 120));
        grid.place(p, wall(Some(owner), 50, system));
    }
    for (x, y) in STALLS {
        grid.place(
            GridPos { x, y, z: 0 },
            MapPart {
                hp: WOOD_HP,
                ..part(PartKind::Prop, Material::Wood, Some(owner), 40)
            },
        );
    }
    for (at, system, utility, value) in [
        (GAS_TANK_AT, EmbeddedSystem::GasTank, POWER_UTILITY, 120),
        (
            WATER_TANK_AT,
            EmbeddedSystem::WaterTank,
            WATER_MONOPOLY,
            150,
        ),
    ] {
        grid.place(
            at,
            MapPart {
                hp: crate::grid::TANK_HP,
                embedded: Some(Embedded {
                    system,
                    owner: Some(utility),
                    value,
                }),
                ..part(PartKind::Prop, Material::Metal, Some(owner), 30)
            },
        );
    }
    for y in STATION_Y {
        for x in STATION_X {
            let border = x == STATION_X.start
                || x + 1 == STATION_X.end
                || y == STATION_Y.start
                || y + 1 == STATION_Y.end;
            if border && !STATION_DOORS.contains(&(x, y)) {
                grid.place(GridPos { x, y, z: 0 }, wall(Some(WATER_MONOPOLY), 30, None));
            }
            // The roof hides the station from the office deck.
            grid.place(
                GridPos { x, y, z: 1 },
                part(PartKind::Floor, Material::Concrete, Some(WATER_MONOPOLY), 0),
            );
        }
    }
    for y in DECK_Y {
        for x in DECK_X {
            grid.place(
                GridPos { x, y, z: 1 },
                part(PartKind::Floor, Material::Concrete, Some(WATER_MONOPOLY), 0),
            );
        }
    }
    grid.place(
        STAIRS_AT,
        part(PartKind::Stairs, Material::Metal, Some(WATER_MONOPOLY), 20),
    );
    for p in EXITS {
        grid.exit(p);
    }
    for p in [
        SILT_START,
        GridPos { y: 9, ..SILT_START },
        GridPos {
            x: CONDUIT_AT.x,
            ..SILT_START
        },
    ] {
        grid.water(p);
    }
    grid.soften(|_| false);
    grid.build()
}

pub(crate) fn field_agent(id: UnitId, pos: GridPos, initiative: u8, facing: Facing) -> Unit {
    Unit::with_facing(id, Side::Squad, pos, 10, initiative, facing)
        .with_weapon(crate::ranged::CARBINE)
}

/// The original four positions shared by all sites. Campaign dispatch can
/// add a third row behind the entrance without changing anonymous scenarios.
pub(crate) fn squad_units(x: u16, y: u16, facing: [Facing; 4]) -> Vec<Unit> {
    let squad = [(x, y, 9), (x + 1, y, 8), (x, y + 1, 7), (x + 1, y + 1, 6)];

    let mut units = Vec::new();
    for (i, (x, y, init)) in squad.into_iter().enumerate() {
        units.push(field_agent(
            UnitId(1 + i as u16),
            GridPos { x, y, z: 0 },
            init,
            facing[i],
        ));
    }
    units
}

/// A squad of four, three enemies in the pump station and a Silt in standing water.
pub fn prototype_units() -> Vec<Unit> {
    let mut units = squad_units(2, 2, [Facing::East; 4]);
    let enemies = [(20, 18, 8), (19, 19, 5), (20, 20, 4)];
    // Each enemy's starting facing (ADR 0019, proposed): enemies never turn toward a unit they
    // cannot see, so these are fixed. Chosen to face the squad's side of the pump station,
    // on the open floor each enemy can see down; the squad starts out of every enemy's sight.
    let facings = [Facing::NorthWest, Facing::North, Facing::North];
    for (i, (x, y, init)) in enemies.into_iter().enumerate() {
        units.push(Unit::with_facing(
            UnitId(10 + i as u16),
            Side::Enemy,
            GridPos { x, y, z: 0 },
            8,
            init,
            facings[i],
        ));
    }
    units.push(crate::silt::silt(SILT_ID, SILT_START, 3));
    units
}

/// The prototype's civilians: shoppers in the market, passers-by on the streets, and
/// Watershed staff on the office deck, who report to their faction (ADR 0008).
pub fn prototype_civilians() -> Vec<Civilian> {
    // Shoppers at the market stalls (x < 15) keep to their cell as a home (ADR 0014); the
    // passers-by on the street stay still, so they have no home.
    let public = [
        (3, 17, 0, true),
        (6, 18, 0, true),
        (4, 20, 0, true),
        (5, 1, 0, false),
        (11, 13, 0, false),
        (21, 13, 0, false),
    ];
    let staff = [(20, 3, 1), (21, 6, 1)];
    let mut out = Vec::new();
    for (i, (x, y, z, shopper)) in public.into_iter().enumerate() {
        let pos = GridPos { x, y, z };
        let id = CivilianId(1 + i as u16);
        let civilian = if shopper {
            Civilian::with_home(id, pos, Affiliation::Public, pos)
        } else {
            Civilian::new(id, pos, Affiliation::Public)
        };
        out.push(if id == WINDOW_CIVILIAN {
            civilian.with_nature(Nature::Window)
        } else {
            civilian
        });
    }
    for (i, (x, y, z)) in staff.into_iter().enumerate() {
        out.push(Civilian::new(
            CivilianId(20 + i as u16),
            GridPos { x, y, z },
            Affiliation::Faction(WATER_MONOPOLY),
        ));
    }
    out
}

/// The prototype mission's starting state: the map, a fixed seed and the battle, in a
/// district with no heat.
pub fn prototype_state() -> SimState {
    prototype_state_with_heat(0)
}

/// The prototype mission in a district that already has `district_heat` (ADR 0012).
pub fn prototype_state_with_heat(district_heat: u32) -> SimState {
    prototype_mission(DISTRICT_OWNER, district_heat, 1)
}

/// The prototype mission as the city layer launches it (ADR 0015): in a district owned by
/// `owner`, with that district's heat, and a seed drawn from the campaign.
pub fn prototype_mission(owner: FactionId, district_heat: u32, seed: u64) -> SimState {
    SimState::mission(
        prototype_map_owned_by(owner),
        seed,
        prototype_battle(),
        district_heat,
    )
}

/// The prototype's enemy beats (ADR 0014): each enemy walks a short beat inside the derelict
/// pump station until it sees a squad unit. A beat starts on the enemy's own cell.
pub fn prototype_beats() -> Vec<(UnitId, Vec<GridPos>)> {
    vec![
        (
            UnitId(10),
            vec![
                GridPos { x: 20, y: 18, z: 0 },
                GridPos { x: 21, y: 18, z: 0 },
                GridPos { x: 21, y: 19, z: 0 },
                GridPos { x: 20, y: 19, z: 0 },
            ],
        ),
        (
            UnitId(11),
            vec![
                GridPos { x: 19, y: 19, z: 0 },
                GridPos { x: 19, y: 20, z: 0 },
            ],
        ),
        (
            UnitId(12),
            vec![
                GridPos { x: 20, y: 20, z: 0 },
                GridPos { x: 21, y: 20, z: 0 },
                GridPos { x: 21, y: 21, z: 0 },
            ],
        ),
    ]
}

/// The prototype battle: units, civilians, and each enemy's beat.
pub fn prototype_battle() -> Battle {
    let mut battle = Battle::with_civilians(prototype_units(), prototype_civilians());
    for (id, beat) in prototype_beats() {
        // The prototype's beats are fixed data, checked by a test: a refusal here is a bug in
        // the map, so the battle keeps no patrol for it rather than panicking in the game.
        let _ = battle.set_beat(id, beat);
    }
    battle
}

pub(crate) fn part(
    kind: PartKind,
    material: Material,
    owner: Option<FactionId>,
    value: u32,
) -> MapPart {
    MapPart {
        kind,
        material,
        owner,
        value,
        hp: PART_HP,
        embedded: None,
    }
}

/// A concrete wall, optionally carrying a city system with its own owner and value.
pub(crate) fn wall(
    owner: Option<FactionId>,
    value: u32,
    system: Option<(EmbeddedSystem, FactionId, u32)>,
) -> MapPart {
    let mut w = part(PartKind::Wall, Material::Concrete, owner, value);
    if let Some((system, owner, value)) = system {
        w.hp = SYSTEM_HP;
        w.embedded = Some(Embedded {
            system,
            owner: Some(owner),
            value,
        });
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fog::sees;
    use crate::path::{find_path, is_standable};

    #[test]
    fn the_battle_is_a_squad_of_four_against_placeholder_enemies() {
        let units = prototype_units();
        let squad = units.iter().filter(|u| u.side() == Side::Squad).count();
        let enemies = units.iter().filter(|u| u.side() == Side::Enemy).count();
        assert_eq!(squad, 4);
        assert!(enemies >= 1);
    }

    #[test]
    fn every_unit_and_civilian_starts_on_its_own_standable_cell() {
        let g = prototype_map();
        let mut cells = std::collections::BTreeSet::new();
        for u in prototype_units() {
            assert!(is_standable(&g, u.pos()), "unit {:?}", u.id());
            assert!(cells.insert(u.pos()), "two share {:?}", u.pos());
        }
        for c in prototype_civilians() {
            assert!(is_standable(&g, c.pos()), "civilian {:?}", c.id());
            assert!(cells.insert(c.pos()), "two share {:?}", c.pos());
        }
    }

    #[test]
    fn the_battle_keeps_every_civilian() {
        let s = prototype_state();
        let crowd = s.battle().map(|b| b.crowd().present().len());
        assert_eq!(crowd, Some(prototype_civilians().len()));
    }

    #[test]
    fn ids_are_unique() {
        let units = prototype_units();
        let ids: std::collections::BTreeSet<_> = units.iter().map(|u| u.id()).collect();
        assert_eq!(ids.len(), units.len());
        let civs = prototype_civilians();
        let ids: std::collections::BTreeSet<_> = civs.iter().map(|c| c.id()).collect();
        assert_eq!(ids.len(), civs.len());
    }

    #[test]
    fn has_the_prototype_dimensions() {
        assert_eq!(prototype_map().dims(), PROTOTYPE_SIZE);
    }

    /// The map has one of each city system the surfaces rules know, plus a second gas
    /// line for the market, each owned by its utility.
    #[test]
    fn the_map_carries_every_city_system() {
        let g = prototype_map();
        let systems: Vec<(GridPos, EmbeddedSystem, Option<FactionId>)> = g
            .iter()
            .filter_map(|(p, part)| part?.embedded.map(|e| (p, e.system, e.owner)))
            .collect();
        assert_eq!(
            systems,
            vec![
                (SPINE_GAS_AT, EmbeddedSystem::GasLine, Some(POWER_UTILITY)),
                (
                    WATER_MAIN_AT,
                    EmbeddedSystem::WaterMain,
                    Some(WATER_MONOPOLY)
                ),
                (
                    CONDUIT_AT,
                    EmbeddedSystem::PowerConduit,
                    Some(POWER_UTILITY)
                ),
                (MARKET_GAS_AT, EmbeddedSystem::GasLine, Some(POWER_UTILITY)),
                (GAS_TANK_AT, EmbeddedSystem::GasTank, Some(POWER_UTILITY)),
                (
                    WATER_TANK_AT,
                    EmbeddedSystem::WaterTank,
                    Some(WATER_MONOPOLY)
                ),
            ]
        );
    }

    /// The market's gas tank takes the kitchen's gas line with it (ADR 0026).
    #[test]
    fn the_market_gas_tank_chains_into_the_kitchen_gas_line() {
        let mut g = prototype_map();
        let chain = g.damage_chain(GAS_TANK_AT, crate::grid::TANK_HP);
        let released: Vec<GridPos> = chain
            .outcomes
            .iter()
            .filter(|(_, o)| {
                matches!(
                    o,
                    crate::grid::DamageOutcome::Destroyed {
                        released: Some(_),
                        ..
                    }
                )
            })
            .map(|(p, _)| *p)
            .collect();
        assert_eq!(released, vec![GAS_TANK_AT, MARKET_GAS_AT]);
    }

    #[test]
    fn the_market_is_wood_and_burns() {
        let g = prototype_map();
        for y in MARKET_Y {
            for x in MARKET_X {
                if (GridPos { x, y, z: 0 }) == GAS_TANK_AT {
                    continue;
                }
                let part = g.get(GridPos { x, y, z: 0 });
                assert_eq!(part.map(|p| p.material), Some(Material::Wood), "({x},{y})");
            }
        }
        // The market gas line touches the wooden floor, so its fire can spread.
        let below = GridPos {
            y: MARKET_GAS_AT.y + 1,
            ..MARKET_GAS_AT
        };
        assert!(g.get(below).is_some_and(|p| p.material.flammable()));
    }

    #[test]
    fn the_map_lists_its_exits_on_standable_ground() {
        let g = prototype_map();
        assert_eq!(g.exits(), &{
            let mut e = EXITS;
            e.sort();
            e
        });
        for p in EXITS {
            assert!(is_standable(&g, p), "{p:?}");
        }
    }

    #[test]
    fn every_civilian_can_reach_an_exit() {
        let g = prototype_map();
        for c in prototype_civilians() {
            let out = EXITS
                .iter()
                .any(|e| find_path(&g, c.pos(), *e, |_| false).is_some());
            assert!(out, "civilian {:?} is walled in", c.id());
        }
    }

    #[test]
    fn the_deck_is_reached_by_its_stairs() {
        let g = prototype_map();
        let deck = GridPos { x: 18, y: 5, z: 1 };
        let path = find_path(&g, GridPos { x: 2, y: 2, z: 0 }, deck, |_| false);
        assert!(path.is_some_and(|p| p.steps.contains(&STAIRS_AT)));
    }

    #[test]
    fn every_pump_station_enemy_can_walk_to_the_squad() {
        let g = prototype_map();
        for u in prototype_units()
            .iter()
            .filter(|u| u.side() == Side::Enemy && u.kind() == crate::battle::UnitKind::Standard)
        {
            let path = find_path(&g, u.pos(), GridPos { x: 2, y: 2, z: 0 }, |_| false);
            assert!(path.is_some(), "enemy {:?} is walled in", u.id());
        }
    }

    /// Witnessing must depend on what the squad does: nobody sees an enemy at the start.
    #[test]
    fn no_civilian_starts_in_sight_of_an_enemy() {
        let g = prototype_map();
        for c in prototype_civilians() {
            for u in prototype_units().iter().filter(|u| u.side() == Side::Enemy) {
                assert!(
                    !sees(&g, c.pos(), u.pos()),
                    "civilian {:?} sees enemy {:?}",
                    c.id(),
                    u.id()
                );
            }
        }
    }

    #[test]
    fn opening_the_spine_can_reveal_the_window_and_power_can_clear_the_silt() {
        use crate::battle::{Command, UnitKind};
        use crate::civilians::Awareness;
        use crate::replay::{Command as ReplayCommand, apply};

        let scout = UnitId(1);
        let g = prototype_map();
        assert!(crate::silt::is_water(&g, SILT_START));
        let mut state = SimState::mission(
            g,
            1,
            Battle::with_civilians(
                vec![
                    Unit::new(
                        scout,
                        Side::Squad,
                        GridPos {
                            y: 12,
                            ..WATER_MAIN_AT
                        },
                        10,
                        9,
                    ),
                    crate::silt::silt(SILT_ID, SILT_START, 3),
                ],
                prototype_civilians(),
            ),
            0,
        );
        let awareness = |s: &SimState| {
            s.battle()?
                .crowd()
                .get(WINDOW_CIVILIAN)
                .map(Civilian::awareness)
        };
        let attack = ReplayCommand::Battle(Command::AttackPart {
            unit: scout,
            at: WATER_MAIN_AT,
        });
        assert_eq!(apply(&mut state, &attack), Ok(()));
        assert_eq!(awareness(&state), Some(Awareness::Unaware));
        assert_eq!(apply(&mut state, &attack), Ok(()));
        assert_eq!(awareness(&state), Some(Awareness::Witness));
        for _ in 0..2 {
            assert_eq!(
                apply(&mut state, &ReplayCommand::Battle(Command::EndTurn)),
                Ok(())
            );
        }
        let turned_id = UnitId(crate::windows::WINDOW_UNIT_BASE + WINDOW_CIVILIAN.0);
        assert_eq!(awareness(&state), None);
        assert_eq!(
            state
                .battle()
                .and_then(|b| b.unit(turned_id))
                .map(Unit::kind),
            Some(UnitKind::Window)
        );

        let move_to_conduit = ReplayCommand::Battle(Command::Move {
            unit: scout,
            to: GridPos {
                y: 12,
                ..CONDUIT_AT
            },
        });
        let cut = ReplayCommand::Battle(Command::AttackPart {
            unit: scout,
            at: CONDUIT_AT,
        });
        assert_eq!(apply(&mut state, &move_to_conduit), Ok(()));
        assert_eq!(apply(&mut state, &cut), Ok(()));
        for _ in 0..3 {
            assert_eq!(
                apply(&mut state, &ReplayCommand::Battle(Command::EndTurn)),
                Ok(())
            );
        }
        assert_eq!(apply(&mut state, &cut), Ok(()));
        assert!(crate::silt::is_live(state.grid(), SILT_START));
        assert!(state.battle().is_some_and(|b| b.unit(SILT_ID).is_none()));
    }

    /// The spine's combination: a burst main floods the cells beside the conduit and
    /// the gas line, so the next cut electrifies or steams that water.
    #[test]
    fn the_water_main_floods_next_to_the_conduit_and_the_gas_line() {
        let mut g = prototype_map();
        let _ = g.damage(WATER_MAIN_AT, SYSTEM_HP);
        for system in [CONDUIT_AT, SPINE_GAS_AT] {
            for dy in [-1i32, 1] {
                let q = GridPos {
                    y: u16::try_from(i32::from(system.y) + dy).unwrap_or(0),
                    ..system
                };
                assert_eq!(
                    g.surface(q),
                    Some(crate::grid::Surface::Water),
                    "{q:?} beside {system:?}"
                );
            }
        }
    }
}
