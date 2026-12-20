# Megacity Tactics

*Working title.* A squad-based tactical game in the spirit of X-COM: Apocalypse, built in Rust with Bevy.

The player runs a small agency in one bright, domed megacity, fighting a cosmic-horror threat while depending on rival factions that run the city. Every mission is also a political act: where you fight, what you break and who sees it all move faction relations.

## Docs

- [Design](docs/design/README.md): the game design, split by topic; source of truth
- [Decision records](docs/decisions/): why key technical and design choices were made
- [AGENTS.md](AGENTS.md): context for AI coding agents

## Running

Requires Rust 1.97.1 or newer (Bevy 0.20's minimum). On Linux, Bevy also needs system libraries such as Wayland, ALSA and udev development packages; see Bevy's Linux dependency guide.

```sh
cargo run
cargo test
```

The game saves each tactical mission attempt to `playtests/` in the working
directory. Starting or restarting a mission opens a new file. Replay an attempt
headlessly with the same build to print its final simulation hash.

```sh
cargo run -- --replay playtests/<recording>.jsonl
```

## City view

Click a district label to see its incident and deadline. **Deploy** or **1–4**
sends the squad to the open case in the Hub, Reservoir, Terrace or Market.
**Wait a day** or **Space** advances all deadlines. **Heat guide** explains press
coverage, funding cuts and inquiries. The Senate pays 15 per day. A host at
+6 or above requests help on new calls. At −6 or below you enter uninvited.

### Filing a report

After a mission, click a filing option or use its key. The preview shows the
price, added heat, projected funds and district heat after the day passes.

| Key | Filing | Price | Extra heat |
| --- | --- | --- | --- |
| **Enter** or **1** | Suppress | Full witness and injury bill | 0 |
| **2** | Selective disclosure | Half, rounded up | 1 |
| **3** | Publish | Free | 3 |

Without witnesses or injuries, **Enter** files the report without a disclosure
charge. All choices pay compensation to each outside owner suffering at least
100 damage, at 10% rounded down. The host reacts through standing instead.
See [the complete rules and worked examples](docs/decisions/0035-mission-consequences.md).

### City controls

| City control | What it opens |
| --- | --- |
| Click a building | Its dossier, owner, accessible areas and latest case |
| **Dossier** or **I** | The selected district's incident file. The button also opens the directory in quiet districts. |
| **M** | Correspondence from the latest campaign update. **Open file** follows a case to its property. |
| **L** | Tour of the [nine faction headquarters](docs/design/factions.md#headquarters), including Skyward on the Rim and Caisson underground. **File** opens the property. |
| **B** | Headquarters. Hire the crew and pay for one restoration at a time. Waiting or completing a mission advances construction. |
| **←** and **→** | Browse buildings in the same district, letters or landmarks |
| **Esc** | Return to the map |

Use the **Ring** button in a dossier to jump to the next populated boulevard
in that district. **Civic** wraps back to the landmarks. Browsing leaves the
clock alone. Only an active incident permits deployment.
The address stays fixed through a restart and is recorded in each new replay.
After one day, an outside faction can send a team to an open case. Check
**Mail** and the dossier for who arrived and how their relations with the host
changed. Their personnel will be in the section if you deploy.

### Saving and resuming

The game automatically saves strategic decisions and the active mission to
`saves/campaign.json` in the working directory. Run `cargo run` from the same
directory to continue. Choose a different filename to start or resume another
campaign without touching the default one.

```sh
cargo run -- --campaign saves/second.json
```

This build writes campaign journal version 4. Compatible version 2 and 3 slots upgrade on the first successful autosave after validation. Replaying prior days applies current grants and rules, so balances may change and some older campaigns cannot resume. Keep version 1 slots for the previous build and use a fresh filename here. Use the same game build when resuming. A campaign contains its decision history
and mission commands. A broken file, unsupported version or mission hash
mismatch stops loading before the game writes to that slot. The tactical
`--replay` command remains separate. Use one running game per save file.

The [miniature](crates/game/src/city/skyline.rs) shares its address book with
[the simulation](crates/sim/src/sites.rs). The district labels mark wards and
camera trips target the actual property. Trains, pedestrians, taxis, airships,
fountains and Panorama's displays move independently of the campaign clock.
[City materials](crates/game/src/city/texture.rs) generate repeating colour
and normal maps at startup. The buildings share one material per finish.
Each finish sets its texture scale in miniature coordinates, and smaller
mip levels filter the detail as the camera pulls away.

[Mission layouts](crates/sim/src/venues.rs) cover 24 faction headquarters areas,
the shared Hub plaza, Pump Street in Market hall and 453 numbered properties.
The numbered addresses use residential, factory, hospital and shop templates
with individual entrances and service bays. Each area has two playable sections,
so 479 areas give 958 small maps. A mission spans [one to five floors](docs/decisions/0032-map-generation.md#playable-floors).
The Senate’s delegates’ aisle occupies floors 67–70.

## Try a section directly

Run `cargo run -- --section amarant` for a three-floor investigation. These
standalone cases record tactical replays and leave campaign saves alone.
Press **R** to retry. Close the window to leave a standalone session.

| `--section` | Location | Assignment |
| --- | --- | --- |
| `senate` | Delegates’ aisle and private box | Evacuate three people |
| `amarant` | Seedling walk and overhead path | Visit both evidence markers |
| `caisson` | Underground lift junction and gantry | Escort the marked worker to safety |
| `residence` | Apartments and shared landing | Visit the terminal and return to the west exit |
| `market` | Single-storey Pump Street delivery lane | Hold the seal through two round ends |
| `excavation` | Caisson shaft from B42 to B38 | Collect evidence at the bottom and top |

The [room kits](docs/decisions/0032-map-generation.md) cover apartments,
shops, the Market delivery lane, hospitals, factories, administrative offices,
control halls and substations. Each section draws four rooms or stalls. Changing the incident leaves the structure in place.
Run `cargo test -p megacity-tactics --test section_runs -- --nocapture` to
compare an idle squad with scripted play against normal enemy turns. The
script knows the map and checks each recording against its final state.

For a visual check, run
`cargo run --example calyx_landmarks_check -- /tmp/calyx-sections 1440 810 sections`.
Each set of three PNGs shows the opening with normal fog, an overview of
all decks and a rotated entry-floor view. The last two reveal terrain
for inspection. The standalone missions use normal visibility throughout.
Replace the final `sections` with `areas` to capture a front section of each
of the 30 area types. The log pairs the area index with its address. For
index 7 the opening, cutaway and lower floor are `0070.png`, `0071.png` and
`0072.png`. Use `cutaways` to compare the six opening views with a reverse
angle and the same angle after pressing **Page Up**. Fog stays on in all three.
Use `floors` for a revealed view of every floor in both wings of each area
type. The last digit is the local level, counting up from zero. For example,
`0460.png` through `0464.png` show the five decks of the excavation.

## Tactical view

The upper right panel gives the objective and current progress. Gold arrows mark
the points you need. **O** cycles through them and selects their floor. The squad arrives near
the north lift or platform. The brass edge marks the playable boundary.

| Mission | Success condition |
| --- | --- |
| Combat | Clear the section of enemies |
| Rescue | Get the designated staff member C20 to an exit |
| Investigation | Move onto both evidence sites, in either order |
| Containment | Keep a squad member on the seal at two consecutive round ends |
| Infiltration | Reach the terminal and bring the same agent to the marked west exit |
| Evacuation | Get three civilians out. Press do not count. |

Click an adjacent civilian to order evacuation. They travel in the civilian
phase. A person who gets out independently also counts. Losing the courier
fails infiltration. Losing the squad fails any objective. See
[ADR 0034](docs/decisions/0034-section-operations.md).

Hover a visible adjacent enemy to see melee odds. A frontal attack has an 80%
chance to hit. A flank has 100%. Both cost 2 AP. Shift-click to fire instead.
Human patrols can scare bystanders through violence. Only Silt and turned
Windows create horror witnesses.

Cyan crosses mark controls. Hover and press **U** alongside a control for 1 AP.
Open the shutter directly or at the console, take a lift or vent steam into
the lobby. **X** uses the stairs or lift underfoot. The view follows the
agent across floors. Lobby lifts serve the first two levels. Take the stairs
to reach higher galleries. Pump Street front keeps its original stair location.

Overhead walkways cut away when they obscure the squad below. Click through
the opening to select the lower floor. **Page Up** or **,** steps up one floor.
**Page Down** or **.** steps down one. The selected deck and those below stay in view.
**Home** restores automatic cutaways while preserving zoom and rotation.
Hover over the entrance desk and original objective sites for clues.

Press **Tab** to center the view on the active agent and their floor while keeping the current
zoom and rotation. The mint ring follows the agent as they move. The lower
left panel shows remaining AP, including partial points.

Press **H** for controls and the map key. **L** opens the combat log. Browse
older and newer entries with **[** and **]**, and close either panel with
**Esc**. **R** restarts the mission and restores the opening view.

During a mission, **V** toggles ambient sound and **N** toggles steady
lighting. Both choices last until you quit. When the squad sees a Silt
or a turned Window, the room tone changes and shadows drift. These cues
fade after contact and have no effect on sight or movement.

The HUD uses Fira Sans under the [SIL Open Font License](crates/game/assets/fonts/FiraSans-License.txt).

The tactical HUD matches each agent to their service number. The painted
master sheet is [squad-v1-agy.jpg](art/portraits/squad-v1-agy.jpg), with
the [portrait brief](art/portraits/squad.txt) alongside it. Read the four
512 × 512 quadrants left to right, top to bottom. Trim two pixels from each
edge of each quadrant and resize to 96 × 96 with Lanczos filtering. Save
the results as `01.png` through `04.png` in `crates/game/assets/portraits/`.

## 3D models

The editable Sculta scenes are in `art/sculta/`, and the humanoid rig and walk
cycle are in `art/bonedry/`. Bevy loads the shipped GLBs in `crates/game/assets/models/`.
To regenerate them, run `scripts/build-models.sh` with Sculta, Python 3, and
BoneDry on your path. Set `BONEDRY` to the executable path to use a local
BoneDry build, including the WASM CLI from its source checkout.

Ship a single GLB per figure. Bevy applies status colors to the named accent
material while reusing the mesh and rig. The asset tests check that the shipped
GLBs match the runtime list and check duplicate geometry and texture bytes.
Run `scripts/build-models.sh --scenery` to rebuild just scenery. Ship the
generated PNGs beside the GLBs. Shared atlases use relative paths, and
paving motifs load separate colour and linear roughness maps. Keep the
named material slots in `models/scenery_finish.rs` intact.
See [fitting dimensions](docs/design/fittings.md) for the tactical catalogue.
Keep rendered playtest previews out of Git.

After rigging, `scripts/texture_figures.py` bakes color and roughness maps into
the seven figures, four helmets and four packs. It uses the Python standard library.
Edit the surface patterns and material mapping there, and the base paint in
Sculta. Texture coordinates follow the mesh through animation. Status colors
multiply the surface pattern.

The squad shares a navy uniform, ivory armor, a Patrol helmet and a Patrol
pack. Service numbers 01–04 attach to the vest. Only the status bands
change color during play. The other helmet and pack designs stay in the
asset catalog for future loadouts and are not loaded into missions.

Each agent has a distinct build, breathing pace, glance and lean. The
animation layer in `crates/game/src/models/motion/stance.rs` keeps those
traits independent of equipment. Separate upper body and leg pivots let
the agent shift weight and step into a turn.

Human combatants show fatigue, an uneven stride and wear as they lose HP
relative to the mission start. Rebuild the worn texture maps with
`python3 scripts/texture_figures.py --wear-only crates/game/assets/models/{squad,enemy}.glb`.
The intact and worn finishes use the same atlas layout.

Civilian builds, faces and accessories in `crates/game/src/models/people.rs`
depend on public ID and occupation. They stay on the same rig during
evacuation. Staff keep their transit uniform.

Edit the attachments in `art/sculta/gear/`. Run `scripts/build-models.sh --kits`
to rebuild the helmets, packs and service numbers using Sculta and Python 3.

Run `scripts/build-models.sh --district` with Sculta and Python 3 to rebuild
the market shopfronts, posters, recycling bins, pavement inlays and litter.
The shops belong to existing kitchen walls. Street furniture sits beyond
the walkable kerb.

Pump Street's wind moves named GLB parts in `crates/game/src/atmosphere.rs`.
When editing a planter or stall, keep its node names and attachment points
in sync with that file. Pollen, falling leaves, dust and station lights
belong to their map cells. Remembered cells keep their last pose and hide
those effects. Calm shoppers look toward nearby stalls and gesture using
the shared rig in `crates/game/src/models/motion/idle.rs`.

Scenery damage follows health changes in the displayed grid. The code in
`crates/game/src/destruction/` copies mesh handles before a stall or wall
becomes rubble, then animates those parts and adds material-specific debris.
When changing scenery models, check the node names in `collapse.rs` and
the crack positions in `wear.rs`. Debris has no effect on movement or cover.

## Status

Pre-prototype. Current milestone: one playable mission, end to end (see AGENTS.md).
