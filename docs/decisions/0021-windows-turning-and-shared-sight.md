# 0021: Windows: civilians who turn, and shared sight (provisional)

- Status: proposed
- Date: 2026-12-13

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR.

## Context

ADR 0018 and `docs/design/enemies.md` describe Windows: people the sleeper sees through, who look like civilians until they turn, and whose sight every enemy shares. Two rules are missing from the sim: nothing turns a civilian into a unit, and ADR 0013 says enemies share no information. Clement asked on 2026-12-13 for the code the roster needs.

For when a Window turns, the options were: when it first witnesses a horror, when a squad unit comes within a few tiles, or on a round the map sets. Clement chose the first on 2026-12-13.

## Decision

Prototype rules, in `crates/sim/src/windows.rs`, `civilians.rs` and `battle.rs`:

- **Hidden in the crowd.** A civilian has a nature, `Human` or `Window`. A Window witnesses, flees and evacuates like anyone else, and the view must not show its nature. (ADR 0025, agreed 2026-12-16, adds one exception: an unturned Window does not flee violence, noise or panic.)
- **Turning.** At the end of a round, before civilians move, every Window still on the map that has witnessed a horror leaves the crowd and becomes an enemy unit of kind `Window` on its cell (`WINDOW_HP` 8, `WINDOW_INITIATIVE` 5, unit id `WINDOW_UNIT_BASE` + its civilian id). It joins the next round. It no longer counts as a witness. A Window that left the map never turns.
- **Shared sight (an exception to ADR 0013).** While a living Window sees a squad unit, every enemy counts that unit as seen when choosing whom to approach. Steam and walls that block the Window's view break the link. A turned Window sees all round (no facing, ADR 0019), so the link does not depend on which way it faces.
- **Replay hash.** A Window's nature is written only for Windows, so existing hashes and golden snapshots do not change.

## Reasons

- Turning on witnessing reuses the existing sight rule and gives the player counterplay with tools they already have: block the view with steam or doors, or evacuate before it sees anything.
- Turning before the civilian phase means a fleeing Window cannot slip out on the same round it turns, so the rule reads simply: seen this round, enemy next round.

## Consequences

- The prototype mission hides a Window among the public civilians south of the utility spine. It uses the public civilian model until it turns and then takes the Window silhouette.
- Not built: shooting a Window before it turns (civilians cannot be attacked yet, ADR 0008), which the design wants to read as harming a civilian to onlookers.

## Open

- Whether shared sight should also let enemies attack at range or only steer their approach.
