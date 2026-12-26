# Concept art

The [creature studies](creatures/README.md) select Vatborn C, Bulwark B and Stoker B. Compare the Bulwark and Stoker paintings with their [models in the tactical camera](creatures/models-v1-local.jpg). The other studies remain available for possible variants.

Concept images made to settle shapes, colours and mood before they are modelled in Sculta or built in the game. They are for decisions, not for shipping, with one exception: `scripts/crop_catalogue.py` cuts the [Catalogue’s pictures](../../docs/design/interface/catalogue.md#pictures) and the [places on case files](../catalogue/README.md#places-on-case-files) from the picked ones. See the [picked Daybook sheets](../catalogue/README.md#picked-paintings) and [Act One creature studies](creatures/README.md#act-one-studies).

## Making one

Each prompt is a text file here. Run it through the free Antigravity plan (`agy`, signed in with a Google account) with:

```sh
python3 scripts/agy_image.py art/concepts/squad-sheet.txt art/concepts/squad-sheet-v1-agy.jpg
python3 scripts/agy_image.py art/concepts/squad-sheet-v2.txt art/concepts/squad-sheet-v2-agy.jpg \
    --image art/concepts/squad-sheet-v1-agy.jpg "appearance reference"
```

It needs a Python with Pillow. Each image gets a `.json` record with the prompt, the inputs and the repository revision. Antigravity records also include its reply. Give each retake a new version, and use `-local` for a retouch made on this machine. Exit status 8 means the plan's image quota is spent until its reset time. Use the free plan only, and ask before any paid call.

## Prompt rules

These rules come from the Unsung's prompting work.

- **Fields:** use Use, Request or Scene, Subject, Composition, Finish, Light and palette, Exclude and Output, and only the ones the image needs.
- **Describe the references, never name them.** The design cites *X-COM: Apocalypse* and *Phoenix Point*. A prompt carries their traits in words instead ("civic, inhabited, planted terraces"; "practical, modular field gear"). It never names the games and never asks for their look.
- **No lettering.** Signs, banners and panels are colour and shape only. Every prompt excludes letters, numbers and logos, and real text is added in the engine.
- **Consistency comes from images, not words.** Once an image of a subject is picked, pass it as an appearance reference (`--image`) to every later prompt that shows that subject, instead of describing it again.
- **Size figures against something beside them,** not against the frame.
- **Review at crop scale.** Check each image against its prompt's Request and Exclude lines one by one before picking it, including hands, eyes and small parts.

## What is committed

The prompts, the `.json` records and only the images that were picked. Takes that were not picked stay out of git. Record each decision in the table below.

## Images

| Subject | Selected reference | Notes |
| --- | --- | --- |
| [Squad](squad-sheet.txt) | [v1](squad-sheet-v1-agy.jpg) | Armour, helmet shapes and dark high collars. v2 repeated the lower row's scale and angle. Check readability with the game camera. |
| [Window](window-single-eye.txt) | [Portraits](window-single-eye-v1-local.png) · [Lineup](window-single-eye-lineup-v1-local.png) | Witness, Aperture and Hollow. Keep the [original commuter](window-turn-v1-agy.jpg) and reserve the [many-eyed sculpt](../sculta/figures/window-advanced.sculta) for later. |
| [Silt](silt.txt) | [v1](silt-v1-agy.jpg) | Body shape, side profile and amber slit pupils. Check the S-bend in motion in the game. |
| [House Amarant](amarant/README.md) | [Research laboratory](amarant/laboratory-v1-agy.jpg) · [The second set](amarant/slides-v1-agy.jpg) · [Cultivation terraces](amarant/terraces-v1-agy.jpg) | Pressed leaves, a slide carousel and hanging baskets connect the laboratory to the harvest. |
| [Panorama](panorama/README.md) | [Studio](panorama/studio-v1-agy.jpg) · [Viewfinder](panorama/camera-v1-agy.jpg) · [Transmission deck](panorama/transmission-v1-agy.jpg) | Empty theatre boxes face the camera. Only the disconnected channel carries music. |
| [Caisson depths](caisson-depths/README.md) | [Assembly halls](caisson-depths/halls-v1-agy.jpg) · [Tea break brief](caisson-depths/press.txt) · [Survey drift brief](caisson-depths/excavation.txt) | Follow the round brass blanks in the halls and the striped survey staffs at the dig. |
| [Founders’ Reserve](reserve/README.md) | [Banking hall](reserve/banking-v1-agy.jpg) · [Tomorrow’s post](reserve/offices-v1-agy.jpg) · [The empty deposit](reserve/vault-v1-agy.jpg) | Brass fans, green lamp shades and numbered steel drawers distinguish three stages of a transaction. |
| [Wellspring](wellspring/README.md) | [Control hall](wellspring/control-v1-agy.jpg) · [Duty meter](wellspring/meter-v1-agy.jpg) · [Substation](wellspring/substation-v1-agy.jpg) | Repeat the desk meter along the gallery wall. Carry the copper from the sealed reel into the underground paving. |
| [North Intake](waterworks/README.md) | [Reservoir](waterworks/reservoir-v1-agy.jpg) · [Gauge](waterworks/reading-v1-agy.jpg) · [Treatment works](waterworks/treatment-v1-agy.jpg) | Water levels under the arches, a scratched dial and four matching samples. |
| [Orchard Row factory](factory/README.md) | [Assembly line](factory/line-v1-agy.jpg) · [Parcel](factory/parcel-v1-agy.jpg) · [Loading bay](factory/bay-v1-agy.jpg) | Blue enamel, orange frames and the parcel addressed to its packer. |
| [East Ward](east-ward/README.md) | [Gallery](east-ward/gallery-v1-agy.jpg) · [Dispensary](east-ward/dispensary-v1-agy.jpg) · [Rounds](east-ward/rounds-v1-agy.jpg) | Twin aisle lines, pleated screens, empty beds and three matching bottles. |
| [Pump Street market](pump-street/README.md) | [Morning](pump-street/morning-v1-agy.jpg) · [Scale](pump-street/scale-v1-agy.jpg) · [Lane](pump-street/lane-v1-agy.jpg) | Canvas, tile and the empty brass pan. The two playable wings keep their own plans. |
| [Pump Street](pump-street.txt) | [v1](pump-street-v1-agy.jpg) | Utilities, civic materials and landmarks. Use the prototype map for the complete footprint and the squad sheet for the agents. |
| [Strata](strata-v4.txt) | [v4](strata-v4-agy.jpg) | Four layers, intact opaque Canopy and terrace farms. v4 repaints only the founding band of [v3](strata-v3-local.png), as stripped classical concrete after the [Caisson descent](caisson/descent-v1-agy.jpg). Its workers are about twice the height of v3’s, so make the hall more colossal than it looks here. Hang the lamps in one row and make the doors bronze. |
| [Daymark Eve](calyx-eve.txt) | [v3 local retouch](calyx-eve-v3-local.png) | Title-screen reference with the hairline inside one panel and the departing liner framed by storm sky. |

## The Morning Shift

The [Orchard Row studies](morning-shift/README.md) follow a passenger from the tram to the inspection lift, show the irrigation gallery below and test the two floors together. Two costume sheets cover six residents and staff from all nine factions. See the [playable study](../../docs/design/opening-chapter.md).

## Caisson

The [lift junction studies](caisson/README.md) follow the night shift from the lift threshold to the time clock. The tactical cutaway shows the rescue at the meter booth.

## East apartments

The [residential tower studies](east-apartments/README.md) follow a breakfast delivery to a vacant flat. Compare the landing at eye level, the tea tray up close and the shared hall from the tactical camera.

## VIGIL

| Study | Reference for the [playable office](../../docs/design/campaign.md#headquarters) |
| --- | --- |
| [First day](vigil/first-day-v1-agy.jpg) | The ribbed counter, pigeonholes, high windows and brass lines in the terrazzo. |
| [Restored](vigil/restored-v1-agy.jpg) | Six wide bays under a flat crown with sloping wings. The fluted arches, coffered ceiling and three stone footings stay in place through construction. The workshop has warm light, the lab a pale wash and the tanks a turquoise glow. |
| [Archive](vigil/archive-v1-agy.jpg) | The sunburst and red seal should read even from the ledger. The door stays closed. |
| [Restored v2](vigil/restored-v2.txt) | Not yet generated. Keeps the v1 house inside an undercity hall, with dug levels below it going down to the sealed archive door (proposed in ADR 0033's digging amendment). |

The first painting supplied the colour and architecture reference for both later studies. The playable 3D cutaway keeps the roofline of the six-bay study and divides each floor into three equal bays. Four footings support the outer walls and both partitions. Run `cargo run --example calyx_landmarks_check -- /tmp/vigil 1440 810 vigil` to photograph the ledger, work in progress, completed rooms and the bunk after Orchard Row.

## Faction headquarters

Start with the Hub. The three institutions share a plaza, so compare them in one view. The other groups are visual comparisons. Their pairings do not assign districts or imply that both buildings share a site. The [landmark designs](../../docs/design/factions.md#headquarters) and [ADR 0031](../../docs/decisions/0031-faction-landmarks.md) describe what each shape should communicate.

| Study | Selected reference | Modelling notes |
| --- | --- | --- |
| [The Hub](hq-hub.txt) | [v1](hq-hub-v1-agy.jpg) | Keep the Senate drum on the left and the Reserve on the right. Give the bank more mass than the painting suggests. Leave clear space around Wellspring's gold petals. |
| [The Gardens](hq-gardens-v2.txt) | [v2](hq-gardens-v2-agy.jpg) | Both roofs fit in frame. Keep Watershed's twin channels and stepped falls. The long, ribbed vault distinguishes Amarant even in greyscale. |
| [Corporate power](hq-corporate.txt) | [v1](hq-corporate-v1-agy.jpg) | Pax's sloping shoulders frame one recessed door. Preserve the long gaps between Panorama's three decks as the display bands dim. |
| [The margins](hq-margins-v2.txt) | [v2](hq-margins-v2-agy.jpg) | Skyward's ribs spring from the Rim wall. Keep Caisson's broad working floor and galleries below the street deck. The first study separated the cathedral from the wall. |

The first Bevy study of the Hub widened the upper terrace to fit both public buildings. The crown was hard to see against the distant towers until we opened the petals, lit the centre and lowered the roofs behind it. Check this sightline again when placing the finished models.

### Proposed workflow

1. Paint each group using [Daymark Eve](calyx-eve-v3-local.png) for the garden city and [Strata](strata-v3-local.png) for the layers, in that order. Review the full image and a small greyscale copy. Record which shapes to keep.
2. Build simple 3D volumes in Bevy, starting with the Hub on its existing terrace. Use the [overview camera](../../crates/game/src/city/view.rs) and check the approach to the district. Look for buildings hiding one another, then turn the labels back on and check the incident cards.
3. Refine the approved shapes with the city's existing materials, planting and lighting. Add movement where it tells the player what the place does, such as water crossing an aqueduct. Check again at city scale.

## Gangs and private forces

The [five hired groups](armed-groups/README.md) have a [line-up](armed-groups/lineup-v1-agy.jpg). The Tallymen's lender has a [high-street branch](armed-groups/evenhand-branch-v1-agy.jpg).

## Other studies

1. Faction heads, three to a sheet. Crop each portrait and check it at thumbnail size. The first sheet was generated once and never reviewed, so look at that before making the others. Pass the picked sheet to the next one as an appearance reference.
   - [Sheet 1](faction-heads.txt): Mara Vale, Augustin Calder and Lio Ferrant.
   - [Sheet 2](faction-heads-2.txt): Ines Halloran, Dorian Kessane and Sabine Oduya.
   - [Sheet 3](faction-heads-3.txt): Priya Castellane, the Lamplighter and Honora Pell.
2. [Agency headquarters](headquarters.txt) with [Strata v4](strata-v4-agy.jpg) as the founding-city reference.
3. [Murmurations](murmurations.txt) with Pump Street v1 as the garden-city reference.
4. [Vatborn](vatborn.txt), then [Bulwark](bulwark.txt) with the selected Vatborn and Squad v1 as appearance references.
