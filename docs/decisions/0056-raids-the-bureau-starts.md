# 0056: Raids the Bureau starts

- Status: the rules under "Agreed" accepted 2026-12-25, the details under "Proposed" not confirmed. Gear and evidence raids built, seizing a suspect not built
- Date: 2026-12-25

Numbers in this record are tunable placeholders. Changing one needs no new ADR.

## Context

Clement, 2026-12-25: "Shouldn't all the districts be selectable etc in case you want to raid them?"

Every district could be selected, but a squad could only go where there was an open case. The design had one line on this: factions that turn hostile or become compromised can be raided, at a political cost.

## Options

1. **Raid a district.** It is one click on the map, but a district has no single owner to hold the raid against the Bureau.
2. **Raid only hostile or compromised factions,** as the design said. Most campaigns would never offer a raid, and nobody could make the mistake of raiding a friend.
3. **Raid any building** (chosen). Each building has an owner with standing to lose, so the price is always clear.

## Decision

Agreed by Clement on 2026-12-25, in answer to this list:

- **Where:** any building, unless an inquiry has closed its district. This is looser than the earlier design.
- **Why:** the player picks a goal. Gear and evidence come first, and seizing a suspect may follow.
- **Price:** the Bureau is always uninvited and earns no fee. The owner's standing drops sharply, but less if they are already hostile or the Bureau holds proof against them.
- **Risk:** the owner's own guards defend the building, and the raid adds heat.
- **Limit:** the squad is busy while other cases keep counting down.

Proposed by Claude, and not confirmed:

- **Prices.** A raid costs `RAID_STANDING` (-12) with the owner whether it works or not, or `JUSTIFIED_RAID_STANDING` (-6) with a cause, and adds `RAID_HEAT` (4). Damage, injuries and witnesses cost what they always do.
- **Proof is used up.** A raid that relies on a statement spends it, like showing or selling it. A statement about a horror goes last, because it is worth more elsewhere. A hostile owner is cause enough and costs no statement.
- **On alert for a week.** Nobody can raid the same faction again for `ALERT_DAYS` (7), at any of its addresses. Without this, the cheapest plan is to raid one weak owner every day.
- **The strongroom holds one kind of gear for each owner,** worth `HAUL` (30) at the makers' prices. Reaching it and bringing that agent out follows the infiltration rules. If the Bureau can already make that gear, there is nothing to take.
- **Papers are a statement and a clue.** The search follows the investigation rules. The statement accuses the owner of working against whoever it gets on worst with, and is used like a [captive's statement](0027-unconscious-bleeding-out-and-captives.md#questioning-captives-and-knocking-out-civilians-2026-12-24).
- **Guards are not hired.** They belong to no [group](0053-armed-groups.md) and never carry only a street pistol. A captured guard has nobody to name. Handing one back earns nothing, and a ransom costs `GUARD_RANSOM_STANDING` (-2).
- **An open case comes first.** A building with an open case is answered, not raided. A raid does nothing to spread, because it settles no horror.

## Trials

[Scripted campaigns](../design/playtests/campaign-results.md#raids-on-2026-12-25) raided weekly or as often as they could. Raiding always left the Bureau poorer and less liked than answering cases.

## Consequences

- A raid is an ordinary mission with a different stance, so tactical recordings do not change. Campaign journals need version 48 to hold one.
- A raid's heat can bring an inquiry that closes a district with an open case in it. That case is lost.
- A script cannot say whether a raid is fun or worth its price to a person. The haul and the standing loss need a human trial.
- Guards stand and fight like any patrol. Buildings have no alarms or locked strongrooms of their own yet.
