# 0013: Fog of war and enemy sight (provisional)

- Status: accepted (2026-12-12; see "Review" at the end)
- Date: 2026-12-12

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

The whole map is visible from the first turn, for the squad and the enemy alike. The enemy picks its target by distance across every unit on the map, with no check that it could see that unit. The design doc asks for "line of sight that can't be trusted" and "enemies only some soldiers can see" (Tactical layer), and ADR 0007 already defines what blocks sight. What is missing is who can see what, and what the player is shown.

Witnesses and fleeing civilians depend on this too: a monster should only frighten a civilian that can see it. That is a later decision (ADR 0008's open list); this one sets the sight rules they will use.

## Decision

Prototype rules, named constants in `crates/sim`:

**Sight.** A unit sees every cell it has line of sight to (`los::has_line_of_sight`, ADR 0007 and ADR 0010 steam rules) within `SIGHT_RADIUS` = 8 steps (6 until the review below), counted as the greater of the x and y distance on one level. Sight does not pass a level change except as ADR 0007 allows.

**Squad vision.** The squad's visible set is the union of what its units see. A cell the squad can see now is *visible*.

**Memory.** A cell that was visible at some point stays *remembered*: its terrain, walls and surfaces stay drawn as last seen. Units and civilians are shown only on visible cells. A remembered cell shows no enemy, and the last-known position of a unit is not shown, except a contact marked by a [Spotter](../design/knacks.md).

**Enemy sight.** Direct targeting requires personal sight or a turned Window sharing sight. [ADR 0038](0038-campaign-pressure.md) lets standard enemies exchange fresh observations locally. A remembered location can guide a search for three rounds. Moving out of sight leaves that location behind.

**Civilians** keep their present behaviour (they look before and after each command, ADR 0008) and are not changed here.

## Reasons

- The sight check already exists and is tested; the new rule is a radius over it, so the cost stays low.
- Memory of terrain keeps the map readable while enemies are hidden, which is the usual trade in tactical games with fog.
- Using the same radius for both sides keeps the rule symmetric and the game fair to test, so any change to it is one constant.

## Consequences

- `battle` gains a function that computes the squad's visible set; `enemy_ai` filters its targets through it. The replay state does not change: visibility is derived from positions and walls, so the state hash stays the same.
- The game shows only visible units and remembers terrain. This needs a per-cell memory in the game (not the sim): it is presentation state, like `View`, and it is rebuilt from the replay.
- With no current sight, enemies investigate recent evidence or return to their patrol.

## Open

- Whether the squad can see into the level above, and whether a unit sees further up or down than one level.
- Whether enemies should have a larger or smaller radius than the squad (for example, to make a monster in the dark more dangerous).
- Whether an enemy that has seen a unit should remember its last position for a few turns.
- Whether steam and smoke should hide a unit from its own side (ADR 0010 says they hide from sight in general).

## Review (2026-12-12)

Accepted by Clement on 2026-12-12. On how far anyone sees, the options were one shared radius, walls only with no radius, different ranges by role, and a range set by light. Clement chose:

- **One shared radius for now.** Squad, enemies and civilians (ADR 0008 review) all use `SIGHT_RADIUS`, raised from 6 to 8 for the first playtest. On the 24 x 24 prototype map, 6 covers a 13 x 13 box (169 of 576 cells, about 29%) and 8 a 17 x 17 box (289 cells, about 50%). Built 2026-12-12: `fog::SIGHT_RADIUS` is 8, and civilians witness through `fog::sees` (ADR 0008).
- **Light-based range is the later direction**: shorter in dark or steam-filled areas, longer under the dome's daylight, once maps carry lighting data.

## Proposed amendment (2026-12-17)

ADR 0028 (proposed) amends this record: section 6 (enemies hear noise and turn toward it). Built 2026-12-20.

## Amendment (2026-12-24): bodies and dropped gear stay

Clement decided on 2026-12-24 that the dead and dropped equipment stay on the floor. Bodies lie where they fell until the mission ends. A body or item the player has seen stays drawn after its cell goes out of sight, as last seen, like the terrain. The living are still shown only on visible cells, and a death nobody saw is not shown until the squad looks there.

A body is only a picture. It does not block movement, sight or shots, and nobody can target it.
