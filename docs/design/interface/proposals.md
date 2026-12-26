# Interface proposals

[Design guide](../README.md) · [Tactical UX](tactical-ux.md) · [Current controls](controls.md) · [Proposed shortcuts](#proposed-shortcuts) · [Open questions](#open-questions)

These ideas extend the playable interface. Built previews and feedback live on the [tactical UX](tactical-ux.md) page. The [rules ledger](../implemented.md) tracks which supporting rules are built.

## Action previews

### Movement

- **Ghost (later).** A translucent copy of the unit stands on the hovered cell, facing the way it would arrive.
- **Sight from the ghost (later).** Keep the existing Alt preview visible when the ghost appears so the player can check for potential witnesses before moving.
- **Cover from there (later).** Shield icons on the ghost's cell edges: full or half, per side, from the same cover rule a shot reads (ADR 0023). The icons for the active unit's own cell are drawn too. The Alt preview already shows cover bars from the hovered cell; the ghost is still proposed.

## Health and callouts

[Pips and callouts](tactical-ux.md#health-on-the-unit) are built. This part is not:

- **Weapon statuses.** Callouts such as "Slowed" and "Disarmed", once weapons cause them.

## Equipment in the battle

Choosing gear before a mission has [its own agreed screen](../equipment.md#the-equipment-screen). The active-unit panel shows the loadout strip. A click uses the weapon selected on the strip.

**Still proposed.**

- **Ammunition** (main game only): a magazine counter on every gun and a Reload button, 1 AP. The prototype counts shots only for the cell carbine.

## Mission results

**Proposed additions.** Account for recovered gear by provenance. The report already lists injured and dead civilians, split into accidental and deliberate harm, Reflex gains, and gear lost or recovered.

### The captive choice

**Partly built.** Headquarters has [one page per captive](../campaign.md#captives) with keep, return, ransom, sell and put down, each with its forecast. Questioning and watching are on the same page. The default is keep, and the debrief leads there when someone has no place. Keep names the research holding them opens. Restrained civilians are released to medics on the results screen, and an unturned Window among them is never singled out. Still proposed:

- **Sell or trade** lists offers of gear or research as well as funds. A horror sale already warns that the buyer learns part of the truth, spread rises, and unfinished research leaves with it.

## Undo

**Proposal.** Backspace is available for rebinding in the current controls.

- **Backspace undoes the active unit's last move,** as long as nothing new was learned. A mission is a seed plus a command log, so undo is the replay without the last command.
- A move can be undone only if it revealed no new cell, unit or civilian, drew no roll (a watch shot it triggered rolls), and the turn has not passed. Attacks, throws, breaks, evacuations, stabilise and restrain cannot be undone.
- Undone commands stay in the playtest record, marked undone, so a bug report still replays what the player did.
- With undo for moves, moves need no confirm click. The confirms that remain are the rule-driven ones: [area harm to civilians](tactical-ux.md#civilians-in-a-blast) and [attacks on civilians](tactical-ux.md#civilians-and-down-units).

## Settings

- A corner minimap waits for maps too big for the [overview](tactical-ux.md#overview).

## Proposed shortcuts

| Key | Action |
| --- | --- |
| Undecided | Arm belt item 1, 2. T now delays a turn. |
| Undecided | Show all known enemy threat |
| Backspace | Undo last move |

## Still waiting on rules

- **Campaign withdrawal.** The [standalone trials](../campaign.md#standalone-playtests) allow individual exits. The campaign's leave menu now names who is leaving. When that ends the mission, it also lists each agent's fate, the gear and how many civilians are still inside.
- **Backpack items** (ADR 0024): each future pack gets its own verb and preview when built.

## Open questions

- Should undo exist on every difficulty?
- Is it right that a captive can wait at headquarters only while Containment has a place?
