//! What finished creature studies show a squad in the field (ADR 0016).
use super::*;
use crate::projects::Project;

impl Battle {
    /// Whether a conscious teammate sees `target` for an agent trained in Linked sights. What a
    /// thermal visor finds in steam is its wearer's alone.
    pub(crate) fn shares_sight(&self, grid: &TileGrid, agent: &Unit, target: &Unit) -> bool {
        agent.briefing.has(Project::LinkedSights) && self.teammate_sees(grid, agent, target)
    }

    /// Whether another conscious agent sees `target`. A drone or a lamp is no line of fire.
    pub(crate) fn teammate_sees(&self, grid: &TileGrid, agent: &Unit, target: &Unit) -> bool {
        agent.side == Side::Squad
            && self.units().any(|u| {
                u.side == Side::Squad
                    && u.id != agent.id
                    && u.down.is_none()
                    && u.sees_plainly(grid, target)
            })
    }

    fn taught(&self, project: Project) -> bool {
        self.units().any(|u| u.briefing.has(project))
    }

    /// Windows that have not turned, among the people an agent can see (research U1). Once
    /// Skyward has named them, everywhere.
    pub fn window_tells(&self, grid: &TileGrid) -> Vec<CivilianId> {
        if !self.marked && !self.taught(Project::WindowAutopsy) {
            return Vec::new();
        }
        self.crowd
            .present()
            .iter()
            .filter(|c| c.nature() == crate::civilians::Nature::Window)
            .filter(|c| {
                self.marked
                    || self.units().any(|u| {
                        u.side == Side::Squad && u.down.is_none() && u.sees_cell(grid, c.pos())
                    })
            })
            .map(Civilian::id)
            .collect()
    }

    /// Flooded cells where Silt wait, wherever they are on the map (research U5).
    pub fn silt_pools(&self, grid: &TileGrid) -> Vec<GridPos> {
        if !self.taught(Project::SiltSample) {
            return Vec::new();
        }
        self.units()
            .filter(|u| u.kind == UnitKind::Silt && u.down.is_none())
            .map(Unit::pos)
            .filter(|&p| crate::silt::is_water(grid, p))
            .collect()
    }
}
