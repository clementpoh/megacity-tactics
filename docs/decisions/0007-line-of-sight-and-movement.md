# 0007: Line of sight and movement on the grid (provisional)

- Status: proposed (battle move wired to `is_standable`; the rest is unchanged)
- Date: 2026-12-11

## Context

ADR 0004 makes the grid the authoritative data for pathfinding and line of sight, and the design doc requires both to work on any number of levels. Witnesses (design doc, "Witnesses and collateral") need line of sight, and moving more than one tile needs pathfinding. The design doc does not say what blocks sight or movement, nor how units change level.

The grid holds one part per cell. A floor part is read as the slab at the bottom of its cell, so a unit at level `z` stands on the floor in cell `z`.

## Decision

Prototype rules, chosen to get witnesses and movement working, not tuned. Numbers are named constants in `crates/sim`.

**Line of sight** (`sim::los::has_line_of_sight`):

- Traced from eye to eye in integer sub-cell units: 12 per cell (`los::CELL`), eyes 8 above the level's base (`los::EYE`), centred in the cell.
- Walls block. The two end cells are not checked.
- A diagonal slip between two cells is blocked only if both are walls.
- Crossing between levels passes through the base of the upper cell: a floor, wall or prop there blocks; stairs and rubble do not. A destroyed floor is therefore a hole you can see through.
- Props and rubble do not block sight within a level; they will matter as cover.
- Symmetric by construction: `a` sees `b` exactly when `b` sees `a`.

**Movement** (`sim::path`):

- A unit can stand on a floor, rubble or stairs. Walls and props fill their cell; an empty cell is air.
- Steps go to the four neighbours on the same level. No diagonal moves, matching the battle's adjacent-tile move (ADR 0003).
- A new part kind, `Stairs`, connects levels: a unit on stairs steps straight up to the cell above, and back down.
- Entering a cell costs 1 (`path::STEP_COST`), or 2 for rubble (`path::RUBBLE_COST`), since the design doc calls rubble rough terrain.
- `find_path` is A* with a Manhattan heuristic and position tie-breaks; `reachable` lists every cell within a budget, for movement range.

## Consequences

- Witness checks and multi-tile moves can be built on these two functions.
- One part per cell cannot express a prop or a wall standing on a floor, so the rules read a wall or prop as also having a base under it, and rubble as having none. When a wall on an upper level is destroyed, its cell becomes a hole in both sight and support. Splitting a cell into a floor slot and a content slot would fix this, and will be needed for collapse.
- Stairs are a vertical link in one column, closer to a ladder than a staircase. Good enough to test multi-level maps; ramps that span cells can come later.
- The prototype map has no stairs yet, so its upper level is unreachable on foot.
- `Battle`'s move uses `path::is_standable` as its single walkability rule (done when this PR merged, with a test that a unit cannot step into a wall). The battle still charges 1 AP per step, not `path`'s cost: rubble costs 2 in `path` but 1 in the battle until the two are unified.
