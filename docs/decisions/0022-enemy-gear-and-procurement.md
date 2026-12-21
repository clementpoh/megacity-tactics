# 0022: Enemy gear and how the agency procures gear

- Status: proposed
- Date: 2026-12-13

## Context

ADR 0018 set the non-human roster: creatures escalate by kind, not stats. Clement pointed out (2026-12-13) that in X-COM enemy equipment changes too, and asked whether the agency can also procure gear legitimately. [Story](../design/narrative/story.md#research-and-technology) already says factions own human tech that the agency can license, trade for or steal, and that selling horror-derived tech spreads the horror.

## Decision (proposed)

Agreed in principle by Clement on 2026-12-13. The details are in `docs/design/enemies.md`, "Enemy gear".

- **People escalate by gear, creatures by kind.** Gear changes for human and half-human enemies only. One exception (ADR 0021, amended 2026-12-17): a turned Window keeps what the person was carrying and uses it badly. The horror never issues gear; Windows carry whatever the district's people carry.
- **Three sources of enemy gear:** faction issue (grows with that faction's power), the black market (what the agency sells comes back in enemy hands), and horror-derived kit in acts 2 and 3.
- **Every gear step adds a verb.** No damage-only tiers, in keeping with "Fun to the end".
- **The agency procures gear by license or purchase, by trade, or by theft or capture,** each with its own cost: funding and standing with supply that can be cut, findings that leak the truth, or no resupply and evidence against the agency.

## Options considered

- **X-COM-style damage tiers** (pistol, rifle, heavy) for enemies: familiar, but it is stat escalation, which "Fun to the end" rules out.
- **No enemy gear change:** simplest, but it loses the loot that feeds research and the link between the economy and the fight.

## Consequences

- Units need loadouts before any of this can be built; today every unit has the same melee attack. Each gear verb (smoke, breaching, electrifying, jamming) is a rule change with its own ADR when built.
- The city layer needs a record of what the agency has sold, so the black market can pass it on.
