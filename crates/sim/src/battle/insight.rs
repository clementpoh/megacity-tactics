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

    /// Where Borers on their feet are, behind any wall (research U7).
    pub fn borer_digs(&self) -> Vec<GridPos> {
        if !self.taught(Project::GutStone) {
            return Vec::new();
        }
        self.units()
            .filter(|u| u.kind == UnitKind::Borer && u.down.is_none())
            .map(Unit::pos)
            .collect()
    }

    /// The steps that each shell in the squad's sight will take on its next turn, if nothing
    /// changes before then (research U10).
    pub fn shell_steps(&self, grid: &TileGrid) -> Vec<GridPos> {
        if !self.taught(Project::HuskTissue) {
            return Vec::new();
        }
        let watched = |shell: &Unit| {
            self.units()
                .any(|u| u.side == Side::Squad && u.down.is_none() && u.sees_cell(grid, shell.pos))
        };
        let shells = self.units().filter(|u| u.is_shell() && watched(u));
        shells
            .flat_map(|shell| {
                let orders = crate::enemy_ai::plan_turn(grid, &self.on_turn_of(shell));
                orders.into_iter().filter_map(|order| match order {
                    Command::Move { to, .. } => Some(to),
                    _ => None,
                })
            })
            .collect()
    }

    /// The same battle at the start of `unit`'s next turn.
    fn on_turn_of(&self, unit: &Unit) -> Self {
        let mut next = self.clone();
        if next.active() != Some(unit.id) {
            next.round = Round::new([Entry {
                unit: unit.id,
                initiative: unit.initiative,
            }]);
            let ap = next.ap_of(unit.id);
            next.start_pool(unit.id, ap.begin_turn_for(next.endurance(unit.id)));
        }
        next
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
