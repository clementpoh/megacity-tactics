# Recognising a location from the lift

[Design guide](../README.md) · [Art direction](../art-direction.md#reviewing-a-location) · [East Ward](../fittings.md#east-ward-visual-study)

## Visual review, 23 December 2026

I compared all 30 front sections with the HUD hidden. The strongest clues were close to the lift and large enough to see beside the squad. A fluted column or a barred screen survives the first camera angle. A bottle label disappears. These are visual judgements from one dispatch per area. Player recognition and the service wings still need separate checks.

Run `cargo run --example calyx_landmarks_check -- /tmp/entrances 1440 810 audit`. The [tour](../../../crates/game/examples/calyx_landmarks_check.rs) uses the [registry order](../../../crates/game/src/playtest/studies.rs). Each of 30 areas has three frames, giving 90 images. For area 26 compare `0260.png` at deployment with normal fog, `0261.png` with the terrain revealed and `0262.png` rotated onto the entry floor. The two revealed frames are for inspection. Floor signs, people, movement cues and dispatch props can still give clues. Ignore the floor number and ask what work happens here.

## What changed and what to try next

**Built.** Compare hospital 26 with laboratory 13. Their green tile, plum strip, bottles and glass made them close matches. The new ivory floor, twin green lines and ribbed partitions distinguish the hospital even when the gallery is out of sight. The plum signatures reward a closer look.

**Factory follow-up.** The original [factory](../fittings.md#factory-visual-study) already had a roller table beside the squad. Its flat load and narrow square bars were easy to miss in the striped floor. The smoother slate, blue lane and round rollers make the parcel easier to spot in both wings. Compare the lift with areas 04 and 05. At deployment the two stamps are too small to read.

**North Intake follow-up.** [Both wings of each site](../fittings.md#north-intake-visual-study) now have different counters. At deployment the round dial and four copper caps are visible even with movement previews covering much of the aisle. Turning towards the lift reveals the arches or the filter banks. The scratch and matching labels need the close camera.

**Wellspring follow-up.** Compare [04 and 05](../fittings.md#wellspring-visual-study) with the HUD on. At both entrances the brass loops on ivory paving and three copper lines on slate are visible beside the movement preview. The meter is nearly edge-on from deployment. Reverse the camera to see its face or use Page Up to compare the wall dials with the porcelain stacks. The pencil line and wax seal need a closer look.

**Pump Street follow-up.** The [front junction](../fittings.md#pump-street-visual-study) now shows striped canvas and crates on the edges of the deployment view. Orange slices in the paving lead away from the squad. Turn back to see the hanging balance. The delivery lane shown in the [five studies](../art-direction.md#comparing-the-five-studies) is the other wing.

**Founders’ Reserve follow-up.** Compare [06–08](../fittings.md#founders-reserve-visual-study) in both wings. The bank still has a black aisle on pale stone. Look for the gold wings around each diamond. The green carpet on parquet and steel plates with two rows of studs stand out through the movement preview. From the lift the lid of the red box hides some of the seals. Turn around to see the packets and use Page Up to compare the galleries.

**Proposals.** The nave already has tall columns and rows of pews, so it can wait.

## Lift approaches, 25 December 2026

Run `cargo run --example calyx_landmarks_check -- /tmp/inlays 1280 720 inlays`. The capture order below includes the front and service wing of each site. Each wing gives three views, so 8 × 2 × 3 = 48 frames. Check the deployment camera first. The marks are flush with the paving and carry no gameplay meaning.

| Capture pair | Area | What to look for |
| --- | --- | --- |
| 00–01 | Observatory | Gold orbit and a pale satellite on midnight blue |
| 02–03 | Security | White checkpoint stripes with brass bars |
| 04–05 | Studio | A white waveform across turquoise |
| 06–07 | Transmission | Aerial marks on dark slate |
| 08–09 | Access | Twin ivory ribs on blue grey |
| 10–11 | Assembly halls | Brass blanks on green enamel and a brushed steel floor |
| 12–13 | Excavation | Ivory survey ticks on a dark lane across rust-coloured concrete |
| 14–15 | Plaza | Terracotta flowers on ivory |

The overlay hides the middle of the lane. The waveform and orbit still read in the exposed tiles. The two Caisson approaches needed more than the central mark. The first pass paired riveted red panels in the halls with brass tracks on pale stone at the dig. The table above reflects the later Caisson study. The Access and Plaza stalls still look alike in reverse. This was a visual inspection, with no player recognition scores.

**Panorama follow-up.** Compare [17 and 18](../fittings.md#panorama-visual-study) with the movement preview on. At both lifts the white waveform across the maple floor and paired cyan marks on blue steel are visible beyond the squad. Reverse the view or use Page Up to see the empty theatre boxes and the row of dishes. The camera’s paper smile and the empty middle socket need the close view.

**Caisson follow-up.** Compare [21 and 23](../fittings.md#caisson-depths-visual-study) with the movement preview on. The brass discs and survey ticks run past the preview in both wings. At the lift, look for the green press or the red seal between striped posts. Page Up reveals the tall presses or the bands of rock. The wedding rings and delivery arrow need the close camera.

**House Amarant follow-up.** Compare [13 and 14](../fittings.md#house-amarant-visual-study) at both entrances. The paired slides on plum and the white leaves on terracotta continue past the movement preview. Turn back towards the lift to see the solid backs of the laboratory cases. Page Up reveals the tall cabinets or the suspended baskets. The matching eyes on the slides and the roots through the packet seams need a closer look.

## Front and service entrances

The [matched atlas](../art-direction.md#map-atlas-and-city-tour) pairs the two wings of 30 area types. Check the lamp at the mouth of the lift, then follow the floor beyond the movement overlay. The front has a fluted post and a frosted globe. The service side has horizontal ribs and a caged amber lamp. Both sit outside the grid. Open a reverse view to check the lift, then change floors to check the gallery. The floor inlay, including the new motifs below, leaves with the tile when it breaks.

| Place | Mark beyond the squad |
| --- | --- |
| Public concourse | Paired ivory diamonds between gold edges |
| Archives | Uneven book spines on burgundy |
| Aqueduct | Turquoise ripples inside two pale banks |
| Glasshouse | Paired leaves within brass rails |
| Detention | Three pale crossbars between brass uprights |
| Nave | Ivory rays above a brass disc |
| Shop | Cream and gold checks on petrol green |

Compare the two wings of the [laboratory and terraces](../fittings.md#house-amarant-visual-study) with the [studio and transmission deck](../fittings.md#panorama-visual-study). The three uninterrupted walls share a set of gallery meshes. The wall with the lift keeps its own gap. Turn the camera to check that only the near wall comes down and that its lights and glazing come down with it.

## Field notes

| Area | At deployment | What the wider views add |
| --- | --- | --- |
| 00 · Assembly chamber | Crimson aisle and fluted shafts. | The curved gallery and voting seats make the chamber unmistakable. |
| 01 · Public concourse | A red strip runs between short columns. | The scattered counters are easy to mistake for banking desks. |
| 02 · Archives | Stacks of brown files flank the red aisle. | Rows of freestanding shelves repeat across the floor. |
| 03 · Crown observatory | Short columns and a gold strip resemble a public lobby. | The ring of instruments appears only from above. |
| 04 · Control hall | Pale cabinets and a gold service lane match the substation. | The ground floor has two rows of machinery. |
| 05 · Underground substation | The same gold service lane and consoles sit in deeper shade. | Cable reels are the best clue on the lower floor. |
| 06 · Banking hall | Black inlay distinguishes the bank from the concourse. | The dark counters still resemble an administrative office. |
| 07 · Administrative floor | Dark paving and pale cabinets echo the bank. | Office partitions separate the work areas. |
| 08 · Vaults | A dark strip leads past a stack of square cases. | The cases form a ring around the secure centre. |
| 09 · Reservoir | A round dial stands beside a navy scale on pale marble. | Measuring staffs under the arches echo the scale beside the broad pool. |
| 10 · Treatment works | Four copper caps stand out beside a grated drain on green tile. | Groups of three filter vessels line the long channels. |
| 11 · Aqueduct | Trees bracket the pale blue walk. | Two long straight waterways run side by side. |
| 12 · Glasshouse | Green paving, water and brass-edged cases mark the nursery. | The wide glazed arches frame the far gallery. |
| 13 · Research laboratory | Green tile, a plum stripe and bottles matched the old hospital. | Parallel glass banks dominate the ground floor. |
| 14 · Cultivation terraces | A green lane and planting trays resemble the nursery. | Rows of growing beds run along the blue channel. |
| 15 · Security offices | A navy aisle runs between dark cabinets. | The guard desks enclose a central square. |
| 16 · Detention centre | Tall barred screens interrupt the view from the lift. | Long rows of bars divide the visiting lanes. |
| 17 · Broadcast studio | A turquoise runner and camera desk stand out against stone. | The stage occupies a square of low equipment. |
| 18 · Transmission deck | A cyan stripe and small aerials sit on a dark deck. | Four diagonal rows of relay units meet in the middle. |
| 19 · Cathedral nave | Tall white columns echo the Senate. The runner is grey. | The nave becomes clear between two banks of red pews. |
| 20 · Canopy access gallery | A tan aisle and equipment stands resemble the plaza entrance. | A ring of stations surrounds the crossing. |
| 21 · Assembly halls | The orange lane and packing cases resemble the excavation site. | Long ranks of machinery sit under the service walks. |
| 22 · Maintenance tunnels | An ochre plate marks the lift above the shaft. | Iron bridges and lamps carry the eye down the shaft. |
| 23 · Excavation site | Orange plating and crates repeat the assembly hall entrance. | The excavation opens into a central pit. |
| 24 · Civic plaza | Planters and salmon paving flank the apron. | The stepped fountain is the clearest cue. |
| 25 · Pump Street | The front junction opens onto a bare service apron. | Canvas awnings and the timber square emerge beyond the pump roofs. |
| 26 · Hospital | The old green tile and plum lane echoed the lab. Look for twin green lines on ivory now. | Four groups of ribbed screens separate the beds from the pharmacy. |
| 27 · Factory | The former gold aisle resembled the switching aisle. Look for the blue lane and tied parcel now. | Orange frames carry a row of pitched roofs behind the long belts. |
| 28 · Residential tower | Honey boards and a narrow teal stripe point to the flats. | Blue doors and laundry ring the court. |
| 29 · Shop arcade | The striped kiosks identify the arcade at the lift. | The cross aisle divides the shops. |
