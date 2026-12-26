# Tactical fitting dimensions

[Design guide](README.md) · [Measured catalogue](#measured-catalogue) · [Interactive fittings](#interactive-fittings) · [Terrain and mission audit](playtests/terrain-audit.md)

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

## Light below ground

Every section below street level is [lit by its lamps](../../crates/game/src/lighting.rs). Fill light, daylight and sky reflections drop so the work lamps set the contrast, the lamp housings glow slightly, and haze starts beyond the framed floor, so zooming out never greys the squad. Lamps are amber in the archives, vaults and works. The Pax detention centre is lit white and more evenly. Every floor finish has a wear map, with damp and trodden patches that catch the light.

Run `cargo run --example calyx_landmarks_check -- /tmp/underground 1440 810 underground` to capture the front section of all seven areas, with fog at deployment and then with the terrain revealed.

### Homes and markets

The flats get warm late sun and brighter amber lamps. The shops and Pump Street get noon light, with darker shade under the awnings and galleries. Both use less light overall than the Canopy setting, so the movement outlines are not lost on pale floors. Dim the lights rather than the camera exposure, which dims the outlines too.

Append `streets` in place of `underground` to capture the front section of all three areas.

### Civic halls, works and gardens

Every other section at or above street level stays sunny. The sun is almost as strong as over the city, and the Glasshouse gets the strongest. Fill and sky reflections drop so columns and galleries cast clear shade, and haze starts beyond the framed floor. The works keep more fill, because their steel decks are dark. Use `civic` to capture them.

## Motion, damage and visibility

The planter base, press housing and conveyor stay fixed. The foliage bends from the soil, the press head moves vertically, the load slides over the rollers and the fan turns around its hub. Copies of the same variant share a moving mesh. Remembered objects hold their last pose. A lift carriage follows the passenger during the vertical segment of a ride.

A broken cell keeps a low silhouette of its original fitting, such as a split seat frame, bent casing or broken pane. The starting plan supplies this detail even on a restored map. Gas and power failures leave scorch marks. Fresh impacts throw fragments, with dust reserved for materials other than glass and metal. A repair clears the marks with the rubble.

On automatic cutaway, small chevrons identify the squad and a double chevron marks the active agent. Explicit floor selection shows chevrons only on that floor. The camera frames the highest known terrain at or below the selected level. If the nearest known tile on that deck lies more than one fifth of the camera distance from the focus, the camera pans to it. Stairs and lifts still follow the agent to the actual destination.

### Inspection tools

For the Glasshouse and Pump Street, the [matched review](art-direction.md#matched-reviews) collects gameplay, detail, motion and performance together. For individual studies, use the capture command above with one of these final arguments in place of `finishes`.

- `profile-window amarant` measures the Glasshouse in a visible window. Use `1280 720` for the default window. Replace `amarant` with another standalone section to measure it.
- `orbit amarant` records a half turn with the squad in view. `glasshouse-break` and `market-break` record two seconds around a break on the display copy.

- `readability` captures both wings of each area type with fog enabled, at deployment, from the reverse angle and after Page Up.
- `fixtures` captures three frames per mechanism, before, midway through and after a command. The five sequences show an office door, residential curtain, archive shelf, Aqueduct walkway and Treatment drain. The drain study supplies a small test spill. No campaign or save is involved.
- `motion` captures a 30 fps sequence of planting, channels, machinery, seating and windows. This study damages only the displayed grid and runs without a campaign.
- `profile` (all studies, or one with a section name such as `profile caisson`) prints CSV rows beginning with `profile`, followed by area, level count, view, sample count and mean, median and 95th percentile frame intervals in milliseconds. Each view discards 45 warm-up frames and measures 120 consecutive wall-clock intervals. The opening uses normal fog. The revealed overview draws all levels. Compare the same resolution and build settings with other builds stopped. These offscreen intervals include the app and renderer and do not measure display refresh or GPU time alone.

### Glasshouse visual study

The Seedling Walk is a public nursery. Follow the green runner between the irrigation channels to the fanlight and plum Amarant standards. A pair of satchels and a pressed flower on a worksheet tie the labels on the pots to a school visit. The opposite bench holds a watering can and a trowel. Both Glasshouse wings share this dressing.

The [Blender source](../../art/blender/glasshouse.py) repeats the vault fanlight in the case panels and the six petals of the standard in the flowers. Each case body and each of four foliage variants uses a single shared mesh with baked vertex colours. The moving plants use the existing soil pivots. The case reuses the porcelain maps. Rebuild with `scripts/build-art.sh glasshouse`.

The low beds remain in view when the tall planting and vault cut away. Overhead ribs cast shadows through the cutaway without blocking the camera. A darker porcelain finish marks the damp paving beside permanent channels. The cases have brushed brass edging and a reflective film over opaque coloured panes that mark the sight boundary. The film and trim disappear with the case. Drippers and foliage freeze outside current sight and disappear with their planter.

Run `cargo run --example calyx_landmarks_check -- /tmp/seedling-walk 1440 810 glasshouse` to capture the same five frames after each change. Keep each run in a separate directory. The study uses the Amarant investigation layout without actors, fog or HUD.

| PNG | View | Check |
| --- | --- | --- |
| 0000 | Eye level on the entry floor | Clear aisle, planting silhouettes and the arch at the end of the walk |
| 0001 | Upper galleries | Separation of the decks and clearance above the planting |
| 0002 | Entry floor from above | Paths, cover and the near edge cutaway |
| 0003 and 0004 | One glass case, intact and broken | The case disappears with its cell and leaves glass debris. Damage affects only the display copy. |

For the [location review](art-direction.md#reviewing-a-location), run the capture again with `amarant` in place of `glasshouse` and a fresh output directory. The first frame shows deployment with fog, actors and UI. The following two reveal terrain for inspection.

To check motion and the Window reveal in daylight, capture the nine-second study at 30 frames per second.

```sh
cargo run --example calyx_landmarks_check -- /tmp/seedling-visitors 1440 810 glasshouse-window
ffmpeg -framerate 30 -i /tmp/seedling-visitors/%04d.png -frames:v 270 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/seedling-visitors.mp4
```

Watch the drippers, the bench and then the visitors under the fanlight. The example stages three figures and plays the game's Window animation. It never reads a hidden civilian identity, issues a battle command or writes a campaign save. Use `amarant` to check the actual mission.

### Senate visual study

The delegates left in the middle of a roll call. A coat hangs over a chair, tea sits beside an open ledger and the two passes on the ballot desk bear the same thumbprint. The [Senate furniture](../../crates/game/src/city/fittings/senate/furniture.rs) replaces the standard seat, ledger and reception desk in the Assembly. Each voting lens belongs to its chair and disappears with it.

Use a fresh directory for each capture. The first command records seven fixed views without actors, fog or HUD. The second checks the evacuation with the normal deployment view followed by two views with terrain revealed.

```sh
cargo run --example calyx_landmarks_check -- /tmp/senate-study 1440 810 senate
cargo run --example calyx_landmarks_check -- /tmp/senate-live 1440 810 senate-live
```

| Frames | What to check |
| --- | --- |
| 0000–0002 | Follow the crimson aisle to the clock. From above, the near gallery cuts away and the brass sill marks the edge of play. |
| 0003 | Compare the two passes at the ballot desk. |
| 0004–0005 | Breaking one chair in the display copy removes its lens and leaves the adjacent chairs intact. |
| 0006 | Look up at the stained glass. Only the leadwork casts shadows. |

For the [staged roll call](../../crates/game/examples/calyx_landmarks_check/senate.rs), watch the empty chair after the close-up of the passes. One green light comes on. In the playable evacuation (`cargo run -- --section senate`), every lens stays dark. The example changes only the rendering and issues no battle commands.

```sh
cargo run --example calyx_landmarks_check -- /tmp/senate-vote 1440 810 senate-vote
ffmpeg -framerate 30 -i /tmp/senate-vote/%04d.png -frames:v 390 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/senate-vote.mp4
```

### Caisson visual study

At the Lift junction the squad enters on B26 beside a time clock, a jacket and two matching cards. The duty worker is one level up, inside the meter booth. The [concept paintings](../../art/concepts/caisson/README.md) compress the return walks into the distance. The playable rescue keeps both upper decks, the spiral stairs and the lift. The shaft beyond the brass edge is scenery.

The [booth panels](../../crates/game/src/city/fittings/caisson.rs) follow the existing wall cells in both tunnel wings. The panes are opaque. The three lamps sit above the rail and disappear with the middle panel. The [clock, lever and stamps](../../crates/game/src/city/fittings/caisson/clock.rs) belong to the entrance desk.

Use a fresh directory for each run. The study records the scene without actors, fog or HUD. The live capture starts with normal deployment, then reveals the terrain for an overview and a rotated view of B26.

```sh
cargo run --example calyx_landmarks_check -- /tmp/caisson-study 1440 810 caisson
cargo run --example calyx_landmarks_check -- /tmp/caisson-live 1440 810 caisson-live
```

| Study frames | What to check |
| --- | --- |
| 0000–0001 | Find the three lamps across the junction, then look across the shaft at the pipe and the bridge. |
| 0002 | Compare the clipped corners, punches and red stamps on the two cards. |
| 0003–0004 | Check the booth entrance and narrow gantry on B25, then the overlapping walks on B24 and B23. |
| 0005–0006 | The centre panel breaks in the display copy. Both neighbouring windows remain. |

The tunnels were the first to get the [lamp-lit look](#light-below-ground). To compare frame times, add a section name to the profile: `cargo run --example calyx_landmarks_check -- /tmp/profile 1440 810 profile caisson`.

In the [13-second film](../../crates/game/examples/calyx_landmarks_check/caisson.rs), the lever drops twice on its own. The capture example stages both impressions. In the playable rescue (`cargo run -- --section caisson`), both cards are already stamped and the lever stays still. These commands reproduce the silent picture.

```sh
cargo run --example calyx_landmarks_check -- /tmp/caisson-shift 1440 810 caisson-shift
ffmpeg -framerate 30 -i /tmp/caisson-shift/%04d.png -frames:v 390 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/caisson-shift.mp4
```

### East apartments visual study

The [three paintings](../../art/concepts/east-apartments/README.md) follow a breakfast delivery on F42 of residential tower 1-13. In the playable infiltration (`cargo run -- --section residence`), four flats open onto a central hall. The upper galleries return over the hall. The teal inlay runs along the floor regardless of the route to the terminal or the west exit.

The [balconies and blue doors](../../crates/game/src/city/fittings/residence.rs) sit outside the playable floor. The near wall cuts away above the seats. Inside, the [beds, kitchens, sofas and pictures](../../crates/game/src/city/fittings/residence/rooms.rs) follow the existing furniture and partition cells. In both wings the [tray, key and steam](../../crates/game/src/city/fittings/residence/breakfast.rs) belong to the entrance desk. Steam stops moving in fog memory.

Use a fresh directory for each capture. The study hides the actors, fog and HUD. The live capture starts at deployment with all three visible, then reveals the terrain for a full overview and a rotated view of F42.

```sh
cargo run --example calyx_landmarks_check -- /tmp/east-study 1440 810 residence
cargo run --example calyx_landmarks_check -- /tmp/east-live 1440 810 residence-live
```

| Study frames | What to check |
| --- | --- |
| 0000–0001 | Compare the bare nameplate and empty mat with the occupied balconies opposite. |
| 0002 | Find the brass key between the saucers and the edge of the tray. |
| 0003–0005 | Inspect a furnished flat, the galleries above it and the inlay down the hall. |
| 0006–0007 | Breaking the shelf in the display copy removes the entire breakfast. The adjacent fittings remain. |

The key moves once in the [13-second film](../../crates/game/examples/calyx_landmarks_check/residence.rs). It stays still during play. These commands reproduce the silent picture.

```sh
cargo run --example calyx_landmarks_check -- /tmp/east-breakfast 1440 810 residence-breakfast
ffmpeg -framerate 30 -i /tmp/east-breakfast/%04d.png -frames:v 390 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/east-breakfast.mp4
```

### Pump Street visual study

On the delivery lane (`cargo run -- --section market`), hold the seal through two round ends. On the [original junction](../../crates/sim/src/prototype_map.rs) the office deck and pump station roof sit above the street. The scale occupies the first stall of the timber square there. The delivery lane puts it near the lift.

The [morning paintings](../../art/concepts/pump-street/README.md) informed the [shopfronts](../../crates/game/src/city/fittings/market/street.rs) and [stall fittings](../../crates/game/src/city/fittings/market.rs). The high awnings leave with the near edge. The low counters and handcarts stay beyond the playable perimeter. At the [Pump junction entrance](../../crates/game/src/city/fittings/market/entrance.rs) short striped shades sit far enough behind the produce to remain in the opening view. A tipped bag spills oranges along the west counter. Turn back towards the lift to see the brass balance above its doors. The full pan hangs lower. The sign leaves with the near wall.

The strip of orange slices runs from the flower roundel to the crossroads. It and the flat paving beside the shops belong to individual floor cells. The original stalls remain on the timber square.

The [empty scale](../../crates/game/src/city/fittings/market/scale.rs) carries a deflected needle and a hanging receipt. Both move slightly in sight and freeze in fog memory. Breaking the desk removes both parts. The [13-second film](../../crates/game/examples/calyx_landmarks_check/market.rs) stages the needle swinging across the dial and three advances of the paper. These commands reproduce the silent picture.

```sh
cargo run --example calyx_landmarks_check -- /tmp/pump-study 1440 810 market
cargo run --example calyx_landmarks_check -- /tmp/pump-front 1440 810 market-front
cargo run --example calyx_landmarks_check -- /tmp/pump-live 1440 810 market-live
cargo run --example calyx_landmarks_check -- /tmp/pump-entry 1440 810 market-front-live
cargo run --example calyx_landmarks_check -- /tmp/pump-gate 1280 720 market-gate
ffmpeg -framerate 30 -i /tmp/pump-gate/%04d.png -frames:v 240 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/pump-gate.mp4
cargo run --example calyx_landmarks_check -- /tmp/pump-scale 1440 810 market-scale
ffmpeg -framerate 30 -i /tmp/pump-scale/%04d.png -frames:v 390 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/pump-scale.mp4
```

| Capture | What to check |
| --- | --- |
| Study 0000–0002 | Look across the shops, find the cart below the hanging orange, then compare the empty brass pan with the reading on the dial. |
| Study 0003–0005 | Check the four approaches, the bakery and the diamond borders down the long lane. |
| Study 0006–0007 | The desk breaks in a display copy. The paper and needle leave with it. |
| Front 0000–0005 | Check the deck and timber square, the balance and the spill, then the desk scale before and after damage. |
| Entry 0000–0002 | Pump junction deployment, a half turn towards the lift and Page Up. Fog and the HUD stay on. |
| Gate 0000–0239 | Eight seconds of staged camera movement from the junction to the balance and the spill. |
| Live 0000–0002 | Check normal deployment with fog and HUD, then the revealed terrain before and after rotation. |

### East Ward visual study

Run `cargo run -- --section east-ward` for the [hospital rescue](playtests/east-ward.md). The [three paintings](../../art/concepts/east-ward/README.md) put two petrol-green lines in the ivory floor. The previous green paving and plum runner made the entrance look like the research laboratory in the [entrance audit](playtests/entrances.md). Both hospital wings now share the new floor, opaque ribbed glass and [prescription desk](../../crates/game/src/city/fittings/ward.rs). The upper walkways retain their green deck and brass rails.

A round light hangs over each empty bed beyond the perimeter. The curtains fold around two bends in the rail. Turning the camera cuts the near curtains, skylights and lights away together. The low beds and bedside water stay. On the map, look for the small amber occupancy light over an occasional empty bed. The folded prescription and clipped stack repeat the same stroke in plum ink.

```sh
cargo run --example calyx_landmarks_check -- /tmp/ward-live 1440 810 ward-live
cargo run --example calyx_landmarks_check -- /tmp/ward-study 1440 810 ward
cargo run --example calyx_landmarks_check -- /tmp/ward-film 1440 810 ward-rounds
ffmpeg -framerate 30 -i /tmp/ward-film/%04d.png -frames:v 330 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/ward.mp4
```

The [live camera](../../crates/game/examples/calyx_landmarks_check/ward.rs) keeps the HUD and fog through deployment, a half turn and Page Up. The study shows all three levels, the entry floor, the gallery, an empty bed, the lift approach and the dispensary before and after damage to the display copy. The 11-second film follows the beds and ends at the two forms. The actual register remains a separate mission objective.

### Factory visual study

Factory 1-05 on Orchard Row has an assembly line on F27–30 and a loading bay on F31–33. The [three paintings](../../art/concepts/factory/README.md) informed the blue enamel, the orange frames along the outer wall and the parcel at the lift. The [roller table](../../crates/game/src/city/fittings/factory.rs) occupies the existing reception tile in each wing. The parcel travels a quarter tile either side of centre. Its straps, paperwork and wear marks move together. Destroying the table removes the load.

From the lift, follow the ivory-edged blue lane past the Caisson crest. At eye level look for two identical broken stamps on the waybill. The longer belts around the perimeter are scenery. Their glazed roofs, frames and lamps cut away on the near side. The reels, presses, rollers and pallet loads in the production rooms keep their own fittings.

```sh
cargo run --example calyx_landmarks_check -- /tmp/factory-live 1440 810 factory-live
cargo run --example calyx_landmarks_check -- /tmp/factory-study 1440 810 factory
cargo run --example calyx_landmarks_check -- /tmp/factory-film 1440 810 factory-line
ffmpeg -framerate 30 -i /tmp/factory-film/%04d.png -frames:v 330 -c:v libx264 -pix_fmt yuv420p -crf 16 /tmp/factory.mp4
```

The [live tour](../../crates/game/examples/calyx_landmarks_check.rs) keeps fog and the HUD on for deployment, a half turn and Page Up. Compare frames 0000–0002 in the assembly hall with 0010–0012 in the loading bay. The [staged views](../../crates/game/examples/calyx_landmarks_check/works.rs) cover the four levels, ground floor, outer belts, lift and parcel. The last frame breaks only the display copy of the table. The 11-second film ends on the matching stamps.

### North Intake visual study

The [Conservancy paintings](../../art/concepts/waterworks/README.md) pair the reservoir on F24–30 with the treatment works on F47–52. In each area the lift opens onto the east filtration gallery or the valve hall. The [two counters](../../crates/game/src/city/fittings/waterworks.rs) occupy the same reception tile in their respective wings. Both keep the existing inspection lines.

At the reservoir the dial hand trembles just above the red zero and stops moving in fog memory. A family name is scratched beside the mark. Ivory ticks on the navy aisle repeat the scale beneath the arches. At the treatment works, follow a drain between two copper strips. Four bottles have the same label. Beyond the channels, a copper pipe joins each group of three filters. Turning the camera cuts away the near arches and tanks. Low troughs and tank bases remain visible.

Run the [live tour](../../crates/game/examples/calyx_landmarks_check.rs) with the HUD and normal fog. Compare deployment, the reverse view and Page Up in each set. Frames 0000–0002 and 0010–0012 show the reservoir. Frames 0020–0022 and 0030–0032 show treatment. The [fixed cameras](../../crates/game/examples/calyx_landmarks_check/works.rs) show the full section, entry floor, two gallery angles, lift and counter before and after damage to the display copy. Append `-line` to either fixed mode for an 11-second tracking shot at 30 fps.

```sh
cargo run --example calyx_landmarks_check -- /tmp/intake 1440 810 waterworks-live
cargo run --example calyx_landmarks_check -- /tmp/reservoir 1440 810 reservoir
cargo run --example calyx_landmarks_check -- /tmp/treatment 1440 810 treatment
```

### Wellspring visual study

The [Wellspring paintings](../../art/concepts/wellspring/README.md) follow the shift from the control hall on F87–91 to the underground substation on B15–10. The switching aisle and cable gallery share the same [instruments](../../crates/game/src/city/fittings/wellspring.rs) within each area. The counter still occupies one tile and keeps its original inspection text.

Upstairs, brass loops lead past a fan meter. Its red hand moves while the pencil mark stays put. Fog memory stops the hand. Beyond the grid the same fan shape fills each arch. Below ground, three copper strips run past a sealed reel. The fins and porcelain stacks cut away with the near wall, leaving low copper rails.

Run the [live tour](../../crates/game/examples/calyx_landmarks_check.rs) to check deployment, the reverse angle and Page Up with normal fog. Frames 0000–0002 and 0010–0012 show the control hall. Frames 0020–0022 and 0030–0032 show the substation. The [fixed views](../../crates/game/examples/calyx_landmarks_check/works.rs) end with the counter intact and then broken on a display copy. Append `-line` to either fixed mode for an 11-second camera move at 30 fps.

```sh
cargo run --example calyx_landmarks_check -- /tmp/wellspring 1440 810 wellspring-live
cargo run --example calyx_landmarks_check -- /tmp/control 1440 810 control
cargo run --example calyx_landmarks_check -- /tmp/substation 1440 810 substation
```

### Founders Reserve visual study

At the [Founders’ Reserve](../../art/concepts/reserve/README.md), the public queue, the typing pool and the custody vaults occupy three different parts of the tower. Each [counter](../../crates/game/src/city/fittings/reserve.rs) keeps its original inspection line. The stamp, carriage and middle packet stop in fog memory and disappear with the desk. The [galleries](../../crates/game/src/city/fittings/reserve/galleries.rs) sit beyond the playable cells. The near wall and its lights cut away together, leaving the low sills.

| Location | Front and service sections | From the lift | At the desk |
| --- | --- | --- | --- |
| Banking hall, F15–19 | East counters and Cashier lobby | Winged diamonds run down a black marble strip. A fan of brass bars crowns each teller window. | A stamp keeps cancelling bonds beside a brass bell. |
| Administrative floor, F62–66 | Records wing and Intake corridor | A green carpet crosses the parquet. Green shades stand out against walnut and ribbed glass. | The carriage advances one key at a time. A cup ring stains tomorrow’s post. |
| Vaults, B11–7 | Index stacks and Transfer lobby | Two rows of brass studs lead towards steel doors and numbered drawers. | One of three sealed packets rattles in an open box. |

The [live tour](../../crates/game/examples/calyx_landmarks_check.rs) shows deployment, a half turn and Page Up with the HUD and normal fog. Each section starts ten frames after the previous one, in table order, front then service. The [detail views](../../crates/game/examples/calyx_landmarks_check/works.rs) end with the intact desk and then rubble on the display copy. Add `-line` to a detail mode for an 11-second tracking shot at 30 fps.

```sh
cargo run --example calyx_landmarks_check -- /tmp/reserve 1440 810 reserve-live
cargo run --example calyx_landmarks_check -- /tmp/bank 1440 810 banking
cargo run --example calyx_landmarks_check -- /tmp/post 1440 810 offices
cargo run --example calyx_landmarks_check -- /tmp/custody 1440 810 vault
```

### Panorama visual study

The [three paintings](../../art/concepts/panorama/README.md) show the sound stage, the paper face and the transmission deck. Both wings keep their original [inspection text](../../crates/game/src/city/fittings/traces.rs).

| Area | Front | Service | From the lift |
| --- | --- | --- | --- |
| Broadcast studio | Sound stage, F64–66 | Editing suite, F67–68 | A white waveform crosses turquoise enamel on maple. The television camera turns on its pedestal. A smiling paper face covers the viewfinder. |
| Transmission deck | Instrument bay, F115–117 | Relay corridor, F118–120 | Cyan signals cross a blue steel floor. The two outer meters have patch leads. Only the needle above the empty socket moves. |

The [theatre boxes and dishes](../../crates/game/src/city/fittings/panorama/galleries.rs) stand outside the playable floor. The near side cuts away down to the plinths and copper pipes. The [two desks](../../crates/game/src/city/fittings/panorama.rs) stop moving in fog memory. The amber light goes out with the rack.

Run the [entrance tour](../../crates/game/examples/calyx_landmarks_check.rs) with the HUD and normal fog. Frames 0000 and 0010 start the two studio views. Frames 0020 and 0030 start the deck views. The [detail studies](../../crates/game/examples/calyx_landmarks_check/works.rs) finish with the desk intact and broken on a display copy. Append `-line` to either detail mode for an 11-second tracking shot at 30 fps.

```sh
cargo run --example calyx_landmarks_check -- /tmp/panorama 1440 810 panorama-live
cargo run --example calyx_landmarks_check -- /tmp/studio 1440 810 studio
cargo run --example calyx_landmarks_check -- /tmp/transmission 1440 810 transmission
```

### Caisson depths visual study

The [assembly halls and excavation](../../art/concepts/caisson-depths/README.md) flank the [maintenance tunnels](#caisson-visual-study) in the Foundation Cut. The [entrance desks](../../crates/game/src/city/fittings/depths.rs) each occupy one cell. Fog memory stops the die and delivery tag. Both leave with their parent when the desk breaks.

| Location | Front | Service | At the lift |
| --- | --- | --- | --- |
| Assembly halls | North transept, B18–B16 | Choir stairs, B21–B19 | Brass blanks run along green enamel set into a steel floor. A press keeps stamping beside a mug of tea. |
| Excavation site | Lift junction, B42–B38 | Survey drift, B46–B43 | Survey ticks cross rust-coloured concrete. A red seal holds down the cord on the crate. The label points down. |

Beyond the grid, [galleries](../../crates/game/src/city/fittings/depths/galleries.rs) of presses give way to exposed rock and suspended cages. The near side cuts away with its lamps, leaving a plinth or a low retaining wall. The pool at the centre of the excavation remains water.

The [live tour](../../crates/game/examples/calyx_landmarks_check.rs) captures deployment, the reverse angle and Page Up with normal fog. The halls start at frames 0000 and 0010, the dig at 0020 and 0030. The [detail cameras](../../crates/game/examples/calyx_landmarks_check/works.rs) show each front desk intact and then broken on a display copy. Append `-line` to either detail mode for an 11-second tracking shot at 30 fps.

```sh
cargo run --example calyx_landmarks_check -- /tmp/depths 1440 810 depths-live
cargo run --example calyx_landmarks_check -- /tmp/halls 1440 810 halls
cargo run --example calyx_landmarks_check -- /tmp/excavation 1440 810 excavation
```

### House Amarant visual study

The [three paintings](../../art/concepts/amarant/README.md) follow the same plant through House Amarant. The [two desks](../../crates/game/src/city/fittings/amarant.rs) keep their original inspection lines. The carousel and the shoot stop in fog memory and leave with their desks. Breaking the microscope bench also removes its light.

| Area | Front | Service | From the lift |
| --- | --- | --- | --- |
| Research laboratory | East ward, F42–44 | Isolation wing, F45–46 | Paired slides cross a plum strip on lilac paving. A microscope bends over six slides beside two loose copies. |
| Cultivation terraces | Seedling walk, F21–23 | Packing bay, F21–22 | Pairs of leaves mark the terracotta aisle. A shoot rises through the seed packets. The crop beds sit beside the original channels. |

The [outer galleries](../../crates/game/src/city/fittings/amarant/galleries.rs) cut away on the near side, including the cabinet fronts and picking baskets. The laboratory’s solid-backed cases still show where sight stops. The Glasshouse keeps its own [nursery](#glasshouse-visual-study).

The [live tour](../../crates/game/examples/calyx_landmarks_check.rs) shows deployment, a reverse angle and Page Up with fog and the HUD. The laboratory starts at frames 0000 and 0010, the terraces at 0020 and 0030. The [detail views](../../crates/game/examples/calyx_landmarks_check/works.rs) finish with the front desk intact and broken on a display copy of the grid. Append `-line` to either detail mode for an 11-second film at 30 fps.

```sh
cargo run --example calyx_landmarks_check -- /tmp/amarant 1440 810 amarant-live
cargo run --example calyx_landmarks_check -- /tmp/laboratory 1440 810 laboratory
cargo run --example calyx_landmarks_check -- /tmp/terraces 1440 810 terraces
```

## Pools and channels

Built-in pools and the Reservoir ward service channels have a bed at −0.090, water at 0.134 and stone coping at 0.200 with a brass strip reaching 0.204. These heights use the same local origin as the furniture. Only the outer edges of a basin have coping. The ripple pattern repeats every four tiles. Each cell keeps its own visibility and electrical effects. Narrow channels carry moving glints along the banks. Spills and charged water have no glints.

Spilled water uses a thin overlay centred at 0.220. Bursting a main leaves the original paving and banks in place. Walking costs the same at either depth. Only a permanent basin cushions a fall. A drain clears connected spills and leaves the basin intact. The grid records permanent water before applying district flooding.

Fire, oil, gas, foam and steam keep a flat tile or box that marks the exact cell, with small moving parts over it: flames, embers and smoke, a slow sheen, drifting puffs, and bubbles that swell and sink. They stay inside their own cell, stop while the battle is paused, and show only where the squad can see now, so a remembered fire is a flat tile. `hazards.rs` holds them. Film them with `cargo run --example calyx_landmarks_check -- <dir> 640 640 spills-motion`.

## Worktops

The bench top sits at 0.5925 and the cabinet top at 0.6880. Centre attachments at the origin of the top surface. Keep them inside the smaller shared footprint of 0.94 × 0.84. The 16 attachments include a monitor, register, ledger, bottles, microscope, bread, cloth bolts, kitchenware, tea, orrery, dial, bonds, files, studio camera, relay and candles. Bases and attachments bake into one mesh per combination.

## Measured catalogue

The catalogue test measures the highest vertex of each [standard fitting](../../crates/game/src/city/fittings.rs), including attachments and moving parts at rest. Values are rounded to four decimal places.

The [Glasshouse nursery](../../crates/game/src/city/fittings/glasshouse.rs) supplies its own meshes for `Fern`, `Planter` and `Window`. They share the wear heights and debris types below. Their maximum heights can differ. Separate tests check that the nursery pieces fit their cells and clear the gallery, and that the winter garden stays outside the playable grid.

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
| WardGlass | 1.3640 | 1.3440 | Glass |
| PrescriptionDesk | 0.9805 | 0.5925 | Glass |
| Ward | 0.9950 | 0.6110 | Chips |
| Theatre | 1.0000 | 0.6110 | Chips |
| ParcelTable | 0.9360 | 0.9200 | Metal |
| Rollers | 0.8070 | 0.8070 | Metal |
| Press | 1.0120 | 1.0120 | Metal |
| Pallet | 0.7070 | 0.6950 | Timber |
| Cable | 0.8230 | 0.8230 | Metal |
| Dispensary | 0.8605 | 0.5925 | Glass |
| LaboratoryBench | 1.0188 | 0.5925 | Glass |
| Baking | 0.7640 | 0.5925 | Timber |
| Cloth | 0.9825 | 0.5925 | Timber |
| Kitchen | 0.9005 | 0.5925 | Timber |
| BondPress | 0.9650 | 0.5350 | Chips |
| Typewriter | 0.9890 | 0.5350 | Timber |
| CustodyBox | 0.9965 | 0.5350 | Metal |
| SlideBench | 0.9906 | 0.4900 | Glass |
| SeedTray | 0.9627 | 0.5350 | Timber |
| CropBed | 0.7680 | 0.5350 | Chips |
| Herbarium | 1.3780 | 1.3600 | Glass |
| WeddingPress | 0.9610 | 0.4640 | Metal |
| FreightCrate | 0.9500 | 0.7170 | Timber |
| ShiftMeter | 0.9540 | 0.5380 | Chips |
| SealedReel | 0.8660 | 0.8190 | Metal |
| WaterGauge | 0.7500 | 0.6740 | Metal |
| SampleRack | 0.9650 | 0.5330 | Glass |
| Dial | 0.7310 | 0.6685 | Chips |
| Orrery | 0.9995 | 0.6685 | Chips |
| Bonds | 0.8675 | 0.5925 | Chips |
| MaskedCamera | 0.9880 | 0.4700 | Chips |
| SignalRack | 0.9390 | 0.4700 | Metal |
| StudioCamera | 0.9985 | 0.5925 | Chips |
| Relay | 1.0115 | 0.5925 | Metal |
| Candles | 1.0115 | 0.5925 | Timber |
| Files | 0.8200 | 0.5925 | Timber |
| Tea | 0.7775 | 0.5925 | Timber |
| Citrus | 1.7126 | 0.5400 | Timber |
| CitrusCart | 1.3728 | 0.5400 | Metal |
| DutyDesk | 1.2941 | 0.6700 | Metal |

[Orchard Row](opening-chapter.md#playable-orchard-row-study) uses the Hall rise of 2.5. The lift surround is a separate fitting on each floor. While the lift runs it is four posts and a roof over the walkable LiftPad. Once the lift is out of service the cell becomes a wall and jade shutters close all four sides. Its brass roof ring reaches 1.726. The taller tree sits on the open platform. The trolley uses a shorter tree to keep the queue visible.

## Drawn walls must be real walls

Movement and sight read the map and never the models. A fitting with sides on a floor cell can therefore be walked and seen through. The [solidity check](../../crates/game/src/city/fittings/solidity.rs) measures the finished models of all 958 sections and every authored mission, and fails when a cell people can enter is drawn with a wall towards somewhere the map leaves open. Posts, bars and railings pass. When it fails, make the cell a wall in the simulation or draw the fitting open. Run it alone with `cargo test -p megacity-tactics --lib solidity`.

## Open edges must show the floor below

Cells nobody has seen are not drawn, so the drop past an open edge can look like the end of the map. Every map with upper decks has a dark ground plane with paving joints one cell apart, which reads as a floor below. The joints cover the whole map evenly and give nothing away about unseen rooms. A new map gets this ground by default. Orchard Row draws its own sunken court instead. The [drop check](../../crates/game/src/city/fittings/drops.rs) looks down through every opening on every section and authored mission, and fails when there is no ground below or only a blank sheet. Run it alone with `cargo test -p megacity-tactics --lib drops`.

## Interactive fittings

[Hardware](../../crates/game/src/city/fittings/hardware.rs) caches the movable furniture, door frames, valves, controls, grate and deck inserts. The map retains the last visible model and rail mask in fog. The cart and shelves use the same caster and tray construction. A trolley reaches 0.735, a rolling shelf 1.255, a folded curtain 1.2225 and a doorway 1.335. Keep controls near the corner of walkable cells. See [interactive terrain](tactical.md#interactive-terrain-pushing-and-falling) for commands.

The entrance desk is reserved for the local clue. Look for matching ticket numbers in the Concourse, red seals in the Archives, crumbs on café plates and an occupancy light over occasional empty ward beds. Lift-bank directories beyond the brass line use the building’s actual floor labels. The exterior walkways cut away with the far facade and never contribute to the pathfinder.
