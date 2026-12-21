# 0017: Bases: one dug-out headquarters plus leased outposts

- Status: proposed
- Date: 2026-12-12

For the later staffing direction, see [ADR 0048](0048-bureau-personnel.md#what-this-changes). It replaces professional staff pools while leaving base expansion open.

## Context

Research costs money and staff, so it ties to the economy (ADR 0016). Clement asked whether the agency builds bases and whether staff live in them. The design only said the agency inherits an undercity headquarters and a sealed archive. The "fun to the end" principles warn against logistics busywork, and open-questions.md names "two games in one" as a risk.

Three shapes were considered:

1. **Apocalypse-style bases:** lease whole buildings across districts from faction landlords; staff live in them, landlords can evict, bases can be raided, and a base speeds response in its district. The most politics, and the most management.
2. **One headquarters only:** everything in the inherited office. Simplest, but base building carries no politics.
3. **The headquarters plus a few leased outposts.**

## Decision (proposed)

Clement chose option 3 on 2026-12-12 ("for now"):

- **The headquarters** is the founding-era office. It grows by digging down: unsealing or restoring rooms (labs, workshop, quarters, containment). Deeper rooms are older and larger but closer to the horror.
- **2 or 3 outposts** leased from factions speed research, manufacturing or recovery. Their landlord sees the work there (findings leak) and can evict the agency when standing drops.
- **Staff are pools.** Quarters cap headcount; scientists and engineers cost salaries; scientists take exposure from the unknown track. No individual needs.

Details are in README.md, "The player". Outpost count and examples are placeholders.

## Consequences

- Base building stays political through the outposts' landlords, without a building to manage in every district.
- The dig-down HQ gives the art strata (README.md, Tone) and the archive reveal a place in the base screen.
- Whether the HQ can be raided, and whether outposts affect response time in their districts, is left open.
- [ADR 0033](0033-city-sites-and-restoration.md) implements the headquarters restoration loop. Outposts and staffing are still proposals.
