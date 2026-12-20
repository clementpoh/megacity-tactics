# 0014: Idle civilians and patrolling enemies (provisional)

- Status: accepted (Clement, 2026-12-12; see "Review" at the end)
- Date: 2026-12-12

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Playtesting showed that nothing moves unless something is burning or ordered. Market shoppers stand still for the whole mission, and enemies that cannot see the squad end their turn (ADR 0013), so the map looks dead from turn one. The design doc asks for civilians who flee and enemies who act, but it does not say what an idle civilian or an unaware enemy does. This decision fills that gap. It does not change any other rule.

## Decision

Prototype rules, named constants in `crates/sim`:

**Shoppers keep to their stall.** A public civilian may be given a home cell. While it is staying (not evacuating, not fleeing), it wanders: on each civilian phase it may step to one floor cell within `ROUTINE_RADIUS` = 2 steps (Manhattan distance, the same metric as the flee and press radii) of its home, on the same level. It never leaves that radius and never steps onto a unit, another civilian or a hazard. Its routine does not change its awareness, so a shopper who has seen a horror event remains a witness. Fleeing and evacuation take priority over the routine, as they do now.

**Passers-by stay still.** Civilians without a home cell keep their current behaviour. Giving them routes along the streets is a later decision.

**Enemies patrol when they have no lead.** Under [ADR 0038](0038-campaign-pressure.md) an enemy without a sighting or recent lead returns toward its beat one step at a time. Once back on the beat it moves one step per turn along a fixed beat: a list of cells on its own level, walked in order and reversed at each end. It is not a routed walk, so it does not need the search. The beat is data in the prototype map. As soon as the enemy sees a squad unit (ADR 0013), the approach rule takes over again and the beat is not used.

Patrol steps cost ordinary AP and must be legal under `Battle::check`, as every other move is. If the next beat cell is blocked, the enemy waits for the next turn rather than stepping elsewhere.

**Determinism.** Both behaviours are functions of the state and the fixed home cells and beats. The state gains the home cells and beats (so the replay hash covers them); no random choice is made.

## Reasons

- Shoppers that move a little within their stall read as people shopping, and keep the market's shape, so the player still knows where the stalls are.
- Patrols give enemies a position that changes every turn, so the player can plan around them, without changing the rule that enemies only target what they can see.
- Using fixed home cells and fixed beats keeps replays exact and makes both behaviours testable.

## Consequences

- `Civilian` gains an optional home cell. `Unit` (enemies only) gains an optional beat and a position in it.
- The replay state and its hash change, so the golden snapshots need reviewing.
- Enemies that patrol can walk into a squad's view, which makes the fog matter earlier.

## Open

- Whether passers-by should walk routes along the streets.
- Whether shoppers should react to the squad (for example, step back from a unit that walks close).
- Whether a patrol should resume its beat after it has seen and lost the squad, or restart it.

## Review (2026-12-12)

Accepted by Clement on 2026-12-12 as written, with the numbers as placeholders.
