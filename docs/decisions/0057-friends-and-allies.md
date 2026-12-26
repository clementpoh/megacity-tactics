# 0057: Friends and allies

- Status: accepted 2026-12-25. Discounts, licences, friendly offers, the standing limit, alliances, requests, favours, the nine secrets and tip-offs are built
- Date: 2026-12-25

Numbers in this record are tunable placeholders. Changing one needs no new ADR.

## Context

Clement asked on 2026-12-25 what happens when a faction is friendly or allied. The game has no allied level. Friendly (+6) brings guaranteed invitations, a lower price for damage and better odds that shared research stays private. Everything else, such as buying gear and leasing rooms, only needs a faction not to be hostile. Bad relationships cost a lot and good ones earn little.

Standing also comes quickly and has no limit. In 80 scripted campaigns, squads that answered cases reached +12 with somebody by about day 6, and had 3.5 to 5.5 factions at +12 or more after 25 days ([figures](../design/alliances.md#how-fast-standing-grows-today)).

## Decision

The outline, agreed by Clement on 2026-12-25:

- **Friends reward the Bureau:** discounts, good offers on their technology and an occasional tip-off.
- **Allied is a new level above friendly.** The discounts are greater, "super secret tech is available", and each faction has one favour that only it can give.
- **An alliance has a price.** Rivals cool, allies ask for favours back and refusing costs standing, so nobody can befriend all nine.

The details, drafted by Claude and agreed by Clement later that day:

- **An alliance is an agreement, not a number.** At +12 the faction asks for one thing, and doing it seals the alliance.
- **A rival of an ally stays at +5 or below.** This one rule makes rivals cool, stops the Bureau allying with both sides of a feud, and limits it to five allies.
- **One favour, then one request.** Calling in a favour creates one request, and the next favour waits until it is settled.
- **Licences lapse, research lasts.** A friend's licence is cheap and instant but ends below 0 standing. An ally's is free and permanent.
- **Secret technology is on loan.** One piece from each ally, which can't be copied, traded or licensed, and goes back if the alliance ends.
- **Standing stops at +20 and -20.**
- The offers, favours, secrets, requests and prices in [Friends and allies](../design/alliances.md).

**Amended the same day** by [ADR 0058](0058-more-gear-from-every-faction.md): the Wellspring and Panorama offers become items that anyone or a friend can buy.

**Gaps filled while building alliances,** chosen by Claude and not yet confirmed by Clement:

- One faction a day at most offers an alliance, and one that was refused waits a week.
- A request to file a report lapses without blame if no testimony turns up. An ally that finds nothing to ask for within a week lets the favour go.
- A favour for one case is used up when the squad leaves for it, or lost if the case expires. It can't be used on a case with a story of its own.
- The two officers are Pax's, have carbines, hold one exit and never leave it.
- While the water is off, a ward has no Silt, burst mains don't flood and hydrants are dry. Tanks and pools keep what they hold.
- Buried testimony costs neither money nor secrecy, but the injured are still paid.
- Older campaigns can make allies from the first day after they are opened in this version.

**Gaps filled while building the first three secrets** on 2026-12-26, chosen by Claude and not yet confirmed by Clement:

- The crowd stunner goes off around its carrier, who stays up. The design said it takes your own squad down too, and it still does that to everyone else. If the carrier fell as well, nobody could use the opening.
- It is loud, walls stop it, and the bystanders it floors miss one turn without harm.
- The mains key needs a working main beside the agent. It reaches the agent's own room, up to 8 steps, and the water stays.
- The design has the Bureau pay for what the water ruins, but water ruins nothing in the game yet. Live current and Silt are the risk until it does.
- The keystone charge waits a turn like any other charge, needs a raised floor, reaches 2 tiles, and counts as an explosion.
- A used secret is ready again for the next mission. A lost one costs 4 standing and 60 funds to replace.
- Secrets go back just before a raid on their owner. Nobody but an ally hears what they are.

**Gaps filled while building the next four secrets** on 2026-12-26, chosen by Claude and not yet confirmed by Clement:

- The master seal can't undo its own lock, and a lock stops the squad too. Breaking the door still works.
- "Exits can't be locked while civilians are inside" became "no door is locked that would leave a civilian with no way out". That is the harm the first wording was after, and it also covers inner doors.
- The daylight lamp shows tiles on its own level only and gives nobody a shot, like the drone. Its light does not help or bother enemies.
- A stand-in is chosen by the same rules as an agent, so an enemy with a better shot at somebody real still takes it. Nothing hurts the copy, and nobody learns that it is one.
- The litany follows its carrier and covers the whole squad. Attacking a horror frees only that one.
- A stand-in and the litany stop if their agent goes down.
- The Vatborn, Bulwark and Windows count as horrors here, as they do for witnesses.

**Gaps filled while building the Garrison rifle and the Vatborn** on 2026-12-26, chosen by Claude and not yet confirmed by Clement:

- The rifle ignores all cover but a carried shield, because it goes through what cover is made of. It leaves the wall standing.
- A drone or a lamp doesn't count as the teammate who sees the target, as with linked sights.
- The Vatborn is paid for by the mission, since the design lends it "for one mission". The other secrets are paid for once and kept until the alliance ends.
- Nobody gives it orders. It fights on the squad's side but is not an agent, so it can't carry, operate doors or be healed.
- It is no kill, sample or captive for the Bureau if it dies, and Amarant sends no bill beyond the 6 standing.
- It counts as a horror to bystanders, Windows, the crowd stunner and chalked doorways. The litany and the Bad feeling knack ignore it.

**Gaps filled while building tip-offs** on 2026-12-26, chosen by Claude and not yet confirmed by Clement:

- Once a week has passed, a friend tells of a case on about one day in three, so the week isn't always spent before a raid comes up. A raid is always told of.
- The best friend tells, or the owner of the address if they are a friend too. The faction that pays the raiders never does.
- What was told is settled that evening and opens the next morning, before any story case. Only an inquiry in that ward stops it, and nobody writes to say so.
- A tip-off costs nothing and doesn't change when raiders come.
- Older campaigns get tip-offs from the first new day in this version.

## Options considered

- **Allied at +12 automatically.** It is simpler, but most active campaigns would have several allies within a month without choosing any.
- **A higher number, such as +25.** This only delays the same result: active squads had 2.5 to 3.5 factions there after 25 days. It also rewards repeating jobs for one host.
- **A fixed limit of two allies.** It is easy to state, but nothing in the city explains it.
- **Rivals lose a little standing every week.** Without a limit on standing the loss would not matter, and with one it would need constant upkeep.
- **Secret technology as stronger guns and armour.** [ADR 0022](0022-enemy-gear-and-procurement.md) wants gear that does something new, not better numbers.

## Consequences

- Pax Mutual has three rivals, so it is the most expensive ally. Its offer has to be worth that.
- An ending that wants two rivals on side has to accept friendly standing, not an alliance.
- The +20 limit changes every campaign. Older saves must keep their own rule when they replay.
- Scripts can check prices and pacing, but not whether a favour feels worth what it costs.
