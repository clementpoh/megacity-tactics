# Equipment pictures

[Equipment design](../../docs/design/equipment.md#the-equipment-screen) · [How to run Antigravity](../concepts/README.md#making-one)

Clement asked for these on 2026-12-24. They follow the armour and colours of the [squad sheet](../concepts/squad-sheet-v1-agy.jpg). Each painting has its prompt as `.txt` and its record as `.json`.

## The equipment screen

| Painting | Holds |
| --- | --- |
| [Guns](guns-v1-agy.jpg) | Carbine, marksman rifle, pistol, suppressed pistol. The carbine follows [its model in the game](../catalogue/carbine.jpg) |
| [Kit](kit-v1-agy.jpg) | Knife, stun baton, and the steam canister and breaching charge for the belt. Its four guns were replaced, because they looked like real ones |
| [Armour](armour-v1-agy.jpg) | A work shirt for no armour, vest, plate, composite vest, sealed suit, bulwark plate |
| [Figures](figures-v1-agy.jpg) · [with the rifle](figures-rifle-v1-agy.jpg) | The agent in each armour, holding each main weapon. The script paints the bare arms as sleeves, because one figure stands for every agent |

`python3 scripts/cut_equipment.py` (Pillow and NumPy) removes the magenta and writes `equipment.png`, `equipment-small.png` and `figure.png` in `crates/game/assets/ui`.

**To add an item:** paint it on flat magenta with [the kit sheet](kit-v1-agy.jpg) as the style reference, add it to `ITEMS` in the script and to `Gear` in `crates/game/src/symbols.rs` in the same order, and run the script. New armour or a new main weapon also needs its figures. A test fails if an item has no picture.

## Daybook pages

A square painting for an item's page in the [Daybook](../../docs/design/interface/catalogue.md). No item but the carbine has a page yet. To use one, add its square to `CROPS` in `scripts/crop_catalogue.py` in the same change as its page, because a test refuses a picture that no page shows.

| Painting | Top row | Bottom row |
| --- | --- | --- |
| [Tools](daybook-tools-v1-agy.jpg) | Knife · Stun baton | Steam canister · Breaching charge |
| [Armour](daybook-armour-v1-agy.jpg) | Work shirt · Vest · Plate | Composite vest · Sealed suit · Bulwark plate |

## Still to paint

The free plan's image quota ran out on 2026-12-24. Both prompts are ready to run.

- **[Four guns for the Daybook](daybook-guns.txt),** with [the guns](guns-v1-agy.jpg) as the appearance reference and [the Pump Street scale](../concepts/pump-street/scale-v1-agy.jpg) as the painting style. The first one replaces the [carbine's stand-in](../catalogue/README.md#no-painting).
- **[The carbine figures again](figures-carbine.txt),** with [the first try](figures-v1-agy.jpg) as the sheet to edit and [the cropped carbine](carbine-crop-v1-local.png) as the gun. The vest, plate and bulwark figures hold a carbine with a telescope that the real one does not have. Put the new sheet first in `FIGURES` in the script.
