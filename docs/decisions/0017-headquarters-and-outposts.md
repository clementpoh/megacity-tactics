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
- Whether the HQ can be raided, and whether outposts affect response time in their districts, was left open. See the amendment below.
- [ADR 0033](0033-city-sites-and-restoration.md) implements the headquarters restoration loop.

## Amendment 2026-12-24: leases in play (proposed, built)

Clement asked for outposts and staff "in parallel" with other work on 2026-12-24, as something bigger to spend money on between missions. The first version is playable. The staff are the individual employees of [ADR 0048](0048-bureau-personnel.md#payroll-2026-12-24), not the pools above. Every number is a placeholder.

| Outpost | Landlord and district | Deposit, then rent a week | What it does | What the landlord gets |
| --- | --- | --- | --- | --- |
| University annex | Senate, Hub | 40, 12 | A second bench for the Bureau's own projects and new technology. It stands in for the Laboratory. | Reads what is finished there |
| Caisson workshop | Caisson, Market ward | 30, 10 | A second bench for the Bureau's own projects and copied gear. It stands in for the Workshop. | Reads what is finished there |
| Amarant clinic | Amarant, Terrace ward | 30, 8 | Every agent wounded on a case is back a day sooner | Keeps notes: 1 secrecy for each patient |

- **Two at once.** With three on offer, the player leaves one out.
- **A cheap start and a running cost.** A deposit costs less than restoring the room at home, and the rent never stops. The Bureau's own room is the better buy in the long run and never leaks.
- **Home first.** A project goes to an outpost only when headquarters has no bench or no room for it. The research page names the reader before the order is given. Creature studies never leave the Bureau's own laboratory.
- **Findings leak.** The landlord learns every project finished in its room, with the same consequences as [a trade](0016-research-structure.md): work on horror matter costs 3 secrecy, the owner of a copied design takes 5 standing off, and the landlord may sell the finding on. The Bureau is not paid, and can no longer sell that finding to the landlord. Caisson takes the same 5 off when its own design is copied in its own workshop.
- **Rent day.** Rent builds up by the day and is paid every seventh day with the wages. If paying rent leaves the Bureau in debt, each landlord takes 1 standing.
- **Eviction.** A landlord signs only at 0 standing or better, warns at −3 and takes the room back at −6, the standing at which it also stops selling. Unfinished work there is lost and can be started again. Ending a lease has no fee, and waits for work in the room to finish.

**Decided 2026-12-24:** new cases in an outpost's district wait one day longer for the Bureau, so where a lease is matters as well as what it does.

**Decided 2026-12-24:** enemies can raid the headquarters. It comes after outposts and staff, as a defence mission inside the office with its own map and rules for losing rooms or people.

## Amendment 2026-12-24: raids on the headquarters (built, partly proposed)

**Decided by Clement:** staff are in the building during a raid and can be killed for good. A wrecked room closes until it is repaired for half its price.

**Proposed, and built so it can be played:** raiders come for one thing the Bureau chose to keep. Two rules make that a fight about a place and not a count of bodies:

- **A raider has to end a turn beside the prize to take it.** Whoever has it stops fighting and runs for the street. If they go down, it drops, and an agent beside it takes it back.
- **The raid is over when the prize is out or the raiders are.** Once the squad has it back, the raiders leave.

The alternative was a last stand against a fixed number of raiders. It would have been simpler, but it would play like any other fight and give no reason to split the squad.

**Also proposed and built:**

- **What brings them.** A gunman held for two days brings their own gang or company. A copied design brings a group hired by its owner, once that faction is hostile. A Bureau that keeps nothing is left alone, so a raid always follows from a choice.
- **One day's warning.** The letter says what they want but not who pays. Letting the captive go calls it off.
- **The door comes first.** On the day, nothing else can happen until the Bureau defends or stands aside. Standing aside hands over the prize and costs nothing more.
- **Private business.** A raid earns no fee and changes no standing, heat or secrecy.
- **Breaking the cells.** Taking a captive smashes the glass around them, which wrecks Containment. Without this rule ordinary fights never wrecked a room, and Clement's repair rule would not have come up.

[When they come to the office](../design/headquarters-raid.md) has the numbers, the trials and what is not built.
