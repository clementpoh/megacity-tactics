# 0055: Collapse, and furniture and glass that break easily

- Status: accepted 2026-12-24 in outline, built. The details under "Details chosen while building" are proposed
- Date: 2026-12-24

Numbers in this record are tunable placeholders. Changing one needs no new ADR.

## Context

[ADR 0004](0004-tile-destruction-on-3d-grid.md) says that unsupported floors collapse by rule, and that parts have support information. Neither was built. A bed, a glass wall and a concrete wall all took 20 HP, so five carbine rounds each, although the design says that glass shatters and concrete holds. Hospital beds were made of glass and did not burn.

Clement, 2026-12-24: "beds and chairs and other props should be quite easy to destroy, make glass etc easy to destroy, at least compared to concrete. Things should fall as well, can you build that?"

## Options for support

1. **Each floor needs something under it.** Simple, but every walkway in the game spans several open tiles, so most would fall at the start.
2. **A limited span.** A floor may reach a set number of tiles from a support. More realistic, but the player would have to count tiles, and existing decks break any small limit.
3. **Joined to something that stands** (chosen). A floor stays up while it is joined, through other floors on its level, to a tile with a wall or stairs directly below. The player can see the rule on the map: cut a walkway loose and it falls.

## Decision

- **Furniture and glass break easily.** Concrete keeps its strength, so what a wall is made of matters.
- **Beds and sofas are wood and cloth**, so they burn.
- **A raised floor can be destroyed, and leaves a hole.** Explosions, fire on wooden floors, and falling debris do it. Shots and melee still cannot aim at a floor.
- **A raised floor with nothing holding it up falls**, with everything and everyone on it. They fall under the one falling rule in [ADR 0036](0036-interactive-terrain-forced-movement-and-falling.md).
- **Falling debris hurts whoever it lands on** and leaves rubble.

| Part | HP | Carbine rounds (4 damage) |
| --- | ---: | ---: |
| Glass wall, glass furniture | 4 (`GLASS_HP`) | 1 |
| Wooden furniture, beds, sofas | 6 (`WOOD_PROP_HP`) | 2 |
| Other furniture | 8 (`PROP_HP`) | 2 |
| Raised metal floor | 10 (`DECK_HP`) | not a target |
| Wooden wall | 10 | 3 |
| Concrete wall, metal shutter | 20 | 5 |

## Details chosen while building

- **What bears a floor.** Walls, stairs and doorways, open or shut. Furniture and rubble do not. A folded bridge or an open hatch still joins its two sides.
- **What the map starts with stands.** A floor that nothing held up when the mission began hangs from the building above it. None of the 958 sections has one.
- **The ground never falls**, and stairs cannot be destroyed, so a squad can always leave a level.
- **Blasts.** A blast that damages parts also damages the raised floors it covers. A gas tank (10) therefore blows a hole in a metal walkway. Rubble on a raised floor gives way at once.
- **Breaching charges** can be set on a raised floor beside the agent or under them. They go off at the start of the agent's next turn, as on a wall.
- **Falling furniture** takes the same damage as a person falling that far: 2, 6 or 12 HP for one, two, or three or more levels. A crate that has HP left lands whole if there is room. Otherwise it smashes, and a tank or barrel lets out what it holds where it lands.
- **Debris** does the same damage to one part or person directly below, then covers bare ground as rubble. It never covers an exit, a control or water.
- **The unconscious die if they fall.** Bodies, dropped gear, evidence and charges come to rest below.
- **Collateral.** A floor or prop that falls and smashes is charged once to whoever owns it, like any destroyed part.
- **Forecasts.** The targeting panel and the marked tiles show how many tiles would collapse and who would fall. They use floors in sight and floors that are as the squad last saw them. A floor nobody has looked at is taken to stand and to hold its neighbours up, so the panel can stay silent about a collapse nobody could have foreseen. An order that would drop a floor with a civilian on it or under it asks for a second click, like any blast.

## How fragile the maps are

Each wall and raised floor tile was broken on its own, in every section with more than one level (843 of 958), on 2026-12-24:

- **No single wall brings a floor down.** 56,760 walls were tried. It takes several.
- **A charge on one floor tile usually only makes a hole.** That was so for 67,560 of 70,229 tiles. Of the rest, 2,668 also cut loose one to seven more.
- **The office deck in Market hall is the exception.** All of it hangs on the landing at the top of its stairs, so one charge there drops the other 55 tiles. It stays that way until Clement decides otherwise.

## Older recordings and saves

Recordings and saves from before this rule keep their sturdy furniture and floors that never fall. A new recording stores `collapses`. The old maps are restored part by part, and a test pins their hash over every section.

## Consequences

- One charge or gas tank can cut an enemy off, open a way down, or drop the squad's own route home.
- Glass walls stop being cover once anyone fires at them. [ADR 0023](0023-ranged-combat-cover-and-watch.md) already sends misses into cover, so a firefight in the hospital opens it up quickly.
- A cell still holds one part. A wall or piece of furniture on an upper floor reads as including the slab under it, so breaking it leaves rubble to stand on. The floor and content split planned in [ADR 0007](0007-line-of-sight-and-movement.md) was not needed.
- Water still does not pour through a hole ([ADR 0010](0010-surfaces.md)), and a tank's blast still stays on its own level.
