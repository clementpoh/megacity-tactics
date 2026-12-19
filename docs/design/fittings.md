# Tactical fitting dimensions

All measurements use one tile width as the unit. The origin is the base of the local level. The standing plane is 0.2000 above it. For example, the sofa reaches 0.8000 at its back, or 0.8000 − 0.2000 = 0.6000 above the standing plane. The wear height locates the surface where cracks appear. A seat takes wear on its cushion.

The [storey table](art-direction.md#vertical-scale) covers all 30 areas. The column and pier measurements below cover the base section. Extensions run to 0.045 below the next level origin and cut away with the upper floor. Balconies have a top rail at 0.4500 and the lowest beam reaches 0.1140 below the level origin. Stairs rise 0.1000 per tread, with 16 treads per turn.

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
