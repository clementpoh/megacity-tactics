# 0010: Surfaces and their interactions (prototype)

- Status: accepted (Clement, 2026-12-12; see "Review" at the end). Amended 2026-12-17 with oil, foam and gas leaks (accepted by Clement and built 2026-12-25; see "Built" at the end).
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
- Oil, foam and gas leaks are in the 2026-12-17 amendment below, built on 2026-12-25. Ice, acid and ichor are listed there as later candidates.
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
  - Civilian fire damage and live water follow [ADR 0028](0028-rules-consistency-fixes.md#implementation-status).
- Fixed along the way: a round that ended on a knocked-down unit's skipped turn started the next round without the civilian phase. Every round end now runs the civilian phase and then the surface tick. No golden snapshot changed.

## Review (2026-12-12)

Accepted by Clement on 2026-12-12. On the open points: water does not fall to lower levels in the prototype, and water and steam do not change movement cost. Both can be revisited after playtesting.

## Amendment (2026-12-17): oil, foam and gas leaks

Clement asked on 2026-12-17 for oil as a surface, and which other surfaces make sense. He picked oil, foam and gas leaks, and asked that ice, acid and ichor be documented as proposed for later. They were built on 2026-12-25, with [these choices](#built-oil-foam-and-gas-leaks-2026-12-25). Containers for oil, and barrels for every fluid, are in ADR 0026's amendment.

### The new set

- Ground: `Oil`, `BurningOil`, `Foam`, added to water, electrified water and fire. A cell still holds at most one ground surface.
- Cloud: `Gas`, added to steam. A cell still holds at most one cloud.

**Oil** is synthetic machine fluid. The city is short on matter, so it is made and recycled, never pumped from the ground, and a spill is real collateral.

- Sources: a new embedded system, the oil line, runs through the Caisson Syndicate's machinery (lifts, pumps, freight hoists), and its contents belong to the Caisson. A broken oil line spills a slick within `OIL_SPILL_RADIUS` (2) on its level, spreading through floor and rubble the way a flood does. Oil barrels and tanks (ADR 0026) hold machine oil (Caisson) or cooking oil (House Amarant, in markets and kitchens).
- Effect on units: no status. It is slippery, so each oil cell costs double movement to enter.
- Oil does not expire. It stays until it burns or is covered with foam.

**Burning oil** is oil on fire.

- Fire, a spark, or a blast that lights fire, reaching any oil cell sets the whole connected slick burning at once, the way current runs through a connected pool.
- It gives Burning, like fire, and spreads to flammable cells and damages flammable parts like fire.
- It burns for `OIL_FIRE_ROUNDS` (5), longer than plain fire (3), then clears: the fuel is spent.
- Water does not put it out. Foam does.

**Foam** is fire suppressant from Watershed sprinkler heads and from the Watershed's licensed foam gear (`docs/design/research.md`).

- Sources: a new embedded system, the sprinkler, set in ceilings and walls of buildings the Watershed supplies. A broken sprinkler covers its cell and the cells next to it with foam. The squad's foam gear, once licensed, sprays the same. (A foam canister that anyone can buy is built, [ADR 0058](0058-more-gear-from-every-faction.md).)

- It covers whatever ground surface is there: it puts out fire and burning oil without leaving steam, and it smothers oil, water and electrified water.
- It does not conduct and does not burn, so it is a safe path through live water.
- No status, no movement cost. It clears after `FOAM_ROUNDS` (3), and what it covered is gone.

**Gas** is a leak, not a burst.

- Sources: a gas line, gas tank or gas barrel that is damaged but not destroyed leaks. Each round, in the environment phase, it fills the open cells next to it with gas, and the gas already there spreads one more step, up to `GAS_CLOUD_RADIUS` (2) from the leak. After `GAS_LEAK_ROUNDS` (3) the source is empty or shut off, and the part loses its system (a tank becomes a plain prop). Gas in a cell clears 2 rounds after it stops being fed.
- Gas does not block sight and gives no status. The view draws it as a haze, and civilians treat it as a hazard to flee (ADR 0025).
- **Flash:** fire, burning oil, a spark or a blast touching any gas cell ignites the whole connected cloud in the same tick or command. It is an explosion under ADR 0026's shared blast rule, with the cloud as its area instead of a radius: units in it take `GAS_FLASH_UNIT_DAMAGE` (3), parts take none, and every cloud cell catches fire. It counts as an explosion for noise and gunfire scrutiny. The cloud is gone afterwards.
- Gas does not enter a cell with steam. Steam is wet; it does not put gas out.

### Interaction table, extended

Rows are what arrives; columns are what is on the cell. The prototype table above still holds for its own cells; this adds the new rows and columns.

| Element hits | Water / electrified | Fire | Oil | Burning oil | Foam | Nothing |
| --- | --- | --- | --- | --- | --- | --- |
| Electricity | As above | No change | Spark: whole slick burns | Refreshes it | No change | As above |
| Fire | As above | Refreshes it | Whole slick burns | Refreshes it | No change | As above |
| Water | No change | Puts it out, steam | No change (liquids don't mix) | No change | No change | Water |
| Oil (spill) | No change (liquids don't mix) | Oil lands burning, joins the fire | No change | Joins the burning slick | No change | Oil |
| Foam | Foam | Foam, no steam | Foam | Foam | Refreshes it | Foam |

Any cloud of gas on a cell that fire, burning oil or a spark reaches flashes, as above, whatever the ground is.

### Politics

- Collateral: oil lines and their contents are tallied to the Caisson Syndicate, sprinklers to the Watershed, as for any system. Surfaces themselves still add no collateral.
- Scrutiny: a broken oil line or sprinkler is a burst system (+2, ADR 0012). Burning oil counts as burning fire. A gas flash counts as an explosion.
- Witnesses: none. All three are ordinary chaos.

### Later candidates (proposed for later, not designed)

Documented at Clement's request on 2026-12-17, to pick up if playtesting wants more.

| Surface | Effect | Source in the setting |
| --- | --- | --- |
| Ice | Anyone entering an icy cell is knocked down. Fire melts it back to water. | Wellspring coolant lines: an energy-rich city runs cold loops through its plants; burst coolant freezes the water it touches. |
| Acid | Eats parts and armour each round, which matters when metal is scarce. Water dilutes it. | House Amarant biotech vats, and spent Wellspring cells. |
| Ichor | Residue from the Below family. Seeing it counts as a horror event, so it would be the first surface that makes witnesses. | Wounded or killed Below creatures, and their nests. |

The earlier idea of Wellspring power that behaves wrong (current through dry ground) stays a candidate for a horror surface alongside ichor.

### Options considered

**Oil and movement**

1. **Double movement cost** (recommended). Predictable and deterministic, and the path preview already shows costs.
2. **Knocked down on entering** (Divinity-like, from memory). Reuses a status, but that's ice's role, and two surfaces that do the same thing blur.
3. **No effect until lit.** Simplest, but then oil is only fuel.

**Water on burning oil**

1. **Does not put it out; foam does** (recommended). Matches the real-world rule most players know, and gives foam a job.
2. **Puts it out like fire.** Simpler table, but makes foam redundant.

**Gas flash**

1. **Whole connected cloud ignites at once, as a blast with the cloud as its area** (recommended). One flash, one log entry, and it reuses ADR 0026.
2. **Ignites one cell a round.** A slower fuse, but a burning cloud spreading over several rounds is hard to read.

### Reasons

- Each new surface adds one verb: oil slows and fuels, foam suppresses and insulates, gas is a fuse you can see.
- Each comes from a faction's system (Caisson, Watershed, Wellspring), so the chaos stays political.
- No new statuses: burning oil reuses Burning, and the flash reuses the shared blast.

### Consequences

- `Surface` gains `Oil`, `BurningOil { rounds }` and `Foam { rounds }`; `Cloud` gains `Gas { rounds }`. `EmbeddedSystem` gains `OilLine` and `Sprinkler`. The replay hash covers them.
- `TileGrid::hit` gains the rows and columns above. Gas leaks and flashes run in `tick_surfaces` and in the checked blast method from ADR 0026.
- Movement cost reads the ground surface for oil.
- Tests: a scenario per new interaction, a property test that one spark lights a whole connected slick, and one that a flash ignites each gas cell exactly once.

## Proposed amendment (2026-12-17)

[ADR 0028](0028-rules-consistency-fixes.md#implementation-status) applies burning and live water during the civilian phase. Since 2026-12-23 people caught in a hazard run out through it.

## Built: oil, foam and gas leaks (2026-12-25)

Clement approved building the 2026-12-17 amendment on 2026-12-25. It is in `grid/spills.rs`, with the element table in `grid/surfaces.rs` and scenarios in `crates/sim/tests/spills.rs`. Where the amendment left a choice, the code takes this reading:

- **Foam reaches two steps** (`FOAM_RADIUS` 2), not one, so that a sprinkler covers a crossing and not only its own corner.
- **Fire sets a sprinkler off.** Fire or burning oil in or next to a sprinkler trips it in the next environment phase. That costs nobody anything: no collateral and no scrutiny. A red pull on the floor nearby does the same for 1 AP. A sprinkler works once, by pull, by fire or by breaking.
- **Burning oil blocks sight** (Clement, 2026-12-25). Its smoke hides the burning cells and whatever is behind them, by the same rule as steam: neighbours still see each other, bullets pass, and nobody witnesses through it. Plain fire does not. Sight comes back when the oil burns out or foam covers it.
- **Oil and rubble do not stack.** A step onto oil costs double (`OIL_FACTOR` 2), and rubble under the oil adds nothing.
- **Nothing but fire, a spark or a fiery blast lights gas or oil.** A cut power conduit sparks into the cells beside it. Gunfire and a burning person do not light gas.
- **Shutting the valve stops a leak.** A leaking gas container that runs dry is billed to its owner once and becomes an ordinary part.
- **Steam displaces gas,** as well as keeping it out.
- **Civilians flee gas. Enemies walk around burning oil** as they do around fire, but do not avoid gas.
- **On the maps,** Caisson works (factories, tunnels, excavations, treatment plants and substations) get an oil line with a shut-off and one oil barrel. Markets, shops and halls get one barrel of Amarant cooking oil. Every indoor section gets a Watershed sprinkler and its pull on each of its first two floors.
- **Not built:** the squad's own foam projector, which waits for the Watershed licence in [research](../design/research.md).

Missions, saves and recordings from before the rule start without any of it.
