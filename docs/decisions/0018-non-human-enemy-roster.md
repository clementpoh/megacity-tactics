# 0018: Non-human enemy roster

- Status: proposed
- Date: 2026-12-12

Names and numbers in this record are placeholders. The roster itself is in `docs/design/enemies.md`.

## Context

Clement asked what the agency fights apart from human factions. The canon already set one source with three faces (within, below, outside), an indifferent sleeper, witnesses made only by horror events, "rules that break" in the tactical layer, evidence that feeds research, and the fun-to-the-end rules: escalate by kind not stats, no adaptation to the player's tactics, short enemy turns. Nothing named any non-human enemy.

## Options

1. **Three families, one per face.** Each act adds the family that matches its face; older families stay beatable.
2. **One organism with a lifecycle.** A single creature in stages that breed and grow. Strong spawning loop, but close to X-COM: Apocalypse and at odds with a sleeper that is indifferent rather than invading.
3. **Mostly human plus horror effects.** Cultists and the possessed fight; the horror is map effects. Cheapest, but act 3 thins out and kinds barely escalate.

## Decision (proposed)

Option 1, agreed in principle by Clement on 2026-12-12. Within each family:

- **Creatures are the bulk of fights,** with strange (rule-breaking) kinds mixed in. Clement asked for creatures and for larger, tougher enemies.
- **Every kind has a weakness that is a verb,** mostly from surfaces (ADR 0010).
- **Swarms die fast and act as a group,** so headcount can rise without slowing enemy turns.
- **Large enemies are tough by mechanic** (multi-tile bodies, weak points, wall breaking), not HP; 2x2 at most for regular enemies, larger only for one set piece per act.
- **Every kind drops evidence** for the research web (ADR 0016, proposed).
- **The sleeper is never fought.**

**Amended 2026-12-23 (Clement):** A family says where a creature comes from, not when the squad meets it. This replaces the part of option 1 where each act adds its family. Each creature has its own [first appearance](../design/enemies.md#first-appearances). Silt appear in the first mission and the Stoker can come early, as the game already plays.

## Consequences

Building parts of the roster needs rule decisions of their own, each a separate ADR: Windows sharing sight (an exception to ADR 0013), per-soldier visibility for Afterimages (ADR 0013), Folds that make remembered cells lie (ADR 0013), flying movement (ADR 0007) and multi-tile units. Silt introduced [water-dependent movement](0020-silt-water-only-movement.md). Windows need two (turning into enemies, and sharing sight), so they come after it.
