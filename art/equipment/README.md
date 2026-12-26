# Equipment pictures

[Equipment design](../../docs/design/equipment.md#the-equipment-screen) · [How to run Antigravity](../concepts/README.md#making-one)

Clement asked for these on 2026-12-24. They follow the armour and colours of the [squad sheet](../concepts/squad-sheet-v1-agy.jpg). Each painting has its prompt as `.txt` and its record as `.json`.

## The equipment screen

| Painting | Holds |
| --- | --- |
| [Guns](guns-v1-agy.jpg) | Carbine, marksman rifle, pistol, suppressed pistol |
| [Kit](kit-v1-agy.jpg) | Knife, stun baton, and the steam canister and breaching charge for the belt. Its four guns were replaced, because they looked like real ones |
| [Cell carbine and field stim](cells-v1-agy.jpg) | The cyan cell and the green injector · [brief](cells.txt) |
| [The open range](range-v1-agy.jpg) | The [nine items that every faction sells](../../docs/design/gear-range.md): shotgun, hammer, loudhailer, coat, foam, flash, decoy, spare cell and tonic. [Brief](range.txt) and [layout reference](range-v1-local.svg) |
| [For friends](friends-v2-local.png) | The [nine items sold to friends only](../../docs/design/gear-range.md#the-nine-for-friends-in-play): heavy gun, riot shield, sedative pistol, gag order, gas and water canisters, shaped charge, warding chalk and spotter drone. The [painting](friends-v1-agy.jpg) with its chalk line redrawn. [Brief](friends.txt) and [layout reference](friends-v1-local.svg) |
| [Three allies' secrets](secrets-v1-agy.jpg) | Crowd stunner, mains key, keystone charge. Painted when these were the only three, so its [record](secrets-v1-agy.json) holds the shorter brief |
| [Five more secrets](secrets-v1-local.png) | Stand-ins for the Garrison rifle, at the end of the first row, and the master seal, daylight lamp, stand-in projector and litany in the second, from the [secrets that agents carry](../../docs/design/alliances.md#the-nine-secrets-in-play). Drawn as [vectors](secrets-v1-local.svg), not painted. The rest of the first row was the layout for the painted three |
| [The Bureau's own inventions](inventions-v1-local.png) | Stand-ins for the [home-made charge, Last stand, cutting rig and flight harness](../../docs/design/research.md#home-made-charges). Drawn as [vectors](inventions-v1-local.svg), not painted |
| [Helmets](helmets-v1-agy.jpg) | The [six helmets](../../docs/design/helmets.md). [Brief](helmets.txt) and [layout reference](helmets-v1-local.svg). The same pictures go over the figure's head, so each keeps its place in its cell |
| [Backpacks](packs-v1-agy.jpg) | Field medical pack, jammer. The empty slot is the first one's outline |
| [Armour](armour-v1-agy.jpg) | A work shirt for no armour, vest, plate, composite vest, sealed suit, bulwark plate |
| Figures: [carbine](figures-carbine-v1-agy.jpg), [rifle](figures-rifle-v1-agy.jpg), [cell carbine](figures-cell-v1-agy.jpg), [shotgun](figures-shotgun-v1-agy.jpg), [heavy gun](figures-heavy-v1-agy.jpg) | The agent in six armours, with each main weapon. The last three are edits of the carbine sheet, so every pose matches: [cell brief](figures-cell.txt), [shotgun brief](figures-shotgun.txt), [heavy gun brief](figures-heavy.txt). The carbine sheet corrects the [first one](figures-v1-agy.jpg) ([brief](figures-carbine.txt)). The script paints the rifle sheet's bare arms as sleeves, because one figure stands for every agent |
| [Figures in the coat](figures-coat-v1-agy.jpg) | The Watcher's coat with each main weapon, in the order of `MainWeapon`. [Brief](figures-coat.txt) and [layout](figures-coat-v1-local.png), which is the sealed suit from each sheet |

`python3 scripts/cut_equipment.py` (Pillow and NumPy) removes the magenta and writes `equipment.png`, `equipment-small.png`, `figure.png` and `helmets.png` in `crates/game/assets/ui`.

**To add an item:** paint it on flat magenta with [the kit sheet](kit-v1-agy.jpg) as the style reference, add it to `ITEMS` in the script and to `Gear` in `crates/game/src/symbols.rs` in the same order, and run the script. A new main weapon also needs its sheet of figures, and a place at the end of the coat sheet. New armour needs a figure with every main weapon. A test fails if an item has no picture.

## Daybook pages

A square painting for an item's page in the [Daybook](../../docs/design/interface/catalogue.md). Every square below is on its item's page, except the work shirt, which has no page. The other items' pages show the picture from the equipment screen, because they have no painting. To add one, put its square in `CROPS` in `scripts/crop_catalogue.py` and name it in `picture` in `crates/game/src/city/hud/files/catalogue/gear.rs`.

| Painting | Top row | Bottom row |
| --- | --- | --- |
| [Issued equipment](daybook-guns-v1-agy.jpg) | Carbine · Marksman rifle | Pistol · Suppressed pistol |
| [Tools](daybook-tools-v1-agy.jpg) | Knife · Stun baton | Steam canister · Breaching charge |
| [Armour](daybook-armour-v1-agy.jpg) | Work shirt · Vest · Plate | Composite vest · Sealed suit · Bulwark plate |

## Still to paint

The Garrison rifle, master seal, daylight lamp, stand-in projector and litany use vector stand-ins. The [brief](secrets.txt) covers all eight that agents carry, so a new sheet can replace the painted three as well. The home-made charge, Last stand, cutting rig and flight harness use them too, and have their own [brief](inventions.txt). Every other item's picture is painted. The full-length preview has a painted figure for every armour with every main weapon except the Garrison rifle, which borrows the marksman rifle's.

If the helmets are painted again, check `HEAD` in the script so that every one still covers the helmet on the figure. It is in pixels of the painting.
