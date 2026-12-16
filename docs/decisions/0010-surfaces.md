# 0010: Surfaces and their interactions (prototype)

- Status: accepted (Clement, 2026-12-12; see "Review" at the end)
- Date: 2026-12-11

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

The design doc asks for surfaces that interact as in Divinity: Original Sin 1 (Tactical layer, "Environment"), and caps the prototype at 2 or 3 surfaces. PR #1 added the first one: a burst water main floods floor and rubble within 2 steps. ADR 0009 added the Burning and Knocked down statuses, applied by command, and left the surfaces that cause them to a separate decision. This is that decision.

The Divinity behaviour referred to below is from memory, not checked against the game: water plus electricity electrifies a connected pool and stuns those in it, fire plus water makes steam, and steam blocks sight.

## Decision (provisional, for playtesting)

Clement chose the prototype set on 2026-12-11: water, electricity, fire and steam.

**Layers.** Each cell holds at most one ground surface and at most one cloud.

- Ground: `Water`, `ElectrifiedWater`, `Fire`.
- Cloud: `Steam`, which acts like smoke and blocks vision (Clement, 2026-12-11; see "Steam and sight" below). It is a byproduct, not a fourth element, so the prototype stays within 3 elements.

**Sources are the embedded city systems.**

- A burst water main floods (radius 2 on its level, through floor and rubble). When the flood expands or joins a live pool, the whole connected body shares the longest charge already remaining in it. It all goes back to plain water when that charge expires.
- A cut power conduit electrifies water: every cell of the connected water body it touches becomes `ElectrifiedWater`. With no water next to it, it sparks and sets fire to a flammable cell.
- A broken gas line sets `Fire` on its cell and the cells next to it.

**Interactions** are one fixed table, so a replay always gives the same result:

| Element hits | Water | Electrified water | Fire | Nothing |
| --- | --- | --- | --- | --- |
| Electricity | Whole connected body becomes electrified water | Refreshes it | No change | Spark: fire on a flammable cell |
| Fire | Water becomes steam (cloud) and the ground clears | Same as water | Refreshes it | Fire if the cell is flammable |
| Water | No change | No change | Puts the fire out, leaves steam | Water |

**Effects on units** reuse ADR 0009, on entering the cell or starting a turn in it:

- `Fire`: Burning.
- `ElectrifiedWater`: Knocked down, standing in for Divinity's stun.
- `Water` and `Steam`: no status. Steam only blocks sight (see below).

**Steam and sight.** Steam acts like smoke: it occludes vision, and it is the same tool the design doc names for blocking sightlines.

- A sight line is blocked if it passes through any cell with steam, including either end cell. This extends ADR 0007, where the end cells are never checked. So a unit standing in steam can't see out and can't be seen.
- Exception: units in neighbouring cells (no diagonals) still see each other, so steam never hides an adjacent attacker.
- It stays symmetric: `a` sees `b` exactly when `b` sees `a`, as ADR 0007 requires.
- Witnesses follow the same rule. A civilian whose line to a horror event is blocked by steam does not become a witness. Steaming a street before a fight is a legitimate cover-up move.
- Steam does not block movement or attacks between adjacent cells, and it gives no status.

**Timing.** Surfaces tick once per round, in the civilian and environment phase the design already has. Electrified water goes back to water after 1 round, steam clears after 2 rounds, and fire burns for 3 rounds. In each tick, fire spreads to the flammable cells next to it (wood parts) and damages flammable parts. Starting numbers are named constants.

**Witnesses.** Only horror events make witnesses (Clement, 2026-12-11). Ordinary chaos such as fire, floods or electrified streets creates none. It raises collateral, and it raises scrutiny instead (ADR 0012): public attention that makes witnesses in that district costlier to cover up.

**Collateral.** A part that fire destroys is tallied to its owner like any other destroyed part, so spreading fire raises collateral. The system that caused a surface is charged once, when it breaks: power conduits belong to the Wellspring Authority, water mains to the Watershed Conservancy. Surfaces themselves add no collateral.

## Open

- Whether water falls to lower levels, and whether water or steam changes movement cost.
- Oil, ice and poison come after the prototype, if playtesting shows the combinations are fun.
- Later idea: Wellspring power that behaves wrong (current flowing uphill, through dry ground) could be the first surface that counts as a horror event for witnesses.

## Reasons

- One table of interactions is easy to test exhaustively and keeps replays exact.
- Using the embedded systems as sources ties every surface to a faction, so environmental chaos stays political.
- Reusing the ADR 0009 statuses means no new unit rules.
- Steam as a byproduct gives a sight-blocking tool without adding a fourth element to test.

## Consequences

- `TileGrid` gains a cloud layer and more surface variants. The replay hash covers both.
- The environment phase needs a surface tick, after the civilians move.
- `los::has_line_of_sight` checks clouds on every cell of the line, end cells included, except between neighbours. Civilians' witness checks use it, so they need no change of their own.
- `Material` gains a flammable rule (wood for now).

## Implemented (2026-12-11)

- `crates/sim/src/grid/surfaces.rs`: `Surface` (water, electrified water, fire) and `Cloud` (steam) per cell, `TileGrid::hit` as the one interaction table, `release` for the city systems, and `tick_surfaces` for the environment phase. Numbers are the named constants above.
- `Battle::apply` returns every `DamageOutcome` a command caused, in order: the part attack, then any parts that fire destroyed at the end of a round. `replay` tallies them all. ADR 0006's amendment covers the tick: it is one of the grid's checked methods, and the boundary property now rebuilds each command's change from `damage` and `tick_surfaces`.
- `los::has_line_of_sight` treats steam as described above, so witnessing follows with no change to civilians.
- Choices the decision above left open:
  - A fire damages flammable parts in its own cell and in the four cells next to it, once per fire per round, so a wall between two fires takes double damage.
  - Fire spreads from the fires burning at the start of the tick, so it moves one step a round.
  - A surface under a unit when the battle starts takes effect from that unit's next turn.
  - Surfaces do not affect civilians yet.
- Fixed along the way: a round that ended on a knocked-down unit's skipped turn started the next round without the civilian phase. Every round end now runs the civilian phase and then the surface tick. No golden snapshot changed.

## Review (2026-12-12)

Accepted by Clement on 2026-12-12. On the open points: water does not fall to lower levels in the prototype, and water and steam do not change movement cost. Both can be revisited after playtesting.
