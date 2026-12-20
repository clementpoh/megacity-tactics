//! Resolve once, before comparing cells. Wear, debris and rotation follow the
//! same object that was put on screen, even after the grid turns to rubble.
use crate::{Look, Scenery, Shape, city::fittings::Fitting, view::Storey};
use bevy::prelude::*;
use sim::{
    grid::{GridPos, TileGrid},
    sites::{Location, Wing},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Model {
    Scene(Scenery),
    Built(Fitting),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Visual {
    pub detail: crate::city::fittings::Detail,
    pub model: Model,
    pub rotation: Quat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Debris {
    Chips,
    Metal,
    Timber,
    Glass,
    Produce,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Surface {
    pub height: f32,
    pub debris: Debris,
}

impl Visual {
    pub fn resolve(
        site: Option<Location>,
        pos: GridPos,
        grid: &TileGrid,
        look: Look,
        storey: Storey,
    ) -> Option<Self> {
        if let Some(fit) = Fitting::resolve(site, pos, grid, look) {
            let rotation = if fit == Fitting::Foot {
                Quat::from_rotation_y(storey.stair_rotation())
            } else if site
                .is_some_and(|a| a.wing() == Wing::Service && a.plan_position(pos).is_some())
                && matches!(look, Look::Part(Shape::Low, _))
            {
                Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)
            } else {
                Quat::IDENTITY
            };
            return Some(Self {
                detail: default(),
                model: Model::Built(fit),
                rotation,
            });
        }
        let scene = Scenery::for_cell(look, pos, grid)?;
        Some(Self {
            detail: default(),
            model: Model::Scene(scene),
            rotation: scene.rotation_at(pos, grid.dims()),
        })
    }

    pub fn name(self) -> &'static str {
        match self.model {
            Model::Scene(scene) => scene.name(),
            Model::Built(fit) => fit.name(),
        }
    }

    /// Glassware on a bench shatters at the worktop. Only actual panes
    /// need the vertical impact pattern.
    pub fn pane_depth(self) -> Option<f32> {
        match self.model {
            Model::Scene(Scenery::GlassWall | Scenery::GlassProp) => Some(-0.373),
            Model::Built(Fitting::Furniture(crate::city::fittings::Piece::Window)) => Some(-0.476),
            _ => None,
        }
    }

    pub fn surface(self) -> Surface {
        use Scenery::*;
        let scene = match self.model {
            Model::Built(fit) => return fit.surface(),
            Model::Scene(scene) => scene,
        };
        let height = match scene {
            GlassWall => 0.935,
            GlassProp => 0.505,
            Stall | StallTeal => 1.0,
            Crate => 0.49,
            StationPlanter => 0.976,
            StationWall | StationSign => 0.974,
            Pump => 0.965,
            Wall | WoodWall | ShopTea | ShopBakery | ShopFlorist => 0.968,
            Utility(_) => 0.828,
            _ => 0.201,
        };
        let debris = match scene {
            GlassWall | GlassProp => Debris::Glass,
            Utility(_) | Pump => Debris::Metal,
            Stall | StallTeal => Debris::Produce,
            WoodWall | Boards | MarketLitter => Debris::Timber,
            _ => Debris::Chips,
        };
        Surface { height, debris }
    }
}
