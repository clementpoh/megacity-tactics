# 0010: Surfaces and their interactions (prototype)

- Status: proposed
- Date: 2026-12-11

## Context

The design doc asks for surfaces that interact as in Divinity: Original Sin 1 (Tactical layer, "Environment"), and caps the prototype at 2 or 3 surfaces. PR #1 added the first one: a burst water main floods floor and rubble within 2 steps. ADR 0009 added the Burning and Knocked down statuses, applied by command, and left the surfaces that cause them to a separate decision. This is that decision.

The Divinity behaviour referred to below is from memory, not checked against the game: water plus electricity electrifies a connected pool and stuns those in it, fire plus water makes steam, and steam blocks sight.

## Decision (provisional, for playtesting)

Clement chose the prototype set on 2026-12-11: water, electricity, fire and steam.

**Layers.** Each cell holds at most one ground surface and at most one cloud.

- Ground: `Water`, `ElectrifiedWater`, `Fire`.
- Cloud: `Steam`, which acts like smoke and blocks vision (Clement, 2026-12-11; see "Steam and sight" below). It is a byproduct, not a fourth element, so the prototype stays within 3 elements.

**Sources are the embedded city systems.**

- A burst water main floods (already built: radius 2 on its level, through floor and rubble).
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

**Collateral.** A part that fire destroys is tallied to its owner like any other destroyed part, so spreading fire raises collateral. The system that caused a surface is charged once, when it breaks: power conduits belong to the Wellspring Authority, water mains to the Watershed Conservancy. Surfaces themselves add no collateral.

## Open

- **Witnesses: the design doc contradicts itself.** "Environment" says spreading fire creates witnesses, but "Witnesses" says only horror events do, and ordinary gunfire doesn't count. Recommendation: only the horror makes witnesses, and ordinary chaos draws attention instead (for example, it raises media interest after the mission). Clement to decide; the design doc changes once he does.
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
