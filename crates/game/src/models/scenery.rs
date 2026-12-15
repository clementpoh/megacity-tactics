//! Scenery selection for each cell. Its mesh is authored in Sculta at the tile's pivot.

use bevy::prelude::*;
use sim::grid::{EmbeddedSystem, GridPos, MapPart};
use sim::prototype_map::{STATION_DOORS, STATION_X, STATION_Y, WATER_MONOPOLY};

use crate::{Look, Shade, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Utility {
    Water,
    Power,
    Gas,
}

impl From<EmbeddedSystem> for Utility {
    fn from(system: EmbeddedSystem) -> Self {
        match system {
            EmbeddedSystem::WaterMain => Self::Water,
            EmbeddedSystem::PowerConduit => Self::Power,
            EmbeddedSystem::GasLine => Self::Gas,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scenery {
    Paving,
    Deck,
    DeckStripe,
    Boards,
    Stairs,
    Wall,
    WoodWall,
    GlassWall,
    GlassProp,
    Crate,
    Stall,
    StallTeal,
    StationWall,
    StationSign,
    StationPlanter,
    Pump,
    Rubble,
    Utility(Utility),
    BrokenUtility(Utility),
}

impl Scenery {
    pub(crate) const ALL: [Self; 23] = [
        Self::Paving,
        Self::Deck,
        Self::DeckStripe,
        Self::Boards,
        Self::Stairs,
        Self::Wall,
        Self::WoodWall,
        Self::GlassWall,
        Self::GlassProp,
        Self::Crate,
        Self::Stall,
        Self::StallTeal,
        Self::StationWall,
        Self::StationSign,
        Self::StationPlanter,
        Self::Pump,
        Self::Rubble,
        Self::Utility(Utility::Water),
        Self::Utility(Utility::Power),
        Self::Utility(Utility::Gas),
        Self::BrokenUtility(Utility::Water),
        Self::BrokenUtility(Utility::Power),
        Self::BrokenUtility(Utility::Gas),
    ];

    pub(crate) fn for_cell(look: Look, pos: GridPos, original: Option<&MapPart>) -> Option<Self> {
        let Look::Part(shape, shade) = look else {
            return None;
        };
        Some(match shade {
            Shade::WaterMain => Self::Utility(Utility::Water),
            Shade::PowerConduit => Self::Utility(Utility::Power),
            Shade::GasLine => Self::Utility(Utility::Gas),
            Shade::Rubble => original
                .and_then(|part| part.embedded)
                .map_or(Self::Rubble, |embedded| {
                    Self::BrokenUtility(embedded.system.into())
                }),
            Shade::Stairs => Self::Stairs,
            Shade::WoodFloor => Self::Boards,
            Shade::Floor if pos.z != 0 => {
                if (u32::from(pos.x) + u32::from(pos.z)).is_multiple_of(4) {
                    Self::DeckStripe
                } else {
                    Self::Deck
                }
            }
            Shade::Floor => Self::Paving,
            Shade::Wood if shape == Shape::Low => {
                if (u32::from(pos.x) + u32::from(pos.y)).is_multiple_of(2) {
                    Self::Stall
                } else {
                    Self::StallTeal
                }
            }
            Shade::Wood => Self::WoodWall,
            Shade::Glass if shape == Shape::Low => Self::GlassProp,
            Shade::Glass => Self::GlassWall,
            Shade::Wall if shape == Shape::Low => Self::Crate,
            Shade::Wall
                if pos.z == 0
                    && STATION_X.contains(&pos.x)
                    && STATION_Y.contains(&pos.y)
                    && original.is_some_and(|part| part.owner == Some(WATER_MONOPOLY)) =>
            {
                Self::station_wall(pos)
            }
            Shade::Wall => Self::Wall,
        })
    }

    fn station_wall(pos: GridPos) -> Self {
        let (entrance_x, entrance_y) = STATION_DOORS[0];
        match (pos.x, pos.y) {
            (x, y) if y == entrance_y && x == entrance_x + 1 => Self::StationSign,
            (x, y) if y == entrance_y && (x + 1 == entrance_x || x == entrance_x + 3) => {
                Self::StationPlanter
            }
            (x, y) if (u32::from(x) + u32::from(y)).is_multiple_of(4) => Self::Pump,
            _ => Self::StationWall,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Paving => "paving",
            Self::Deck => "deck",
            Self::DeckStripe => "deck-stripe",
            Self::Boards => "wood-floor",
            Self::Stairs => "stairs",
            Self::Wall => "wall",
            Self::WoodWall => "wood-wall",
            Self::GlassWall => "glass-wall",
            Self::GlassProp => "glass-prop",
            Self::Crate => "crate",
            Self::Stall => "stall",
            Self::StallTeal => "stall-teal",
            Self::StationWall => "station-wall",
            Self::StationSign => "station-sign",
            Self::StationPlanter => "station-planter",
            Self::Pump => "pump",
            Self::Rubble => "rubble",
            Self::Utility(Utility::Water) => "water-main",
            Self::Utility(Utility::Power) => "power-conduit",
            Self::Utility(Utility::Gas) => "gas-line",
            Self::BrokenUtility(Utility::Water) => "broken-water-main",
            Self::BrokenUtility(Utility::Power) => "broken-power-conduit",
            Self::BrokenUtility(Utility::Gas) => "broken-gas-line",
        }
    }

    pub(crate) fn load(self, server: &AssetServer) -> Handle<WorldAsset> {
        super::scene(server, self.name())
    }
}
