# Equipment pictures

[Equipment design](../../docs/design/equipment.md#the-equipment-screen) · [How to run Antigravity](../concepts/README.md#making-one)

Clement asked for these on 2026-12-24. They follow the armour and colours of the [squad sheet](../concepts/squad-sheet-v1-agy.jpg). Each painting has its prompt as `.txt` and its record as `.json`.

## The equipment screen

| Painting | Holds |
| --- | --- |
| [Guns](guns-v1-agy.jpg) | Carbine, marksman rifle, pistol, suppressed pistol. The carbine follows [its model in the game](../catalogue/carbine.jpg) |
| [Kit](kit-v1-agy.jpg) | Knife, stun baton, and the steam canister and breaching charge for the belt. Its four guns were replaced, because they looked like real ones |
| [Cell carbine and field stim](cells-v1-local.png) | Stand-ins. The carbine painting with a cell in place of its magazine, and an injector drawn to match. Not painted |
| [The open range](range-v1-local.png) | Stand-ins for the [nine items that every faction sells](../../docs/design/gear-range.md): shotgun, hammer, loudhailer, coat, foam, flash, decoy, spare cell and tonic. Drawn as [vectors](range-v1-local.svg), not painted |
| [For friends](friends-v1-local.png) | Stand-ins for the [nine items sold to friends only](../../docs/design/gear-range.md#the-nine-for-friends-in-play): heavy gun, riot shield, sedative pistol, gag order, gas and water canisters, shaped charge, warding chalk and spotter drone. Drawn as [vectors](friends-v1-local.svg), not painted |
| [Helmets](helmets-v1-local.png) | Stand-ins for the [six helmets](../../docs/design/helmets.md), after their models. Drawn as [vectors](helmets-v1-local.svg), not painted. The same pictures go over the figure's head, so each keeps its place in its cell |
| [Backpacks](packs-v1-agy.jpg) | Field medical pack, jammer. The empty slot is the first one's outline |
| [Armour](armour-v1-agy.jpg) | A work shirt for no armour, vest, plate, composite vest, sealed suit, bulwark plate |
| [Figures](figures-v1-agy.jpg) · [with the rifle](figures-rifle-v1-agy.jpg) | The agent in each armour, holding each main weapon. The script paints the bare arms as sleeves, because one figure stands for every agent, and dyes the sealed suit green to stand in for the Watcher's coat |

`python3 scripts/cut_equipment.py` (Pillow and NumPy) removes the magenta and writes `equipment.png`, `equipment-small.png`, `figure.png` and `helmets.png` in `crates/game/assets/ui`.

**To add an item:** paint it on flat magenta with [the kit sheet](kit-v1-agy.jpg) as the style reference, add it to `ITEMS` in the script and to `Gear` in `crates/game/src/symbols.rs` in the same order, and run the script. New armour or a new main weapon also needs its figures. A test fails if an item has no picture.

## Daybook pages

A square painting for an item's page in the [Daybook](../../docs/design/interface/catalogue.md). No item but the carbine has a page yet. To use one, add its square to `CROPS` in `scripts/crop_catalogue.py` in the same change as its page, because a test refuses a picture that no page shows.

| Painting | Top row | Bottom row |
| --- | --- | --- |
| [Tools](daybook-tools-v1-agy.jpg) | Knife · Stun baton | Steam canister · Breaching charge |
| [Armour](daybook-armour-v1-agy.jpg) | Work shirt · Vest · Plate | Composite vest · Sealed suit · Bulwark plate |

## Still to paint

The free plan's image quota ran out on 2026-12-24. The prompts are ready to run.

- **[Cell carbine and field stim](cells.txt),** with [the guns](guns-v1-agy.jpg) and [the kit](kit-v1-agy.jpg) as references. Replace `cells-v1-local.png` in the script with the new sheet. The figures show the plain carbine for both guns until it has figures of its own.
- **[The open range](range.txt),** with [the guns](guns-v1-agy.jpg) and [the kit](kit-v1-agy.jpg) as references and [the stand-ins](range-v1-local.png) for the layout. Replace `range-v1-local.png` in the script. The shotgun and the coat also need figures of their own: the shotgun borrows the carbine's row.
- **[For friends](friends.txt),** with [the guns](guns-v1-agy.jpg) and [the kit](kit-v1-agy.jpg) as references and [the stand-ins](friends-v1-local.png) for the layout. Replace `friends-v1-local.png` in the script. The heavy gun also needs figures of its own: it borrows the carbine's row.
- **[Helmets](helmets.txt),** with [the figures](figures-v1-agy.jpg) as the style reference and [the stand-ins](helmets-v1-local.png) for the layout. Replace `helmets-v1-local.png` in the script, then check `HEAD` there so that every helmet still covers the painted one.
- **[Four guns for the Daybook](daybook-guns.txt),** with [the guns](guns-v1-agy.jpg) as the appearance reference and [the Pump Street scale](../concepts/pump-street/scale-v1-agy.jpg) as the painting style. The first one replaces the [carbine's stand-in](../catalogue/README.md#no-painting).
- **[The carbine figures again](figures-carbine.txt),** with [the first try](figures-v1-agy.jpg) as the sheet to edit and [the cropped carbine](carbine-crop-v1-local.png) as the gun. The vest, plate and bulwark figures hold a carbine with a telescope that the real one does not have. Put the new sheet first in `FIGURES` in the script.
