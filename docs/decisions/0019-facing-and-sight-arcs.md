# 0019: Facing and sight arcs (provisional)

- Status: proposed
- Date: 2026-12-13

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here.

## Context

ADR 0013 gives every unit the same all-round sight, and the design asks for flanking and fronts (`docs/design/enemies.md`: "armoured in front", "flank" as a weakness). Neither can act with no direction to act on. A scoping run counted nine tests that depend on all-round sight, so the change is bounded, but it is a change to a shared rule.

## Decision

**Facing.** Each unit has a facing: one of the eight directions (`Facing`). A unit's facing is stored, not derived from its last move, so a unit that holds position keeps its front.

**Turning.** A unit changes facing with `Command::Turn { unit, facing }`. A turn costs half an AP (`TURN_UNITS`, two quarter-points), and does not move the unit. Changed 2026-12-14: first free, then half an AP. Free turns let one unit see every direction in one turn (a full sweep revealed all 289 cells in a probe), so a turn must cost something. Half an AP means a full sweep is 4 AP, which fits in one 4-AP grant, so a unit can still turn all round in one turn if it spends the whole turn doing it; this is the value to revisit. A unit also faces the way it moves: a successful step sets its facing to that step's direction, so units turn naturally as they walk. It faces what it acts on too: an attack (hit or miss), a wall attack or an evacuation order turns the actor toward the target, at no extra cost, once the action is accepted. A refused action changes nothing. A unit that stands still keeps its front until it turns.

**Default.** A unit created without a facing keeps all-round sight (`Facing::All`). Existing units and tests are unchanged until a unit is given a facing, so the nine tests stay as they are until their scenarios set one.

**Sight arcs.** A unit with a facing sees only the cells in its front arc: the facing's own direction and the two directions either side of it, plus the two directions beside those (five of the eight directions). A 90 degree arc would cover only three directions, which is lopsided on an eight-way grid, so the arc is the front half-plane. The radius (`SIGHT_RADIUS`) and the line-of-sight rule are unchanged.

**Flanking.** A melee attack on a target from outside the target's front arc is a flank. A flank adds `FLANK_HIT_BONUS` (20) to the attack's hit chance, out of 100, capped at 100 (Clement: raise hit chance, a bit more but not double; melee only, not ranged). Damage is unchanged. A target with no facing (`All`) has no front and cannot be flanked.

**Hit chance.** Melee attacks roll on the seeded RNG in `replay::apply`, against `hit_chance` (the attacker's position and the target's facing). `Battle` never draws a number: `Battle::apply_with_hit` takes the decided hit. `BASE_HIT_CHANCE` is 100, so every attack still lands and play does not change until a lower base is chosen. Later, accuracy will come from each unit's stats (Clement), and the base becomes an input to it.

**Enemies.** Enemy units use the same sight arcs (built). An enemy never turns toward a unit it cannot see, so enemies keep the facing they start with. This keeps ADR 0013's "enemies share no information" rule unchanged, and gives flanking meaning: the squad can get behind a fixed front. Each enemy's starting facing is set deliberately in the prototype map, not left at the default. If playtesting shows enemies feel stuck, a blind enemy noticing a unit behind it is a separate later decision.

## Reasons

- A stored facing lets a unit hold a front, which a derived facing cannot.
- A default of all-round sight keeps every existing scenario and golden hash unchanged until a scenario asks for an arc.
- Flanking as a hit-chance bonus, not a reach change, keeps attack reach (ADR 0011) the same for every unit.

## Consequences

- `Unit` gains a facing. The state hash writes it only when it is not the default, so existing hashes do not move.
- The golden report changes only where a unit with a facing sees something; the placeholder scenarios are unchanged.
- The nine all-round tests (listed in the PR that adds this ADR) keep all-round units until they are updated deliberately.

## Open

- Whether the front half-plane (five directions) is right, or a narrower front of three directions (sight behind a unit is blocked either way).
- Whether a blind enemy should notice a unit behind it and turn toward it. Deferred until playtesting shows enemies feel stuck; it would change ADR 0013's "enemies share no information".
- The base hit chance, and the flank bonus once the base is below 100.
- Decided 2026-12-15, to build later as presentation: a missed attack shows a "Miss" callout (wording fixed now). Each unit's health is drawn as pips, one per fifth of its maximum HP rounded up, so the squad (10 HP) and enemies (8 HP) show 2 pips and Silt (4 HP) shows 1. A rule for pips is a number, not a rule, so it can change without a new record.
- Whether steam, smoke or a closed door blinds an arc, as the roster suggests for Windows.

## Proposed amendment (2026-12-17)

ADR 0028 (proposed) amends this record: section 4 (a flank ignores armour) and 6 (a blind enemy turns toward noise). Until it is accepted, the text above stands.
