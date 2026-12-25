# 0007: Line of sight and movement on the grid (provisional)

- Status: accepted (2026-12-12; the floor/content split is the decided direction, built when collapse starts; see "Review" at the end)
- Date: 2026-12-11

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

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
- Steps go to the four neighbours on the same level. ADR 0011 later added diagonal steps; see there.
- A new part kind, `Stairs`, connects levels: a unit on stairs steps straight up to the cell above, and back down. [Interactive terrain](0036-interactive-terrain-forced-movement-and-falling.md) adds deliberate drops and forced falls. Walking routes still use stairs.
- Entering a cell costs 1 (`path::STEP_COST`), and a step onto rubble costs `path::RUBBLE_FACTOR` = 2 times as much, since the design doc calls rubble rough terrain. (Was 1 plus 1 for rubble until the review below.)
- `find_path` is A* with a Manhattan heuristic and position tie-breaks; `reachable` lists every cell within a budget, for movement range.

## Consequences

- Witness checks and multi-tile moves can be built on these two functions.
- One part per cell cannot express a prop or a wall standing on a floor, so the rules read a wall or prop as also having a base under it, and rubble as having none. When a wall on an upper level is destroyed, its cell becomes a hole in both sight and support. Splitting a cell into a floor slot and a content slot would fix this, and will be needed for collapse.
- Stairs are a vertical link in one column, closer to a ladder than a staircase. Good enough to test multi-level maps; ramps that span cells can come later.
- The prototype map reaches its office deck by stairs at (14, 8).
- `Battle`'s move uses `path::is_standable` as its single walkability rule (done when this PR merged, with a test that a unit cannot step into a wall). The battle now charges `path::step_cost` for every step, so rubble costs the same in both (see "Review").

## Review (2026-12-12)

Accepted by Clement on 2026-12-12, with these rulings on the open points:

- **Stairs stay one column** (a ladder-like vertical link) for the prototype. Staircases that span cells can come later.
- **Splitting a cell into a floor slot and a content slot is the decided direction**, built when collapse starts. Until then a wall or prop destroyed on an upper level leaves a hole, as described above. Collapse was built on 2026-12-24 without the split ([ADR 0055](0055-collapse-and-easy-breaking.md)): a wall or prop on an upper level includes its slab and leaves rubble.
- **The battle charges rubble double**: 2 AP for a straight step onto rubble and 3 AP for a diagonal one (ADR 0011). Built 2026-12-12: `path::step_cost` multiplies the step by `RUBBLE_FACTOR` = 2 (it used to add 1 AP, so a diagonal onto rubble was 2.5 AP), and `battle::step_cost` delegates to it, so the battle, the reach display and pathfinding share one cost rule. Tests: `the_battle_charges_rubble_double` and `a_diagonal_step_onto_rubble_costs_double_a_diagonal`.
