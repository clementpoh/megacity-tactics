# Concept art

Concept images made to settle shapes, colours and mood before they are modelled in Sculta or built in the game. They are for decisions, not for shipping.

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
| [Window](window-turn.txt) | [v1](window-turn-v1-agy.jpg) | Commuter, turned posture and feeler silhouette. v2 flattened the diagonal socket. The [detail study brief](window-details.txt) covers the turned face and hands. |
| [Silt](silt.txt) | [v1](silt-v1-agy.jpg) | Body shape, side profile and amber slit pupils. Check the S-bend in motion in the game. |
| [Pump Street](pump-street.txt) | [v1](pump-street-v1-agy.jpg) | Utilities, civic materials and landmarks. Use the prototype map for the complete footprint and the squad sheet for the agents. |
| [Strata](strata.txt) | [v3 local retouch](strata-v3-local.png) | Four layers, intact opaque Canopy, clean plaques and terrace farms. |
| [Calyx Eve](calyx-eve.txt) | [v3 local retouch](calyx-eve-v3-local.png) | Title-screen reference with the hairline inside one panel and the departing liner framed by storm sky. |

## Next studies

1. [Faction heads](faction-heads.txt) for Mara Vale, Augustin Calder and Lio Ferrant. Crop each portrait and check it at thumbnail size.
2. [Headquarters](headquarters.txt) with Strata v3 as the founding-city reference.
3. [Murmurations](murmurations.txt) with Pump Street v1 as the garden-city reference.
4. [Vatborn](vatborn.txt), then [Bulwark](bulwark.txt) with the selected Vatborn and Squad v1 as appearance references.
