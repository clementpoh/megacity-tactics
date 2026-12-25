# Equipment pictures

[Equipment design](../../docs/design/equipment.md#the-equipment-screen) · [How to run Antigravity](../concepts/README.md#making-one)

Clement asked for these on 2026-12-24. They follow the armour and colours of the [squad sheet](../concepts/squad-sheet-v1-agy.jpg). Each painting has its prompt as `.txt` and its record as `.json`.

## The equipment screen

| Painting | Holds |
| --- | --- |
| [Guns](guns-v1-agy.jpg) | Carbine, marksman rifle, pistol, suppressed pistol. The carbine follows [its model in the game](carbine-model.jpg) |
| [Kit](kit-v1-agy.jpg) | Knife, stun baton, and the steam canister and breaching charge for the belt. Its four guns were replaced, because they looked like real ones |
| [Cell carbine and field stim](cells-v1-local.png) | Stand-ins. The carbine painting with a cell in place of its magazine, and an injector drawn to match. Not painted |
| [The open range](range-v1-local.png) | Stand-ins for the [nine items that every faction sells](../../docs/design/gear-range.md): shotgun, hammer, loudhailer, coat, foam, flash, decoy, spare cell and tonic. Drawn as [vectors](range-v1-local.svg), not painted |
| [Backpacks](packs-v1-agy.jpg) | Field medical pack, jammer. The empty slot is the first one's outline |
| [Armour](armour-v1-agy.jpg) | A work shirt for no armour, vest, plate, composite vest, sealed suit, bulwark plate |
| [Figures](figures-v1-agy.jpg) · [with the rifle](figures-rifle-v1-agy.jpg) | The agent in each armour, holding each main weapon. The script paints the bare arms as sleeves, because one figure stands for every agent, and dyes the sealed suit green to stand in for the Watcher's coat |

`python3 scripts/cut_equipment.py` (Pillow and NumPy) removes the magenta and writes `equipment.png`, `equipment-small.png` and `figure.png` in `crates/game/assets/ui`.

**To add an item:** paint it on flat magenta with [the kit sheet](kit-v1-agy.jpg) as the style reference, add it to `ITEMS` in the script and to `Gear` in `crates/game/src/symbols.rs` in the same order, and run the script. New armour or a new main weapon also needs its figures. A test fails if an item has no picture.

## Daybook pages

A square painting for an item's page in the [Daybook](../../docs/design/interface/catalogue.md). **Not used yet.** Every item has a page since 2026-12-25, and it shows the picture from the equipment screen, so an item looks the same everywhere. Only 9 of the 26 items have a square here, because the work shirt has no page. To change to these, paint the rest first, then add the squares to `CROPS` in `scripts/crop_catalogue.py` and name them in `Topic::picture`.

| Painting | Top row | Bottom row |
| --- | --- | --- |
| [Tools](daybook-tools-v1-agy.jpg) | Knife · Stun baton | Steam canister · Breaching charge |
| [Armour](daybook-armour-v1-agy.jpg) | Work shirt · Vest · Plate | Composite vest · Sealed suit · Bulwark plate |

## Still to paint

The free plan's image quota ran out on 2026-12-24. The prompts are ready to run.

- **[Cell carbine and field stim](cells.txt),** with [the guns](guns-v1-agy.jpg) and [the kit](kit-v1-agy.jpg) as references. Replace `cells-v1-local.png` in the script with the new sheet. The figures show the plain carbine for both guns until it has figures of its own.
- **[The open range](range.txt),** with [the guns](guns-v1-agy.jpg) and [the kit](kit-v1-agy.jpg) as references and [the stand-ins](range-v1-local.png) for the layout. Replace `range-v1-local.png` in the script. The shotgun and the coat also need figures of their own: the shotgun borrows the carbine's row.
- **[Four guns for the Daybook](daybook-guns.txt),** with [the guns](guns-v1-agy.jpg) as the appearance reference and [the Pump Street scale](../concepts/pump-street/scale-v1-agy.jpg) as the painting style.
- **[The carbine figures again](figures-carbine.txt),** with [the first try](figures-v1-agy.jpg) as the sheet to edit and [the cropped carbine](carbine-crop-v1-local.png) as the gun. The vest, plate and bulwark figures hold a carbine with a telescope that the real one does not have. Put the new sheet first in `FIGURES` in the script.
