//! Small maps, units and orders shared by the scenario tests. Each test program compiles its
//! own copy and uses only some of it.
#![allow(dead_code, clippy::unwrap_used)]

use sim::battle::{Battle, Command, Side, Unit};
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::events::{Event, apply_with_events_decided};
use sim::grid::{
    Embedded, EmbeddedSystem, FactionId, GridPos, MapPart, Material, PartKind, TANK_HP, TileGrid,
    TileGridBuilder,
};
use sim::replay::{self, SimState, StepError};
use sim::turn::UnitId;

/// A cell on the ground floor.
pub const fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// A plain concrete part that nobody owns.
fn concrete(kind: PartKind, hp: u16, value: u32) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value,
        hp,
        embedded: None,
    }
}

/// Floor that any hit breaks.
pub fn floor() -> MapPart {
    concrete(PartKind::Floor, 1, 0)
}

/// Floor that stands up to fire and blasts.
pub fn thick_floor() -> MapPart {
    concrete(PartKind::Floor, 20, 0)
}

pub fn wall() -> MapPart {
    concrete(PartKind::Wall, 5, 1)
}

/// A part worth something to somebody.
pub fn part(kind: PartKind) -> MapPart {
    concrete(kind, 5, 10)
}

/// Fill `levels` levels with `base`, then place `parts` over it.
pub fn filled(
    w: u16,
    d: u16,
    levels: u8,
    base: &MapPart,
    parts: impl IntoIterator<Item = (GridPos, MapPart)>,
) -> TileGridBuilder {
    let mut b = TileGridBuilder::new(w, d, levels);
    for z in 0..levels {
        for y in 0..d {
            for x in 0..w {
                b.place(GridPos { x, y, z }, base.clone());
            }
        }
    }
    for (p, part) in parts {
        b.place(p, part);
    }
    b
}

/// A single level of bare floor.
pub fn open(w: u16, d: u16) -> TileGrid {
    filled(w, d, 1, &floor(), []).build()
}

/// The ground floor of a two-level map, with nothing above it and walls at `walls`.
pub fn room(w: u16, d: u16, walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, 2);
    for y in 0..d {
        for x in 0..w {
            let kind = if walls.contains(&at(x, y)) {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            b.place(at(x, y), part(kind));
        }
    }
    b.build()
}

pub fn unit(id: u16, side: Side, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(UnitId(id), side, pos, 10, initiative)
}

pub fn citizen(id: u16, pos: GridPos) -> Civilian {
    Civilian::new(CivilianId(id), pos, Affiliation::Public)
}

/// The unit with this id in a running mission.
pub fn unit_in(s: &SimState, id: UnitId) -> &Unit {
    s.battle().unwrap().unit(id).unwrap()
}

/// Give an order whose attack, if it has one, hits.
pub fn give(s: &mut SimState, command: Command) -> Result<Vec<Event>, StepError> {
    apply_with_events_decided(s, &replay::Command::Battle(command), true)
}

/// Give an order that has to be accepted.
pub fn send(s: &mut SimState, c: Command) {
    let result = replay::apply(s, &replay::Command::Battle(c));
    assert!(result.is_ok(), "{c:?} failed with {result:?}");
}

/// Everyone still to act passes, and nothing gets broken.
pub fn finish_round(b: &mut Battle, grid: &mut TileGrid) {
    let round = b.round_number();
    while b.round_number() == round {
        assert_eq!(b.apply(grid, Command::EndTurn), Ok(vec![]));
    }
}

/// Whoever owns the walls and tanks below.
pub const STALL_OWNER: FactionId = FactionId(1);
/// Whoever owns the systems inside them.
pub const UTILITY: FactionId = FactionId(3);

/// A wall with an optional city system inside.
pub fn service_wall(hp: u16, system: Option<EmbeddedSystem>) -> MapPart {
    MapPart {
        owner: Some(STALL_OWNER),
        embedded: system.map(|system| Embedded {
            system,
            owner: Some(UTILITY),
            value: 50,
        }),
        ..concrete(PartKind::Wall, hp, 20)
    }
}

pub fn tank(system: EmbeddedSystem) -> MapPart {
    MapPart {
        material: Material::Metal,
        owner: Some(STALL_OWNER),
        embedded: Some(Embedded {
            system,
            owner: Some(UTILITY),
            value: 100,
        }),
        ..concrete(PartKind::Prop, TANK_HP, 30)
    }
}

/// Thick floor on `levels` levels, with `parts` placed over it.
pub fn map(w: u16, d: u16, levels: u8, parts: &[(GridPos, MapPart)]) -> TileGrid {
    filled(w, d, levels, &thick_floor(), parts.iter().cloned()).build()
}
