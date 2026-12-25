//! Full-map traversal for scripted dispatch tests. No assumptions about player knowledge.
use sim::{
    battle::{Battle, Command},
    civilians::Movement,
    grid::{TileGrid, neighbours_on_level},
    objectives::{STAFF, Task},
    path::find_path,
    turn::UnitId,
};

pub(super) fn order(grid: &TileGrid, b: &Battle, id: UnitId) -> Command {
    let Some(from) = b.unit(id).map(|u| u.pos()) else {
        return Command::EndTurn;
    };
    let obj = b.objective();
    let task = obj.task();
    let markers = obj.markers(b);
    let mut targets = Vec::new();
    if b.extraction_enabled() && b.primary_complete() {
        if b.holds_field() {
            return Command::Secure { unit: id };
        }
        if grid.is_exit(from) {
            return Command::Extract { unit: id };
        }
        targets.extend_from_slice(grid.exits());
    } else {
        match task {
            Task::Rescue if id != UnitId(1) => return Command::EndTurn,
            Task::Rescue | Task::Evacuation => {
                for c in b.crowd().present() {
                    if (task == Task::Rescue && c.id() != STAFF)
                        || c.role() == sim::civilians::Role::Press
                        || c.movement() != Movement::Staying
                    {
                        continue;
                    }
                    let command = Command::Evacuate {
                        unit: id,
                        civilian: c.id(),
                    };
                    if b.check(grid, command).is_ok() {
                        return command;
                    }
                    targets.extend(neighbours_on_level(c.pos()).filter(|p| b.grid_free(*p)));
                }
            }
            Task::Investigation => targets.extend(markers),
            Task::Containment | Task::Infiltration if id == UnitId(1) => targets.extend(markers),
            _ => return Command::EndTurn,
        }
    }
    // Step aside after the order so the worker can use the same stair.
    if task == Task::Rescue
        && targets.is_empty()
        && from.z == 1
        && sim::path::stairs_link(grid, from, sim::grid::GridPos { z: 0, ..from })
    {
        targets.extend(neighbours_on_level(from).filter(|p| b.grid_free(*p)));
    }
    let next = targets
        .into_iter()
        .filter_map(|p| find_path(grid, from, p, |p| !b.grid_free(p)))
        .min_by_key(|p| p.cost)
        .and_then(|path| path.steps.first().copied())
        .map(|to| Command::Move { unit: id, to });
    next.filter(|&c| b.check(grid, c).is_ok())
        .unwrap_or(Command::EndTurn)
}
