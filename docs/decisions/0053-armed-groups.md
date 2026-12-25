# 0053: Gangs and private forces

- Status: the five groups and the Tallymen's front accepted 2026-12-24, the detailed rules proposed. Names, hidden clients, looks, and the behaviour of all five groups built, and the lender and the Ferrymen's market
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

He asked the same day for each group to have "iconography etc, and their own appearance too":

- **Each group has its own patch, clothes and headgear.** The patch is a stitched hexagon, so it never looks like a faction's seal. The designs are Claude's.

He confirmed one more rule by approving the change that built it:

- **A captive can be returned only after a statement names the client,** and a group pays its own ransoms. This amends the owner rules in ADR 0027 that he confirmed earlier that day.

Proposed by Claude, and not confirmed:

- **The lender is called Evenhand Household Credit.** It lends to the Bureau, two of three pieces of evidence prove the link, and each choice after that has a price.
- **The client still pays for the kit** ([ADR 0022](0022-enemy-gear-and-procurement.md)). The kit becomes a clue, and the four kits and their days do not change.
- The grudges, usual clients, field rules, the Ferrymen's market and the order of building.

The full design is in [Gangs and private forces](../design/armed-groups.md).

## First step built (2026-12-24)

- **Five names, no new behaviour.** The group is fixed at launch from the mission's seed. The usual client's group has weight `USUAL_WEIGHT` (3) against 1 for each other. The Old Garrison is available from `FULL_DAY` (14). Nobody raids their own usual client.
- **The scripted campaign cases have a group too,** because their captives already had an employer. The Morning Shift and the standalone trials do not.
- **The captive rules above are built as proposed.** One statement names the client for everyone on that raid, and still counts once it has been used.
- **Older saves keep the old rules.** Campaign journal 41 and tactical recording 36 record the group. The name does not affect the state hash, because it changes nothing in a fight yet.

## Quiet Hours built (2026-12-24)

- **They hold a place, never chase, keep the last shot for Guard, and walk out once at least half are down.** That is the behaviour in the agreed list, made exact. The full rules are in [Quiet Hours](../design/armed-groups.md#quiet-hours).
- **One of them guards the objective** (Claude's pick). With everybody at their starting places the script lost 1.4% of missions, and with all three at the objective 29.8%. One gave 12.8%, against 13.6% for an ordinary patrol. With the changes that merged by 2026-12-25, the figures are 7.8% and 17.0%.
- **Nobody holds a place on an office raid.** They came to take something ([ADR 0017](0017-headquarters-and-outposts.md)).
- **They walk to that place** instead of starting there, so missions already under way keep their starting positions.
- **Leaving is not a death.** The guard who leaves is no longer on the patrol, so the squad can secure the field or win a combat case. It adds nothing to the harm the press counts.
- **No new save version.** Enemy orders are already recorded, so an old recording replays the orders it was played with. A guard's place and who has left are worked out from those orders and are not in the state hash.

## Tallymen built (2026-12-25)

- **One of them takes hold of a civilian and walks to an exit. Bring the collector down and the person is free. Whoever leaves the map with them is missing, not dead.** That is the behaviour in the agreed list, made exact. The full rules are in [Tallymen](../design/armed-groups.md#tallymen).
- **They go looking for someone** (Claude's pick). In a first version the collector had to see a person first, and it happened in only 115 of 2,340 scripted missions (5%). Now it is 1,211 of 2,334 (52%).
- **A missing person costs the host's standing as much as a death,** 1 for each, and nothing else. Clement has not confirmed the price.
- **The collector is an enemy carrying a civilian,** under the rules agents already use for casualties: the same command, the same double movement cost and full hands. The person is awake, but cannot act until they are let go.
- **No new save version.** Enemy orders are already recorded. The list of people taken enters the state hash only when somebody is on it, so older recordings hash as before.

## Sumpers built (2026-12-25)

- **One of them breaks the water mains and the ordinary flooding rules do the rest.** That is the behaviour in the agreed list, made exact. The full rules are in [Sumpers](../design/armed-groups.md#sumpers).
- **The Bureau does not pay for what a gunman breaks on purpose** (proposed). A separate tally holds it, and the report shows it. The scrutiny from a burst main stays, because the public does not ask who did it.
- **Only deliberate blows are separated.** Stray shots by gunmen and walls smashed by creatures stay on the Bureau's bill. Both are in older recordings, so moving them would need a new recording version as well as a decision.
- **No new save version.** The separate tally enters the state hash only when it is not empty, and before this no gunman ever attacked a wall.

## Evenhand built (2026-12-25)

- **The Bureau can borrow, prove the link with two of three pieces of evidence, and then publish it, take it to the Reserve or keep quiet.** That is the agreed outline made exact. Every name, price and number is Claude's pick, and the full rules are in [the design](../design/armed-groups.md#a-respectable-front-evenhand-household-credit).
- **A missed day changes who comes, not how many.** The Tallymen replace whichever group would have been hired, so a debt never adds a gunman. They still do not raid the Reserve.
- **"Leave one case alone" became a truce of 14 days** in which other groups are hired instead. A case with no enemies would break its own objectives.
- **Knowing is worth something only until it comes out.** A kept secret ends at the next exposé, by the ordinary heat rules.
- **Campaign journal 57** records loans, repayments and the choice. Evidence is worked out from the missions already in a journal, so an older save may open with some of it found. Tactical recordings do not change.

## Ferrymen built (2026-12-25)

- **They want one crate, fight only whoever is in the way or starts it, and leave once it is gone.** That is the behaviour in the agreed list, made exact. The full rules are in [Ferrymen](../design/armed-groups.md#ferrymen).
- **"In the way" means within 3 tiles** (Claude's pick), and a quarrel lasts for the rest of the mission. Both can be seen before you act.
- **The crate is worth 15 funds and letting it go costs nothing** (proposed). A penalty would make it another objective instead of a temptation.
- **They are the easiest group, at 0.9% of missions lost against 13.4%.** That follows from the agreed behaviour, because a patrol that ignores the squad rarely hurts it.
- **Campaign journal 58 and tactical recording 48.** The crate is part of the starting state, so an older save or recording plays on without one.

## The Ferrymen's market built (2026-12-25)

- **Scarce guns and plate at 25 funds, to anyone.** It is the way round a maker who refuses, at two thirds more than the maker's 15.
- **It costs only money** (Claude's pick). A hidden price in standing or secrecy would make a safety net into a second penalty for having angered somebody.
- **Restricted technology comes late and one at a time.** Clement asked on 2026-12-25 to restrict some technology, then to let the Ferrymen have it after two or three weeks in scarce numbers. Built as one item a week from day 15 at 50 funds. The day, the number, the price and [the list](../design/armed-groups.md#between-missions) are Claude's picks.
- **The week's item follows from the campaign's seed and the day.** Nothing is rolled, so it survives a reload and never changes what else happens. Campaign journal 64 records a purchase.
- **Shown only when it is useful.** The card names the Ferrymen once the maker refuses, because until then the maker is always cheaper.
- **The Bureau cannot sell to them yet.**
- **Campaign journal 60** records what was bought from them.

## Old Garrison built (2026-12-25)

- **One of them sets a breaching charge on what an agent hides behind, and it goes off at the start of their next turn.** That is the behaviour in the agreed list, made exact. The full rules are in [Old Garrison](../design/armed-groups.md#old-garrison).
- **The charge is the Bureau's own, with the same numbers.** A player who has used one already knows what it does. A gunman who dies drops it.
- **The squad is always told where it is** (Claude's pick). A blast nobody could have known about would punish the player for using cover, which the rest of the game teaches.
- **The patrol shares what it sees at any distance, for this only.** Together with a longer walk, and with waiting clear of the blast, that took the group from 13.5% of missions lost to 15.4%.
- **What the charge breaks is not the Bureau's bill,** by the rule already made for the Sumpers. The whole chain it sets off counts, such as a gas main behind the wall.
- **Hardest of the five at 15.4% of missions lost against 13.4%,** and no measurable change to the ordinary mix (6.5% with or without it).
- **Campaign journal 62 and tactical recording 50.** The charge is part of the starting state, so an older save or recording plays on without one.

## Consequences

- Five behaviours is a judgement, not a measured limit. Better equipped patrols already raised defeats, so each behaviour needs its own trial.
- "A private security firm" leaves the shortlist of minor organizations.
