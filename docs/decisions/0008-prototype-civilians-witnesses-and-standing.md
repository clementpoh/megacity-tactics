# 0008: Prototype rules for civilians, witnesses and the standing change

- Status: proposed
- Date: 2026-12-11

## Context

Milestone items 4 and 5 need civilians who become witnesses, a per-faction collateral tally and one standing change. The design doc ("Witnesses, collateral and civilians") sets the direction but leaves the mechanics open. These are the choices made to get the prototype running. None of them changes a recorded decision; they fill gaps, so they are proposed here for review rather than written into `docs/design.md`.

## Decision (provisional, for playtesting)

**Civilians**

- Civilians are not in the initiative round. They act in one civilian phase at the end of each round (ADR 0003).
- A civilian stands still unless the squad orders it to evacuate. Evacuating costs 1 AP from an adjacent squad unit (`EVACUATE_AP`); enemies cannot order it.
- An evacuating civilian walks up to 2 tiles per civilian phase (`CIVILIAN_STEPS`) toward the nearest map edge, in a straight line, and leaves the map from an edge tile. A wall, a prop or anyone in the way stops it for that phase. It will use pathfinding once that lands.
- Units cannot walk onto a civilian's tile. Civilians cannot be attacked yet; civilian harm waits for area damage.

**Witnesses**

- The only horror event in the prototype is an enemy unit in view. Ordinary gunfire, and the squad itself, never make a witness.
- Civilians look before and after every battle command. Any civilian with line of sight to an enemy becomes a witness, permanently, including after evacuating.
- Ordinary citizens count against citywide secrecy; faction personnel are counted per faction they report to. Witnesses do not move standing in the prototype: secrecy belongs to the city layer.
- Line of sight uses a private placeholder in `sim::civilians` (walls block, same level only) until `sim::los` lands; then the placeholder is deleted.

**Standing change**

One change, for the faction whose district the mission is in:

`change = outcome bonus - (that faction's collateral / tolerance)`

- Outcome bonus: +10 for a squad win, -10 for a loss, 0 while unfinished.
- Tolerance (collateral value per point of standing lost): 50 if the faction requested the mission, 20 if the agency came uninvited (design doc: a requesting faction tolerates more damage).
- Other factions' collateral is tallied and shown, but does not move standing yet.

## Reasons

- Standing-still civilians keep the civilian phase cheap and predictable while the rest of the battle is grey-box; panic and fleeing can come with playtesting.
- Looking before each command means an enemy killed by the first shot was still seen, which matches the fiction.
- A single formula with named constants is easy to read on the results screen and easy to tune.

## Open

- Whether witnesses should also cost standing with the faction whose personnel saw it.
- Civilian panic and fleeing, and how civilian harm feeds the tally.
- Whether the mission context (district owner, requested or not) belongs in `SimState`, so a replay log alone reproduces the report. For now it is a parameter of `mission_report`.
