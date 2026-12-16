//! Scenery selection for each cell. Its mesh is authored in Sculta at the tile's pivot.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;
use sim::grid::{EmbeddedSystem, GridPos, TileGrid};
use sim::prototype_map::{
    DECK_X, DECK_Y, PROTOTYPE_SIZE, STAIRS_AT, STATION_DOORS, STATION_X, STATION_Y, WATER_MONOPOLY,
};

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
    PavingMedallion,
    PavingPlanter,
    PavingExit,
    Deck,
    DeckStripe,
    DeckEdge,
    DeckPier,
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
    pub(crate) const ALL: [Self; 28] = [
        Self::Paving,
        Self::PavingMedallion,
        Self::PavingPlanter,
        Self::PavingExit,
        Self::Deck,
        Self::DeckStripe,
        Self::DeckEdge,
        Self::DeckPier,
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

    pub(crate) fn for_cell(look: Look, pos: GridPos, blueprint: &TileGrid) -> Option<Self> {
        let Look::Part(shape, shade) = look else {
            return None;
        };
        let original = blueprint.get(pos);
        let is_prototype = blueprint.dims() == PROTOTYPE_SIZE;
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
            Shade::Floor if pos.z == 0 && blueprint.exits().contains(&pos) => Self::PavingExit,
            Shade::Floor
                if is_prototype
                    && pos.z == 1
                    && DECK_X.contains(&pos.x)
                    && DECK_Y.contains(&pos.y)
                    && (pos.x, pos.y) != (STAIRS_AT.x, STAIRS_AT.y)
                    && Self::deck_edge_yaw(pos).is_some()
                    && original.is_some_and(|part| part.owner == Some(WATER_MONOPOLY)) =>
            {
                if (pos.y == DECK_Y.start || pos.y == DECK_Y.end - 1)
                    && matches!(pos.x - DECK_X.start, 1 | 4 | 7)
                {
                    Self::DeckPier
                } else {
                    Self::DeckEdge
                }
            }
            Shade::Floor if pos.z != 0 => {
                if (u32::from(pos.x) + u32::from(pos.z)).is_multiple_of(4) {
                    Self::DeckStripe
                } else {
                    Self::Deck
                }
            }
            Shade::Floor if is_prototype && Self::planter_yaw(pos).is_some() => Self::PavingPlanter,
            Shade::Floor
                if is_prototype
                    && matches!((pos.x, pos.y), (9, 12) | (15, 14) | (10, 18) | (17, 10)) =>
            {
                Self::PavingMedallion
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

    fn deck_edge_yaw(pos: GridPos) -> Option<f32> {
        match (pos.x, pos.y) {
            (_, y) if y == DECK_Y.start => Some(PI),
            (_, y) if y == DECK_Y.end - 1 => Some(0.),
            (x, _) if x == DECK_X.start => Some(-FRAC_PI_2),
            (x, _) if x == DECK_X.end - 1 => Some(FRAC_PI_2),
            _ => None,
        }
    }

    fn planter_yaw(pos: GridPos) -> Option<f32> {
        let (width, depth, _) = PROTOTYPE_SIZE;
        match (pos.x, pos.y) {
            (0, 4 | 9 | 14 | 19) => Some(0.),
            (x, 6 | 10 | 17) if x == width - 1 => Some(PI),
            (5 | 10 | 17, 0) => Some(-FRAC_PI_2),
            (6 | 14 | 20, y) if y == depth - 1 => Some(FRAC_PI_2),
            _ => None,
        }
    }

    pub(crate) fn rotation_at(self, pos: GridPos, (width, depth, _): (u16, u16, u8)) -> Quat {
        let yaw = match self {
            Self::PavingPlanter => Self::planter_yaw(pos),
            Self::DeckEdge | Self::DeckPier => Self::deck_edge_yaw(pos),
            Self::PavingExit if pos.y == 0 => Some(0.),
            Self::PavingExit if pos.y == depth - 1 => Some(PI),
            Self::PavingExit if pos.x == 0 => Some(FRAC_PI_2),
            Self::PavingExit if pos.x == width - 1 => Some(-FRAC_PI_2),
            _ => None,
        };
        yaw.map_or(Quat::IDENTITY, Quat::from_rotation_y)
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
            Self::PavingMedallion => "paving-medallion",
            Self::PavingPlanter => "paving-planter",
            Self::PavingExit => "paving-exit",
            Self::Deck => "deck",
            Self::DeckStripe => "deck-stripe",
            Self::DeckEdge => "deck-edge",
            Self::DeckPier => "deck-pier",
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
