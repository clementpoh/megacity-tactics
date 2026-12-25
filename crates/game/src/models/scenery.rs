//! Scenery selection for each cell. Its mesh is authored in Sculta at the tile's pivot.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;
use sim::grid::{EmbeddedSystem, GridPos, TileGrid};
use sim::prototype_map::{
    DECK_X, DECK_Y, KITCHEN_X, KITCHEN_Y, MARKET_GAS_AT, PROTOTYPE_SIZE, STAIRS_AT, STATION_DOORS,
    STATION_X, STATION_Y, WATER_MONOPOLY,
};

use crate::{Look, Shade, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Utility {
    Water,
    Power,
    Gas,
    Oil,
    Foam,
}

impl From<EmbeddedSystem> for Utility {
    fn from(system: EmbeddedSystem) -> Self {
        match system {
            EmbeddedSystem::WaterMain | EmbeddedSystem::WaterTank => Self::Water,
            EmbeddedSystem::PowerConduit => Self::Power,
            EmbeddedSystem::GasLine | EmbeddedSystem::GasTank => Self::Gas,
            EmbeddedSystem::OilLine | EmbeddedSystem::OilBarrel => Self::Oil,
            EmbeddedSystem::Sprinkler => Self::Foam,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scenery {
    Paving,
    PavingFlower,
    PavingPetal,
    PavingArc,
    PavingStripe,
    PavingJunction,
    PavingDrain,
    PavingBorder,
    PavingBench,
    PavingInlay,
    PavingPoster,
    PavingBins,
    PavingLitter,
    MarketLitter,
    ShopTea,
    ShopBakery,
    ShopFlorist,
    StationFloor,
    PavingMedallion,
    PavingPlanter,
    PavingExit,
    Deck,
    DeckStripe,
    DeckEdge,
    DeckPier,
    Boards,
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
    pub(crate) const ALL: [Self; 48] = [
        Self::Paving,
        Self::PavingFlower,
        Self::PavingPetal,
        Self::PavingArc,
        Self::PavingStripe,
        Self::PavingJunction,
        Self::PavingDrain,
        Self::PavingBorder,
        Self::PavingBench,
        Self::PavingInlay,
        Self::PavingPoster,
        Self::PavingBins,
        Self::PavingLitter,
        Self::MarketLitter,
        Self::ShopTea,
        Self::ShopBakery,
        Self::ShopFlorist,
        Self::StationFloor,
        Self::PavingMedallion,
        Self::PavingPlanter,
        Self::PavingExit,
        Self::Deck,
        Self::DeckStripe,
        Self::DeckEdge,
        Self::DeckPier,
        Self::Boards,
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
        Self::Utility(Utility::Oil),
        Self::Utility(Utility::Foam),
        Self::BrokenUtility(Utility::Water),
        Self::BrokenUtility(Utility::Power),
        Self::BrokenUtility(Utility::Gas),
        Self::BrokenUtility(Utility::Oil),
        Self::BrokenUtility(Utility::Foam),
    ];

    pub(crate) fn for_cell(look: Look, pos: GridPos, blueprint: &TileGrid) -> Option<Self> {
        let Look::Part(shape, shade) = look else {
            return None;
        };
        let original = blueprint.get(pos);
        let is_prototype = blueprint.dims() == PROTOTYPE_SIZE
            && blueprint
                .get(STAIRS_AT)
                .is_some_and(|cell| cell.kind == sim::grid::PartKind::Stairs);
        Some(match shade {
            Shade::WaterMain => Self::Utility(Utility::Water),
            Shade::PowerConduit => Self::Utility(Utility::Power),
            Shade::GasLine => Self::Utility(Utility::Gas),
            Shade::OilLine => Self::Utility(Utility::Oil),
            Shade::Sprinkler => Self::Utility(Utility::Foam),
            Shade::Rubble => original
                .and_then(|part| part.embedded)
                .map_or(Self::Rubble, |embedded| {
                    Self::BrokenUtility(embedded.system.into())
                }),
            Shade::Stairs => return None, // Procedural flight at the actual storey height.
            Shade::WoodFloor
                if is_prototype
                    && pos.z == 0
                    && matches!(
                        (pos.x, pos.y),
                        (1, 16) | (3, 15) | (5, 17) | (3, 19) | (6, 20)
                    ) =>
            {
                Self::MarketLitter
            }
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
            Shade::Floor if is_prototype => Self::street(pos),
            Shade::Floor if blueprint.dims() == PROTOTYPE_SIZE => {
                if Self::border(pos).is_some() || (pos.x <= 4 && pos.y <= 4) {
                    Self::street(pos)
                } else if pos.x == 12 && pos.y == 12 {
                    Self::PavingJunction
                } else if pos.x == 12 || pos.y == 12 {
                    Self::PavingStripe
                } else if pos.x == 4 && pos.y.is_multiple_of(3) {
                    Self::PavingMedallion
                } else if pos.y == 5 || pos.y == 19 {
                    Self::PavingInlay
                } else if pos.y == 3 {
                    Self::PavingDrain
                } else {
                    Self::Paving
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
                if is_prototype
                    && pos.z == 0
                    && STATION_X.contains(&pos.x)
                    && STATION_Y.contains(&pos.y)
                    && original.is_some_and(|part| part.owner == Some(WATER_MONOPOLY)) =>
            {
                Self::station_wall(pos)
            }
            Shade::Wall
                if is_prototype
                    && pos.z == 0
                    && pos.y == KITCHEN_Y
                    && KITCHEN_X.contains(&pos.x)
                    && pos != MARKET_GAS_AT =>
            {
                match pos.x {
                    x if x == KITCHEN_X.start => Self::ShopTea,
                    x if x == KITCHEN_X.end - 1 => Self::ShopFlorist,
                    _ => Self::ShopBakery,
                }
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

    // Dress the original floor cell so that the whole module follows fog and destruction.
    fn street(pos: GridPos) -> Self {
        if STATION_X.contains(&pos.x) && STATION_Y.contains(&pos.y) {
            return Self::StationFloor;
        }
        if let Some((_, along)) = Self::border(pos) {
            return match along {
                1 | 5 | 10 | 15 | 19 | 22 => Self::PavingPlanter,
                3 | 7 | 8 | 14 | 17 | 21 => Self::PavingBench,
                4 | 16 => Self::PavingPoster,
                2 | 9 | 18 => Self::PavingBins,
                _ => Self::PavingBorder,
            };
        }
        match (pos.x, pos.y) {
            (1, 4)
            | (4, 1)
            | (9, 1)
            | (1, 9)
            | (10, 13)
            | (8, 17)
            | (19, 15)
            | (21, 14)
            | (5, 22)
            | (22, 9)
            | (13, 22) => Self::PavingLitter,
            (8 | 11, 2 | 4) | (5 | 7, 7) | (5, 10) | (8 | 14, 13) | (15, 18) | (9 | 15, 21) => {
                Self::PavingInlay
            }
            (3, 3) => Self::PavingFlower,
            (3, 2 | 4) | (2 | 4, 3) => Self::PavingPetal,
            (2 | 4, 2 | 4) => Self::PavingArc,
            (12, 12) => Self::PavingJunction,
            (12, 3) | (18, 12) | (9, 12) | (15, 14) | (10, 18) | (17, 10) => Self::PavingMedallion,
            (12, _) | (_, 12) | (5..=11, 3) | (18, 13..=15) => Self::PavingStripe,
            (6, 1..=11) | (16, 11..=22) | (7..=15, 10) => Self::PavingDrain,
            _ => Self::Paving,
        }
    }

    // Outdoor furniture is authored beyond the west edge. Return yaw and distance along the kerb.
    fn border(pos: GridPos) -> Option<(f32, u16)> {
        let (width, depth, _) = PROTOTYPE_SIZE;
        match (pos.x, pos.y) {
            (0, y) => Some((0., y)),
            (x, y) if x == width - 1 => Some((PI, y)),
            (x, 0) => Some((-FRAC_PI_2, x)),
            (x, y) if y == depth - 1 => Some((FRAC_PI_2, x)),
            _ => None,
        }
    }

    pub(crate) fn rotation_at(self, pos: GridPos, (width, depth, _): (u16, u16, u8)) -> Quat {
        let yaw = match self {
            Self::PavingInlay if pos.y == 2 => Some(PI),
            Self::PavingInlay if pos.x == 5 => Some(FRAC_PI_2),
            Self::PavingInlay if pos.x == 7 => Some(-FRAC_PI_2),
            Self::PavingLitter | Self::MarketLitter => {
                Some(FRAC_PI_2 * f32::from((pos.x + 3 * pos.y) % 4))
            }
            Self::PavingPlanter
            | Self::PavingBench
            | Self::PavingPoster
            | Self::PavingBins
            | Self::PavingBorder => Self::border(pos).map(|(yaw, _)| yaw),
            Self::PavingArc | Self::PavingPetal => {
                let angle = (3. - f32::from(pos.y)).atan2(f32::from(pos.x) - 3.);
                Some(if self == Self::PavingArc {
                    angle + FRAC_PI_2 / 2.
                } else {
                    angle
                })
            }
            Self::PavingStripe if pos.y == 12 || (pos.y == 3 && pos.x < 12) => Some(FRAC_PI_2),
            Self::PavingDrain if pos.y == 10 && pos.x != 6 => Some(FRAC_PI_2),
            Self::StationWall | Self::Pump if pos.x == STATION_X.start => Some(FRAC_PI_2),
            Self::StationWall | Self::Pump if pos.x == STATION_X.end - 1 => Some(-FRAC_PI_2),
            Self::DeckEdge | Self::DeckPier => Self::deck_edge_yaw(pos),
            Self::Stall | Self::StallTeal => Some(PI),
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
            Self::PavingFlower => "paving-flower",
            Self::PavingPetal => "paving-petal",
            Self::PavingArc => "paving-arc",
            Self::PavingStripe => "paving-stripe",
            Self::PavingJunction => "paving-junction",
            Self::PavingDrain => "paving-drain",
            Self::PavingBorder => "paving-border",
            Self::PavingBench => "paving-bench",
            Self::PavingInlay => "paving-inlay",
            Self::PavingPoster => "paving-poster",
            Self::PavingBins => "paving-bins",
            Self::PavingLitter => "paving-litter",
            Self::MarketLitter => "market-litter",
            Self::ShopTea => "shop-tea",
            Self::ShopBakery => "shop-bakery",
            Self::ShopFlorist => "shop-florist",
            Self::StationFloor => "station-floor",
            Self::PavingMedallion => "paving-medallion",
            Self::PavingPlanter => "paving-planter",
            Self::PavingExit => "paving-exit",
            Self::Deck => "deck",
            Self::DeckStripe => "deck-stripe",
            Self::DeckEdge => "deck-edge",
            Self::DeckPier => "deck-pier",
            Self::Boards => "wood-floor",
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
            Self::Utility(Utility::Oil) => "oil-line",
            Self::Utility(Utility::Foam) => "sprinkler",
            Self::BrokenUtility(Utility::Oil) => "broken-oil-line",
            Self::BrokenUtility(Utility::Foam) => "broken-sprinkler",
            Self::BrokenUtility(Utility::Water) => "broken-water-main",
            Self::BrokenUtility(Utility::Power) => "broken-power-conduit",
            Self::BrokenUtility(Utility::Gas) => "broken-gas-line",
        }
    }

    pub(crate) fn base(self) -> Self {
        use Scenery::*;
        match self {
            StallTeal => Stall,
            WoodWall => Wall,
            Utility(self::Utility::Oil) => Utility(self::Utility::Gas),
            Utility(self::Utility::Foam) => Utility(self::Utility::Water),
            BrokenUtility(self::Utility::Oil) => BrokenUtility(self::Utility::Gas),
            BrokenUtility(self::Utility::Foam) => BrokenUtility(self::Utility::Water),
            PavingFlower | PavingPetal | PavingArc | PavingStripe | PavingJunction => Paving,
            _ => self,
        }
    }
}
