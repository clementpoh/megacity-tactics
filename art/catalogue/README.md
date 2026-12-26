# Daybook pictures

The [Daybook](../../docs/design/interface/catalogue.md#pictures) has one square per page. Run `python3 scripts/crop_catalogue.py` with Pillow to rebuild the squares. The script records the crop in fractions of the source width.

## No painting

`borer.jpg` is a render of the [game model](../../scripts/model_borer.py), until a painting from [this brief](../concepts/creatures/borer.txt) is picked. So is `husk.jpg`, from [its model](../../scripts/model_husk.py) and [its brief](../concepts/creatures/husk.txt).

The five hired groups use stills of their game models until the [line-up](../concepts/armed-groups/README.md) is painted: `tallymen.jpg`, `sumpers.jpg`, `ferrymen.jpg`, `quiet-hours.jpg` and `old-garrison.jpg`. They come from `crew_scene` at 3840 by 2160, the near view.

If a new page needs a still, put its JPEG here and list the filename in backticks under this heading. The catalogue test compares that list with this directory. Remove both when the painting lands.

Evenhand's page shows its counter flyer, which is drawn in `evenhand.svg` and rendered to `evenhand.png`. The [painted branch](../concepts/armed-groups/README.md) can replace it.

The finished VIGIL mark in `vigil.png` comes from `art/ui/crests.svg`.

## Picked paintings

| Source and prompt | Pages, in reading order |
| --- | --- |
| [Hazards](../concepts/daybook/hazards-v1-agy.jpg) · [brief](../concepts/daybook/hazards.txt) | Water, live water, fire, steam, oil, foam, gas, filing a report, heat and secrecy |
| [City life](../concepts/daybook/city-life-v1-agy.jpg) · [brief](../concepts/daybook/city-life.txt) | Reservoir ward, shooting and cover, action points, exposés, inquiries. The tram square is spare. |
| [Issued equipment](../equipment/daybook-guns-v1-agy.jpg) · [brief](../equipment/daybook-guns.txt) | Carbine, marksman rifle, pistol, suppressed pistol. See the [other equipment paintings](../equipment/README.md#daybook-pages). |
| [Tools](../equipment/daybook-tools-v1-agy.jpg) · [brief](../equipment/daybook-tools.txt) | Knife, stun baton, steam canister, breaching charge |
| [Armour](../equipment/daybook-armour-v1-agy.jpg) · [brief](../equipment/daybook-armour.txt) | Vest, plate, composite vest, sealed suit, bulwark plate. The work shirt is spare. |
| [Caisson assembly halls](../concepts/caisson-depths/halls-v1-agy.jpg) · [brief](../concepts/caisson-depths/halls.txt) | Caisson Syndicate |

## Designed, not in the game yet

See the [enemy roster](../../docs/design/enemies.md#shape-of-the-roster) for spoilers. The [Act One studies](../concepts/creatures/README.md#act-one-studies) need a tactical scale check before choosing card art. Later creatures still need studies and selections.

| Act | Creatures without a picked painting |
| --- | --- |
| 1 | Afterimages, Murmurations |
| 2 | Seep, Keelworm |
| 3 | Folds, the Regard, Shepherd |
