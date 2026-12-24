# 0053: Gangs and private forces

- Status: the five groups and the Tallymen's front accepted 2026-12-24, the detailed rules proposed, not built
- Date: 2026-12-24

Numbers in this record are tunable placeholders. Changing one needs no new ADR.

## Context

Clement, 2026-12-24: "maybe we should have more criminal/gang/semi criminal/private military or private police organizations?"

The design already has undercity gangs hired for deniable raids, but none has a name. In the game a patrol is a group of anonymous gunmen, and inspecting one from day 6 names the faction that hired it. [ADR 0027](0027-unconscious-bleeding-out-and-captives.md) charges a day of questioning for the same fact.

## Options

1. **More major factions.** Each one adds a relationship with every other: 9 factions make 36 pairs, 10 make 45. Pax already fills the role of private police.
2. **Many thin names.** X-COM: Apocalypse lists [26 organizations](https://new.ufopaedia.org/Relations_(Apocalypse)) besides the player, three of them crime gangs. Names alone add no decisions.
3. **A few small groups, each with its own behaviour** (chosen).

## Decision

Agreed by Clement on 2026-12-24, in answer to a list of the five:

- **Five groups below the nine factions:** the Tallymen, Sumpers and Ferrymen, the private guards of Quiet Hours, and the mercenaries of the Old Garrison.
- **Each has one behaviour in a fight, one grudge and one usual client.** None has relationships to track.
- **The player sees the group, not who hired it.**

He then added "Also maybe a legitimate front of a criminal organization", and agreed to this answer the same day:

- **The Tallymen are a licensed lender on paper,** and the collectors are the same company after hours. The Bureau can deal with the lender openly until evidence ties it to the gang, then expose it or use it as leverage. There is no sixth group.

Proposed by Claude, and not confirmed:

- **The lender is called Evenhand Household Credit.** It lends to the Bureau, two of three pieces of evidence prove the link, and each choice after that has a price.
- **The client still pays for the kit** ([ADR 0022](0022-enemy-gear-and-procurement.md)). The kit becomes a clue, and the four kits and their days do not change.
- **A captive can be returned only after a statement names the client,** and a group pays its own ransoms. This would amend the owner rules in ADR 0027 that Clement confirmed on 2026-12-24.
- The grudges, usual clients, field rules, the Ferrymen's market and the order of building.

The full design is in [Gangs and private forces](../design/armed-groups.md).

## Consequences

- Five behaviours is a judgement, not a measured limit. Better equipped patrols already raised defeats, so each behaviour needs its own trial.
- Sumpers need the collateral tally to know who broke a part. Quiet Hours need enemies that leave the map, and Tallymen need enemies that can move a civilian.
- Missions saved by an earlier version must keep their anonymous patrols.
- "A private security firm" leaves the shortlist of minor organizations.
