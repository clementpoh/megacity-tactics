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

Click a district or its label to inspect the owner, standing, heat and incident
deadline. **Deploy** starts the selected incident. **1–4** launch directly in
the Hub, Reservoir, Terrace or Market respectively. **Wait a day** or **Space**
advances the campaign. **Next** cycles through the latest reports. **Heat guide**
explains press coverage, funding cuts and inquiries.

Click **Landmarks** or press **L** to inspect the [nine faction headquarters](docs/design/factions.md#headquarters).
Use **Previous** and **Next** or the left and right arrow keys to move between them.
**Esc** or **L** returns to the same district selection. Browsing leaves the
campaign clock and incidents unchanged.

After the mission, click **Debrief** or press **Enter** to return to Calyx.
The trains, airships, water and camera animate independently of the city clock.
The miniature is built in [skyline.rs](crates/game/src/city/skyline.rs).
Its landmark positions anchor both the map labels and the camera trips.
[City materials](crates/game/src/city/texture.rs) generate repeating colour
and normal maps at startup. The buildings share one material per finish.
Each finish sets its texture scale in miniature coordinates, and smaller
mip levels filter the detail as the camera pulls away. All four districts
still use the prototype tactical map.

## Tactical view

Press **Tab** to center the view on the active agent while keeping the current
zoom and rotation. The mint ring follows the agent as they move. The lower
left panel shows remaining AP, including partial points.

Press **H** for controls and the map key. **L** opens the combat log. Browse
older and newer entries with **[** and **]**, and close either panel with
**Esc**. **R** restarts the mission and restores the opening view.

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
GLBs match the runtime list and catch new files with duplicate binary payloads.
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
