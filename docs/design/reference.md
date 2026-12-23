# Rules reference

[Design guide](README.md) · [Catalogue design](interface/catalogue.md) · [Rules ledger](implemented.md)

**Generated from the simulation, so do not edit it by hand.** After changing a number or a card, run `cargo run -p sim --example reference`. A test fails while this page is out of date.

This page says what the numbers are now, **including spoilers**. Each card links to the decision record that explains why. The last column is the row in the [rules ledger](implemented.md) that names the code and its test.

Ordinary human enemies have no card yet. The [Catalogue design](interface/catalogue.md#first-version) lists what may come next.

## Weapons

### Carbine

[ADR 0023](../decisions/0023-ranged-combat-cover-and-watch.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Damage | 4 | 0023.7 |
| Range | Best up to 5 cells, 8 at most | 0023.7 |
| Quick shot | 1.5 AP, 55 accuracy | 0040.modes |
| Standard shot | 2 AP, 75 accuracy | 0040.modes |
| Aimed shot | 3 AP, 90 accuracy | 0040.modes |

## Creatures

### Silt

[ADR 0020](../decisions/0020-silt-water-only-movement.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Hit points | 4 | 0020.fragile |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 0035.flank |
| Steps on dry ground | 2× AP | 0020.water |
| Out of water | Dies after ending 2 turns dry in a row | 0020.dry |
| Live water | Kills it | 0020.live |

### Window

[ADR 0021](../decisions/0021-windows-turning-and-shared-sight.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Hit points | 8 | 0021.turn |
| Initiative | 5 | 0021.turn |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 0035.flank |
| Turning | A hidden Window turns after it witnesses a horror | 0021.turn |
| Sight | Every enemy knows where the squad units it sees are | 0021.shared |

### Stoker

[ADR 0041](../decisions/0041-multi-tile-creatures.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Hit points | 20 | 0040.stoker |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 0035.flank |
| Body | 2×2 cells | 0041.placement |
| Movement | Breaks through walls when its body has no clear route | 0041.movement |
| Healing | 4 HP at the end of each round on dry ground | 0040.stoker |
| Steam | Vents every 2 rounds, lasting 1 round | 0040.stoker |
| Water under any part | Stops healing and steam while it stands there | 0040.stoker |
| Finding the heat organ | 2 agents see it at once, or the laboratory study is done | 0040.stoker |
| Exposed heat organ | An Aimed hit stops healing and steam for good. Anatomist can use Standard | 0040.stoker |

### Bulwark

[ADR 0046](../decisions/0046-bulwark.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Hit points | 8 | 0046.loss |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 0035.flank |
| Body | 2×2 cells | 0046.plate |
| Front plate | Hits from the front do no damage | 0046.plate |
| Live water | Kills it | 0046.water |
| Collateral when destroyed | 50, House Amarant | 0046.loss |

### Vatborn

[ADR 0047](../decisions/0047-vatborn.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Hit points | 8 | 0047.body |
| Melee attack | 2 AP, 4 damage, 80% from the front, 100% from a flank | 0035.flank |
| Punch | Throws 1 tile | 0047.throw |
| Haymaker | Throws 2 tiles, a turn after marking the tile | 0047.haymaker |
| Victim thrown into a wall | 2 extra damage | 0047.throw |
| Shoves and throws | Moves one tile less | 0036.resistance |
| Collateral when destroyed | 25, House Amarant | 0047.body |

## Surfaces and clouds

### Water

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Electricity | Turns the whole connected pool into live water | 0010.water |
| Fire | Boils it to steam | 0010.steam |

### Live water

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Lasts | 1 round | 0010.timed |
| Anyone in it | Knocked down, losing 1 turn | 0009.knock |

### Fire

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Lasts | 3 rounds | 0010.timed |
| Anyone in it | Burns for 2 damage a turn, 3 turns | 0009.burn |
| Flammable parts in or beside it | 5 damage a round | 0010.fire |

### Steam

[ADR 0010](../decisions/0010-surfaces.md)

| Fact | Value | Rule |
| --- | --- | --- |
| Lasts | 2 rounds | 0010.timed |
| Sight | Blocked | 0010.steam |
