# Rules reference

[Design guide](README.md) · [Catalogue design](interface/catalogue.md) · [Rules ledger](implemented.md)

**Generated from the simulation, so do not edit it by hand.** After changing a number or a card, run `cargo run -p sim --example reference`. A test fails while this page is out of date.

This page says what the numbers are now, **including spoilers**. Each card links to the decision record that explains why. **On the player's card** says what adds the line to the in-game Catalogue. The last column is the row in the [rules ledger](implemented.md) that names the code and its test.

Ordinary human enemies have no card yet. The [Catalogue design](interface/catalogue.md#first-version) lists what may come next.

## Weapons

### Carbine

[ADR 0023](../decisions/0023-ranged-combat-cover-and-watch.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Damage | 4 | Day one | 0023.7 |
| Range | Best up to 5 cells, 8 at most | Day one | 0023.7 |
| Quick shot | 1.5 AP, 55 accuracy | Day one | 0040.modes |
| Standard shot | 2 AP, 75 accuracy | Day one | 0040.modes |
| Aimed shot | 3 AP, 90 accuracy | Day one | 0040.modes |

## Creatures

### Silt

[ADR 0020](../decisions/0020-silt-water-only-movement.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 4 | On sight | 0020.fragile |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 3 defeated | 0035.flank |
| Steps on dry ground | 2× AP | On sight | 0020.water |
| Out of water | Dies after ending 2 turns dry in a row | 3 defeated | 0020.dry |
| Live water | Kills it | 3 defeated | 0020.live |
| In the water | Once studied, flooded cells where Silt wait show on the map | Study (U5) | 0016.pools |

### Window

[ADR 0021](../decisions/0021-windows-turning-and-shared-sight.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 8 | On sight | 0021.turn |
| Initiative | 5 | 3 defeated | 0021.turn |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 3 defeated | 0035.flank |
| Turning | A hidden Window turns after it witnesses a horror | 3 defeated | 0021.turn |
| Sight | Every enemy knows where the squad units it sees are | 3 defeated | 0021.shared |
| In a crowd | Once studied, a hidden Window an agent can see is marked | Study (U1) | 0016.tell |

### Stoker

[ADR 0041](../decisions/0041-multi-tile-creatures.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 20 | On sight | 0040.stoker |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 3 defeated | 0035.flank |
| Body | 2×2 cells | On sight | 0041.placement |
| Movement | Breaks through walls when its body has no clear route | On sight | 0041.movement |
| Healing | 4 HP at the end of each round on dry ground | 3 defeated | 0040.stoker |
| Steam | Vents every 2 rounds, lasting 1 round | 3 defeated | 0040.stoker |
| Water under any part | Stops healing and steam while it stands there | 3 defeated | 0040.stoker |
| Finding the heat organ | 2 agents see it at once, or the laboratory study is done | Study | 0040.stoker |
| Exposed heat organ | An Aimed hit stops healing and steam for good. Anatomist can use Standard | Study | 0040.stoker |

### Bulwark

[ADR 0046](../decisions/0046-bulwark.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 8 | On sight | 0046.loss |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 1 defeated | 0035.flank |
| Body | 2×2 cells | On sight | 0046.plate |
| Front plate | Hits from the front do no damage | 1 defeated or study | 0046.plate |
| Live water | Kills it | 1 defeated or study | 0046.water |
| Collateral when destroyed | 50, House Amarant | Study | 0046.loss |
| Gap in the plates | Once studied, an Aimed shot does full damage from the front | Study (U12) | 0016.gap |

### Vatborn

[ADR 0047](../decisions/0047-vatborn.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 8 | On sight | 0047.body |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 1 defeated | 0035.flank |
| Punch | Throws 1 tile | 1 defeated | 0047.throw |
| Haymaker | Throws 2 tiles, a turn after marking the tile | 1 defeated | 0047.haymaker |
| Victim thrown into a wall | 2 extra damage | 1 defeated | 0047.throw |
| Shoves and throws | Moves one tile less | 1 defeated | 0036.resistance |
| Collateral when destroyed | 25, House Amarant | Study | 0047.body |

### Borer

[ADR 0059](../decisions/0059-borer.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 12 | On sight | 0059.hide |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 3 defeated | 0035.flank |
| Bite | 2 AP, 10 damage to a wall, a prop or the raised floor under it | On sight | 0059.dig |
| Hide | Takes 2 off each hit, down to 1 | On sight | 0059.hide |
| Off its feet | Knocked down or prone, it takes every hit in full | On sight | 0059.hide |
| Fire | Does nothing to it | 3 defeated | 0059.fire |
| Shoves and throws | Moves one tile less | 3 defeated | 0036.resistance |
| Behind walls | Once studied, it is marked wherever it is on the map | Study (U7) | 0016.digs |

### Husk

[ADR 0060](../decisions/0060-husk.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 8 | On sight | 0060.shell |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 3 defeated | 0035.flank |
| Killed | Gets up as a shell with no hit points. No hit hurts it | On sight | 0060.shell |
| Shell's pace | 2x AP for a step | On sight | 0060.shell |
| Shell and the mission | Does not count as an enemy left | On sight | 0060.count |
| Shell stopped by | Fire or live water | On sight | 0060.break |
| Shell's way | The shortest, through fire and live water | 3 defeated | 0060.path |
| The shell's path | Once studied, the tiles that a shell in sight will walk next are marked | Study (U10) | 0016.steps |

### Murmuration

[ADR 0061](../decisions/0061-murmuration.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Hit points | 5 | On sight | 0061.birds |
| Melee attack | 2 AP, 3 damage, 80% from the front, 100% from a flank | 3 defeated | 0035.flank |
| Birds | One for each hit point. A hit takes one, and a shotgun or a blast takes more | On sight | 0061.birds |
| Losing birds | Its damage is half the birds left, rounded up | On sight | 0061.birds |
| Flight | 2 AP, to any clear tile within 6, over walls and through floors. A level counts as 2 | On sight | 0061.fly |
| Fire | Scatters the whole flock | On sight | 0061.fire |
| Landing | Never within 2 tiles of a fire on the same level | 3 defeated | 0061.fire |
| In the air | Water, live water, shoves and falls do nothing to it | 3 defeated | 0061.ground |
| The lead bird | Once studied, an Aimed shot that hits scatters the whole flock | Study (U11) | 0016.lead |

## Surfaces and clouds

### Water

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Electricity | Turns the whole connected pool into live water | Day one | 0010.water |
| Fire | Boils it to steam | Day one | 0010.steam |

### Live water

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Lasts | 1 round | Day one | 0010.timed |
| Anyone in it | Knocked down, losing 1 turn | Day one | 0009.knock |

### Fire

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Lasts | 3 rounds | Day one | 0010.timed |
| Anyone in it | Burns for 2 damage a turn, 3 turns | Day one | 0009.burn |
| Flammable parts in or beside it | 5 damage a round | Day one | 0010.fire |

### Steam

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Lasts | 2 rounds | Day one | 0010.timed |
| Sight | Blocked | Day one | 0010.steam |

### Oil

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Steps onto it | 2× AP | Day one | 0010.oil |
| Fire or a spark | Lights every joined cell at once | Day one | 0010.oil |
| Once lit | Burns for 5 rounds | Day one | 0010.oil |
| Water | Does not put it out. Foam does | Day one | 0010.oil |
| Sight | Blocked by its smoke while it burns | Day one | 0010.smoke |

### Foam

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| Lasts | 3 rounds | Day one | 0010.foam |
| Fire and oil | Smothers both, without steam | Day one | 0010.foam |
| Live water | Safe to cross where foam covers it | Day one | 0010.foam |

### Leaking gas

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | On the player's card | Rule |
| --- | --- | --- | --- |
| When lit | 3 damage to everyone in the cloud | Day one | 0010.gas |
| Fire or a spark | Lights every joined cell at once | Day one | 0010.gas |
| After the leak stops | Hangs for 2 rounds | Day one | 0010.gas |
