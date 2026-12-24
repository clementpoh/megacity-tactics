# Interface proposals

[Design guide](../README.md) · [Tactical UX](tactical-ux.md) · [Current controls](controls.md) · [Proposed shortcuts](#proposed-shortcuts) · [Open questions](#open-questions)

These ideas extend the playable interface. Some examples combine existing feedback with proposed features. The [rules ledger](../implemented.md) tracks which supporting rules are built.

## Action previews

### Movement

- **Oil.** A route through oil (when ADR 0010's amendment is built) shows its doubled cost on those steps, since the cost comes from the sim's route.
- **Ghost (later).** A translucent copy of the unit stands on the hovered cell, facing the way it would arrive.
- **Sight from the ghost (later).** Keep the existing Alt preview visible when the ghost appears so the player can check for potential witnesses before moving.
- **Cover from there (later).** Shield icons on the ghost's cell edges: full or half, per side, from the same cover rule a shot reads (ADR 0023). The icons for the active unit's own cell are drawn too.
- **Watch danger.** Once enemies can watch, route steps that enter a known enemy watcher's area are marked, with "May draw a watch shot".

### Target status

Show health and armour pips alongside the target. Mark a downed target “Down” and flag the lethal outcome described in [ADR 0028](../../decisions/0028-rules-consistency-fixes.md).

### Break a wall or prop

The full design extends the [current preview](tactical-ux.md#break-a-wall-or-prop).

- material, HP, and whether this attack destroys it;
- its owner and value ("Caisson, value 3"), coloured by current standing with that faction;
- any embedded system, and what breaking it releases ("water main: floods 2 cells around"; "gas tank: explodes, radius 2"), with the release area outlined in the world;
- **chains:** if the release would break another system (a gas tank in a blast), the second area is outlined too, and the panel says "Chain: 2 tanks";
- the noise it makes and the civilians in range (see [hearing preview](tactical-ux.md#noise-fear-and-scrutiny));
- show Standard hit chance for direct map shots. An adjacent melee strike on a part is certain.

### Throw or place

**Partly playable.** Right-click a tile and choose the throw or the charge to see its area, who is in it and what would break. A placed charge keeps a red marker on its own cell. The second click for civilians, the outlined blast after placing and picking from a strip are proposed.

**Proposed.** Picking a [belt item](#equipment-in-the-battle) would start a preview at the target cell.

- **Throws** need a visible cell in range (ADR 0028), land exactly, and roll nothing. The blast or cloud area is outlined using the sim's blast spread, which walls stop (ADR 0026).
- In the area, the panel lists units hit and the damage, parts that break, systems released and chains, fire cells, and **civilians in the area**.
- **Civilians in an area make it deliberate.** ADR 0028 counts area harm as deliberate once the preview listed the civilians and the player confirmed. So an area that holds civilians needs a second click, and the panel says "2 civilians in the blast: deliberate harm. Click again to throw." Without civilians, one click.
- **Placed charges** show their fuse: "Goes off next round at S2's turn" (ADR 0028), with the blast area kept outlined on the map until it goes.

### Civilians, down units and pickups

- **Evacuate.** Include the civilian’s state and chosen exit in the preview.
- **Stabilise.** Explain the change of state and any effect on burning in the prompt.
- **Restrain:** a click on an unconscious enemy neighbour, "Restrain, 1 AP: captive". On an unconscious civilian it reads "Restrain, 1 AP: keeps them down, not a captive".
- **Finishing** a down enemy is never the default click. Shift + click on a down unit attacks it with a lethal weapon and says "Kills (deliberate)" in the panel.
- **Attacking a civilian** (including an unturned Window) is never a plain click either: Shift + click, with "Civilian: deliberate harm, +2 scrutiny" in the panel and a second click to confirm.
- **Pick up** (ADR 0024): hovering a dropped item on the same or a neighbouring cell shows "Pick up, 1 AP". Captured faction gear adds "Using it in sight of Pax Mutual costs standing".

## Health and callouts

[Pips and callouts](tactical-ux.md#health-on-the-unit) are built. These parts are not:

- **Armour.** A second row of pips for armour points, and an "Armour holds" callout, once ADR 0024's armour exists. No body diagram: ADR 0024 settled on no location damage.
- **Fire beside a down unit.** Flash the pips it is about to take off (ADR 0028).
- **Weapon statuses.** Callouts such as "Slowed" and "Disarmed", once weapons cause them.

### Combat log additions

Proposed additions to the [combat log](tactical-ux.md#combat-log) include blast chains, fear and harm categories.

## Camera follow and speed

- **At the start of each squad turn**, the camera glides to the active unit and its level. The player can pan away; the next turn recentres.
- **During enemy turns**, the camera follows each action the squad can see. Actions out of sight are not followed (that would leak fog); the log may say "Gunfire to the north" when an unseen act is loud enough for the squad to hear it, using the same hearing radius as civilians and enemies (ADR 0025, 0028).
- **Watch shots** pause the follow briefly on the shooter and target so the player sees the interrupt.
- **Enemy turn speed:** hold Space during enemy turns to skip to the end; a setting picks normal, fast or instant.

## Equipment in the battle

Choosing gear before a mission has [its own agreed screen](../equipment.md#the-equipment-screen).

**Proposed interface.** The [equipment design](../equipment.md) specifies six slots. Each attack names the weapon it uses.

- **Loadout strip** beside the active unit's pips: main weapon, secondary, armour points, two belt items with uses left, backpack item.
- **Choosing a weapon:** the click uses the obvious weapon (main gun to shoot, secondary to strike); the hover panel names it. If both slots hold guns, use the weapon selected on the strip. Its shortcut is undecided.
- **Belt items:** Select a belt item on the strip. Shortcuts remain undecided. The cursor then previews the [throw or placement](#throw-or-place). Esc or right click disarms.
- **Ammunition** (main game only): a magazine counter on the weapon icon and a Reload button, 1 AP. Nothing in the prototype.

## Fear and harm on the HUD

- **Civilian colours:** add orange for afraid and fleeing, next to white calm, green evacuating and purple witness. Fear spreading one ring per round (ADR 0025) then shows as a wave.
- **HUD scrutiny line:** add the next band's threshold ("4 to high"). The fled count is built.
- **Harm on the HUD:** a count of civilians harmed, split into accidental, deliberate and deaths, as the results screen will show (ADR 0028).

## Mission results

**Proposed additions.** Extend harm reporting to further categories, account for recovered gear by provenance and display Reflex if adopted.

### The captive choice

**Partly built.** Headquarters has [one page per captive](../campaign.md#captives) with every choice and its forecast, including what questioning or watching them would teach. The debrief leads there when someone has no place. Still proposed: offers of standing, gear or research, and the line about released civilians. The original proposal, under [ADR 0027](../../decisions/0027-unconscious-bleeding-out-and-captives.md):

- **One card per captive:** who they are (faction agent, turned Window, horror kind) and what holding them opens in research (interrogation, autopsy).
- **Fates on each card:**
    - **Keep:** the research projects it opens.
    - **Give back** (human captives): the standing it earns with their faction.
    - **Ransom** (human captives): the funding, and the smaller standing.
    - **Sell or trade:** a list of buyers and their offers (funding, standing, gear or research). For a horror, the card warns of the costs: the buyer learns part of the truth, spread rises, and unfinished research on it goes with it. A living Window has no "give back".
- **The default is Keep,** and the choice can be made later from the city layer, since offers may change while the captive is held. The debrief only asks for the choices the player wants to make now.
- **Restrained civilians** are not on this screen: a line says "2 civilians released to medics", and an unturned Window among them is never singled out.

## Expanded tooltips

Further tooltip detail proposed for the full interface includes the following.

- **Units:** side, HP and armour, AP and carryover, statuses with turns left, facing, loadout, watch.
- **Down units:** unconscious or bleeding out, turns left, "Stabilise" or "Restrain" if a squad unit can.
- **Civilians:** state (calm, afraid, evacuating, witness, press), faction if any. Never anything that tells a Window apart.
- **Map parts:** kind, material, HP, owner and value, embedded system, what it does when broken, cover it gives (full or half), whether it blocks sight or movement. Gas tanks in fire show their cook-off fuse ("Explodes next round").
- **Surfaces and clouds:** water, electrified water, fire, steam, and later oil, burning oil and foam (ADR 0010 amendment), with what each does to a unit and to movement.
- **HUD items:** scrutiny band and thresholds, press clock, turn order entries.

## Undo

**Proposal.** Backspace is available for rebinding in the current controls.

- **Backspace undoes the active unit's last move,** as long as nothing new was learned. A mission is a seed plus a command log, so undo is the replay without the last command.
- A move can be undone only if it revealed no new cell, unit or civilian, drew no roll (a watch shot it triggered rolls), and the turn has not passed. Attacks, throws, breaks, evacuations, stabilise and restrain cannot be undone.
- Undone commands stay in the playtest record, marked undone, so a bug report still replays what the player did.
- With undo for moves, moves need no confirm click. The confirms that remain are the rule-driven ones: [area harm to civilians](#throw-or-place) and [attacks on civilians](#civilians-down-units-and-pickups).

## Overview and settings

- **Proposed overview** (M). The camera zooms to fit the whole map, top-down, with the viewed level drawn and squad, known enemies, civilians, exits and placed charges marked. Click a spot to move there and close it. A corner minimap waits for bigger maps.
- **Settings.** Key rebinding is built. Enemy turn speed, edge scrolling and camera speeds remain proposals.

## Proposed shortcuts

| Key | Action |
| --- | --- |
| Undecided | Arm belt item 1, 2. T now delays a turn. |
| Undecided | Switch the selected weapon |
| Shift + click | Direct shots at map parts are built. Finishing a down unit or deliberately attacking a civilian would need a warning. |
| Undecided | Show all known enemy threat |
| Backspace | Undo last move |
| M | Map overview |
| Space (hold, enemy turn) | Skip the enemy turn |

## Still waiting on rules

- **Campaign withdrawal.** The [standalone trials](../campaign.md#standalone-playtests) allow individual exits. The proposed campaign interface would warn about agents and gear left behind.
- **Backpack items** (ADR 0024): each gets its own verb and preview when built.
- **Enemy watch AI:** the [danger markers](#movement) wait for it.

## Open questions

- Should undo exist on every difficulty?
- Is it right that a captive can wait at headquarters only while Containment has a place?
- Is a second click enough for area harm to civilians, or should it be a held key so it can't be done by a double click?
