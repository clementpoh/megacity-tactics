# 0041. Multi-tile creatures

- Status: accepted for the prototype
- Date: 2026-12-20

## Decision

The Stoker in new campaign cases and the large field study occupies a fixed 2×2 square on one deck. The minimum x and y identify its anchor. Keep one identity, turn, health pool, organ, reaction trigger and progress award. Use the nearest clear square on the patrol's deck at dispatch. If none fits, retain the original single-cell encounter. Preserve existing studies and recorded deployments.

Only cardinal steps fit this body. Check every destination cell, allow overlap with the old footprint and charge once at the cost of the most expensive entering cell. Never use a single stair or lift to move the body. Avoid hazards, walk around obstructions and use the ordinary part attack to open a route through a wall or prop if no clear route reaches the goal. Shoves and blast displacement cannot move it. A blast affects a unit once, even if it touches several cells.

Any visible corner shows the creature. Keep terrain fog separate. Count distinct observers for organ discovery. A mark remembers one observed cell. Resolve a target by unit ID and choose the nearest cell in the acting agent's own sight, breaking ties by grid order. Apply the same cell to the preview, command, reaction and replay. Melee uses a reachable pair of cells. Water under any part cools the organ. Steam vents outside the footprint.

The separate study makes it possible to compare sizes without risking a campaign. Larger set pieces, body rotation and multi-deck travel are outside this first implementation.

## Replay

Campaign journals from v13 and tactical recordings from v14 record whether the encounter uses large placement. Older entries default to single-cell placement even after re-saving. A square body adds a size tag to the replay state. A single body retains its previous encoding. The standalone study selects its original or large layout from the recording before replaying commands.
