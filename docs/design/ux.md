# Tactical UX

_Draft, 2026-12-14. How the battle screen should tell the player what will happen before they act, and what did happen after. Written from a gap check of the battle view against the usual tactics-game UX; nothing here is built yet unless it says so._

## Principles

- **Preview before commit.** Every click should be readable before it is made: where the unit goes, what it costs, and what it breaks. Because every mission is a political act, the preview shows the political cost too: whose property, which city system, who could see.
- **The sim decides, the UI asks.** Every preview comes from the same sim calls the command uses (`Battle::check`, `Battle::reach`, `Battle::route`, `hit_chance`), never from a separate estimate, so a preview can't disagree with the result. This already holds for the reach overlay; keep it for everything below.
- **Presentation state stays in the game crate** (ADR 0006): hover, selection, the log's scroll position and settings never touch `sim`.
- **Keys for everything, clicks for the common case.** Every action has a key and appears in the on-screen help.

## Already built

- **Level controls:** PageUp and PageDown step the viewed level; levels above it are hidden.
- **Reach overlay:** reachable cells outlined by AP left (green plenty, amber little, red none), plus red attack, orange break and white evacuate outlines on neighbours.
- **Facing arc** of the active unit (ADR 0019); Q and E turn it.
- **Fog of war** (ADR 0013): enemies out of sight are hidden, seen terrain is remembered.
- **HUD:** round, active unit, AP, turn order with HP and statuses, refusal reasons, scrutiny, press clock and witnesses.
- **Paced enemy turns** (350 ms per command) and R to restart.
- **Camera** pan, zoom and rotation (in progress locally at the time of writing, and on main as of 68c54b1).

## Top priorities

### 1. Hover preview

What the cursor's cell would do if clicked, drawn every frame from the current battle state.

- **Move.** For a reachable cell, draw the route from `Battle::route` as a line along the cell centres, with the AP cost at the end ("2 AP, 1 left"). Steps past the unit's AP are drawn red, and the cell shows "Not enough AP". A route across a level change draws through the stairs.
- **Ghost.** A translucent copy of the unit stands on the hovered cell, facing the way it would face on arrival.
- **Sight from there.** Hold Shift while hovering to outline the cells the unit would see from the ghost (`sees_from_facing` from that cell), and mark any known enemy or civilian it would see. This is how the player checks for horror witnesses before moving.
- **Attack a unit.** Show the target's HP, the damage (`ATTACK_DAMAGE`), "kills" if it would, the hit chance from `hit_chance`, and "Flank +20" when it applies. While the base is 100, the hit chance line is hidden.
- **Break a wall or prop.** This is the political preview and matters most:
    - its material, HP and whether this attack destroys it;
    - its owner faction and value ("Caisson, value 3"), coloured by current standing with that faction;
    - any embedded city system, and what breaking it releases ("water main: floods nearby cells");
    - the civilians who can see the cell now, since breaking things raises scrutiny even though it makes no witnesses.
- **Evacuate.** Show the civilian's state (calm, leaving, witness) and their nearest exit.
- **Nothing.** For a click that would be refused, show the refusal reason from `explain` before the click, not after.

The panel sits beside the cursor; the route and ghost are drawn in the world. A hover over a unit or civilian anywhere on the map (not only the neighbours) shows the same facts as a tooltip (see Tooltips).

### 2. Event callouts, health on the unit, and a combat log

The player should never have to work out what happened by comparing the screen before and after. What matters in this game is what changed, not how much: a wall breached, a main burst, a new witness, a faction's property hit. So there are no floating damage numbers.

- **Event callouts.** A short word or two over the cell where something changed, fading over about a second, only for changes of state: "Breached", "Destroyed", "Main burst", "Electrified", "On fire", "Down", "Witness" (in purple, over a civilian who saw a horror), "Press arrives". Never a bare number. If location damage is added later, callouts name the effect, not the damage: "Leg hit: slowed".
- **Health on the unit.** Each unit shows its health as pips (one per few HP) on its marker, so the player reads damage from the unit itself rather than from a number. Map parts show damage states instead (cracked, holed), drawn on the part. If location damage is added, the pips become a small body diagram with the hit location marked.
- **Combat log**, bottom left, the last 6 lines, toggled with L to show the whole mission. The log keeps the exact numbers for players who want them. One line per event, in the player's terms: "S2 hits E1 for 4 (E1 down to 2 HP)", "S1 breaks a Caisson wall: water main bursts", "2 civilians saw E1: witnesses", "Press arrives".
- **Events come from the sim.** `Battle` should report what each applied command caused (a list of events returned by `apply`, or a per-step event list on `SimState`), rather than the game diffing two states. The log and the callouts both read that list, and replay tests can pin it. This is the one change in `sim` this doc asks for, and it would need its own ADR.
- **Revisit later.** Once ranged attacks and hit chance exist, players will want to see near misses and partial damage. Decide then whether a callout ("Miss", "Grazed") is enough or whether numbers come back.

### 3. Camera follows the action

- **At the start of each squad turn**, the camera glides to the active unit over about 0.3 s and switches to that unit's level. The player can pan away freely; the next turn recentres.
- **During enemy turns**, the camera follows each enemy action that the squad can see. Actions out of sight are not followed (that would leak fog), and the log shows "Movement heard" or nothing.
- **Enemy turn speed.** Hold Shift to skip to the end of the enemy turn; a setting picks normal, fast or instant pacing (the current `EnemyPace` delay).
- **Home key** (H) recentres on the active unit at any time.
- No unit cycling: with individual initiative the game picks the active unit, so Tab-to-cycle has nothing to choose. Tab instead cycles the camera through squad units for a look, without changing who acts.

## Partial today

### Path and AP preview

Covered by the hover preview above. The reach overlay stays as is; the route line and exact cost are what is missing.

### Enemy visibility and threat

- Each enemy in view gets a marker above its head that stays visible through walls on the viewed level, so it can't hide behind geometry.
- Enemies that were seen and then lost leave a faded "last seen" marker at their last known cell, cleared when the squad sees that cell again.
- **Threat on hover.** Hovering an enemy outlines its front arc and the cells it could reach and attack next turn (its `reach` plus melee neighbours). A toggle (V) shows the union of all visible enemies' threat so the player can find a safe cell.
- Enemy sight only shows what the squad could know: the enemy's facing is visible, so its arc is fair to show.

### Enemy turn pacing

Covered under camera above: skip and speed setting.

## Missing today

### Undo

- **Backspace undoes the active unit's last move**, as long as nothing new was learned. Because a mission is a seed plus a command log, undo is the replay of the log without the last command.
- A move can be undone only if it revealed no new cell, unit or civilian (the fog memory and the set of seen enemies are unchanged), used no random roll, and the turn has not passed to another unit. Attacks, breaks, evacuations and turns that revealed something cannot be undone.
- Undone commands stay in the playtest record (marked undone), so a bug report still replays exactly what the player did.
- With undo for moves, no confirm click is needed. A "confirm actions" setting adds a second click for players who want it.
- Open question: whether undo should exist at all on harder difficulties, or cost something.

### Tooltips

Hover for half a second over anything to get a tooltip; the same text appears in the hover preview when the cell is clickable.

- **Units:** name or id, side, HP, AP and carryover, statuses with turns left, facing.
- **Civilians:** state (calm, leaving, witness, press), faction if any, what they have seen.
- **Map parts:** kind, material, HP, owner faction and value, embedded system, what it does when broken, whether it blocks sight or movement.
- **Surfaces and clouds:** water, electrified water, fire, steam, with what each does to a unit standing in it.
- **HUD items:** scrutiny band, press clock, the turn order entries.

### Minimap or overview

- M toggles an overview: the camera zooms to fit the whole map, top-down, with the viewed level drawn and squad, known enemies, civilians and exits marked. Click a spot to move the camera there and close the overview.
- A permanent corner minimap waits until maps are bigger than the prototype's; the overview covers the need for now.

### Settings

A small settings screen (Esc) with: enemy turn speed, edge scrolling on or off, camera rotation and pan speed, the "confirm actions" option, and key rebinding. Rebinding needs the bindings moved from the handlers into one table; `tests/key_bindings.rs` already checks the current ones for clashes.

### Key map

Free keys today, proposed use:

| Key | Action |
| --- | --- |
| Backspace | Undo last move |
| H | Recentre on the active unit |
| Tab | Look at the next squad unit |
| Shift (hold) | Sight from the hovered cell; during enemy turns, skip |
| V | Show all enemy threat |
| L | Expand the combat log |
| M | Map overview |
| Esc | Settings |

## Waiting on rules

These are usual in tactics games but need rules before they need a UI. Notes for when the rules exist:

- **Hit chance.** `hit_chance` exists but the base is 100 (ADR 0019). Once it drops, the attack preview shows the number and its parts (base, flank bonus, later stats), and the log shows rolls as hit or miss (see the revisit note under event callouts).
- **Cover.** No cover rule yet (rubble is described as low cover in [tactical.md](tactical.md)). Once one exists: half or full shield icons on the edges of each hovered cell, and the attack preview shows how much the target's cover reduces the chance.
- **Ranged attacks.** Attacks are melee only. Ranged attacks need a target mode: a key or button enters aiming, the cursor shows line of fire, and enemies in range get a hit chance badge.
- **Overwatch or reaction fire.** Not in the design. If added: a key to set it, an icon over units holding it, and their watched cone drawn on hover, using the same arc drawing as facing.
- **Abilities.** Beyond the current verbs, an ability bar with number keys 1 to 9, each with a cost and its own preview.

## Open questions

- Should the political preview show exact standing changes ("-2 Caisson"), or only owner and value, keeping the exact price for the results screen?
- Should undo exist on every difficulty?
- Is the hover preview enough on its own, or do far moves want a two-click confirm by default?
