# 0011: Diagonal movement and quarter-point AP (provisional)

- Status: accepted (2026-12-12, with diagonal attacks; see "Review" at the end)
- Date: 2026-12-11

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Playtesting felt wrong with four-way movement. Phoenix Point (from memory, and a source we could not fetch) costs diagonal steps by Euclidean distance, which is about 1.41 AP on a square grid. ADR 0003 fixed AP as whole points, so a diagonal would have to cost 1 (free, too cheap) or 2 (too dear).

## Decision

**Units.** AP is stored in quarter-points: 1 AP is 4 units (`ap::UNITS_PER_AP`). Turn grant, cap, and costs are all in units, so every value is exact in integers. The sim crate keeps its no-floats rule.

**Costs.**
- Straight step, on a level or onto stairs: 4 units (1 AP).
- Diagonal step on one level: 6 units (1.5 AP), a rounded √2 chosen so that it is exact in quarters.
- Attacks and evacuation: unchanged in whole AP (2 AP and 1 AP), so they keep their meaning.

**Movement.** The eight neighbours on one level are reachable. Stairs still link levels with a straight step.

**Corner rule.** A diagonal step is refused when both cells beside it are walls, the same corner ADR 0007 refuses for sight. One wall alone does not block it.

**Attacks stay orthogonal.** An attack still needs an orthogonal neighbour; only movement gets diagonals. (Replaced by the review below: attacks may be diagonal.)

**Display.** `Battle::reach` is a cost-ordered search over the same move rule, so the reach display shows exactly the cells the game accepts, with the AP left there rounded down.

## Reasons

- The diagonal feel comes from cost, not from geometry: 1.5 AP is close to √2 and keeps three diagonals inside a 4-AP turn with a leftover quarter.
- Quarter-points keep integer arithmetic, so replays and the state hash stay exact.
- The corner rule matches sight, so one rule explains both.

## Consequences

- The state hash covers the pool in quarter-points. Two golden hash pins moved; their collateral and report behaviour did not.
- `Battle::ap` still returns whole AP for the HUD and the AI thresholds; `ap_units` gives the exact pool.
- `ap::Ap::from_units` and `Battle`'s search-only helpers exist for `reach`. They are called only on a clone inside the search, never by a command.

## Open

- Whether 1.5 is the right diagonal cost, and whether a diagonal should cost more when it is the last step a unit can afford.
- Whether attacks should be possible diagonally.
- Phoenix Point's exact rule, which we could not verify from its guide.

## Review (2026-12-12)

Accepted by Clement on 2026-12-12, with one rule change: **attacks may be diagonal** too, under the same corner rule as movement (refused when both cells beside the diagonal are walls). Moving diagonally but attacking only orthogonally would read as a bug. The 1.5 AP diagonal stays a placeholder. Built 2026-12-12: `battle::in_melee_reach` decides reach for unit and part attacks, the enemy AI attacks a diagonal neighbour rather than stepping round it, and a click on a diagonal enemy or wall attacks it. Evacuation orders still need an orthogonal neighbour, since the review ruled on attacks only. (They reach all eight neighbours since 2026-12-24.)

## Proposed amendment (2026-12-17)

ADR 0028 (proposed) amends this record: section 11 (every neighbour action uses the eight neighbours). Built 2026-12-24.
