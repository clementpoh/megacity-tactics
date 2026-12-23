# 0020. Silt movement, drying and live water (provisional)

- Status: proposed
- Date: 2026-12-13

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR.

## Context

The original roster placed Silt in Act 2 as fragile swarmers confined to flood water. The first prototype used that restriction to distinguish them from ordinary units under ADR 0007. A single dry tile could contain the entire encounter, so the amended rule allows short excursions onto land. The [enemy guide](../design/enemies.md) separates current behaviour from proposed variants. Silt now appear from the first mission ([ADR 0018](0018-non-human-enemy-roster.md), amended 2026-12-23).

## Decision

Prototype rules, in `crates/sim/src/silt.rs` and `battle.rs`:

- **Unit kinds.** The movement and drying rules apply to `UnitKind::Silt` only. Other unit kinds retain their own movement rules.
- **Amphibious movement (amended 2026-12-22).** Price the destination. Water costs the normal step. Dry cells cost twice the normal step, including diagonal and rubble costs. Walls, closed corners, stairs and occupancy still use the usual rules. Attacks are unchanged.
- **Drying.** Count completed turns for each Silt. The first dry finish warns the player. The second consecutive dry finish kills the Silt. A skipped turn counts. Delay merely suspends the turn. Water contact clears the count immediately, even if a pipe floods the tile between turns or the creature crawls back onto land in the same turn. Draining a tile starts no countdown until its occupant finishes a turn there.
- **Live water kills.** After every accepted command, any Silt standing in electrified water dies. That covers a Silt stepping in, a conduit cut into its water, and the environment phase. If the dying Silt was the active unit, the next unit's turn starts.
- **Fragile.** `SILT_HP` equals one ordinary attack's damage.
- **Enemy AI.** Prefer cheap wet routes to a cell within reach of the target. Avoid live water. A Silt that finished a dry turn, or is stranded without a target or lead, seeks reachable water first. It may attack from there. With no way back it can still pursue prey.
- **Witnesses** are unchanged: a Silt is an enemy, so it is a horror event in view (ADR 0008).
- **Replay.** The hash includes a nonzero dry count. Campaign journal v21 and tactical recording v22 store `amphibious_silt` on the attempt layout. Earlier attempts without that field retain water-only movement and no drying, including when resumed.

## Reasons

- A single strip of dry floor used to contain a whole pool. The crawl lets a Silt cross that strip while giving an agent on dry ground time to escape.
- Killing outright, rather than knocking down (ADR 0009), is what makes electrifying the water a street-clearing verb, as the roster intends.
- Checking after every command keeps one rule for all three ways water becomes live, and it reuses the turn hand-off that ending a turn already uses.

## Consequences

- The prototype mission places one Silt in standing water beside the utility spine and draws it with a distinct low silhouette.
- Not built: Silt rising from flooded cells (spawning) and swarms resolving their turns as one group in the game's pacing.

## Open

- Whether Silt should spawn when a water main bursts, how many, and where.
- A [wet-trail variant](../design/enemies.md#wet-trail-variant-proposal) remains a proposal. Ordinary Silt leave the grid unchanged.
