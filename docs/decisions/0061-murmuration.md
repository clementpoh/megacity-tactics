# 0061. Murmuration: a flock that flies over walls

- Status: proposed. The rules are built and playable, and Clement has not reviewed them.
- Date: 2026-12-26

## Context

The [roster](../design/enemies.md#within) describes flocks of the garden city's ornamental birds: fast, many, killed by one hit each, flying to every level, scattered by fire. [ADR 0007](0007-line-of-sight-and-movement.md) covers walking, climbing and falling, and says nothing about flying. Every enemy so far is slowed by a closed door.

The roster left open whether each bird is a unit, how far a flock flies, what fire does to it, and what happens to the last bird.

## Decision

All numbers are placeholders.

### One unit, five birds

- A Murmuration is one unit on one tile, with one hit point for each of its five birds. One flock keeps the enemy turn short, where five separate birds would not.
- **Every hit takes one bird, however much damage it does.** A shotgun's spread, a blast and anything else that hits more than once can take more.
- It strikes for half of the birds it has left, rounded up: 3 damage with a full flock, 1 with two or fewer.
- The birds look every way at once, so nobody gets behind them.
- The last bird can be knocked out and restrained under the [usual rules](0027-unconscious-bleeding-out-and-captives.md).

### Flying

- A flight costs 2 AP and goes up to 6 tiles, counting a diagonal as one. Each level up or down counts as 2 of the 6.
- Walls, closed doors and floors on the way do not matter. The flock needs a free tile to land on, one that somebody could stand on.
- It never walks. A Guard fires at it where it lands.
- Nothing on the floor touches it. It takes no harm from live water or a fall. Nobody can shove it, knock it over or grapple it. [Chalk](0058-more-gear-from-every-faction.md) still keeps it off a tile.

### Fire

- It never lands within 2 tiles of a fire on the same level. If a fire starts near it, it moves away before it does anything else.
- **Fire on its own tile scatters the whole flock**, and so does anything that sets it burning. A scattered flock counts as defeated and leaves no body.

### Where it appears

- From day 5, one ordinary case in four has a Murmuration in the place of one member of the patrol. It keeps that person's starting place and initiative. Scripted cases, cases with a Stoker, a [Borer](0059-borer.md) or a [Husk](0060-husk.md), raids on the office and the Bureau's own raids have none.
- Day 5 is this record's choice. The roster has it in act 1, and it is the easiest of the three new creatures.

### What its body gives

Its body opens the [Flock dissection study (U11)](../design/research.md#what-you-can-research), added on 2026-12-26. After it, an Aimed shot that hits finds the lead bird and scatters the whole flock. With the Drone pattern (C10) it leads to the [Flight harness (H10)](../design/research.md#flight-harness). The animal attack cover story is not built.

## Consequences

- A room with one door is no longer safe. The squad has to cover each other in place of the way in.
- Many light shots beat one heavy shot, so the pistol and the shotgun gain a use that a marksman rifle does not have.
- Oil, gas tanks and steam pipes near a flock are worth more than aim. A fire of the squad's own also keeps the birds off.
- In [scripted campaigns](../design/playtests/campaign-results.md#a-murmuration-in-one-case-out-of-four) defeats went from 7.8% to 9.2%, which chance can explain.
- Campaign saves from version 79 and recordings from version 63 say whether a mission had one. Older ones never do.
- `cargo run -- --section murmuration` starts a standalone study with a wall between the squad and two flocks, and a gas tank to hand.
- [scripts/model_murmuration.py](../../scripts/model_murmuration.py) builds the five birds, from the [painting](../../art/concepts/murmurations-v1-agy.jpg).
