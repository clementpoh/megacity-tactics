# 0005: Enforce with tools before rules

- Status: accepted
- Date: 2026-12-10

## Context

The game is built mostly by AI coding agents. Instructions in AGENTS.md depend on agent judgment, which varies between sessions and costs tokens to re-read and re-apply. Mechanisms that decide deterministically (types, lints, crate boundaries, tests, CI) give predictable results and let the codebase govern itself. Adapted from a talk by @poteto on concrete techniques for working with agents.

## Decision

Prefer, in order: codebase shape (types, crate boundaries), static analysis (lints), tests (scenario, property, golden replay), runtime invariant checks, and only then written rules. Concretely:

- Split simulation into a `sim` crate with no rendering dependencies.
- Enforce determinism in `sim` with lints: no floats, wall-clock time, unseeded RNG or randomly-hashed collections.
- Golden replay tests: seed plus command log reproduces the same final state.
- Property-based tests for simulation invariants.
- Gates on fmt, clippy with warnings denied, and tests. The full gates run locally: `scripts/check.sh` via a git `pre-push` hook. A hosted GitHub Actions job runs fmt plus clippy and tests for `sim` only, so gates still apply in clones where the hook isn't enabled, without paying to compile Bevy on every push. (Amended since: a second hosted job also runs the headless game library, city, opening and results tests.)

## Reasons

- The game's architecture is already deterministic and tick-based, which makes deterministic simulation testing and record/replay unusually cheap to adopt.
- A crate boundary enforces "simulation is independent of presentation" far more reliably than a sentence in AGENTS.md.

## Not adopted (for now)

- Formal methods (TLA+, Lean, Coq, Z3): cost exceeds benefit for a single-player game.
- Production practices (canary releases, feature flags, observability): no production service.
- "Fewer unit tests" is softened: fast, focused tests of pure simulation rules are the cheapest feedback; scenario tests are preferred but not exclusive.
- Mutation testing runs periodically, not as a CI gate.
