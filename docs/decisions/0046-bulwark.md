# 0046. Bulwark field study

- Status: accepted for the prototype
- Date: 2026-12-21

## Decision

Try the [Amarant war-graft](../design/enemies.md#act-1-within) in an isolated study before changing campaign encounters. It shares the 2×2 movement, collision and targeting rules of [ADR 0041](0041-multi-tile-creatures.md). The agents start on opposite sides so passing the first turn shows how the same body looks to the second agent.

The gold plates cover the front half of the body, including the boundary. Measure from the centre of the occupied square to the attacking cell so choosing a different corner cannot change protection. Use the facing after movement or turning. A frontal hit spends the action and deals zero damage. The usual flank bonus applies in melee. The Bulwark has 8 shared HP.

The Bulwark alone is an exception to [ADR 0028](0028-rules-consistency-fixes.md) for ranged damage. Its plates protect it against all three shot modes, Guard and stray hits. Use the direction at impact, including after a step. Accuracy, cover, misses and scrutiny follow their usual rules. A blocked hit gives no hit credit or practice. The preview shows zero damage and keeps the chance to hit separate, since a miss can still damage a different target. Environmental effects bypass the plate.

Electrified water under any part of the body kills the graft. Use the existing water and conduit rules. Destroying the graft by any means adds 50 collateral to House Amarant once, on removal. Both numbers are provisional.

The standalone study uses tactical recording v15 with the site key `bulwark` and its own seed. No campaign journal is written. The new kind has its own encoding tag and existing kinds keep their previous values.
