# 0059. Borer: a creature that comes through the wall

- Status: proposed. The rules are built and playable, and Clement has not reviewed them.
- Date: 2026-12-25

## Context

The [roster](../design/enemies.md#below) asks for a tunneller from below that breaks walls and floors, ignores fire and is knocked down by live water. Every enemy so far respects a closed room, apart from the large Stoker, which only breaks walls when nothing else is open. Since [ADR 0055](0055-collapse-and-easy-breaking.md) walls, props and raised floors can all give way, so the map is ready for a creature that uses this.

The question for the player should be "where will it come through?", with enough warning to answer it.

## Decision

All numbers are placeholders.

### Digging

- A Borer takes up one tile, has 12 HP and uses the ordinary 4-damage melee attack, once a turn.
- A bite costs 2 AP and does 10 damage to a wall or prop beside it, or to the raised floor under it. It does not bite diagonally. A concrete wall has 20 HP, so it takes two bites and a full turn. Glass, wood and a raised deck take one.
- It goes for whoever it can see, or for a sound it heard. It compares the real AP cost of walking round and digging through, and takes the cheaper one. It uses an open door that is close by. It does not dig on patrol.
- **Every bite can be heard.** The log and a callout on the tile show where it is digging, whether or not the squad can see it. The wall that takes two bites is therefore a warning of a turn.
- It does not know what is inside a wall. Biting through a power conduit beside water makes that water live, and the squad can bait it into doing so.
- Walls it breaks go on the mission's property bill, as with any creature.

### Hide

- While it is on its feet, its hide takes 2 off every hit, from any source. A hit that would hurt always does at least 1.
- Knocked down, prone or unconscious, it takes every hit in full.
- Fire does nothing to it, and it walks through flames.
- Live water knocks it down, as it does anyone, and the Borer goes round water that is already live.
- It resists one tile of displacement, like the Vatborn.

### Coming down

- To reach someone below, it can bite out the floor it stands on. It takes the usual fall damage, lands prone whatever the height, and has no AP left. The squad gets one round with the hide out of the way.

### Where it appears

- From day 8, one ordinary case in four has a Borer in the place of one member of the patrol. It keeps that person's starting place and initiative. Scripted cases, cases with a Stoker, raids on the office and the Bureau's own raids have none.
- It does not depend on [spread](0038-campaign-pressure.md), because an active squad rarely lets any district reach 10.
- A captured Borer can be held, sold or put down under the [usual rules](0027-unconscious-bleeding-out-and-captives.md). Nobody claims to own it.

### What its body gives

Clement wants every creature to give something. Its body opens the [Gut stone study (U7)](../design/research.md#what-you-can-research), added on 2026-12-26. After it, a Borer on its feet is marked through any number of walls. With Home-made charges (S5) it leads to the [Cutting rig (H5)](../design/research.md#cutting-rig). The lead to the Veil facility is evidence on the act 2 [case board](../design/research.md#case-boards).

## Consequences

- A closed room is no longer safe, and thick walls, doors left open and water pipes become ways to steer it.
- Carbine fire at a Borer on its feet is slow work. Knocking it down first matters more than aiming.
- In [scripted campaigns](../design/playtests/campaign-results.md#a-borer-in-one-case-out-of-four) defeats rose from 6.5% to 7.5%, within what chance can explain.
- Campaign saves from version 70 and recordings from version 55 say whether a mission had one. Older ones never do.
- `cargo run -- --section borer` starts a standalone study with a conduit and a water tank in the wall.
- [scripts/model_borer.py](../../scripts/model_borer.py) builds the model, because it has no Sculta scene. It uses the same joint names as the other creatures.
