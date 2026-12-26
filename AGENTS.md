# AGENTS.md

Context for AI coding agents (Claude Code, Codex and others) working in this repo. Read this first, then `docs/design/README.md` for anything about game design; it indexes the topic files.

## Project

**Daymark: The Slumbering City** (working title) is a squad-based tactical game in the spirit of X-COM: Apocalypse. The player runs a small agency in one domed, optimistic megacity, fighting a cosmic-horror threat while depending on rival political factions. Every mission is also a political act.

- Language: Rust (edition 2024)
- Engine: Bevy 0.20 (ECS, code-first, no editor)
- Target: 3D; the prototype uses authored models over the tile grid

## Where things live

| Path | What |
| --- | --- |
| `docs/design/` | The design, one file per topic, indexed by `README.md`. Single source of truth for game design. `implemented.md` is the rules ledger: every ADR rule with its status (Built, Partly, Not built) and the test that covers it, checked by `scripts/check_implemented.py`. `playtests/campaign-balance.md` explains the scripted trials and `playtests/campaign-results.md` records the runs. |
| `docs/decisions/` | Architecture and design decision records (ADRs), one file per decision, indexed by `docs/decisions/README.md`. |
| `crates/sim/` | The `sim` crate: every game rule, with no Bevy or other production dependency. `crates/sim/clippy.toml` holds its determinism bans (wall-clock time, std hash collections). |
| `crates/sim/src/replay.rs` | Seeded RNG, `Command`, `SimState`, `step` (and `apply`, which reports refusals), `replay` and `state_hash` (FNV-1a over a fixed encoding). The `*/encoding.rs` modules hold the fixed field order: preserve it for existing journals. |
| `crates/sim/src/grid.rs`, `grid/` | The tactical map grid: authoritative map data (parts, owners, city systems), destruction and flooding. `surfaces.rs` is ADR 0010's element table and environment tick, `blast.rs` the one explosion rule (ADR 0026), `collapse.rs` what holds a raised floor up and what each part can take (ADR 0055), `spills.rs` oil, gas leaks and sprinklers, `fixtures.rs` and `terrain.rs` the installed controls and interactive fittings (ADR 0034, 0036). |
| `crates/sim/src/los.rs`, `path.rs`, `fog.rs` | Line of sight, movement and fog of war (ADR 0007, 0013). |
| `crates/sim/src/ap.rs`, `turn.rs`, `battle.rs`, `battle/` | Action points with carryover, initiative order with delay, and the `Battle` (units, commands, rounds). `battle/orders.rs` carries out a command and everything that follows from one, `battle/command.rs` lists them, `battle/attack.rs` is blows and shots, `battle/step.rs` movement, `battle/turns.rs` turns and the end of a round, `battle/hazards.rs` what blasts and surfaces do, `battle/unit.rs` a unit and `battle/effects.rs` what a command reports. `battle/terrain.rs` is displacement and falling (ADR 0036), `battle/collapse.rs` who and what falls with a floor (ADR 0055), `battle/casualties.rs` downed agents (ADR 0027, 0037), `battle/formation.rs` where the squad starts (ADR 0037), `battle/kneeling.rs` kneeling (ADR 0052), `battle/capture.rs` knocking out and restraining enemies and civilians (ADR 0027), `battle/collector.rs` a Tallyman walking off with a civilian (ADR 0053), `battle/wrecker.rs` a Sumper breaking the water mains and who pays (ADR 0053), `battle/goods.rs` the Ferrymen's crate (ADR 0053), `battle/sapper.rs` the Old Garrison's breaching charge (ADR 0053), `battle/borer.rs` a Borer digging, and its hide (ADR 0059), `battle/husk.rs` a Husk and the shell that gets up when it is killed (ADR 0060), `battle/flock.rs` a Murmuration, which flies and loses a bird to each hit (ADR 0061), `battle/streetcraft.rs` the orders and deeds of the third set of knacks (ADR 0037), `battle/awareness.rs` enemy leads from sight and noise (ADR 0038). |
| `crates/sim/src/equipment.rs`, `battle/gear.rs` | The equipment slots, what each item is and its journal key (ADR 0024), and what a unit's gear does in a fight: melee damage, armour and bulk. `battle/belt.rs` is throwing canisters and placing charges. `battle/pack.rs` is the medical pack and the jammer. `battle/gadgets.rs` is what the factions sell: canisters, the decoy, loudhailer, spare cell, tonic and gag order (ADR 0058). `battle/inventions.rs` is the cutting rig, Last stand and the flight harness (ADR 0016). `battle/drone.rs` is the spotter drone, `battle/chalk.rs` the warding chalk `battle/secrets.rs` what allies lend and `battle/lasting.rs` the ones that go on working for a while (ADR 0057). `battle/helmet.rs` is what each helmet does to sight and hearing (ADR 0024): ask it what one agent sees. `battle/salvage.rs` is gear on the floor, and what comes home or is lost. |
| `crates/sim/src/wares.rs` | One row for each item: its maker, first stock, price, who may buy it and the project behind it. A new item starts here, and `tests/wares.rs` pins the table. |
| `crates/sim/src/makers.rs` | The makers, the prices and what the Ferrymen sell (ADR 0022, 0053). `Campaign::buy` in `city/web.rs` is the order. |
| `crates/sim/src/issue.rs`, `battle/patrol.rs` | What a patrol was sent out with (ADR 0022): the grade by campaign day, the kit by employer, and who has already turned (ADR 0021). `battle/signature.rs` hands out the employer's own item from day 14 and `enemy_ai/signature.rs` uses it (`docs/design/patrol-gear.md`). |
| `crates/sim/src/crews.rs` | The gangs and private forces a faction can hire (ADR 0053), and which one a raid gets. |
| `crates/sim/src/ranged.rs` | Hit chance, directional cover and shot modes (ADR 0023, 0040). Previews read the grid without consuming a roll. |
| `crates/sim/src/catalogue.rs` | Facts about weapons, creatures and surfaces, read from the rule constants (ADR 0050). `examples/reference.rs` writes them to `docs/design/reference.md`. `catalogue/progress.rs` decides which cards a campaign has earned, and `city/hud/files/catalogue.rs` in the game words them, beside `catalogue/articles.rs` for the factions, the city and the Bureau. |
| `crates/sim/src/enemy_ai.rs` | Deterministic enemy turn planning (`plan_turn` is pure). `enemy_ai/draft.rs` plays each order on a private copy as it is chosen. `enemy_ai/friend.rs` is the Vatborn that House Amarant lends (ADR 0057). `enemy_ai/breaker.rs` is for creatures that go through walls, with a route each for the large Stoker (`large.rs`) and the Borer (`digger.rs`). `enemy_ai/flock.rs` is for the Murmuration, which flies. |
| `crates/sim/src/events.rs` | What a command caused, as values for the combat log and callouts. Not state, not hashed. |
| `crates/sim/src/civilians.rs` | Civilians, the civilian phase, evacuation, fleeing, panic, the press crew and witnesses (ADR 0008, 0025). Owned by `Battle`. |
| `crates/sim/src/silt.rs`, `windows.rs` | Silt (ADR 0020) and Windows (ADR 0021). Their rules run in `battle.rs`; these modules hold helpers and constants. |
| `crates/sim/src/objectives.rs` | The six contracts (combat, rescue, investigation, containment, infiltration, evacuation) and their progress (ADR 0034). |
| `crates/sim/src/projects.rs`, `city/web.rs` | The research web (ADR 0016): each project's cost, parents and effect, and the campaign's orders, samples and stores. `battle/insight.rs` is what finished studies show in the field. |
| `crates/sim/src/staff.rs`, `outposts.rs`, `city/bureau.rs` | The payroll (ADR 0048) and rooms leased from factions (ADR 0017): what each costs and does, the weekly bill, leaks to landlords and eviction. |
| `crates/sim/src/city/sharing.rs` | Which faction knows which finding, and trading one for funds, favour, gear or a weekly licence fee (ADR 0016). |
| `crates/sim/src/boards.rs`, `city/casework.rs` | The three revelation case boards (ADR 0016): questions, evidence and the link being checked. Their words are in `city/hud/files/board.rs` in the game. |
| `crates/sim/src/scrutiny.rs`, `results.rs` | Mission scrutiny, the press threshold and witness and injury prices (ADR 0012, 0035, 0038); the mission report with per-faction collateral and standing. |
| `crates/sim/src/city.rs` | The campaign (ADR 0015, 0033, 0038): districts, incidents and deadlines, funding, standing, filing choices, the day clock. Tunables such as `SURGE_INTERVAL` and `VICTORY_PAYMENT` live here. |
| `crates/sim/src/city/captives.rs` | Captives after the mission (ADR 0027): owners, Containment places, and keeping, returning, ransoming or selling each one. |
| `crates/sim/src/city/raids.rs` | Raids on the office in a campaign (ADR 0017): what brings them, the day's warning, defending or standing aside, and what the building and staff lose. |
| `crates/sim/src/city/questioning.rs` | What a captive gives away alive (ADR 0027): statements against an employer, and the second finding of a creature's study. |
| `crates/sim/src/city/lender.rs` | Evenhand, the Tallymen's front (ADR 0053): the loan, the evidence that ties it to the gang, and what to do with it. |
| `crates/sim/src/city/foray.rs` | Raids the Bureau starts (ADR 0056): which buildings, for gear or evidence, what justifies one, and how long the owner stays on alert. |
| `crates/sim/src/city/friends.rs` | What a friendly faction gives (ADR 0057): discounts, licences and the other offers, and the limit on standing. Every price the campaign charges goes through it. |
| `crates/sim/src/city/tips.rs` | Tip-offs from friends (ADR 0057): tomorrow's case, settled a day early, or a raid two days away. |
| `crates/sim/src/city/allies.rs`, `battle/aid.rs` | Alliances (ADR 0057): requests, rivals, and the favour each ally can do. `battle/aid.rs` is what allies change in a mission. `city/hud/files/allies.rs` in the game is the Factions page. |
| `crates/sim/src/city/history.rs` | Starting a mission under older rules, so an older journal replays the way it was played. A new mission rule that changes the start adds a `Rule` here. |
| `crates/sim/src/heat.rs`, `pressure.rs` | District heat with exposé and inquiry fallout (ADR 0012); secrecy and district spread (ADR 0038). |
| `crates/sim/src/factions.rs` | Outside factions bidding for unanswered cases and sending visiting crews (ADR 0034). |
| `crates/sim/src/soldiers.rs` | The roster: identities, hiring, recovery, aim and mode proficiency (ADR 0037). |
| `crates/sim/src/headquarters.rs` | Office restoration work orders (ADR 0033). |
| `crates/sim/src/sites.rs`, `venues.rs`, `assembly.rs` | The city registry of properties, areas and sections (ADR 0033, 0034); the section maps built from plans and room kits (ADR 0032). |
| `crates/sim/src/office.rs`, `battle/raid.rs` | The Bureau's own office as a map that follows the restored rooms, and the raid on it (ADR 0017): what the raiders want and who has it. `examples/raid_trial` plays it with the scripted defenders in `examples/support/defence.rs`. |
| `crates/sim/src/prototype_map.rs` | The original Pump Street mission (with an ASCII plan in its doc comment). Kept as the front section of Market hall and as a regression fixture. |
| `crates/sim/tests/` | Scenario, property (`proptest`) and golden replay (`insta`, in `tests/snapshots/`) tests, and boundary tests. `support/mod.rs` has the small maps, units and orders most of them start from: use it before writing another floor or arena. Snapshot values are pinned, not independently verified: review any change to them. |
| `crates/sim/tests/compile_fail/` | `trybuild` cases that must not compile: private unit fields, no public grid writes, no battle-owned grid (ADR 0006). Their `.stderr` files are the expected errors. |
| `crates/sim/examples/` | `first_act` runs connected campaigns through the opening, personal cases and research. `campaign_balance` retains the ordinary four-agent comparison (see `docs/design/playtests/campaign-balance.md`, summarised by `scripts/summarize_campaign.py`); `section_audit` checks the generated sections. |
| `crates/game/src/main.rs` | Bevy app (the `megacity-tactics` crate): App setup, plugin wiring and the command line (`--campaign`, `--section`, `--replay`). |
| `crates/game/src/lib.rs` | The tactical map view: draws `MapGrid` and redraws the cells that change. |
| `crates/game/src/battle_view.rs`, `battle_view/`, `battle_input.rs` | The playable battle: picking, the keyboard cursor and context menu, targeting forecasts (`targeting.rs`), health pips (`pips.rs`), callouts (`callouts.rs`), the solid shapes painted over the map (`paint.rs`), following turns (`follow.rs`), HUD panels, inspection and terrain actions. Every command goes through `BattleSim::send`, which logs it for replay. |
| `crates/game/src/view.rs`, `camera.rs`, `cutaway.rs` | Which level is shown, the orbit camera and the cutaway of obstructing scenery. Presentation state only (ADR 0006): none of it changes sight or fog memory. |
| `crates/game/src/fog.rs`, `combat_log.rs`, `results.rs` | Fog drawing and terrain memory, the combat log from sim events, and the results and filing screen. |
| `crates/game/src/models/`, `destruction/`, `mechanisms.rs`, `lighting.rs`, `atmosphere.rs`, `ambience.rs`, `water.rs`, `hazards.rs` | Visuals and sound: shared models (sources in `art/sculta/` and `art/blender/`), animation, debris and wear, moving fixtures, daylight, weather and room tone. Presentation only. |
| `crates/game/src/city.rs`, `city/` | The city map of Daymark: districts, landmarks, the HUD with dossiers and correspondence, the office, `input.rs` and `input/` for what each key and click does, and `fittings/`, the reusable pieces for tactical interiors. The title menu in `city/title.rs` shares the city view. |
| `crates/game/src/saves.rs`, `saves/` | The versioned campaign journal (save files go in the working folder's `saves/`), replayed through the same command boundaries as live play. `versions.rs` has the version number and what each version brought: a new saved feature starts there. `decision.rs` is each order and how it is carried out again, `attempt.rs` a recorded mission and the rules it was played by, `restore.rs` rebuilding a campaign, and `slot.rs` logging orders and the autosave. |
| `crates/game/src/playtest.rs`, `playtest/` | Tactical recordings in `playtests/`, the standalone `--section` cases and `--replay`. `versions.rs` has the version number and what each version brought: a new recorded feature starts there. `orders.rs` is how each command is written, `layout.rs` the map and tactical rules an attempt started from (a changed rule goes in `Rules` and `Layout`), `header.rs` and `squad.rs` the first line, `read.rs` what an older or edited file is refused for, and `studies.rs` the standalone cases. |
| `crates/game/src/controls.rs` | Keyboard bindings and the overrides in `saves/controls.json`. Only commands enter mission journals. `settings.rs` keeps enemy turn speed and camera following in `saves/settings.json`. |
| `art/`, `scripts/` | Concept art, portraits and model sources; asset build scripts (`build-models.sh`, `build-art.sh`, `texture_*.py`) and the gates (`check.sh`, `check_implemented.py`). |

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
    - The pre-push hook checks ancestry against the latest `origin/main`, then runs `scripts/check.sh`: documentation links and indexes, the rules ledger check, workspace formatting, the sim dependency check, Clippy with warnings denied, and workspace tests. After each change, run `scripts/check.sh --quick` (documentation, ledger, formatting, dependency boundary, and sim tests). Each clone enables the hook once with `git config core.hooksPath .githooks`.
    - Hosted CI runs `scripts/check.sh --sim` on pushes to `main` and on pull requests. It uses a pinned Rust version and the checked-in lockfile. This mode adds sim Clippy to the quick checks. The separate campaign-ui job runs headless game library, city, opening and results tests. The local hook covers the full workspace.
    - Keep `cargo test -p sim` fast (target: under 10 seconds) and headless, so it can run after every change.
6. **Agent judgment** (this file, reviews) only for what none of the above can decide: game feel, design intent, naming.

Out of scope for this project for now: formal methods (TLA+, proof assistants), and production practices such as canaries and feature flags.

## Current milestone: campaign prototype

The prototype mission milestone is done: a 3D grid, a squad of 4 with AP carryover and initiative, destructible parts with owners and city systems, civilians and witnesses, and a results screen with per-faction collateral. The question is the same: are the political consequences of a mission fun? It is now tested across a campaign, not one mission:

1. The city of Daymark on a 3D map: districts, faction landmarks, and incidents at addresses that resolve to one 24 x 24 section with 1 to 5 floors (ADR 0031 to 0034).
2. Six contracts, visiting faction crews and interactive terrain in each section (ADR 0034, 0036).
3. A debrief choice between suppressing, selectively disclosing and publishing, with funding, standing, heat, secrecy and district spread carried between missions (ADR 0035, 0038).
4. The connected Morning Shift opening, squad selection for one to six ready agents, recovery and growth, office restoration and campaign saves (ADR 0033, 0034, 0037).
5. Shot modes, Guard and read-only forecasts for targeting (ADR 0040).
6. Research that leads to gear: human projects from day one, creature studies and the technology they combine into (ADR 0016).
7. A case board for each act, answered with evidence from the field (ADR 0016).

`docs/design/implemented.md` is the authoritative list of what is built. Out of scope for now: research beyond the projects in `docs/design/research.md` under "What you can research" and the Returnees studies, equipment repair and the cell pack and cordon kit backpacks (all seven slots and dropped gear are built), mental exposure, real-time city play, staff courses and specialists in the field, and more than 2 or 3 surface types.

## Commands

```sh
cargo run              # open the title menu
cargo run -- --campaign <file>  # use another campaign save
cargo run -- --opening <file>   # start or resume The Morning Shift campaign (ADR 0039)
cargo run -- --section <name>   # play one standalone section case
cargo run -- --replay <file>    # replay a tactical recording headlessly
cargo run -p sim --example reference  # regenerate docs/design/reference.md after changing a number
cargo test --workspace # run tests (simulation logic must be covered)
cargo clippy --workspace -- -D warnings
cargo fmt
scripts/check.sh          # all gates: fmt, clippy, tests
scripts/check.sh --quick  # documentation, ledger, formatting, sim dependency boundary, sim tests
```

## Location art

Follow the [location review](docs/design/art-direction.md#reviewing-a-location). Start at deployment with fog and the HUD. Save a baseline before changing the art. Use `scripts/review-art.sh glasshouse` or `scripts/review-art.sh market` for matched shots, movement, damage and window timings. Use `scripts/review-art.sh atlas` for both entrances to every area type, `atlas --key Archives-service` for one wing and `city` for the strategic map. See the [inspection tools](docs/design/fittings.md#inspection-tools) for the individual studies.

Design for ordinary laptops. Reuse meshes and materials, bake small detail and keep the grid in charge of visibility and destruction. Check frame times and peak memory alongside legibility. Record the machine tested, repeat noisy results and flag when a slower integrated GPU is still untested.

## Working across threads

- Use a separate Git worktree for independent changes when another thread is editing the same checkout. Preserve its uncommitted work. Give concurrent Rust builds separate `CARGO_TARGET_DIR` paths.
- Before integrating older work, reread `AGENTS.md` and the [design guide](docs/design/README.md) on the new base. Follow the topic links when moving edits across a split. Preserve the rule IDs in `implemented.md` and reconcile rows by ID.
- Use the [decision index](docs/decisions/README.md) to find an existing decision by subject. Before numbering a new ADR, check the latest `origin/main` and concurrent work for collisions. When numbers conflict, keep the published decision and update references to the incoming decision by subject, including ledger IDs and the proposed decision index.

## Updating the design

- Use `docs/design/narrative/` for story and pacing, `interface/` for controls, tactical feedback and proposals, and `playtests/` for trial guides, methods and dated results. Keep playable behaviour, agreed future design and proposals clearly labelled. A standalone study can be playable outside the campaign.
- Link new pages from their topic index and design pages back to the guide. Update incoming links after moving a page or renaming a heading. Run `python3 scripts/check_docs.py` to check local links, both indexes and duplicate decision numbers.

## Conventions

- Run `scripts/check.sh` before committing (the `pre-push` hook runs it again on push).
- Before every push, fetch and rebase on (or merge) the latest `origin/main`, and rerun the checks if anything changed. Several agents push to this repo, so main moves often. The `pre-push` hook refuses a push that does not contain the latest `origin/main`.
- Every simulation rule (grid, damage, AP, witnesses, collateral) gets a scenario or property test in the same change, and a row in `docs/design/implemented.md` that names it.
- Small, focused commits; one concern per commit.
- Ask before changing a design decision recorded in `docs/design/` or `docs/decisions/`; propose the change with reasoning instead of making it silently.
- When a design decision changes, update the relevant file in `docs/design/` in the same change, and add or amend a record in `docs/decisions/`.
- **Changing a number is not a decision.** A tunable value (a named constant such as a radius, a duration, a cost, a threshold or a rate) can change without a new or amended ADR. Change the constant, update the test that pins it, and update the number in the ADR that states it, if any. An ADR is needed only when a rule changes: what the game does, what is allowed, or what a number means. The records say their numbers are placeholders, so a number's value is not what they decide.
- Bevy's API changes between minor versions. Check the installed version's docs and examples rather than relying on memory of older APIs.

## Character art

Follow the [cast review](docs/design/art-direction.md#reviewing-people-and-creatures). Save a baseline with `scripts/review-art.sh cast --out playtests/art/cast-before`. Compare the same deployment, close views, motion and crowded window timings after editing. Check the public wardrobe before and after a Window turns.
