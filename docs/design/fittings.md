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

Wear gathers around service plates, bolts and the waterline. Lamps under stair landings light the level below and disappear with the landing. Their housings reach −0.109, above the lowest balcony beam. Where two galleries share an exposed edge, the post and its braces fit in the outer 0.09 of the tile, between 0.41 and 0.50 from the centre. They cut away with the upper level. Decorative service cables and hanging fixtures sit beyond the playable grid. Cargo hoists inside the boundary have working controls. These details leave movement and sight rules unchanged.

Run `cargo run --example calyx_landmarks_check -- /tmp/calyx-finishes 1280 720 finishes` to inspect the nine headquarters and four ordinary buildings. The last digit of each PNG name identifies the view. The opening (0) keeps fog of war. The overview (1), upper deck (2) and entry level (3) reveal the terrain for inspection. The preceding digits give the area index printed during capture.

## Motion, damage and visibility

The planter base, press housing and conveyor stay fixed. The foliage bends from the soil, the press head moves vertically, the load slides over the rollers and the fan turns around its hub. Each moving mesh is shared by all copies of the fitting. The height table includes the moving part at rest. Remembered objects hold their last pose. A lift carriage follows the passenger during the vertical segment of a ride.

A broken cell keeps a low silhouette of its original fitting, such as a split seat frame, bent casing or broken pane. The starting plan supplies this detail even on a restored map. Gas and power failures leave scorch marks. Fresh impacts throw fragments, with dust reserved for materials other than glass and metal. A repair clears the marks with the rubble.

On automatic cutaway, small chevrons identify the squad and a double chevron marks the active agent. Explicit floor selection shows chevrons only on that floor. The camera frames the highest known terrain at or below the selected level. If the nearest known tile on that deck lies more than one fifth of the camera distance from the focus, the camera pans to it. Stairs and lifts still follow the agent to the actual destination.

### Inspection tools

Use the capture command above with one of these final arguments in place of `finishes`.

- `readability` captures both wings of each area type with fog enabled, at deployment, from the reverse angle and after Page Up.
- `fixtures` captures three frames per mechanism, before, midway through and after a command. The five sequences show an office door, residential curtain, archive shelf, Aqueduct walkway and Treatment drain. The drain study supplies a small test spill. No campaign or save is involved.
- `motion` captures a 30 fps sequence of planting, channels, machinery, seating and windows. This study damages only the displayed grid and runs without a campaign.
- `profile` prints CSV rows beginning with `profile`, followed by area, level count, view, sample count and mean, median and 95th percentile frame intervals in milliseconds. Each view discards 45 warm-up frames and measures 120 consecutive wall-clock intervals. The opening uses normal fog. The revealed overview draws all levels. Compare the same resolution and build settings with other builds stopped. These offscreen intervals include the app and renderer and do not measure display refresh or GPU time alone.

### Terrain audit, 2026-12-20

The prototype seed generated 958 sections. The [catalogue check](../../crates/sim/tests/terrain.rs) found 958 public address terminals, 466 privacy curtains, 238 sliding shelves, 236 drains and 355 retractable spans with layout 3. These are fixture counts. A section can contain several spans. The [site tests](../../crates/sim/tests/sites.rs) check access to a neighbouring tile for every fixture, along with exits, occupants and objectives.

For all 958 sections, the six contracts give 958 × 6 = 5,748 checks with a visiting team. The checks cover stable fixture wiring between contracts and paths to objective markers. The catalogue test compares every pair of floor plans for exact duplicates, ignoring people and ownership. A unique footprint can still feel familiar.

#### Where actions change a route

Layout 3 traces minimum AP paths from the entrance to the section's fixed objective areas, stairs and exits before installing devices. The same procedure runs for each contract, even when the actual evidence shifts to make room for someone. It favours narrow crossings, keeps moving spans off stair landings and favours water near drains and hydrants. Ordinary doors keep their layout 2 positions so existing shortcuts remain open to foot traffic. Locked passages favour busy routes. Wiring stays stable if the objective or squad changes. Layouts 1 and 2 retain their old generators for playback.

The [placement check](../../crates/sim/src/grid/terrain/placement.rs) takes the first section of each area and wing. It counts the **moving tile**, not the control. A bay counts once if a shelf, hatch or bridge can close a tile on any of the reference paths.

| Sample | Layout 2 on route / installed | Layout 3 on route / installed |
| --- | --- | --- |
| 30 front sections | 11 / 41 | 49 / 60 |
| 30 service sections | 5 / 34 | 36 / 37 |
| Both | 16 / 75 | 85 / 97 |

The score measures placement against the same paths used for generation. It cannot tell us which shortcuts a player will actually use. Twelve moving tiles sit off those paths. Requiring a free adjacent control, a dry tile, a safe landing and a clear objective can limit placement. Upper decks repeat the same bridge or hatch action across floors, especially in the taller industrial buildings.

#### Scripted mission audit

Run `cargo run -p sim --example section_audit` for CSV results. The [audit](../../crates/sim/examples/section_audit.rs) uses the campaign comparison squad with normal fog, a prototype city, mission seed 17, no outside team and no pressure. It samples one address per area and wing across six contracts. Scoring stops after 30 rounds or 1,000 orders. On timeout the script checks the replay and logs a separate continuation up to 60 rounds or 2,000 orders.

| Contract | Squad wins out of 60 | Reached the limit |
| --- | --- | --- |
| Combat | 60 | 0 |
| Rescue | 60 | 0 |
| Investigation | 60 | 0 |
| Containment | 60 | 0 |
| Infiltration | 58 | 2 |
| Evacuation | 60 | 0 |

Layout 2 and layout 3 gave identical outcomes in these 360 trials. All 360 layout 2 starting hashes were reproduced with the compatibility path. With the updated campaign comparison squad, two service infiltrations exceeded the scoring limit. Assembly finished in the continuation. At the scoring limit the Nave scout had yet to discover a return path to the west exit. It did not finish during the continuation. With full map knowledge, the [scripted traversal test](../../crates/game/tests/section_runs.rs) finished Assembly and Nave in 12 rounds each and Beds in 15. All three command logs replayed correctly.

The script completes 358 of 360 cases without deliberately operating the new devices. That makes them optional in this sample. It also raises a design question for human playtests. Can players see a reason to change a route, and do they notice the longer return trip in service wings? Compare travel time and collateral with and without a shortcut before tuning difficulty.

#### Earlier visual and frame-time studies

The visual sample covers one front and one service section for each of 30 area types. At 1280 × 720, `floors` produced 164 deck views and `readability` produced 30 × 2 × 3 = 180 views with fog. The sample checks framing and cutaways across the area types. It does not cover every address or every interaction state.

Three `profile` runs sampled 5 sections × 2 views × 120 intervals × 3 runs = 3,600 intervals. Taking the middle of the three medians for each view gave 7.62–11.68 ms across the ten views. Pump Street at deployment had 95th percentiles of 7.65, 111.79 and 9.35 ms. A fourth run after the workspace checks added 1,200 intervals. Pump Street at deployment measured 16.96 ms at the 95th percentile, and all ten views measured 16.96–17.52 ms at that percentile. The earlier spike did not recur. The change in pacing between runs makes these observations unsuitable for a frame-rate guarantee.

## Pools and channels

Built-in pools and the Reservoir ward service channels have a bed at −0.090, water at 0.134 and stone coping at 0.200 with a brass strip reaching 0.204. These heights use the same local origin as the furniture. Only the outer edges of a basin have coping. The ripple pattern repeats every four tiles. Each cell keeps its own visibility and electrical effects. Narrow channels carry moving glints along the banks. Spills and charged water have no glints.

Spilled water uses a thin overlay centred at 0.220. Bursting a main leaves the original paving and banks in place. Walking costs the same at either depth. Only a permanent basin cushions a fall. A drain clears connected spills and leaves the basin intact. The grid records permanent water before applying district flooding.

## Worktops

The bench top sits at 0.5925 and the cabinet top at 0.6880. Centre attachments at the origin of the top surface. Keep them inside the smaller shared footprint of 0.94 × 0.84. The 16 attachments include a monitor, register, ledger, bottles, microscope, bread, cloth bolts, kitchenware, tea, orrery, dial, bonds, files, studio camera, relay and candles. Bases and attachments bake into one mesh per combination.

## Measured catalogue

The maximum comes from the highest vertex in each [cached fitting](../../crates/game/src/city/fittings.rs), including attachments. Values are rounded to four decimal places. The catalogue test checks this table against the generated meshes.

| Piece | Maximum | Wear height | Debris |
| --- | ---: | ---: | --- |
| Shutter | 1.4600 | 1.4600 | Metal |
| LiftPad | 0.2000 | 0.1740 | Metal |
| Column | 1.4300 | 1.4300 | Chips |
| Pier | 1.3100 | 1.3000 | Metal |
| Seat | 0.8230 | 0.5350 | Timber |
| Counter | 0.9060 | 0.6880 | Timber |
| Planter | 0.8400 | 0.5330 | Chips |
| Console | 0.9180 | 0.6880 | Chips |
| Stacks | 1.2800 | 1.2800 | Timber |
| Cot | 0.7800 | 0.7250 | Timber |
| Machine | 0.8780 | 0.8780 | Metal |
| Bars | 1.3100 | 1.3100 | Metal |
| Window | 1.3575 | 1.3440 | Glass |
| Sofa | 0.8000 | 0.5700 | Timber |
| Stall | 1.3035 | 0.6250 | Produce |
| Partition | 1.3245 | 1.3245 | Timber |
| Fern | 1.3436 | 0.4500 | Timber |
| Ledger | 0.9600 | 0.6880 | Timber |
| Ward | 0.9950 | 0.6110 | Chips |
| Theatre | 1.0000 | 0.6110 | Chips |
| Rollers | 0.8070 | 0.8070 | Metal |
| Press | 1.0120 | 1.0120 | Metal |
| Pallet | 0.7070 | 0.6950 | Timber |
| Cable | 0.8230 | 0.8230 | Metal |
| Dispensary | 0.8605 | 0.5925 | Glass |
| LaboratoryBench | 1.0188 | 0.5925 | Glass |
| Baking | 0.7640 | 0.5925 | Timber |
| Cloth | 0.9825 | 0.5925 | Timber |
| Kitchen | 0.9005 | 0.5925 | Timber |
| Dial | 0.7310 | 0.6685 | Chips |
| Orrery | 0.9995 | 0.6685 | Chips |
| Bonds | 0.8675 | 0.5925 | Chips |
| StudioCamera | 0.9985 | 0.5925 | Chips |
| Relay | 1.0115 | 0.5925 | Metal |
| Candles | 1.0115 | 0.5925 | Timber |
| Files | 0.8200 | 0.5925 | Timber |
| Tea | 0.7775 | 0.5925 | Timber |
| Citrus | 1.7126 | 0.5400 | Timber |
| CitrusCart | 1.3728 | 0.5400 | Metal |
| DutyDesk | 1.2941 | 0.6700 | Metal |

[Orchard Row](opening-chapter.md#playable-orchard-row-study) uses the Hall rise of 2.5. The lift surround is a separate fitting over the walkable LiftPad on each floor. Its brass roof ring reaches 1.726. The taller tree sits on the open platform. The trolley uses a shorter tree to keep the queue visible.

## Interactive fittings

[Hardware](../../crates/game/src/city/fittings/hardware.rs) caches the movable furniture, door frames, valves, controls, grate and deck inserts. The map retains the last visible model and rail mask in fog. The cart and shelves use the same caster and tray construction. A trolley reaches 0.735, a rolling shelf 1.255, a folded curtain 1.2225 and a doorway 1.335. Keep controls near the corner of walkable cells. See [interactive terrain](tactical.md#interactive-terrain-pushing-and-falling) for commands.

The entrance desk is reserved for the local clue. Look for matching ticket numbers in the Concourse, red seals in the Archives, crumbs on café plates and an occupancy light over occasional empty ward beds. Lift-bank directories beyond the brass line use the building’s actual floor labels. The exterior walkways cut away with the far facade and never contribute to the pathfinder.
