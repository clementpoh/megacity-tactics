# Handover: first Claude Code sessions

This repo was set up in a design conversation and is now handed to Claude Code. Read `AGENTS.md` (especially "Engineering principles") and skim `docs/design/README.md` before starting. Delete this file once every step below is done.

## Current state

- `docs/design/`: complete high-level design, split by topic; the source of truth.
- `docs/decisions/`: records 0001 to 0005.
- `src/main.rs`: minimal Bevy 0.20 app with a grey-box scene. **Never compiled**: it was written without access to a matching toolchain, and Bevy 0.20 may differ from the APIs used. Expect small fixes.
- `src/grid.rs`: `TileGrid` with damage, rubble and collateral reporting; 3 unit tests that pass.
- No CI, no lints, single crate.
- Requires Rust 1.97.1+ (Bevy 0.20's minimum). On Linux, Bevy needs Wayland, ALSA and udev development packages.

## First tasks, in order

Each step ends with fmt, clippy and tests passing, and its own commit.

1. **Make it build.** Run `cargo run` and fix any Bevy 0.20 API issues, checking the installed Bevy version's examples rather than memory.
2. **Split the workspace.** Create `crates/sim` (pure simulation: plain Rust, plus `bevy_ecs` only if ECS is genuinely needed there; no rendering, windowing or audio) and `crates/game` (the Bevy app). Move `grid.rs` into `sim`. Update the "Where things live" table in AGENTS.md.
3. **Add lints.** `[workspace.lints]` in the root `Cargo.toml` and a `clippy.toml`. In `sim`, deny `unwrap_used`, `expect_used`, `panic` and `float_arithmetic`, and disallow wall-clock time, unseeded RNG and `std::collections::HashMap`/`HashSet`. Fix whatever they flag.
4. **Add CI.** A GitHub Actions workflow running `cargo fmt --check`, `cargo clippy --workspace -- -D warnings` and `cargo test --workspace`, with dependency caching.
5. **Add test infrastructure in `sim`.**
    - `proptest` with first properties for the grid: destroyed parts become rubble, collateral is reported once, out-of-bounds is a no-op.
    - The replay skeleton: `SimState`, a `Command` enum, a deterministic `step(state, command) -> state`, a seeded RNG resource, and a stable state hash. One golden replay test with `insta`.
6. **Start the prototype milestone** (AGENTS.md, "Current milestone"), in order. For each feature, write the scenario or replay test first, then the code.

## How to work

- Small commits; run the gates before each.
- If something in the design doesn't work in practice, propose a change to the relevant file in `docs/design/` with reasoning; don't change design decisions silently.
- When you're about to write a new rule into AGENTS.md, check whether a type, lint, boundary or test could enforce it instead.
- Report anything surprising (a Bevy limitation, a design conflict) rather than working around it quietly.
