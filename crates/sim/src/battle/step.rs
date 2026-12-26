//! Moving a cell at a time: what a step costs, where one can go and what it lands on.
use super::*;

/// The cost of moving from `from` to the adjacent cell `to`, in quarter-points, or `None`
/// if they are not adjacent or `to` cannot be entered. Straight steps (including stairs)
/// cost 1 AP; diagonals on one level cost 1.5 AP (ADR 0011); a step onto rubble costs
/// double (ADR 0007). This is `path::step_cost`, so the search and the battle cannot
/// disagree about what a move costs.
pub fn step_cost(grid: &TileGrid, from: GridPos, to: GridPos) -> Option<u16> {
    if !is_step(from, to) {
        return None;
    }
    crate::path::step_cost(grid, from, to).and_then(|c| u16::try_from(c).ok())
}

/// Whether `to` is one move from `from`: one of the eight neighbours on its level, or
/// the cell straight above or below.
pub(super) fn is_step(from: GridPos, to: GridPos) -> bool {
    if from.z != to.z {
        return manhattan(from, to) == 1;
    }
    matches!(
        (from.x.abs_diff(to.x), from.y.abs_diff(to.y)),
        (1, 0) | (0, 1) | (1, 1)
    )
}

/// Whether a unit at `from` can attack `to` (ADR 0011, review): an orthogonal neighbour
/// (on its level, or straight above or below across stairs), or a diagonal neighbour on its level whose
/// corner is not sealed by two walls, the same corner rule as movement and sight.
pub fn in_melee_reach(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    orthogonal_neighbour(grid, from, to)
        || (from.z == to.z
            && from.x.abs_diff(to.x) == 1
            && from.y.abs_diff(to.y) == 1
            && !crate::path::corner_blocked(grid, from, to))
}

/// The cells one move from `p` may go to: the eight neighbours on its level (four straight,
/// four diagonal, ADR 0011) and the cells directly above and below (stairs). Only
/// in-range coordinates are returned; `step_cost` and `move_unit` decide what each costs
/// and whether it is allowed.
pub(super) fn step_cells(p: GridPos) -> Vec<GridPos> {
    let xs = [p.x.checked_add(1), p.x.checked_sub(1)];
    let ys = [p.y.checked_add(1), p.y.checked_sub(1)];
    let mut out: Vec<GridPos> = Vec::with_capacity(10);
    for x in xs.into_iter().flatten() {
        out.push(GridPos { x, ..p });
    }
    for y in ys.into_iter().flatten() {
        out.push(GridPos { y, ..p });
    }
    for x in xs.into_iter().flatten() {
        for y in ys.into_iter().flatten() {
            out.push(GridPos { x, y, z: p.z });
        }
    }
    out.extend(
        [
            p.z.checked_add(1).map(|z| GridPos { z, ..p }),
            p.z.checked_sub(1).map(|z| GridPos { z, ..p }),
        ]
        .into_iter()
        .flatten(),
    );
    out
}

/// Whether `to` is a straight neighbour of `from`: one of the four on its level, or the
/// cell above or below when stairs join them (ADR 0007). A floor between two levels is a
/// ceiling to the one below, so nothing is done through it.
pub(super) fn orthogonal_neighbour(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    manhattan(from, to) == 1 && (from.z == to.z || crate::path::stairs_link(grid, from, to))
}

pub(super) fn manhattan(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) + u16::from(a.z.abs_diff(b.z))
}

/// The facing for a one-cell step from `from` to `to` on one level, or `None` for a stair
/// step between levels or a step that is not one of the eight directions (ADR 0019).
pub(super) fn facing_of_step(from: GridPos, to: GridPos) -> Option<crate::fog::Facing> {
    if from.z != to.z {
        return None;
    }
    crate::fog::Facing::from_step(
        i32::from(to.x) - i32::from(from.x),
        i32::from(to.y) - i32::from(from.y),
    )
}

impl Battle {
    /// Every cell the active unit can reach by single steps with its remaining AP, and the
    /// AP left there. Built on `check`, so it agrees with `apply` cell for cell: a cell is
    /// listed only if the game would accept a legal path of steps to it. The unit's own
    /// cell is not listed. Empty when the unit cannot act.
    pub fn reach(&self, grid: &TileGrid) -> std::collections::BTreeMap<GridPos, u8> {
        let Some(start) = self.active().and_then(|id| self.unit(id)).map(Unit::pos) else {
            return std::collections::BTreeMap::new();
        };
        self.search_reach(grid)
            .into_iter()
            .filter(|(cell, _)| *cell != start)
            .map(|(cell, (units, _))| (cell, u8::try_from(units / UNITS_PER_AP).unwrap_or(u8::MAX)))
            .collect()
    }

    /// The steps the active unit would take to reach `to` for the least AP, in order and
    /// ending at `to`, or `None` if `reach` does not list it. Each step is a `Move` that
    /// `apply` accepts in turn, so the view can send them one by one.
    pub fn route(&self, grid: &TileGrid, to: GridPos) -> Option<Vec<GridPos>> {
        let start = self.unit(self.active()?)?.pos;
        if to == start {
            return None;
        }
        let found = self.search_reach(grid);
        let mut steps = vec![to];
        let mut at = to;
        while let Some((_, Some(prev))) = found.get(&at) {
            if *prev == start {
                steps.reverse();
                return Some(steps);
            }
            steps.push(*prev);
            at = *prev;
        }
        None
    }

    /// Dijkstra on AP spent from the active unit's cell: for every reachable cell, the
    /// most AP (in quarter-points) the unit can have left there, and the cell it steps
    /// from on that route (`None` for the start).
    pub(super) fn search_reach(
        &self,
        grid: &TileGrid,
    ) -> std::collections::BTreeMap<GridPos, (u16, Option<GridPos>)> {
        let mut best: std::collections::BTreeMap<GridPos, (u16, Option<GridPos>)> =
            std::collections::BTreeMap::new();
        let Some(id) = self.active() else { return best };
        let Some(start) = self.unit(id).map(Unit::pos) else {
            return best;
        };
        let start_pool = self.ap_of(id).units();
        // Retain the state reached by the best path. A probe starts where
        // its predecessor actually ended, including objectives and hazards.
        let mut paths = std::collections::BTreeMap::new();
        paths.insert(start, (self.clone(), grid.clone()));
        let mut open = std::collections::BinaryHeap::new();
        best.insert(start, (start_pool, None));
        open.push((start_pool, start));
        while let Some((pool, pos)) = open.pop() {
            if best.get(&pos).is_some_and(|(b, _)| *b > pool) {
                continue;
            }
            let Some((current, board)) = paths.remove(&pos) else {
                continue;
            };
            for next in step_cells(pos) {
                let cost = if current
                    .unit(id)
                    .is_some_and(|u| u.footprint == Footprint::Square)
                {
                    current.square_step(&board, id, pos, next).ok()
                } else {
                    current
                        .movement_cost(&board, id, pos, next)
                        .map(|cost| cost + current.rise_units(id))
                };
                let Some(left) = cost.and_then(|cost| pool.checked_sub(cost)) else {
                    continue;
                };
                if best.get(&next).is_some_and(|(b, _)| *b >= left) {
                    continue;
                }
                let mut probe = current.clone();
                let cmd = Command::Move { unit: id, to: next };
                let mut next_board = board.clone();
                if probe.apply(&mut next_board, cmd).is_err() {
                    continue;
                }
                best.insert(next, (left, Some(pos)));
                // A final step can be legal even though the turn or mission
                // ends there. Never use a later activation's AP in this route.
                if left > 0 && probe.outcome().is_none() && probe.same_turn(self.round_number(), id)
                {
                    paths.insert(next, (probe, next_board));
                    open.push((left, next));
                }
            }
        }
        best
    }

    pub(super) fn move_unit(
        &mut self,
        grid: &mut TileGrid,
        id: UnitId,
        to: GridPos,
        extra: u16,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        if !grid.in_bounds(to) {
            return Err(BattleError::OffMap);
        }
        let mover = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        // Birds only `Swoop`.
        if mover.flies() {
            return Err(BattleError::Unavailable);
        }
        let from = mover.pos;
        if !is_step(from, to) {
            return Err(BattleError::NotAdjacent);
        }
        // ADR 0011: a diagonal step may not pass between two walls (shared with `path`).
        if crate::path::corner_blocked(grid, from, to) {
            return Err(BattleError::Blocked);
        }
        let cost = if self
            .unit(id)
            .is_some_and(|u| u.footprint == Footprint::Square)
        {
            self.square_step(grid, id, from, to)?
        } else {
            if self.occupied(to) {
                return Err(BattleError::Occupied);
            }
            // ADR 0007: one walkability rule for movement, shared with pathfinding.
            if !crate::path::is_standable(grid, to) && !grid.walk_door(to) {
                return Err(BattleError::Blocked);
            }
            if !self.amphibious_silt
                && self.unit(id).is_some_and(|u| u.kind == UnitKind::Silt)
                && !crate::silt::is_water(grid, to)
            {
                return Err(BattleError::NeedsWater);
            }
            // ADR 0007: rubble costs double, by the same cost rule as pathfinding.
            self.movement_cost(grid, id, from, to)
                .ok_or(BattleError::Blocked)?
        } + extra
            + self.rise_units(id);
        self.pay(id, cost)?;
        if grid.walk_door(to) {
            grid.change_door(to);
        }
        if let Some(u) = self.unit_mut(id) {
            u.pos = to;
            u.haymaker = None;
            u.clear_kneel();
            // A unit faces the way it moved (ADR 0019): the step's direction, when it is one
            // of the eight. A stair step between levels leaves the facing as it was.
            if let Some(dir) = facing_of_step(from, to) {
                u.facing = dir;
            }
        }
        self.follow_passengers(id, to);
        self.advance_patrol(id, to);
        Ok(())
    }

    /// What the surface under a unit does to it (ADR 0010): fire sets it burning, and
    /// electrified water knocks it down. Applied when it steps onto the cell and when
    /// its turn starts there.
    pub(super) fn surface_status(grid: &TileGrid, pos: GridPos) -> Option<Status> {
        match grid.surface(pos) {
            Some(Surface::Fire { .. } | Surface::BurningOil { .. }) => Some(Status::Burning),
            Some(Surface::ElectrifiedWater { .. }) => Some(Status::KnockedDown),
            Some(Surface::Water | Surface::Oil | Surface::Foam { .. }) | None => None,
        }
    }

    pub(super) fn step_onto_surface(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
    ) {
        match self.unit(id).and_then(|u| u.floor_status(grid)) {
            Some(Status::Burning) => {
                let _ = self.add_condition(id, Status::Burning, BURN_TURNS);
            }
            Some(Status::KnockedDown) => {
                let _ = self.knock_down(grid, effects, id);
            }
            Some(Status::Prone | Status::Kneeling | Status::Dazzled | Status::Tonic) | None => {}
        }
    }

    /// Face `facing`, at `TURN_AP` (ADR 0019). A refused turn changes nothing.
    pub(super) fn turn(
        &mut self,
        id: UnitId,
        facing: crate::fog::Facing,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.require_up(id)?;
        self.pay(id, TURN_UNITS)?;
        if let Some(u) = self.unit_mut(id) {
            u.facing = facing;
        }
        Ok(())
    }

    /// Turn `id` to face the cell `target` from `from` (ADR 0019): an attack or an evacuation
    /// order faces what it acts on. Costs nothing extra; the action's own AP already paid for it.
    pub(super) fn face(&mut self, id: UnitId, from: GridPos, target: GridPos) {
        if let Some(dir) = facing_of_step(from, target)
            // A flock looks every way at once.
            && let Some(u) = self.unit_mut(id).filter(|u| !u.flies())
        {
            u.facing = dir;
        }
    }
}
