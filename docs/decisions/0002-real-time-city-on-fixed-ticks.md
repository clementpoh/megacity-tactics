# 0002: Real-time city layer on fixed ticks

- Status: accepted
- Date: 2026-12-10

## Context

X-COM: Apocalypse's city ran in pausable real time, which made it feel alive. Discrete turns are simpler to build and give political decisions room for thought.

## Decision

The city layer runs in pausable real time with several speeds, and auto-pauses when something needs a decision (new incident, finished research, faction offer). Under the hood the simulation advances in fixed ticks, for example one per in-game hour. Missions are turn-based and stop the city clock.

## Reasons

- Keeps the live, bustling feel of Apocalypse.
- Fixed ticks keep simulation logic as simple, deterministic and testable as discrete turns.
- Auto-pause gives players time to deliberate.

## Consequences

- All city simulation code must be tick-driven, never frame-driven.
- Tick length is a tuning value, not a constant baked into logic.
