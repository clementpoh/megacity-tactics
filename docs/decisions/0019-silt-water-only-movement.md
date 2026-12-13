# 0019: Silt: water-only movement and death in live water (provisional)

- Status: proposed
- Date: 2026-12-13

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR.

## Context

ADR 0018 and `docs/design/enemies.md` name Silt as the first roster enemy to build: small act 2 swarmers that rise from flood water, move only through it, come in numbers and die fast, and that electrifying the water clears. Every unit moves by the same rule today (ADR 0007): any floor, rubble or stairs, whatever its surface. Clement asked on 2026-12-13 for the code the roster needs.

## Decision

Prototype rules, in `crates/sim/src/silt.rs` and `battle.rs`:

- **Unit kinds.** A unit has a kind, `Standard` or `Silt`. Every existing unit is `Standard` and its rules are unchanged.
- **Water-only movement.** A Silt can step only into a flooded cell (water or electrified water), on top of every ordinary movement rule. Any other step is refused with its own reason (`NeedsWater`). A Silt on dry ground can still attack, but it cannot move except into water.
- **Live water kills.** After every accepted command, any Silt standing in electrified water dies. That covers a Silt stepping in, a conduit cut into its water, and the environment phase. If the dying Silt was the active unit, the next unit's turn starts.
- **Fragile.** `SILT_HP` equals one ordinary attack's damage.
- **Enemy AI.** A Silt's route search treats dry cells as blocked (except the target's own cell), so it approaches through water and waits at the water's edge.
- **Witnesses** are unchanged: a Silt is an enemy, so it is a horror event in view (ADR 0008).
- **Replay hash.** A unit's kind is written only when it is not `Standard`, so existing hashes and golden snapshots do not change.

## Reasons

- Kind is an enum, not a flag, so the next roster rules (Windows, flying) add variants instead of booleans.
- Killing outright, rather than knocking down (ADR 0009), is what makes electrifying the water a street-clearing verb, as the roster intends.
- Checking after every command keeps one rule for all three ways water becomes live, and it reuses the turn hand-off that ending a turn already uses.

## Consequences

- No Silt is on the prototype map yet, so nothing changes in play until a map places some.
- Not built: Silt rising from flooded cells (spawning), swarms resolving their turns as one group in the game's pacing, and a distinct marker in the view (Silt shows as an ordinary enemy).

## Open

- Whether Silt should spawn when a water main bursts, how many, and where.
- Whether water that drains or turns to steam should strand Silt or kill them.
