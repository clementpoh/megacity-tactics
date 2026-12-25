# Catalogue pictures still to paint

Clement, 2026-12-23: keep track of the pages without art. The [Catalogue](../../docs/design/interface/catalogue.md#pictures) gives every page a picture, so a page with no painting uses a stand-in from this folder. A test fails if a stand-in is missing from the first table.

To replace one, paint and pick it as described in [Making one](../concepts/README.md#making-one), point its line in `scripts/crop_catalogue.py` at the painting, then delete the stand-in and its row.

## No painting

| Page | Stand-in | What the painting should show |
| --- | --- | --- |
| Carbine | `carbine.jpg` | The issued carbine in side view, ivory enamel over blue-grey housing |
| Water | `water.jpg` | A burst main spreading across pale paving |
| Live water | `live-water.jpg` | The same flood with a cut cable in it, clearly dangerous at a glance |
| Fire | `fire.jpg` | A gas line burning beside timber stalls |
| Steam | `steam.jpg` | A white bank of steam hiding a street |
| Oil | `oil.jpg` | A black slick under a burst drum in a workshop, one edge alight |
| Foam | `foam.jpg` | White foam across a hall floor, with a person crossing beside a dead cable |
| Gas | `gas.jpg` | A yellow haze round a cracked gas main |

`vigil.png` is the finished VIGIL mark from `art/ui/crests.svg`, so it needs no painting.

## Borrowed painting

These have art, but it was painted for something else. They matter less than the eight above.

| Page | Borrows | A better subject |
| --- | --- | --- |
| Filing a report | The Pump Street scale and its receipt | A Bureau desk with a report and three stamps |
| Heat, secrecy and spread | The Orchard Row tram stop | A crowd under a Panorama screen |
| Reservoir ward | The Pax Mutual fortress, also on the Pax page | Charter Steps and the aqueducts |
| Shooting and cover | The first Pump Street layout | An agent braced behind a low wall |
| Action points | The Caisson cutaway | A squad moving through a room |
| Exposés | The Panorama figure from the faction staff sheet | A city screen showing the Bureau's own door |
| Inquiries | The Pax figure from the same sheet | A cordon across a ward street |

## Designed, not in the game yet

These need a painting before they can have a card. The [enemy roster](../../docs/design/enemies.md#shape-of-the-roster) describes them (**spoilers**).

| Act | Creatures without a picked painting |
| --- | --- |
| 1 | Afterimages, Murmurations ([prompt written](../concepts/murmurations.txt)) |
| 2 | Seep, Borers, Keelworm |
| 3 | Folds, the Regard, Husks, Shepherd |

Heavy weapons and backpacks in the [equipment design](../../docs/design/equipment.md) have none either. The armour, the melee weapons and the belt items have [paintings ready for their pages](../equipment/README.md#daybook-pages).
