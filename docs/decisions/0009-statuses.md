# 0009: Statuses: burning, prone and knocked down (provisional)

- Status: accepted (Clement, 2026-12-12; see "Review" at the end)
- Date: 2026-12-11

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Divinity: Original Sin 1 makes the environment matter through status effects: a fire surface sets a unit on fire, and ice can knock a unit down so it skips turns. The design doc asks for status-affecting environments (Tactical layer, "Environment"), but does not say which statuses exist or how long they last. The prototype has no statuses yet, and its surfaces are still under review (PR #1, ADR 0006).

## Decision

Three statuses, applied per unit. Numbers are provisional and named constants in `crates/sim`.

- **Burning.** At the start of the unit's turn, it takes `BURN_DAMAGE` (2) and the status counts down one turn. It lasts `BURN_TURNS` (3) turns. A new burn does not stack, it refreshes the count.
- **Prone.** A short fall or a Vatborn throw can put a unit on the floor and cancel Guard. Automatically spend `STAND_AP` (1 AP) to rise on the unit’s own turn. After a drop, pay immediately if possible. Otherwise keep any fractional AP and stand when the next activation can pay. Knockdown or incapacitation clears prone, so recovery never costs both a skipped turn and a stand. Burning can coexist with either posture.
- **Knocked down.** The unit skips its turn: it gets no AP and no action, and the turn passes on. Each skipped turn counts one off, and when the count reaches zero the unit stands up at the end of that skipped turn (so it acts again on its next turn). The count is `KNOCKDOWN_TURNS` (1). A unit that is knocked down cannot act until it stands up.

Statuses are applied by commands (`Command::Ignite`, `Command::KnockDown`). Since ADR 0010, fire and electrified water also apply them.

No randomness: there is no saving throw. DOS1's saving throw is a candidate for later, on the seeded RNG.

## Reasons

- Statuses carry the environment's consequences without a full damage model.
- Fixed durations keep replays exact and tests simple.
- Applying statuses by command means the rules don't depend on the surface model still being decided.

## Consequences

- `Unit` gains a status list. The replay hash covers it.
- A burning unit can die at the start of its turn, which ends the battle the same way an attack does.

## Review (2026-12-12)

Accepted by Clement on 2026-12-12 as written, with the numbers as placeholders.
