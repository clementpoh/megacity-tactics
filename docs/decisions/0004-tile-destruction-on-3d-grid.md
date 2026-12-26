# 0004: Tile-based destruction on an authoritative 3D grid

- Status: accepted
- Date: 2026-12-10

## Context

Collateral damage is central to the game's politics, so destruction matters. Options ranged from breakable props only, through tile-based destruction (original X-COM, Apocalypse, Phoenix Point), to voxel or physics destruction (Teardown).

## Decision

- Maps are a 3D grid of modular parts: floors, wall segments and props.
- Each part has hit points, a material, an owner faction, an optional embedded city system (water, power, gas) and support information.
- Destroyed parts become rubble that persists as rough terrain or low cover.
- Unsupported floors collapse by rule, not physics ([ADR 0055](0055-collapse-and-easy-breaking.md)).
- Any part can be targeted directly. (Amended by [ADR 0055](0055-collapse-and-easy-breaking.md): shots and melee cannot aim at a floor.)
- The grid is the authoritative state. Pathfinding, line of sight and destruction read and write it; 3D visuals follow it.
- The grid is 3D from day one; maps usually have 2 to 4 levels.

## Reasons

- Tile destruction gives real tactical and political consequences at a cost a solo developer can afford.
- Voxel or physics destruction would complicate pathfinding, line of sight, AI and art far beyond scope.
- An authoritative grid keeps the simulation deterministic and testable.
- Retrofitting height into a 2D grid later would be a painful rewrite.

## Consequences

- Visuals are modular pieces snapped to the grid, swapped for damaged and destroyed variants.
- The camera and level-switching interface need early work; Phoenix Point's designer flagged verticality's interface as a hard problem.
