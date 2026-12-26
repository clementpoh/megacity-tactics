# 0008: Prototype rules for civilians, witnesses and the standing change

- Status: accepted (2026-12-12; see "Review" at the end)
- Date: 2026-12-11

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Milestone items 4 and 5 need civilians who become witnesses, a per-faction collateral tally and one standing change. The design doc ("Witnesses, collateral and civilians") sets the direction but leaves the mechanics open. These are the choices made to get the prototype running. None of them changes a recorded decision; they fill gaps, so they are proposed here for review rather than written into the design doc (now `docs/design/tactical.md`).

## Decision (provisional, for playtesting)

**Civilians**

- Civilians are not in the initiative round. They act in one civilian phase at the end of each round (ADR 0003).
- A civilian stands still unless the squad orders it to evacuate. (Replaced: civilians now flee hazards, see the amendment below, and shoppers wander near their stall, ADR 0014.) Evacuating costs 1 AP from an adjacent squad unit (`EVACUATE_AP`); enemies cannot order it.
- An evacuating civilian walks up to 2 tiles per civilian phase (`CIVILIAN_STEPS`) toward the nearest map edge, in a straight line, and leaves the map from an edge tile. A cell it cannot stand on (ADR 0007) or anyone in the way stops it for that phase. Routing around obstacles with pathfinding comes later.
- Units cannot walk onto a civilian's tile. Civilians can suffer accidental injuries, bleed out and receive first aid under [ADR 0028](0028-rules-consistency-fixes.md#implementation-status). They cannot be shot at directly. A stun baton can knock one out, which counts as deliberate harm ([ADR 0027](0027-unconscious-bleeding-out-and-captives.md)).

**Witnesses**

- Every creature counts as a horror, turned Windows included (ADR 0035). Seeing a human or hearing gunfire alone never creates a witness.
- Civilians look on deployment, on press arrival and after accepted actions. A witness retains that awareness after evacuation.
- Ordinary citizens count against citywide secrecy; faction personnel are counted per faction they report to. Witnesses do not move standing in the prototype: secrecy belongs to the city layer.
- Line of sight is `sim::los::has_line_of_sight` (ADR 0007).

**Standing change**

One change, for the faction whose district the mission is in:

`change = outcome bonus - (that faction's collateral / tolerance)`

- Outcome bonus: +10 for a squad win, -10 for a loss, 0 while unfinished.
- Tolerance (collateral value per point of standing lost): 50 if the faction requested the mission, 20 if the agency came uninvited (design doc: a requesting faction tolerates more damage).
- Other factions' collateral is tallied and shown, but does not move standing yet.

## Reasons

- Standing-still civilians keep the civilian phase cheap and predictable while the rest of the battle is grey-box; panic and fleeing can come with playtesting.
- Deployment sightings mean the first attack cannot erase an initial sighting.
- A single formula with named constants is easy to read on the results screen and easy to tune.

## Open

- Whether witnesses should also cost standing with the faction whose personnel saw it.
- Civilian panic and fleeing, and how civilian harm feeds the tally.
- ~~Whether the mission context belongs in `SimState`~~: `SimState::mission` now carries the district heat; the district owner and request are still a `MissionContext` parameter of `mission_report`.

## Amended (2026-12-11): civilians flee chaos, toward map exits

Agreed with Clement on 2026-12-11. Built on 2026-12-11; see "Implemented" at the end of this amendment.

**Exit points.** Each map defines exit tiles (street ends, stairwells out, transit doors) as map data. Civilians leave the mission only from an exit tile, not from any edge. Evacuation and fleeing both head for an exit.

**Fleeing.** In the civilian phase, before surfaces tick, a civilian within 2 tiles (`FLEE_RADIUS`) of fire, electrified water or flood water flees on its own, without an order or AP. It keeps fleeing until it leaves the map.

- A fleeing or evacuating civilian moves up to 2 tiles per civilian phase (`CIVILIAN_STEPS`) along a path to the nearest reachable exit (`sim::path`), never entering a hazard cell. This replaces the straight-line walk above.
- Ties between exits or paths break by a fixed order (lowest cell index), so replays stay deterministic.
- If no exit is reachable without crossing a hazard, the civilian moves away from the nearest hazard instead, or stays put if it cannot.
- Fleeing civilians can still see horrors after moving.

**Why.** Civilians standing in a fire read as broken. Fleeing also makes chaos a double-edged cover-up tool: a fire can clear a street before the horror shows itself, at a cost in collateral and scrutiny (ADR 0012), but a panicking crowd goes where it wants and may run into view. Exits make the map's shape matter: an exit blocked by fire, flooding or a cordon traps civilians where they can see.

**Open.**

- Whether fleeing becomes the dominant way to avoid witnesses. Needs playtesting.
- Optional link to scrutiny: each civilian who flees chaos and exits adds scrutiny, in place of "+1 per round a fire burns" (ADR 0012). A fire in an empty building would then draw little notice. Not adopted yet.
- Whether civilians also flee from enemies and gunfire. (Enemies: answered in the review below. Violence and noise: ADR 0025, agreed 2026-12-16.)
- Whether hazards can harm civilians caught in them; civilian harm still waits for area damage.

**Implemented (2026-12-11).**

- Exits are map data: `TileGridBuilder::exit` lists them, and `TileGrid::is_exit` answers for a cell. A map that lists no exits treats every edge tile as one, so older maps and tests keep working. The prototype map lists four, one in the middle of each ground-level edge. The replay hash covers exits only when a map lists some, so the prototype's golden hash changed and the others did not.
- `Movement::Fleeing` joins `Staying` and `Evacuating`. The civilian phase first marks civilians within `FLEE_RADIUS` of a hazard on their level, then moves every fleeing or evacuating civilian in id order.
- Hazards are fire, electrified water and flood water. Routes are breadth-first over `path::neighbours`, counted in tiles, not AP cost (rubble costs a civilian one step like any floor). They avoid hazards, units and other civilians.
- A civilian standing on an exit leaves, which uses one of its steps.
- Two civilian tests changed because the straight-line walk is gone: an evacuee now routes around a unit or a wall instead of waiting behind it.


## Review (2026-12-12)

Accepted by Clement on 2026-12-12, with these rulings on the open points:

- **Witness range.** Civilians witness only within the same sight range as units (`SIGHT_RADIUS`, ADR 0013), not at any distance. One sight rule for everyone, and distance becomes a cover-up tool. The range is 8 for the first playtest (ADR 0013). Built 2026-12-12: `Crowd::notice` uses `fog::sees`, the units' rule, so a civilian also sees only on its own level, as units do.
- **Witnesses do not cost standing.** They count against secrecy only; collateral alone moves standing, so nothing is counted twice (ADR 0012). Revisit when the city layer has secrecy.
- **Civilians who see a horror flee.** A civilian who becomes a witness flees to the nearest exit, by the same rules as fleeing a hazard. Gunfire alone does not make civilians flee for now. Built 2026-12-12: a staying bystander who becomes a witness switches to `Movement::Fleeing`; one already evacuating keeps evacuating, and the press stays to film. Tests: `a_civilian_who_sees_a_horror_flees_to_an_exit`, `gunfire_alone_does_not_make_civilians_flee`, `an_enemy_beyond_sight_range_makes_no_witness`.
- **Scrutiny from fleeing civilians stays open** until playtesting; fire keeps its +1 a round (ADR 0012).
- **The standing formula stays**, with its numbers as placeholders.

## Proposed amendment (2026-12-17)

ADR 0035 adopts ADR 0028 section 1. People caught in a hazard run out through it since 2026-12-23, and evacuation orders reach diagonally since 2026-12-24.
