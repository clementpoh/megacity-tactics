# AGENTS.md

Context for AI coding agents (Claude Code, Codex and others) working in this repo. Read this first, then `docs/design/README.md` for anything about game design; it indexes the topic files.

## Project

**Megacity Tactics** (working title) is a squad-based tactical game in the spirit of X-COM: Apocalypse. The player runs a small agency in one domed, optimistic megacity, fighting a cosmic-horror threat while depending on rival political factions. Every mission is also a political act.

- Language: Rust (edition 2024)
- Engine: Bevy 0.20 (ECS, code-first, no editor)
- Target: 3D; prototype uses grey-box geometry

## Where things live

| Path | What |
| --- | --- |
| `docs/design/` | The design, one file per topic (world, factions, tactical, story, open questions), indexed by `README.md`. Single source of truth for game design. |
| `docs/decisions/` | Architecture and design decision records (ADRs), one file per decision. |
| `crates/game/src/main.rs` | Bevy app (the `megacity-tactics` crate): App setup and plugin wiring. |
| `crates/sim/src/grid.rs` | The tactical map grid (the `sim` crate): authoritative map data (parts, surfaces such as flood water), destruction and flooding, independent of rendering. `sim` has no Bevy dependency. |
| `crates/sim/clippy.toml` | Determinism bans for `sim` (wall-clock time, std hash collections). Scoped to `sim` so the game crate is not affected. |
| `crates/sim/src/replay.rs` | Seeded RNG, `Command`, `SimState`, `step` (and `apply`, which reports refusals), `replay` and `state_hash` (FNV-1a over a fixed encoding). |
| `crates/sim/src/grid/surfaces.rs` | Surfaces and clouds (ADR 0010): the element interaction table, what each city system releases, and the environment-phase tick. |
| `crates/sim/src/los.rs`, `path.rs` | Line of sight (`has_line_of_sight`) and movement (`is_standable`, `find_path`, `reachable`) on the grid. Provisional rules in ADR 0007. |
| `crates/sim/src/ap.rs`, `turn.rs`, `battle.rs` | Action points with carryover, initiative order with delay, and the `Battle` (units, commands, rounds). Prototype numbers are named constants. |
| `crates/sim/tests/` | Grid properties (`proptest`), replay properties, the golden replay (`insta` snapshots in `tests/snapshots/`), battle and destruction scenarios (including a golden prototype water-main burst), and boundary tests. Snapshot values are pinned, not independently verified: review any change to them. |
| `crates/sim/tests/compile_fail/` | `trybuild` cases that must not compile: private unit fields, no public grid writes, no battle-owned grid (ADR 0006). Their `.stderr` files are the expected errors. |
| `crates/game/src/lib.rs` | The map view: draws `MapGrid` (parts, city systems, surfaces, steam) and redraws the cells that change. |
| `crates/game/src/battle_view.rs`, `battle_input.rs` | The playable battle: unit and civilian markers, click picking on the viewed level, clicks that walk, attack, break walls and props or evacuate civilians, tile outlines, paced enemy turns, HUD with refusal reasons and scrutiny, R to restart. Every command goes through `BattleSim::send`, which logs it for replay. |
| `crates/game/src/view.rs` | Which level the camera shows. Presentation state, so it lives in the game crate, not `sim` (ADR 0006). |
| `crates/sim/src/civilians.rs` | Civilians, the civilian phase, evacuation, fleeing to map exits, and witnesses (ADR 0008). Owned by `Battle`. |
| `crates/sim/src/results.rs` | The mission report: per-faction collateral, witnesses, scrutiny band and cover-up cost, and the one standing change (ADR 0008, 0012). |
| `crates/sim/src/scrutiny.rs` | Mission scrutiny (ADR 0012): what raises it, the bands, the cover-up cost, the press clock threshold and its travel time. The news crew itself is in `civilians.rs`. |
| `crates/sim/src/heat.rs` | District heat (ADR 0012): scrutiny that outlasts a mission, its decay on the city clock, and exposé and inquiry fallout. Owned by `city::Campaign`. |
| `crates/sim/src/silt.rs` | Silt (ADR 0020): water-only movement, death in electrified water, `SILT_HP`. The rules sit in `battle.rs`; this module holds the helpers and constants. |
| `crates/sim/src/windows.rs` | Windows (ADR 0021): hidden civilians who turn into enemies after witnessing, and their shared sight. Turning runs in `battle.rs` at the end of each round. |
| `crates/sim/src/prototype_map.rs` | The prototype mission: map (with an ASCII plan in its doc comment), units and civilians. |
| `crates/game/src/results.rs` | The results screen. Shows `MissionResults` when the battle sets it. |
| `crates/sim/src/city.rs` | The minimal city layer (ADR 0015): `Campaign` with placeholder districts, incidents, funding, standing, days, and heat's fallout. |
| `crates/game/src/city.rs` | The city map panel: pick a district's incident (1 to 4), wait a day (Space), debrief with Enter. The game starts here. |

## Key decisions (see `docs/decisions/` for reasoning)

- **The city layer runs on fixed ticks** (one tick per in-game hour, tunable). In the prototype, days pass on the player's command (ADR 0015); real time with auto-pause on incidents, finished research and faction offers is the later direction (ADR 0002). Simulation logic must stay tick-based and deterministic.
- **Missions are turn-based.** Action points with carryover (around 4 per turn), individual initiative order, delay turn for every unit. Civilians and the environment act together in one phase per round.
- **Maps are a 3D tile grid with tile-based destruction.** Floors, wall segments and props are parts with hit points, material, owner faction and optional embedded city systems (water, power, gas). Destroyed parts leave rubble. Collapse follows support rules, not physics.
- **The grid is the authoritative data.** Pathfinding, line of sight and destruction read and write the grid; 3D visuals follow it. Never derive game state from meshes or physics.

## Architecture principles

- Keep simulation separate from presentation. Game rules live in plain Rust types and Bevy systems that do not touch rendering, so they can be unit-tested without a window.
- Determinism: no wall-clock time or unseeded randomness in simulation code. Use fixed ticks and a seeded RNG resource.
- Prefer small, focused Bevy plugins (one per feature area: grid, turns, witnesses, factions) over one large app setup.
- Data over hard-coding: faction rosters, materials and AP costs should end up in data files, not scattered constants.

## Engineering principles: enforce with tools before rules

Prefer mechanisms that decide deterministically over instructions that rely on judgment, in this order. When you are about to add a rule to this file, first ask whether a type, lint, structural boundary or test could enforce it instead, and build that.

1. **Codebase shape.** Make the right thing the easy thing.
    - Make illegal states unrepresentable: newtypes for ids and units (`FactionId`, `Ap`, `Hp`), enums instead of bool flags, typestate for mission phases where it helps.
    - Deep modules with small interfaces and clear boundaries. Only replay commands can change a running tactical `SimState`. The `sim` crate has no production dependencies, checked by `scripts/check.sh`.
    - Delete dead code and superseded APIs promptly, so no one copies the wrong pattern.
    - Use syntax-aware tools for repo-wide mechanical rewrites.
2. **Static analysis.** Workspace lints in `Cargo.toml` and `clippy.toml`, run with `-D warnings`.
    - In `sim`: no `unwrap`/`expect`/`panic` (return `Result` or use checked types), no floating-point arithmetic (integer or fixed-point math for determinism), no wall-clock time, no unseeded RNG, no `HashMap`/`HashSet` with random hashing where iteration order can affect results (use `BTreeMap` or a fixed hasher). Enforce these with `disallowed_methods`, `disallowed_types` and clippy lints, not by memory.
3. **Testing.** Check behavior, cheapest first.
    - Scenario and integration tests over isolated unit tests: set up a small map, run commands, assert outcomes.
    - Property-based tests (`proptest`) for invariants, for example: collateral is never double-counted, AP never goes negative, destroyed parts always become rubble.
    - Golden replay tests: a mission is a seed plus a command log; replaying it must reproduce the same final state hash and snapshot (`insta`). Every reproduced bug becomes a replay test.
    - A monthly, manually runnable `cargo-mutants` workflow probes the replay module and uploads the results. Run `cargo mutants -p sim` for the full simulation crate.
4. **Runtime checks.** The simulation is deterministic by design.
    - Debug checks verify the battle AP cap and press schedule after every replay command and rubble invariants after destruction.
    - The game records each tactical mission attempt to `playtests/` as its starting parameters and command log. Run `cargo run -- --replay <file>` to replay it headlessly.
5. **Feedback loop.**
    - The pre-push hook checks ancestry against the latest `origin/main`, then runs workspace formatting, the sim dependency check, Clippy with warnings denied, and workspace tests. After each change, run `scripts/check.sh --quick` (formatting, dependency boundary, and sim tests). Each clone enables the hook once with `git config core.hooksPath .githooks`.
    - Hosted CI runs `scripts/check.sh --sim` on pushes to `main` and on pull requests. It uses a pinned Rust version and the checked-in lockfile. This mode adds sim Clippy to the quick checks. The local hook covers the game crate.
    - Keep `cargo test -p sim` fast (target: under 10 seconds) and headless, so it can run after every change.
6. **Agent judgment** (this file, reviews) only for what none of the above can decide: game feel, design intent, naming.

Out of scope for this project for now: formal methods (TLA+, proof assistants), and production practices such as canaries and feature flags.

## Current milestone: prototype mission

One mission, end to end, to test whether the political consequences of a mission are fun:

1. 3D grid, 2 levels, grey-box rendering, camera with level switching
2. Squad of 4 vs placeholder enemies; AP with carryover, initiative order, delay turn
3. Destructible walls and props with owner tags; one embedded system (a water main)
4. Civilians who become witnesses on line of sight to horror events
5. Results screen: per-faction collateral tally and a standing change for one faction

Out of scope for now: a city layer beyond the minimal one in ADR 0015 (heat carried between missions), research, collapse, mental exposure, more than 2 or 3 surface types.

## Commands

```sh
cargo run              # run the game
cargo test --workspace # run tests (simulation logic must be covered)
cargo clippy --workspace -- -D warnings
cargo fmt
scripts/check.sh          # all gates: fmt, clippy, tests
scripts/check.sh --quick  # formatting, sim dependency boundary, sim tests
```

## Conventions

- Run `scripts/check.sh` before committing (the `pre-push` hook runs it again on push).
- Before every push, fetch and rebase on (or merge) the latest `origin/main`, and rerun the checks if anything changed. Several agents push to this repo, so main moves often. The `pre-push` hook refuses a push that does not contain the latest `origin/main`.
- Every simulation rule (grid, damage, AP, witnesses, collateral) gets a scenario or property test in the same change.
- Small, focused commits; one concern per commit.
- Ask before changing a design decision recorded in `docs/design/` or `docs/decisions/`; propose the change with reasoning instead of making it silently.
- When a design decision changes, update the relevant file in `docs/design/` in the same change, and add or amend a record in `docs/decisions/`.
- **Changing a number is not a decision.** A tunable value (a named constant such as a radius, a duration, a cost, a threshold or a rate) can change without a new or amended ADR. Change the constant, update the test that pins it, and update the number in the ADR that states it, if any. An ADR is needed only when a rule changes: what the game does, what is allowed, or what a number means. The records say their numbers are placeholders, so a number's value is not what they decide.
- Bevy's API changes between minor versions. Check the installed version's docs and examples rather than relying on memory of older APIs.
