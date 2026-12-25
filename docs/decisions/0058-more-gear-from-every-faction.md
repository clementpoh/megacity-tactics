# 0058: More gear from every faction

- Status: accepted 2026-12-25. The nine items that anyone can buy are built. The nine for friends are not
- Date: 2026-12-25

Numbers in this record are tunable placeholders. Changing one needs no new ADR.

## Context

[Friends and allies](0057-friends-and-allies.md) made friendship lower prices and open offers. Clement asked on 2026-12-25 for more gear so that this makes sense. Only eight items were for sale, and four of the nine factions sold nothing on the open market.

## Decision

Agreed by Clement on 2026-12-25, from [the draft](../design/gear-range.md):

- **Each faction sells two new items:** one that anyone can buy, and a better one for friends only.
- **Each does something no other gear does,** as [ADR 0022](0022-enemy-gear-and-procurement.md) asks.
- **The close-range gun is called a shotgun.**
- **Two offers from ADR 0057 are replaced.** Wellspring's 6-shot cells become the spare cell and gas canister. Panorama's drone footage becomes the spotter drone.

Details that Claude chose while building. Clement has not confirmed them:

- **Shotgun.** The push works like a shove: walls and falls hurt, and plate and heavy creatures resist it. Armour that stops the shot does not stop the push.
- **Flash canister.** Whoever throws it looks away. Everyone else who would see it is dazzled, on either side. Nearby enemies and civilians hear it.
- **Loudhailer.** Enemies within 6 tiles hear it too. It needs someone who can hear. The press, the downed and people already leaving don't count.
- **Foam canister.** It also puts out people who are on fire.
- **Decoy speaker.** Enemies within 8 tiles take it for gunfire. A guard with a post looks and stays. Civilians ignore it.
- **Tonic.** Taking it costs no AP. It is refused if there isn't room for all of its AP, or if one is at work. The price ignores armour and can put the agent down.
- **Watcher's coat.** It hides the wearer from horrors only, hidden Windows included. People see as usual.
- **Trading a finding for gear.** A faction offers its open item only if it makes nothing better.

## Options considered

- **More of the same guns with better numbers.** Simple, but it gives no reason to deal with a particular faction.
- **New gear for friends only.** It would make friendship worth more at once, but four factions would still have nothing to sell on the first day.
- **A reload rule for every gun.** The spare cell needs only the cell carbine's count of shots. Magazines for every gun still wait for the main game ([ADR 0024](0024-equipment-and-loadouts.md)).

## Consequences

- Every faction's price now matters from the first day.
- An agent has more choices for the same two belt slots. The belt page shows up to nine cards, so low windows leave the description to the line below.
- Campaigns saved before version 59 load as before, and can buy the new items once they go on.
- Scripted campaigns never buy gear, so nothing here is measured for balance.
- The first nine item pictures are now [painted](../../art/equipment/README.md#the-equipment-screen).
