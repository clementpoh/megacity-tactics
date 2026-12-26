# Art direction

[Design guide](README.md) · [Strata](#strata-the-order-gets-older-as-you-go-down) · [Palette](#palette) · [Symbols and crests](#symbols-and-crests) · [Interfaces](#interface-as-paperwork) · [Concept briefs](#concept-art-briefs)

_Draft, 2026-12-18, for Clement's review. Proposed in ADR 0030. Names, colours and references are placeholders to react to. The concept studies already picked are in [art/concepts](../../art/concepts/README.md); this file sets the direction they follow, and [Picked art this changes](#picked-art-this-changes) lists where they differ._

## The idea in one line

**A civic monument that turned into an office.** The founders built Daymark as a temple to survival: columns, domes, colossal stairs and inscriptions, in a futurist neoclassical style. Two centuries of government, utilities and monopolies then filled it with counters, queues, forms, meters and stamps. The city's beauty is classical and its daily life is paperwork, and both are sincere: citizens are proud of the halls and patient in the queues.

The horror breaks this order. Cosmic horror reads best against a world that is symmetrical, filed and stamped, because a column with one capital too many or a form filled in by no one is already wrong before anything moves.

## Why it fits the canon

Every part of this already exists in the design; the art direction names it.

- **The founding was a civic act.** The dome was sold as a monument to survival, and Founding Day is a civic holiday of pageants and inscriptions ([Founding Day](world.md#founding-day)). Neoclassicism is how states build monuments.
- **The Veil is a protocol.** Its traditions survive as rituals nobody understands (the Hush, the Lighting). Bureaucracy is the same thing: procedure that outlived its reason. The Office of Civic Continuity is literally a founding-era office whose forms still exist.
- **Daily life is already paperwork.** Water meters, Pax tier plaques, rationing, licences and lifts as chokepoints ([Daily life](world.md#the-city)).
- **The mechanics are bureaucratic.** Scrutiny, inquiries, licences for faction gear (ADR 0022), standing, funding votes, the sealed archive, the cover-up. The art can show the rules instead of decorating them.
- **The agency is the cover-up.** A bureau whose job is to make things go away is a natural home for redaction, filing and stamps, and the act 2 turn (the player learns they are the cover-up) lands harder if the player has been stamping files all along.

## Strata: the order gets older as you go down

This keeps the four strata from [Tone](README.md#tone) and gives each one a version of the civic style. The deeper the player goes, the older the order, until it stops being human.

| Stratum | Architecture | Bureaucracy | Light | Feels like |
| --- | --- | --- | --- | --- |
| **Garden city** (AF 120 to 200; spires and mid-levels) | Garden classicism: white ceramic and pale stone colonnades with planted terraces, glass domes, slim futurist columns, terraced plazas, Art Deco transit | Bright and friendly: service counters, ticket kiosks, queue ribbons, meter dials, Panorama screens with civic notices, pneumatic tubes in glass | Warm made daylight from the Canopy, gold and even | A civic pavilion at a world's fair |
| **Founding city** (AF 0 to 120; upper undercity) | Monumental stripped classicism in poured concrete: colossal pillars without ornament, coffered vaults, giant stairs, inscriptions in Roman capitals, bronze doors | Heavy and paper: card catalogues, typewritten registers, rubber stamps, brass numbered tokens, hatches instead of counters, filing stacks that fill whole halls | Sodium amber lamps, deep shadow under vaults | A ministry built to outlast its staff |
| **The Veil facility** (pre-collapse) | Clinical and exact: white tile, rounded corners, sealed doors, instrument panels; symmetry without ornament | Protocols, not forms: checklists painted on walls, numbered procedures, signage in an older version of the city's script | Cold, shadowless white-green | A laboratory that was evacuated in an orderly way |
| **The deep** (before the collapse) | Columns and stairs at a scale no one could use; proportions close to classical but not quite; surfaces that look carved, grown or both | None. The paperwork stops. Its absence is the warning | No source; things are lit from the wrong side | A temple built for something that never needed stairs |

**The founding city is still concrete.** Tone used to call it brutalist. This draft keeps the concrete but makes it stripped classical (the colossal order without ornament, as in 1930s civic buildings), so the garden city reads as its descendant and the descent reads as one civilisation getting older. Clement agreed this on 2026-12-18; ADR 0030 records it.

**The Hub is the purest version.** The Senate, the Wellspring Authority and the Founders' Reserve sit over Station Zero, so the grandest classical halls in the city stand directly above the tap. The Rim is the loosest: ship gates, cheap housing, Skyward's chalk marks, where the order frays and the real sky shows.

## Palette

The made daylight is warm and even, so the city is mostly light, warm stone and green. Strong colour is kept for things the player must read.

- **Civic base:** ivory stone, warm white ceramic, garden green, verdigris bronze, brass. Daylight is a soft gold.
- **Paper:** manila, off-white, and carbon-copy colours (white, canary, pink, pale blue). Ink is blue-black. **Stamp red** is the one loud colour of the bureaucracy, so it is reserved for official verdicts: approved, refused, closed, redacted.
- **Founding concrete:** warm grey concrete, dark bronze, sodium amber.
- **Horror:** creatures keep the colours of their picked studies (the Window’s clouded eye with an amber iris, the Silt's olive hide and amber eyes). Beyond the creatures, the horror shows as wrong light rather than a colour: a shadow that falls toward the lamp, a patch of true night in made daylight, a colour that is too even (the paper white of a face, the blue of an unlit Canopy).

**Readability comes first.** The tactical camera must show owner faction, cover, AP overlays and units at a glance (the tactical UX draft, PR 19). So:

- Each major faction gets one identifying colour, used as a tint on its property (walls, props) and on its paperwork, so the collateral preview and the results report use the same colour.
- Squad armour follows the picked squad sheet: ivory enamel plates, a dark navy undersuit, sky-blue or green helmets. Ivory and green are also city colours, so the squad reads by helmet colour, silhouette and the dark undersuit; check it against the garden city's pale stone from the game camera.
- Overlays (reach, routes, blast areas) stay in the UX colours; paper styling never sits on top of the battlefield.

## Factions: whose paperwork

Each faction has a building style, an emblem and a form colour, so its property and its paperwork read as the same owner. All placeholders; the Wellspring, Conservancy and Amarant colours follow the [faction heads brief](../../art/concepts/faction-heads.txt).

| Faction | Building style | Emblem idea | Form colour |
| --- | --- | --- | --- |
| Senate of Daymark | The grandest colonnades in the Hub; worn, unpainted, mended with plywood where money ran out | A laurel round the dome | Ivory, frayed edges |
| Pax Mutual | Polished service fronts on old civic buildings: help desks, tier plaques, glass booths | A shield with a tier ribbon (bronze, silver, gold) | Navy, tier-coloured stripe |
| Wellspring Authority | Temple-like substations, fluted cooling towers, meter halls with giant dials | A spring rising in a ring | Amber on slate |
| Watershed Conservancy | Fountains, reservoirs and baths in marble; ration offices with ledgers chained to desks | A drop inside a ledger | Pale blue and navy |
| Caisson Syndicate | Founding-era concrete, painted with shift numbers and union notices; tool cages and tally boards | Three caisson piles under a load line | Hazard ochre |
| House Amarant | Glasshouses on classical frames, terraced farms, sterile white labs behind | A flower that never fades | Plum and ivory |
| Panorama | Screens everywhere; a broadcast hall like an opera house | An open eye in a frame | Bright cyan |
| Skyward | No buildings of its own: chalked eyes and graffiti on others' walls, open-air gatherings at the Rim | An eye with no lid, looking up | Chalk white on any colour |
| Founders' Reserve | A vault-bank with a columned front and no windows; bonds and seals | A keystone | Black and gold |
| The agency | The inherited founding-era office: brass, card catalogues, sealed doors; the new Bureau of Civic Assurance logo stuck over the old Office of Civic Continuity crest | Old crest: a rising sun over a fluted tower, as on the archive seal. New logo: a tick in a circle. VIGIL: a closed eye under a flame | Manila; redaction black |

The agency's two crests are the cover-up in one image: the new logo is pasted over the old one, and in act 2 the player learns what the old one meant.

**The office is a house in a hall, with the dig below it.** VIGIL's building keeps the civic Art Deco of the [VIGIL studies](../../art/concepts/README.md#vigil): travertine, fluted piers, green tile and brass. It stands on the floor of a founding-era undercity hall, so stripped classical concrete surrounds it instead of sky. Below it, each dug level is older, taller and plainer, and the finish wears back to bare founding concrete. The sealed archive door waits at the bottom. This follows the [proposed digging amendment](../decisions/0033-city-sites-and-restoration.md#amendment-2026-12-23-digging-down-proposed).

**VIGIL has a third mark:** a closed eye under a flame, on manila (Clement, 2026-12-23). It draws the motto *So that the city may sleep.* Use it on internal files, the ledger and the radio. Outgoing letters keep the Bureau's tick. Keep the sun-and-tower crest for the old office, so that it still means something when the archive opens. Panorama, Skyward and the Window all have open eyes; VIGIL's is the only closed one.

## Symbols and crests

**The shape behind a symbol says what kind of thing it is.** A flame on a square tag means that someone is burning. The same flame on a diamond means that the floor is.

| Kind | Backing | Used for |
| --- | --- | --- |
| Order | None | Something the player can do: the [tactical pictograms](interface/tactical-ux.md#tactical-action-icons) and the three filing choices |
| State | Square tag | Something true of a unit: guarding, burning, bleeding, unconscious, knocked down, prone, restrained, marked, drying |
| Hazard | Diamond | Something on the ground or in the air: fire, water, electrified water, steam |
| Contract | Ticket | The six contracts |
| Creature | Arched niche | Window, Silt, Stoker, Bulwark, Vatborn |
| Ledger | None, always beside a number | Funds, standing, secrecy, heat, spread, scrutiny, witnesses, press, and an agent's aim, reflex, toughness, strength and resolve |
| Room | Gabled front | The nine rooms at headquarters |
| Faction | Round seal with a brass ring | The nine factions, VIGIL and the public Bureau |
| Gang or private force | Hexagonal cloth patch with a stitched edge | The [five hired groups](armed-groups.md#how-you-tell-them-apart) |
| Commendation | Pointed ribbon with a gold pin | [First Responder, Lifesaver and Veteran](personnel.md#recognition-and-the-memorial) |

- **Keep the words.** A symbol sits beside its name the first time a screen shows it. In tight rows, such as the turn order, the symbol can stand alone with the name on hover.
- **Never rely on colour alone.** Simulated red-blind vision makes the Conservancy and Panorama colours almost identical (a CIEDE2000 difference of 2.6), and simulated green-blind vision is little better (3.6). Wherever colour shows an owner, show the crest as well.
- **Check at 18 pixels.** Knock out the symbol from its backing, so that one colour can tint the whole mark.
- **Reveal creatures as the player meets them.** A creature's symbol must not appear before the player could know about it.

The sources are [the symbol sheet](../../art/ui/symbols.svg), one white mask in the same 44-pixel cells as the tactical sheet, then [the crests](../../art/ui/crests.svg), [the patches](../../art/ui/crews.svg) and [service ribbons](../../art/ui/commendations.svg) in full colour. Pair each ribbon with its name at debrief and in staff files. A cross on teal, a lifebuoy on vermilion and a star on navy distinguish the three awards by shape as well as colour. Run `python3 scripts/export_icons.py` after editing any of them; it needs Chrome or Chromium. The city map's ward labels show the owner's crest, the contract and the heat, and the [turn order](interface/tactical-ux.md#turn-order-states) shows unit states. A dossier and the restoration ledger open with VIGIL's mark; the dossier also shows the owner's crest and the contract. The filing choices carry their own symbols, or the recipient's crest. The mission report puts a crest beside each faction's line and a symbol beside each figure. Beside each agent it marks what they gained and whom they helped. A letter opens with its sender's crest. The Bureau's own desks sign with its tick on green, and the Returnees, who belong to no office, have no crest. A staff file opens with VIGIL's mark, shows a crest when the agent's old employer or a friend's workplace belongs to a faction's landmark, and puts a symbol beside each figure. Shot practice reuses the battle's own order pictograms. A service record marks each mission with its contract. The restoration ledger and the tour show a symbol beside each room.

The enamel crests in the floors and on the cabinets copy the same drawings. A test compares each one with the exported sheet, so change both together.

## Reviewing people and creatures

Start with what the player needs to recognise from above. Give each figure a readable outline, a characteristic movement and one detail that rewards a closer look. Keep role, condition and equipment legible when an individual changes pose or moves to a different squad seat. The [coverage table](art-coverage.md) lists the existing studies, tests and gaps.

1. **Save the current view.** Start at deployment with the HUD, fog and neighbouring figures. Pick a pose and a movement that could disprove the design. For a commuter, check whether a player can spot a hidden Window before it turns. For a founder, follow the same person after a change of equipment or seat.
2. **Study the shape.** Compare the [squad sheet](../../art/concepts/squad-sheet-v1-agy.jpg), [single eye study](../../art/concepts/window-single-eye-lineup-v1-local.png) or [creature studies](../../art/concepts/creatures/README.md) with front, side and overhead views. Sketch the head, ribcage, pelvis and supporting limbs. Check the line of weight through the planted foot or hand. Use broad value changes that survive a small greyscale crop. Keep fine identifiers on the portrait or equipment screen too.
3. **Fit the rig.** Sculpt in Sculta or Blender. Keep the stance inside the tile and clear of nearby figures. Share geometry and clips where possible. Bake colour and roughness into the figure atlas. Test the worn finish and the status bands separately. Measure geometry, texture count and process memory before paying for new parts.
4. **Watch the transition.** Check one beat before, at and after contact. Follow both soles, the free hand and the load through a turn, a fall and a recovery. Use the [field studies](art-coverage.md#repeat-the-review) for actions. In a reveal, track the same face, clothes and belongings across the change. Only the simulation can trigger a reveal. Keep a concealed figure indistinguishable from its public counterpart.
5. **Compare in Bevy.** Review deployment first, then the two movies together at normal and half speed. Record the improvement, a remaining weakness and any change in frame times. Repeat on a busy map and a modest integrated GPU before claiming low-end support. The [performance guidance](#performance-on-ordinary-computers) applies to characters too.

### Matched cast review

Run from the repository root with Cargo, Python 3.11+, FFmpeg with libx264 and /usr/bin/time (GNU time on Linux). Keep each run in a fresh directory. Stop other builds and leave the window visible on the same display.

```sh
scripts/review-art.sh cast --out playtests/art/cast-before
# Edit the sources. Rebuild only when the meshes or textures change.
scripts/build-models.sh --cast
scripts/review-art.sh cast --baseline playtests/art/cast-before --out playtests/art/cast-after
```

The rebuild uses Sculta 0.5.1 and BoneDry 0.2.0. It rigs the squad, refits the commuter to the shipped rig and exports the matching Window. Use `--civilian-rigs` first for changes to the commuter skeleton or clips. The [review example](../../crates/game/examples/field_art/cast.rs) runs Orchard Row and three seeds of the same Pump Street scene. Open `index.html` in the latest directory. Keep the earlier directory alongside it. The close camera follows Sera on her actual storey. For the three reveals it keeps the turned subject visible for inspection while the scout faces away. Deployment uses normal fog.

Each two-second film samples every other 60 Hz game tick. For timing, the game runs separately with 90 warm-up frames, 120 deployment intervals and 120 orbit intervals per launch. The report pools all intervals across three launches by default (`--runs`), uses the nearest rank for p95 and reports the median peak resident memory across launches. Compare the same physical resolution and number of runs. Retain the raw traces and increment the recipe version in [review_cast.py](../../scripts/review_cast.py) when the shots or timing change.

### Creatures and hired groups

Use the same comparison for the wider cast. The two directories must use the same camera recipe, cast, physical resolution and run count.

```sh
scripts/review-art.sh cast --ensemble --out playtests/art/ensemble-before
# Edit the models and movement. Rebuild for geometry or surface changes.
scripts/build-models.sh --creatures
scripts/review-art.sh cast --ensemble --baseline playtests/art/ensemble-before --out playtests/art/ensemble-after
```

The [comparison](../../scripts/review_cast.py) covers seven creature families, the empty Husk shell, an unaffiliated patrol, five hired groups and the three Window turns. Select Deployment first. Use Greyscale to check outlines without colour. Then check the face, side and back as the camera moves. The portraits use a single figure opposite a scout, except for the turns, which use the original Pump Street crowd. Review the [field studies](art-coverage.md#repeat-the-review) separately for movement between tiles.

For timing, the scout faces a mixed group on the same street. It includes the seven creatures, a shell and four Sumpers. It uses the smaller Stoker. The other Stoker size shares that mesh and motion. To measure another computer without recording movies, run both commands in fresh directories with other builds and game windows closed.

```sh
scripts/review-art.sh cast --ensemble --timing-only --out playtests/art/street
scripts/review-art.sh cast --ensemble --timing-only --720p --out playtests/art/street-720
```

Read the physical dimensions in `timing.json` and keep the raw traces. The second run requests 1280 × 720 physical pixels. A display at 100% scaling may give the same dimensions for both. A smaller frame checks sensitivity to resolution. Testing a modest GPU still requires a machine with one. Use the [30 fps review target](#performance-on-ordinary-computers).

## Tactical interiors and streets

A section should identify itself from the squad entrance. Repeat its materials upstairs and in the adjoining rooms beyond the playable edge. Give each location something a resident would recognise on an ordinary day.

| Space | At the entrance | Beyond the aisle |
| --- | --- | --- |
| Senate | A clerk’s ledger, green desk lamp and crimson runner | Fluted columns, delegates’ benches, a private box and draped galleries |
| Amarant Glasshouse | Labelled seedlings, terracotta pots and brass-trimmed glass cases | Irrigation channels, suspended walks and a glazed arch with plum flower banners |
| Caisson | Ribbed metal plates, amber work lamps and service machinery | A gantry, jacketed pumps, lines and shaft braces in cool shadow |
| Residential tower | Timber boards, cushions and a shared landing | Beds, kitchen stools, laundry, framed walls and a tea table |
| Market | Produce under striped awnings and a tiled lane | Storefronts and delivery crates flanking an open lane |

These five studies establish the circulation patterns. The work being done in a section gives it a more specific identity. In the hospital the visitor passes waiting seats and pharmacy bottles on the way to the theatre and curtained wards. In a factory the line runs from reels through presses and rollers to strapped freight. A bakery sells loaves, a cloth merchant has bolts and swatches, and a shared flat has a kitchen and a sofa. Keep the furniture on the sockets of the actual room, including when the service approach turns the plan.

Repeat the owner's emblem on the lift apron and in the paving. Calm staff wear the colours of their own institution, including when visiting a rival. Witness and evacuation colours take priority. Brass inlay, uneven repairs and brighter or dimmer work lamps suggest the upkeep of an address. Keep these differences stable across visits. Lighted windows, passing trams and work continuing beyond the brass edge suggest the scale of the city. Deep sections look across a braced shaft.

Each of the 30 area types has an interrupted routine. In the six studies a ballot desk, seedling tray, time clock, breakfast tray, fruit scale or prescription slip marks the interruption. The incident letter describes what stopped. The object and the original objective position offer short details on hover while in sight. Keep these details on their grid cells so cutaways, fog and destruction still work. Cyan crosses identify working controls. Gold marks the assignment.

The lift carries the floor number. The apron changes with the dispatch. Look for abandoned luggage during an evacuation, a medical case during a rescue, loose documents during an investigation, passes during infiltration, a cordon during containment or an overturned stool during combat. Cut away the near ceiling as the player rotates. Keep the brass perimeter visible so adjoining spaces read as continuations. Check once with normal fog and again with the full terrain visible in the [section studies](../../README.md#try-a-section-directly).

### Reviewing a location

The [Glasshouse’s Seedling Walk](fittings.md#glasshouse-visual-study) is our first visual benchmark. At eye level, a green runner leads between the channels to a brass sunburst over the arch. A school group left before collecting its seedlings. Each plant already has a name. From above, the tall plants and vault on the near side cut away. The low beds still frame the walk, and the opaque glass cases show where sight stops.

The [Senate study](fittings.md#senate-visual-study) takes its circular colonnade and shallow dome from the [Hub exterior painting](../../art/concepts/hq-hub-v1-agy.jpg). Inside, crimson banners frame the clock above the speaker’s box. An abandoned speech and a cup of tea bring the scale back down to one person. From above, the near galleries cut away and the brass sill separates the playable floor from the public benches.

The [Caisson lift junction](fittings.md#caisson-visual-study) follows the [three night shift paintings](../../art/concepts/caisson/README.md). Rows of amber lamps give the vaults a common horizon. Look down past the iron bridge to see the lower crossings. The green meter booth has an ochre roof that reads from above and three lights that identify it from the stair. At the entrance, two cards beside the time clock carry the same pattern of holes.

At the [East apartments](fittings.md#east-apartments-visual-study), look across the court for washing, flower boxes and a row of blue doors under round lamps. One door has a pale patch where the nameplate should be. The [breakfast paintings](../../art/concepts/east-apartments/README.md) put the tray outside that door. In play the delivery waits at the lift. Two cups are still steaming beside a single key.

On [Pump Street](fittings.md#pump-street-visual-study), the [market paintings](../../art/concepts/pump-street/README.md) put red and cream canvas above counters faced in turquoise tile. The long aisle has a narrow diamond border on each side. At the counter the dial registers a weight while the brass pan sits empty.

Start with the view the player gets on the first turn. A stronger close-up earns its place when the route, people and cover still read from there.

1. **Write a brief.** Identify a reference for the place, its materials and light. Say who uses it, what they left unfinished and what should draw the eye at deployment. An approved concept painting can guide the work. Record its source.
2. **Frame the space.** Save a baseline. Block out the entrance, the main route and the layers above it. Check the rough shapes with fog and the HUD before spending time on detail.
3. **Build reusable pieces.** Use Sculta for modular parts, Blender for shapes that benefit from modelling and BoneDry for character rigs. Fit each piece to its tile and pivot. Keep repeated meshes small and shared.
4. **Apply materials.** Use the shared finishes, vertex colours or Python texture baking for grain, wear and ornament. Compare matching views to see which marks survive at playing distance.
5. **Light the route.** Check the sun, shade and gallery separation before adding lamps or effects. Preserve movement outlines and civilian silhouettes. A Blender render can diagnose a surface. Judge the result in Bevy.
6. **Watch movement.** Give motion a cause such as water or a breeze. Inspect it at normal speed from both sides and check for flicker, clipping and motion in remembered cells.
7. **Check the playable section.** Rotate around the squad, change floors, preview a move and inspect a broken fitting. Keep cutaways, fog and debris attached to the right cells. The simulation owns movement, sight and damage.
8. **Compare and decide.** Keep each pass separately. Record what improved, what regressed and what to preserve. Look first at deployment, then the wide map, motion, damage and close-ups. Compare frame intervals and memory on the same machine. Simplify costly details that only show up in a close-up.

#### Matched reviews

For Pump Street or the Glasshouse, run the [review script](../../scripts/review-art.sh) on macOS or Linux with Python 3.11+, Cargo, FFmpeg with libx264, ffprobe and /usr/bin/time (GNU time on Linux). Use a fresh directory for each pass. Omit `--out` to keep timestamped runs under `playtests/art/`.

```sh
scripts/review-art.sh market --out playtests/art/first
# After editing the scene and rebuilding any changed assets
scripts/review-art.sh market --baseline playtests/art/first --out playtests/art/second
```

Substitute `glasshouse` for both calls to review Seedling Walk. Open `index.html` in the new directory. Slide across each matched view and compare the two movies for each pass. The orbit uses the live squad, HUD and fog. The break uses the same fitting as the intact and broken close-ups on a display copy. These movies run at 30 frames per second regardless of rendering speed. Review notes live in `verdict.md`. Use the [inspection tools](fittings.md#inspection-tools) for other locations.

#### Map atlas and city tour

Use the same [review script](../../scripts/review-art.sh) for the whole map set. These reviews use numbered PNGs and a separate window run. They work without FFmpeg. Keep the two output directories together so the comparison can open the earlier pictures.

```sh
scripts/review-art.sh atlas --out playtests/art/entrances-before
scripts/review-art.sh city --out playtests/art/city-before
# After changing the art
scripts/review-art.sh atlas --baseline playtests/art/entrances-before --out playtests/art/entrances-after
scripts/review-art.sh city --baseline playtests/art/city-before --out playtests/art/city-after
```

**Tactical maps.** The [atlas](playtests/entrances.md#front-and-service-entrances) covers one front and one service dispatch for each area type. For repeated street properties it uses one representative building. Add `--key Archives-service` to both calls to review one wing. Copy a key from the gallery. Pressing Page Up on a one-storey section should leave the level unchanged. The revealed view lifts terrain fog for inspection. The two close cameras inspect the same reception cell before and after damage to a display copy. The tile cursor uses Enter and one arrow step without issuing an order. For motion, append `atlas-orbit Archives-service` to the [example command](fittings.md#inspection-tools) to record 90 frames, or `atlas-stories` for deployment and cursor views of the original mission, standalone studies, special dispatches and trials.

**Strategic map.** Check the overview at playing distance, each landmark, the incident dossier, district conditions and the passage through night. The [Blender source](../../art/blender/city.py) uses the same coordinates as the Hub and Rim. One painted primitive sits in each coordinate frame. Rebuild with `scripts/build-art.sh city` if a building moves. Street-level shading is baked into the housing. The roof colours distinguish the wards, and the separate campaign tint can still darken a ward. The distant housing receives light without casting shadow maps. The city shares the tactical camera's four ambient occlusion samples per pixel and eight contact shadow steps.

Each timing phase collects 40 consecutive wall-clock intervals after warm-up. The game clock advances by 1/30 second per frame. The camera turns through a full circle in the orbit phase, with the last 40 intervals timed. Peak resident memory covers the entire timed process. A single run can miss a stall. Repeat expensive cases with `--key` and repeat the city tour separately. Keep the physical display size and build settings fixed. If the frame recipe changes, bump the version in [review_atlas.py](../../scripts/review_atlas.py).

#### Performance on ordinary computers

Time the default window separately from screenshots. Keep the window visible on the same display, leave the controls alone and stop other builds. The window requests 1280 × 720 logical pixels. The report records physical pixels, which can be higher on a scaled display. Each of three launches measures deployment, a full orbit and the revealed map. Each view gets 45 warm-up frames and 120 wall-clock samples. The report takes the median across runs for the median interval, the 95th percentile and peak process memory. See `timing.csv` for individual frames. Display pacing can hide GPU cost and peak RSS does not isolate video memory.

Use 30 fps (1000 ÷ 30 ≈ 33.3 ms per frame) as an initial review target on a modest integrated GPU. The report also shows the worst frame and counts missed intervals across every run so a single stall remains visible. It highlights a worst frame or 95th percentile over that interval or an increase above 10% in any reported measure. These are prompts to investigate. Repeat a noisy result before attributing it to the art. Check a representative lower-end machine before claiming support. Record the chip, memory, resolution, build settings and any untested hardware in the review.

For a closer comparison, keep two builds of `calyx_landmarks_check` with their corresponding assets in separate worktrees. Use the same camera code, compiler settings and display. Run `scripts/review-art.sh glasshouse --alternate /path/to/previous/example --runs 4` to reverse the order on alternate pairs. Use `--binary` to supply the current example too. Each executable loads assets from its build checkout, so copying the binary alone does not freeze those assets. The checkout field describes where the review ran. Bump the recipe version in [review_art.py](../../scripts/review_art.py) when cameras or timing change.

### Comparing the five studies

Run the [section tour](../../README.md#try-a-section-directly) at one resolution and compare the first five stops. The first view shows deployment. The next two reveal terrain and rotate to the entry floor. The strongest cue changes with the camera.

| Location | Visible at deployment | What the wider view adds |
| --- | --- | --- |
| Senate | Crimson aisle and fluted columns | The curve of the chamber frames the voting seats. |
| Glasshouse | Green walk beside water and brass cases | The arches show the width of the greenhouse above the galleries. |
| Caisson | Ochre plates against a dark shaft | The narrow return walks overlap. Rotate to check which floor carries a crossing. |
| East apartments | Honey boards with a teal strip | The four flats read through the partial upper floors. The small key needs a close view. |
| Pump Street | Diamond paving, shutters and a delivery cart | The awnings establish the market. The open lane stays visible between the stalls. |

The [entrance audit](playtests/entrances.md) adds the other 25 area types, with the front junction representing Pump Street. It led to a sixth study at [East Ward](fittings.md#east-ward-visual-study). Twin green lines on ivory tile distinguish the hospital from the research lab. The dispensary holds three bottles for a closed ward. The [Orchard Row factory](fittings.md#factory-visual-study) is the seventh study. A blue aisle and a cross-strapped parcel on silver rollers distinguish the factory from the control hall. The matching stamps on the parcel need a closer look.

At [North Intake](fittings.md#north-intake-visual-study), the Conservancy crest and upper walks tie the two sites together. In the reservoir, compare the round dial with the arches above the measuring staffs. In the treatment works, four bottles sit beside a drain and banks of tall filters line the windows. The shapes need to read even when the floor colours are hard to tell apart.

For further studies, start with the existing interrupted routine and compare the same three views before adding more props. A useful first check is to cover the HUD and identify the space from the entrance. In the overview, follow one route through the cutaway. At counter height, look for what someone left unfinished. Small story objects can reward inspection while the architecture carries the identity at playing distance.

### Vertical scale

Use the width of a tactical tile as the unit of height. Both wings share the rise for their area. The [number of playable floors](../decisions/0032-map-generation.md#playable-floors) varies by wing. Offset upper walkways and leave open wells between them. Leave the centre of the chamber and nave open between galleries so the squad can see the full height of the colonnade. Retain the proportions of furniture under decks.

| Floor to floor | Areas |
| --- | --- |
| 1.6 | Residential towers, shops, Pump Street |
| 1.8 | Hospitals, offices, archives, laboratories, security offices, detention |
| 2.2 | Factories, maintenance tunnels, excavation, treatment, substations, vaults, transmission, control halls |
| 2.5 | Banking halls, concourses, observatories, glasshouses, cultivation terraces, plazas, reservoirs, aqueducts, Canopy access, studios, assembly halls |
| 3.5 | Senate Assembly chamber, cathedral nave |

A ceiling beam at the tightest edge leaves 1.286 tiles above the standing plane (1.6 − 0.114 − 0.2). A tall agent in the patrol helmet reaches about 0.887 tiles in the idle clip (0.843 × 1.052). Leave that headroom visible when the camera looks across a balcony.

### Reusable fittings

Use the [fitting dimensions](fittings.md) when composing an interior. Pick a base, place the attachment on its top surface and cache the assembled mesh. Keep a cabinet’s small enamel badge on its front. The owner supplies the crest. Inlaid sites polish the finish, patched sites use a warmer, duller finish and repaired floor plates. Damage adds local wear. A sofa sheds timber, and a produce stall spills fruit.

## Interface as paperwork

The prototype keeps immediate dispatch on the miniature. A numbered cream dossier sits next to the building, and incoming letters carry a sender and a tilted stamp. Internal case files and the restoration ledger carry VIGIL. The ledger sits beside a cutaway of headquarters. Incoming letters address the Bureau of Civic Assurance. Keep the old office’s full name and Project CALYX for the archive reveal. An open room shows its fittings where a shutter used to be. The sealed archive retains its red seal.

The overhead camera looks down across Market ward to the Hub, with the Conservancy and House Amarant clear of the incident cards. Four copper-roofed platforms mark the elevated loop. Striped pergolas and flowering trees pick out the inner boulevards. Lantern roofs break up the outer rings. The title camera sees the same streets at dusk.

Run `cargo run --example calyx_landmarks_check -- /tmp/daymark-map 1440 810` to inspect the map and landmark tour. Append `boulevards` with a separate output directory for a 420-frame flyover at 30 fps, without the map controls.

Pedestrians circle the Hub promenade and taxis take the next ring. Water moves down the Conservancy steps and three bands turn around Panorama. Each ward adds its own cars on two boulevards and people in front of its landmark.

**The miniature shows each ward’s condition.** [What you see on the map](campaign.md#reading-the-map) lists the signs. A ward that is losing drains to grey, its streets empty and its lamps go out. Then the same window comes on in every house, cold white in a city whose lamps are amber. That is order that is wrong, not gore. Press vans are Panorama cyan with a dish on a mast. Patrol cars are Pax navy with a blue lamp. An inquiry strings red tape along Pax barriers. Only the marker over an open case is a bright amber diamond, so nothing else on the map competes with it. Run the capture above with `wards` for a quiet city, a troubled one and a day passing.

The city layer and the screens between missions are the agency's desk; the battle screen stays clean. Paper is a frame for information, never a reason to hide it.

| Screen | Paperwork form | What it shows |
| --- | --- | --- |
| City map | The built 3D miniature of Daymark, read as an architect's model on the planning office table; the HUD panels beside it carry the paperwork | Districts on the model, incidents as dockets in the panel, heat as press clippings piling up |
| Incident | A docket: case number, district, reporting faction, a stamp for priority | What happened, who asked, how long it waits |
| Squad prep | Personnel files and an [equipment requisition slip](equipment.md#the-equipment-screen) | Soldiers' stats, knacks and wounds; the loadout as a signed slip |
| Research | Case files in a cabinet; the archive as locked drawers with founding-era seals | Projects and their evidence; the archive's cipher stages as seals that break one by one |
| [Case boards](research.md#case-boards) | A corkboard | Evidence pinned on cork beside the questions. String between them is still to draw |
| Results | An incident report with one carbon copy per faction | Per-faction collateral on each faction's coloured copy; witnesses; the standing change as a stamp |
| Cover-up | A redaction pass on the report | Suppressing is literally striking lines out with black bars; disclosing is a press release |
| Closed district (inquiry) | Red tape on Pax barriers across the district’s boulevards and square | A visible, readable closure with a date |
| Funding and standing | A ledger and stamped letters from each faction | Changes as stamps: NOTED, COMMENDED, CENSURED, REFUSED |

**In battle,** the paperwork is limited to typography and the state-change callouts the UX draft asks for: a short stamp-style word over a unit ("WITNESSED", "DOWN", "FLED") instead of floating numbers. The combat log can look like a typed incident log. Everything else follows the UX draft.

**Typography.** Three voices, one per era: a civic serif with Roman capitals for founding-era inscriptions and the old crest; a clean geometric sans for the garden city, Panorama and the HUD; a typewriter face for agency documents and the combat log. The Veil facility uses an older version of the city's script, legible but strange, so the archive's documents look related to the city's and slightly off.

## Tactical sound and daylight

Each area has a continuous stereo soundscape. Listen for droplets over
rushing water in the Aqueduct, birds in the Glasshouse, the rhythm of the
Factory press and a long bell decay in the Nave. Numbered properties vary
the reflections of their trade. Service wings sound tighter than public
halls. These are synthesized sounds of the surrounding building. They
carry no information about individual machines, hazards or people in fog.

When a Silt or a turned Window is visible on the displayed floors, the
building recedes under two nearly matching notes. As they drift apart
and meet again, the Canopy cools and shadows move across the floor.
A second visible creature deepens the effect. It subsides when contact
ends. A restart clears it. The cues follow the same visibility checks
as the figures, including movement through fog. They reveal no hidden
civilians and imply no lasting change to a property or its district.

During play, **V** mutes the soundscape and **N** holds the normal light
steady. Both toggles last for the session and work independently.

## How the horror breaks the order

The horror is never chaos. It is order that is wrong, and the player should notice it first in the paperwork and the architecture.

- **Act 1, Within: the order is quietly wrong.**
    - Windows are commuters in a queue, holding a ticket. When one turns, the posture snaps first, like a stamp coming down. One eye opens. Keep the commuter’s clothes and belongings so the person is still recognisable. See the [three forms](enemies.md) and the [portrait study](../../art/concepts/window-single-eye-v1-local.png).
    - Afterimages look like carbon copies of the people who saw a horror: flat, slightly offset, in faded copy-blue.
    - Murmurations are the ornamental birds from the garden plazas, flying in shapes that are too regular.
    - Forms come back filled in, in a hand no clerk has. Missing-person reports (the act 1 opening) carry photos that are slightly blurred, always in the same way.
- **Act 2, Below: the order gets older than it should be.**
    - The founding city's ornament repeats in ways that make no sense: inscriptions in the old script, capitals carved on pillars too deep to have been seen.
    - Seep shows in walls as damp in the shape of filing grids. Silt rises from flooded halls with the queue ribbons still standing.
    - Foundation Night's lamps, the songs' "don't look up past the lamps", made visible: every undercity lamp hangs at the same height.
- **Act 3, Outside: the order is not ours.**
    - Folds are rooms that do not match the filed floor plan; the map panel itself shows the plan disagreeing with the room.
    - The Regard reads as an audit: a cone of attention in which everything is suddenly lit evenly, like a document under a copying lamp.
    - Husks and the Shepherd come from the wastes, where there is no paperwork at all.

**What not to do:** no gore as decoration, no tentacles on every surface, no grime on the garden city. The city stays clean and bright to the end, so each wrong thing stands out.

## References

My picks, to discuss: these say what each reference is for, not that the game should copy it.

- **Brazil** (1985): bureaucracy as daily life, ducts and forms, cheerful paperwork that hides violence.
- **Metropolis** (1927) and **Hugh Ferriss's** drawings: the vertical city and monumental strata.
- **The Moscow Metro and Soviet civic grandeur:** classical halls built underground for ordinary commuters, the closest real model for the founding city.
- **Étienne-Louis Boullée's** unbuilt monuments (the Cenotaph for Newton): classical form at an impossible scale, for the deep.
- **Gattaca** (1997): clean, quiet, monumental modernism where order itself is the threat.
- **Control** (Remedy, 2019): a brutalist government bureau facing the paranormal. Closest in theme, so the game should differ visibly: Daymark is bright, green and public where Control's Oldest House is dark and closed.
- **Papers, Please** and **Disco Elysium:** paperwork and case files as an interface that carries the story.
- **X-COM: Apocalypse** and **Phoenix Point** stay the references for the city's civic future, the squad's gear and the creatures (see [Art direction](README.md#art-direction)).

## Concept art briefs

Short briefs for new studies. Each names what the image must prove. Write each as a prompt in `art/concepts/` under its prompt rules: describe references instead of naming them, and no lettering, so inscriptions, forms and stamps are blank shapes in concept art and real text is added in the engine. Briefs 2, 3 and 4 overlap the existing Strata, Headquarters and Window studies, so they are additions to those prompts rather than new ones.

1. **A garden-city plaza at midday.** White colonnades with planted terraces, a Conservancy fountain with a water meter, a queue at a ration counter, Panorama screens showing Founding Day notices, flyers between the spires. _Proves: the city is beautiful, bureaucratic and happy._
2. **The founding city from a lift shaft.** Colossal concrete pillars without ornament, Roman-capital inscriptions half covered by garden-city pipes, sodium lamps all hung at one height, a Caisson crew's tally board. _Proves: the undercity is the same civilisation, older._
3. **The agency headquarters on day one.** A founding-era office hall: card catalogues, brass hatches, a sealed bronze archive door, the new Bureau logo taped over the old crest, the Caretaker at a desk. _Proves: the player inherits something they do not understand._
4. **A Window in a queue.** A ticket queue at a transit counter, one commuter turned slightly too far toward the viewer, posture too still. _Proves: horror can stand in daylight among ordinary people._
5. **The results screen as an object.** An incident report with coloured carbon copies fanned out, one per faction, a red stamp, black redaction bars on two lines. _Proves: the paperwork UI reads at a glance._
6. **A tactical view of a mid-level street** at the game camera's angle, with owner tints on walls, a squad in colour blocks and civilians. _Proves: the style survives the camera and the overlays._
7. **The Veil facility door.** A clean white corridor ending in a sealed door with a numbered procedure painted beside it in the older script. _Proves: the act 2 descent leaves the city's style behind._
8. **The deep.** A stair whose steps are each a storey high, leading up to nothing, lit from below. _Proves: the last stratum is not human, without showing the sleeper._

## Picked art this changes

- **Strata.** The founding band of v3 was raw-concrete brutalist. The picked [v4](../../art/concepts/strata-v4-agy.jpg) repaints it as stripped classical concrete: plain square piers, coffered vaults, giant stairs and blank inscription bands. The other three bands stand.
- **Headquarters** (next study) uses Strata v4 as its founding-city reference.
- **VIGIL restored v1** keeps its house. [Restored v2](../../art/concepts/vigil/restored-v2.txt) sets it inside an undercity hall, moves the archive door to the bottom of dug levels below it, and puts the Caretaker's office where the archive was.
- **Pump Street, Squad, Window, Silt and Daymark Eve** fit this direction as they are. The garden city can gain colonnades and counters in later studies without a retake.

## Open


- The faction colours above are guesses. The built colours have had a [colour-vision check](#symbols-and-crests); the squad and the UX overlays still need one.
- How much paperwork the city map can take before it slows triage: a readable map comes first.
- Whether the stamp callouts in battle feel right in motion, or read as a joke. Needs a test in the prototype.
