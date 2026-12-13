# 0019: Facing and sight arcs (provisional)

- Status: proposed
- Date: 2026-12-13

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here.

## Context

ADR 0013 gives every unit the same all-round sight, and the design asks for flanking and fronts (`docs/design/enemies.md`: "armoured in front", "flank" as a weakness). Neither can act with no direction to act on. A scoping run counted nine tests that depend on all-round sight, so the change is bounded, but it is a change to a shared rule.

## Decision

**Facing.** Each unit has a facing: one of the eight directions (`Facing`). A unit's facing is stored, not derived from its last move, so a unit that holds position keeps its front.

**Turning.** A unit changes facing with `Command::Turn { unit, facing }`, which costs `TURN_AP` (1 AP) and is refused when the unit has no AP. Turning does not move the unit.

**Default.** A unit created without a facing keeps all-round sight (`Facing::All`). Existing units and tests are unchanged until a unit is given a facing, so the nine tests stay as they are until their scenarios set one.

**Sight arcs.** A unit with a facing sees only the cells in its front arc: the facing's own direction and the two directions either side of it, plus the two directions beside those (five of the eight directions). A 90 degree arc would cover only three directions, which is lopsided on an eight-way grid, so the arc is the front half-plane. The radius (`SIGHT_RADIUS`) and the line-of-sight rule are unchanged.

**Flanking.** An attack on a target from outside the target's front arc counts as a flank. A flank does double damage, `FLANK_DAMAGE_MULTIPLIER` = 2. Attacks from the front are unchanged.

**Enemies.** Enemy units use the same sight arcs. An enemy's facing turns toward the squad unit it approaches, at no AP cost, when it takes its first step toward it.

## Reasons

- A stored facing lets a unit hold a front, which a derived facing cannot.
- A default of all-round sight keeps every existing scenario and golden hash unchanged until a scenario asks for an arc.
- Flanking as a damage bonus, not a reach change, keeps attack reach (ADR 0011) the same for every unit.

## Consequences

- `Unit` gains a facing. The state hash writes it only when it is not the default, so existing hashes do not move.
- The golden report changes only where a unit with a facing sees something; the placeholder scenarios are unchanged.
- The nine all-round tests (listed in the PR that adds this ADR) keep all-round units until they are updated deliberately.

## Open

- Whether the front half-plane (five directions) is right, or a narrower front of three directions (sight behind a unit is blocked either way).
- Whether an enemy turns at no cost, or pays `TURN_AP`.
- Whether steam, smoke or a closed door blinds an arc, as the roster suggests for Windows.
