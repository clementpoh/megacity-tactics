# Tactical fitting dimensions

All measurements use one tile width as the unit. The origin is the base of the local level. The standing plane is 0.2000 above it. For example, the sofa reaches 0.8000 at its back, or 0.8000 − 0.2000 = 0.6000 above the standing plane. The wear height locates the surface where cracks appear. A seat takes wear on its cushion.

The [storey table](art-direction.md#vertical-scale) covers all 30 areas. The column and pier measurements below cover the base section. Extensions run to 0.045 below the next level origin and cut away with the upper floor. Balconies have a top rail at 0.4500 and the lowest beam reaches 0.1140 below the level origin. Stairs rise 0.1000 per tread, with 16 treads per turn.

## Finishes and gallery supports

The [material library](../../crates/game/src/city/fittings/materials.rs) shares five pairs of 128 × 128 colour and normal maps. Paving repeats every two tiles in both directions. Each tile takes its offset from the grid so the pattern stays aligned across holes and cutaways. A building can tint the ground floor and galleries separately. Crests and runners keep their original colours.

| Finish | Roughness | Metallic | Visible detail |
| --- | ---: | ---: | --- |
| Marble | 0.32 | 0 | Veins and bevelled joints |
| Oak | 0.58 | 0 | Staggered boards and grain |
| Brushed steel | 0.44 | 0.44 | Panel lips and rivets |
| Porcelain | 0.25 | 0 | Glaze and recessed grout |
| Concrete | 0.91 | 0 | Pits and dirt along joints |

Wear gathers around service plates, bolts and the waterline. Lamps under stair landings light the level below and disappear with the landing. Their housings reach −0.109, above the lowest balcony beam. Where two galleries share an exposed edge, the post and its braces fit in the outer 0.09 of the tile, between 0.41 and 0.50 from the centre. They cut away with the upper level. Service cables and hanging fixtures sit beyond the playable grid. These details leave movement and sight rules unchanged.

Run `cargo run --example calyx_landmarks_check -- /tmp/calyx-finishes 1280 720 finishes` to inspect the nine headquarters and four ordinary buildings. The last digit of each PNG name identifies the view. The opening (0) keeps fog of war. The overview (1), upper deck (2) and entry level (3) reveal the terrain for inspection. The preceding digits give the area index printed during capture.

## Pools and channels

Built-in pools and the Reservoir ward service channels have a bed at −0.090, water at 0.134 and stone coping at 0.200 with a brass strip reaching 0.204. These heights use the same local origin as the furniture. Only the outer edges of a basin have coping. The ripple pattern repeats every four tiles. Each cell keeps its own visibility and electrical effects.

Spilled water uses a thin overlay centred at 0.220. Bursting a main leaves the original paving and banks in place. Water depth is visual and does not affect movement.

## Worktops

The bench top sits at 0.5925 and the cabinet top at 0.6880. Centre attachments at the origin of the top surface. Keep them inside the smaller shared footprint of 0.94 × 0.84. The 16 attachments include a monitor, register, ledger, bottles, microscope, bread, cloth bolts, kitchenware, tea, orrery, dial, bonds, files, studio camera, relay and candles. Bases and attachments bake into one mesh per combination.

## Measured catalogue

The maximum comes from the highest vertex in each [cached fitting](../../crates/game/src/city/fittings.rs), including attachments. Values are rounded to four decimal places. The catalogue test checks this table against the generated meshes.

| Piece | Maximum | Wear height | Debris |
| --- | ---: | ---: | --- |
| Shutter | 1.4600 | 1.4600 | Chips |
| LiftPad | 0.2000 | 0.1740 | Chips |
| Column | 1.4300 | 1.4300 | Chips |
| Pier | 1.3100 | 1.3000 | Chips |
| Seat | 0.8230 | 0.5350 | Timber |
| Counter | 0.9060 | 0.6880 | Timber |
| Planter | 0.8400 | 0.5330 | Chips |
| Console | 0.9180 | 0.6880 | Chips |
| Stacks | 1.2800 | 1.2800 | Timber |
| Cot | 0.7800 | 0.7250 | Timber |
| Machine | 0.8780 | 0.8780 | Chips |
| Bars | 1.3100 | 1.3100 | Chips |
| Window | 1.3575 | 1.3440 | Glass |
| Sofa | 0.8000 | 0.5700 | Timber |
| Stall | 1.3035 | 0.6250 | Produce |
| Partition | 1.3245 | 1.3245 | Timber |
| Fern | 1.3436 | 0.4500 | Timber |
| Ledger | 0.9600 | 0.6880 | Timber |
| Ward | 0.9950 | 0.6110 | Chips |
| Theatre | 1.0000 | 0.6110 | Chips |
| Rollers | 0.8070 | 0.8070 | Chips |
| Press | 1.0120 | 1.0120 | Chips |
| Pallet | 0.7070 | 0.6950 | Timber |
| Cable | 0.8230 | 0.8230 | Chips |
| Dispensary | 0.8605 | 0.5925 | Glass |
| LaboratoryBench | 1.0188 | 0.5925 | Glass |
| Baking | 0.7640 | 0.5925 | Timber |
| Cloth | 0.9825 | 0.5925 | Timber |
| Kitchen | 0.9005 | 0.5925 | Timber |
| Dial | 0.7310 | 0.6685 | Chips |
| Orrery | 0.9995 | 0.6685 | Chips |
| Bonds | 0.8675 | 0.5925 | Chips |
| StudioCamera | 0.9985 | 0.5925 | Chips |
| Relay | 1.0115 | 0.5925 | Chips |
| Candles | 1.0115 | 0.5925 | Timber |
| Files | 0.8200 | 0.5925 | Timber |
| Tea | 0.7775 | 0.5925 | Timber |
