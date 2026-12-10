# AGENTS.md

Context for AI coding agents (Claude Code, Codex and others) working in this repo. Read this first, then `docs/design.md` for anything about game design.

## Project

**Megacity Tactics** (working title) is a squad-based tactical game in the spirit of X-COM: Apocalypse. The player runs a small agency in one domed, optimistic megacity, fighting a cosmic-horror threat while depending on rival political factions. Every mission is also a political act.

- Language: Rust (edition 2024)
- Engine: Bevy 0.20 (ECS, code-first, no editor)
- Target: 3D; prototype uses grey-box geometry

## Where things live

| Path | What |
| --- | --- |
| `docs/design.md` | The design doc. Single source of truth for game design. |
| `docs/decisions/` | Architecture and design decision records (ADRs), one file per decision. |
| `src/main.rs` | App setup and plugin wiring. |
| `src/grid.rs` | The tactical map grid: authoritative map data, independent of rendering. |

## Key decisions (see `docs/decisions/` for reasoning)

- **City layer runs in pausable real time on fixed ticks** (one tick per in-game hour, tunable). Auto-pause on incidents, finished research and faction offers. Simulation logic must stay tick-based and deterministic.
- **Missions are turn-based.** Action points with carryover (around 4 per turn), individual initiative order, delay turn for every unit. Civilians and the environment act together in one phase per round.
- **Maps are a 3D tile grid with tile-based destruction.** Floors, wall segments and props are parts with hit points, material, owner faction and optional embedded city systems (water, power, gas). Destroyed parts leave rubble. Collapse follows support rules, not physics.
- **The grid is the authoritative data.** Pathfinding, line of sight and destruction read and write the grid; 3D visuals follow it. Never derive game state from meshes or physics.

## Architecture principles

- Keep simulation separate from presentation. Game rules live in plain Rust types and Bevy systems that do not touch rendering, so they can be unit-tested without a window.
- Determinism: no wall-clock time or unseeded randomness in simulation code. Use fixed ticks and a seeded RNG resource.
- Prefer small, focused Bevy plugins (one per feature area: grid, turns, witnesses, factions) over one large app setup.
- Data over hard-coding: faction rosters, materials and AP costs should end up in data files, not scattered constants.

## Current milestone: prototype mission

One mission, end to end, to test whether the political consequences of a mission are fun:

1. 3D grid, 2 levels, grey-box rendering, camera with level switching
2. Squad of 4 vs placeholder enemies; AP with carryover, initiative order, delay turn
3. Destructible walls and props with owner tags; one embedded system (a water main)
4. Civilians who become witnesses on line of sight to horror events
5. Results screen: per-faction collateral tally and a standing change for one faction

Out of scope for now: the city layer, research, collapse, mental exposure, more than 2 or 3 surface types.

## Commands

```sh
cargo run              # run the game
cargo test             # run tests (simulation logic must be covered)
cargo clippy -- -D warnings
cargo fmt
```

## Conventions

- Run `cargo fmt`, `cargo clippy` and `cargo test` before committing.
- Write unit tests for simulation rules (grid, damage, AP, witnesses, collateral).
- When a design decision changes, update `docs/design.md` in the same change, and add or amend a record in `docs/decisions/`.
- Bevy's API changes between minor versions. Check the installed version's docs and examples rather than relying on memory of older APIs.
