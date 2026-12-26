# Daybook pictures

The [Daybook](../../docs/design/interface/catalogue.md#pictures) has one square per page. Run `python3 scripts/crop_catalogue.py` with Pillow to rebuild the squares. The script records the crop in fractions of the source width.

## No painting

`borer.jpg` is a render of the [game model](../../scripts/model_borer.py), until a painting from [this brief](../concepts/creatures/borer.txt) is picked. So is `husk.jpg`, from [its model](../../scripts/model_husk.py) and [its brief](../concepts/creatures/husk.txt).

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
| [Hired groups](../concepts/armed-groups/lineup-v1-agy.jpg) · [brief](../concepts/armed-groups/lineup.txt) | Tallymen, Sumpers, Ferrymen, Quiet Hours, Old Garrison |
| [Murmurations](../concepts/murmurations-v1-agy.jpg) · [brief](../concepts/murmurations.txt) | Murmuration |
| [Caisson assembly halls](../concepts/caisson-depths/halls-v1-agy.jpg) · [brief](../concepts/caisson-depths/halls.txt) | Caisson Syndicate |

## Places on case files

`crop_catalogue.py` also cuts thirteen place paintings into `crates/game/assets/places`. The [case file](../../docs/design/campaign.md) shows one beside it when the case is in a painted place. To add a place, add its painting to `PLACES` in the script and its name to `painting` in `crates/game/src/city/hud/files/places.rs`.

| Paintings | Places |
| --- | --- |
| [Founders’ Reserve](../concepts/reserve/README.md) | Banking hall, administrative floor, vaults |
| [Wellspring](../concepts/wellspring/README.md) | Control hall, underground substation |
| [North Intake](../concepts/waterworks/README.md) | Reservoir, treatment works |
| [Caisson depths](../concepts/caisson-depths/README.md) and [lift junction](../concepts/caisson/README.md) | Assembly halls, maintenance tunnels |
| [Factory](../concepts/factory/README.md), [East Ward](../concepts/east-ward/README.md), [East apartments](../concepts/east-apartments/README.md), [Pump Street](../concepts/pump-street/README.md) | Factory, hospital, residential tower, Pump Street |

## Designed, not in the game yet

See the [enemy roster](../../docs/design/enemies.md#shape-of-the-roster) for spoilers. The [Act One studies](../concepts/creatures/README.md#act-one-studies) need a tactical scale check before choosing card art. Later creatures still need studies and selections.

| Act | Creatures without a picked painting |
| --- | --- |
| 1 | Afterimages |
| 2 | Seep, Keelworm |
| 3 | Folds, the Regard, Shepherd |
