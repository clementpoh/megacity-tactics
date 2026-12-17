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
the seven figures and both helmets. It uses the Python standard library.
Edit the surface patterns and material mapping there, and the base paint in
Sculta. Texture coordinates follow the mesh through animation. Status colors
multiply the surface pattern.

Two squad members wear Patrol helmets and two wear Recon helmets. Both are
authored in `art/sculta/gear/` and attach to the head rig.

## Status

Pre-prototype. Current milestone: one playable mission, end to end (see AGENTS.md).
