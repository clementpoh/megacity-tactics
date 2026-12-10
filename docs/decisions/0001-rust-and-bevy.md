# 0001: Rust and Bevy

- Status: accepted
- Date: 2026-12-10

## Context

The game will be built by one developer with AI assistance, eventually in 3D. The simulation is heavy: many factions, city systems and units updating together, plus systemic environmental interactions on the tactical map.

## Decision

Use Rust with the Bevy engine.

## Reasons

- Rust is the developer's preferred language.
- Bevy's entity-component system suits simulation-heavy, systemic games.
- Bevy is code-first: everything is plain Rust files, which AI coding agents can read and edit fully. Editor-centric engines (Unreal Blueprints, Unity scenes) work less well with AI assistance.

## Alternatives considered

- Godot (GDScript or Rust bindings): text-based project files and an editor, but not Rust-first.
- Fyrox: Rust with an editor; smaller community.

## Consequences

- Bevy is pre-1.0; minor releases can break APIs. Pin the version and upgrade deliberately.
- No visual editor; levels and tools are built in code or data files.
