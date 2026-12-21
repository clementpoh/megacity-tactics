# Tactical UX

_Draft, first written 2026-12-14, revised 2026-12-17 for the rules in ADRs 0023 to 0029 and the 0010 and 0026 amendments. How the battle screen should tell the player what will happen before they act, and what did happen after. Items marked **built** are implemented; everything else is proposed._

## Principles

- **Preview before commit.** Every click should be readable before it is made: where the unit goes, what it costs, what it breaks, and who it frightens. Because every mission is a political act, the preview shows the political cost too: whose property, which city system, which civilians, how much noise.
- **The sim decides, the UI asks.** Every preview comes from the same sim call the command uses (`Battle::check`, `Battle::reach`, `Battle::route`, `ranged::shot_preview`, and later the blast and noise helpers), never from a separate estimate, so a preview can't disagree with the result. ADR 0023 relies on this: the hit chance shown is the number the roll uses.
- **The preview never leaks hidden information.** It shows only what the squad could know. An unturned Window looks and previews exactly like any civilian (ADR 0021), so a preview never says who *would* flee or turn, only who is in range. Enemies out of sight are not counted.
- **What changed, not how much.** No floating damage numbers (Clement, 2026-12-14). Callouts name changes of state; exact numbers live in the combat log.
- **Presentation state stays in the game crate** (ADR 0006): hover, selection, the log's page, the camera and settings never touch `sim`.
- **Contextual actions.** A plain click handles common actions. Right-click reveals the choices for the tile. The help panel (H) lists current battle shortcuts.

## Built so far

- **Level controls:** Ctrl-wheel, PageUp and PageDown step the viewed level. Comma moves up and period moves down. Levels above the selected floor are hidden.
- **Reach overlay:** reachable cells outlined by AP left (green 3 or more, yellow 1 to 2, red 0), plus attack, break and evacuate outlines on neighbours.
- **Move preview on hover** (`hover.rs`): the route and the AP left, checked step by step against the sim.
- **Shot preview on hover** (ADRs 0023 and 0040). Show hit chance, damage, AP and what a miss can hit. Click an enemy to compare actions. Shift-click still acts directly on a visible wall or prop.
- **Combat log** from the sim's event list (`sim::events`, `combat_log.rs`): the last 6 lines, L to expand, [ and ] to page.
- **Facing arc** of the active unit (ADR 0019); Q and E turn it for half an AP.
- **Fog of war** (ADR 0013): enemies out of sight are hidden, seen terrain is remembered.
- **HUD panels:** turn order, AP, refusal reasons, scrutiny, press clock and witnesses; Delay, End turn, Focus, Help and Log buttons; a legend.
- **Camera** supports pan, zoom and rotation. Y focuses the active agent and O cycles the objective markers. Both select the corresponding floor. A resumed squad turn centres on the current agent. Unseen upper floors cannot intercept clicks.
- **Local controls** have cyan crosses. Hover for the action and AP cost. Use F alongside the control or X on a stair or lift pad. The view follows the agent between floors. Hover over an entrance object or initial objective position in sight to inspect what was left behind.
- **Paced enemy turns** (350 ms per command) and a confirmed restart in the Esc menu.

### Tactical action icons

The tile menu, targeting panel, footer, controls and battle key bindings share 72 pictograms. Names stay visible alongside the icons. Costs align on the right, and shot choices keep their hit chances and current shortcut. Narrow windows stack footer labels below the icons and shortcuts. The full button accepts a click.

The menu chooses each symbol together with its action. A hidden bridge, hatch or utility line gets a neutral toggle until the squad can see the other end. Evacuating a civilian, handing over a patient and extracting an agent have distinct symbols.

Edit [the SVG sheet](../../art/ui/tactical.svg) and run `swift scripts/tactical-icons.swift` on macOS to export [the shared white mask](../../crates/game/assets/ui/tactical.png). The game loads the PNG directly. [The icon tests](../../crates/game/src/battle_view/icons.rs) check the named cells, transparent margins and battle binding coverage.

## 1. The hover preview

What the cursor's cell would do if clicked, drawn every frame from the current battle state. The panel uses a lower corner away from the cursor and the route, ghost and areas are drawn in the world.

### Move

- **Built** under [ADR 0040](../decisions/0040-tactical-targeting.md). Hover to preview the route and remaining AP. Hold Alt over the agent or destination for a blue outline of known sight, an arrival arrow, visible civilians and shot chances. A dashed line marks sight alone. One amber bar at an edge indicates a half-cover part, two indicate full cover. The shot preview accounts for corners and adjacent attackers.
- **Steps past the unit's AP** are drawn red, and the cell shows "Not enough AP". A route through oil (when ADR 0010's amendment is built) shows its doubled cost on those steps, since the cost comes from the sim's route.
- **Ghost (later).** A translucent copy of the unit stands on the hovered cell, facing the way it would arrive.
- **Sight from the ghost (later).** Keep the existing Alt preview visible when the ghost appears so the player can check for potential witnesses before moving.
- **Cover from there (later).** Shield icons on the ghost's cell edges: full or half, per side, from the same cover rule a shot reads (ADR 0023). The icons for the active unit's own cell are drawn too.
- **Watch danger.** Once enemies can watch, route steps that enter a known enemy watcher's area are marked, with "May draw a watch shot".

### Shoot a unit

The live panel shows the current modifiers, target HP, damage, AP, the consequences of a miss and the extra scrutiny from gunfire. Green dots mean open, amber dots mean covered. Red dots stop at a visible obstruction. A solid tracer appears only in flight. Dashed blue means the squad has sight but the selected agent cannot take the shot. A legal hover turns the model and raises its arms. Facing in the simulation changes only after a command succeeds.

**Built.** Click a visible enemy or use **Tab** to cycle through enemies in squad sight. The panel compares **1 Quick**, **2 Standard** and **3 Aimed** side by side using the selected agent and target. Each activation starts in Standard. Hover previews a choice without selecting it. Number keys, arrows and clicks select. Enter, the Confirm button or a second click on the chosen option commits it. Esc and right-click cancel. A disabled option explains why it cannot be used. Corner marks flag possible impacts. The longer-term design adds more noise details.

```text
Carbine   61%   2 AP
  accuracy 75 | range -10 | half cover -20 | height +10 | aim +6
  Miss hits: Caisson wall, 12 HP (water main)
  Noise: gunfire, 8 tiles, 5 civilians in range | +1 scrutiny this round
```

- Parts come from the sim's shot preview, extended to return the breakdown, not just the total: accuracy, range, cover, the watch penalty, height (ADR 0023) and aim (ADR 0029). A clamped total says so ("clamped to 95").
- **What a miss could hit (built).** Show the part that absorbs a covered miss. In the open, mark the distinct visible first contacts along eight possible paths. Group them by type, including allies and civilians. Hidden contacts stay out of the log and tracer.
- **Noise and scrutiny** (see section 6).
- **Target status:** its health and armour pips, and "Down" if it is down (a shot on a down unit kills it, ADR 0028).
- **Cannot shoot** reasons in the panel before the click: "Out of sight: turn first (0.5 AP)", "Out of range (8)", "Steam in the way".
- **Next to an enemy**, melee and shove appear alongside the shot choices when applicable. Selecting the enemy alone never spends AP.

### Break a wall or prop

**Built.** Shift-hover a visible wall or prop to preview the Standard hit chance, AP, material, HP before and after, owner and utility. When the part would break, outline observed effects and show the known property loss, releases, people in the area and scrutiny. Shift-click commits the shot. Plain clicks keep their adjacent interaction.

The full design also includes these details.

- material, HP, and whether this attack destroys it;
- its owner and value ("Caisson, value 3"), coloured by current standing with that faction;
- any embedded system, and what breaking it releases ("water main: floods 2 cells around"; "gas tank: explodes, radius 2"), with the release area outlined in the world;
- **chains:** if the release would break another system (a gas tank in a blast), the second area is outlined too, and the panel says "Chain: 2 tanks";
- the noise it makes and the civilians in range (section 6);
- show Standard hit chance for direct map shots. An adjacent melee strike on a part is certain.

### Throw or place

For belt items (ADR 0024): pick the item (section 5), then the cursor previews the target cell.

- **Throws** need a visible cell in range (ADR 0028), land exactly, and roll nothing. The blast or cloud area is outlined using the sim's blast spread, which walls stop (ADR 0026).
- In the area, the panel lists units hit and the damage, parts that break, systems released and chains, fire cells, and **civilians in the area**.
- **Civilians in an area make it deliberate.** ADR 0028 counts area harm as deliberate once the preview listed the civilians and the player confirmed. So an area that holds civilians needs a second click, and the panel says "2 civilians in the blast: deliberate harm. Click again to throw." Without civilians, one click.
- **Placed charges** show their fuse: "Goes off next round at S2's turn" (ADR 0028), with the blast area kept outlined on the map until it goes.

### Civilians and down units

- **Evacuate:** the civilian's state and nearest exit, as drawn in the reach overlay today.
- **Stabilise** (ADR 0027): a click on a bleeding-out neighbour, "Stabilise, 2 AP: becomes unconscious, puts out burning".
- **Restrain:** a click on an unconscious human enemy or Window neighbour, "Restrain, 1 AP: captive". On an unconscious civilian it reads "Restrain, 1 AP: keeps them down, not a captive".
- **Finishing** a down enemy is never the default click. Shift + click on a down unit attacks it with a lethal weapon and says "Kills (deliberate)" in the panel.
- **Attacking a civilian** (including an unturned Window) is never a plain click either: Shift + click, with "Civilian: deliberate harm, +2 scrutiny" in the panel and a second click to confirm.
- **Pick up** (ADR 0024): hovering a dropped item on the same or a neighbouring cell shows "Pick up, 1 AP". Captured faction gear adds "Using it in sight of Pax Mutual costs standing".

### Nothing

A click that would be refused shows its reason from `explain` before the click, not after.

## 2. Health, down units and callouts

### Health on the unit

**Civilian rescue is playable.** Hover or use the tile menu to inspect a visible civilian. The person lies down at zero HP. The upper right panel shows the three most urgent visible patients, with bleeding ahead of stable cases and a count of any others. The deadline includes current fire exposure. Click an adjacent bleeding civilian or choose **Stabilise** in the menu for 2 AP. The combat log records visible changes, including stabilisation, waking and death.

A coral cross and corner marks flag a bleeding patient. Mint marks a stable patient. Fire danger takes priority over the wake countdown. Open the patient’s menu with right-click or the keyboard cursor to pull them back or pick them up. The carrier’s panel shows the civilian ID and double movement cost. Open the carrier’s menu for treatment or to evacuate the patient on an exit. Select an adjacent free tile to put them down. The last-departure preview includes the passenger.

The following marker treatments remain proposals.

- Each unit shows health as pips on its marker, with a second row for armour points (ADR 0024). No body diagram: ADR 0024 settled on no location damage.
- **Down units** (ADR 0027) lie down, and their pips are replaced by a countdown of their own turns: grey pips for an unconscious unit's wake count, red pips for a bleeding-out unit's count. Fire next to a down unit takes a pip off each tick (ADR 0028), so a burning body's pips flash.
- **Captives** show a restraint icon instead of a countdown.
- The turn order lists down units with their countdown ("S2 bleeding 2"), so the player sees who needs a medic without looking for the body.
- **Statuses** (burning, knocked down, slowed later) are small icons under the pips, with turns left.

### Callouts

A short word or two over the cell where something changed, fading over about a second. Never a number.

- Combat: "Miss", "Hit cover", "Stray: hit water main" (ADR 0023), "Armour holds" when armour soaks the whole hit, "Down", "Bleeding out", "Stabilised", "Restrained", "Woke", "Killed".
- Map: "Breached", "Destroyed", "Main burst", "Electrified", "On fire", "Explodes", "Chain".
- People: "Witness" in purple over a civilian who saw a horror, "Panic" over a civilian who starts fleeing from violence or noise, "Press arrives".
- Statuses from weapons, when they exist: "Slowed", "Disarmed".

### Combat log

Built. It keeps the exact numbers: "S2 shoots E1: 61%, hit, 4 damage (E1 4 HP left)", "S1 misses: Caisson wall takes 4". Blast chains, fear and flight counts, harm categories and restraint still need log entries.

## 3. Camera follows the action

- **Built:** Y focuses the active agent.
- **At the start of each squad turn**, the camera glides to the active unit and its level. The player can pan away; the next turn recentres.
- **During enemy turns**, the camera follows each action the squad can see. Actions out of sight are not followed (that would leak fog); the log may say "Gunfire to the north" when an unseen act is loud enough for the squad to hear it, using the same hearing radius as civilians and enemies (ADR 0025, 0028).
- **Watch shots** pause the follow briefly on the shooter and target so the player sees the interrupt.
- **Enemy turn speed:** hold Space during enemy turns to skip to the end; a setting picks normal, fast or instant.

## 4. Guard (Watch in ADR 0023)

- **Built.** Hover Guard to check the AP cost and area. The amber dashed line follows the visible boundary within the agent's front arc and range. Turn with Q or E first.
- Click Guard or press G to pay for one standard shot and end the activation. A gold eye and faint boundary persist until the agent reacts, becomes incapacitated or starts their next turn.
- Enemy movement pauses at the step that triggers a reaction. The log shows the reacting agent, target, chance and result.
- Enemy AI choosing Guard and route warnings for known enemy guards remain proposals.

## 5. Equipment in the battle

ADR 0024: six slots, each attack names the weapon it uses.

- **Loadout strip** beside the active unit's pips: main weapon, secondary, armour points, two belt items with uses left, backpack item.
- **Choosing a weapon:** the click uses the obvious weapon (main gun to shoot, secondary to strike); the hover panel names it. If both slots hold guns, use the weapon selected on the strip. Its shortcut is undecided.
- **Belt items:** Select a belt item on the strip. Shortcuts remain undecided. The cursor then previews the throw or placement (section 1). Esc or right click disarms.
- **Ammunition** (main game only): a magazine counter on the weapon icon and a Reload button, 1 AP. Nothing in the prototype.

## 6. Noise, fear and scrutiny

ADR 0025 and 0028 make noise political: gunfire clears a street, fleeing crowds raise scrutiny, enemies turn toward noise.

- **Hearing preview.** Amber dashes mark the possible reach of gunfire, crashes and explosions in the preview. Each floor of separation costs four tiles of hearing distance. Count visible civilians and enemies once across overlapping areas. An unturned Window looks like any other civilian. The preview never predicts who will flee.
- **Scrutiny change on hover.** The panel shows what the act would add: "+1 gunfire (first shot this round)", or "+0 (already fired this round)", "+2 system burst", "+2 deliberate harm". Civilians who would flee and leave are not counted ahead, since that depends on the civilian phase.
- **Civilian colours:** add orange for afraid and fleeing, next to white calm, green evacuating and purple witness. Fear spreading one ring per round (ADR 0025) then shows as a wave.
- **HUD scrutiny line:** add "Fled 3 (+1)" for ADR 0028's fled count, and the next band's threshold ("4 to high").
- **Harm on the HUD:** a count of civilians harmed, split into accidental, deliberate and deaths, as the results screen will show (ADR 0028).

## 7. After the mission: the results screen

The results screen (built: collateral, witnesses, scrutiny, one standing change) grows with the new rules:

- **Harm lines** beside witnesses, with their cover-up cost (ADR 0028).
- **Recovery:** gear coming home, by provenance (ADR 0024); what is lost if the squad did not hold the field.
- **Wounded:** squad units saved from bleeding out, and their recovery time once the city layer has days for it (ADR 0027).
- **Soldier gains** (ADR 0029): each soldier's aim, reflex and toughness gains, and knack progress ("Medic: stabilised 2 of 3"). No floating numbers in the battle for this.

### The captive choice

ADR 0027 gives every captive the same fates. A captive panel follows the results:

- **One card per captive:** who they are (faction agent, turned Window, horror kind) and what holding them opens in research (interrogation, autopsy).
- **Fates on each card:**
    - **Keep:** the research projects it opens.
    - **Give back** (human captives): the standing it earns with their faction.
    - **Ransom** (human captives): the funding, and the smaller standing.
    - **Sell or trade:** a list of buyers and their offers (funding, standing, gear or research). For a horror, the card warns of the costs: the buyer learns part of the truth, spread rises, and unfinished research on it goes with it. A living Window has no "give back".
- **The default is Keep,** and the choice can be made later from the city layer, since offers may change while the captive is held. The debrief only asks for the choices the player wants to make now.
- **Restrained civilians** are not on this screen: a line says "2 civilians released to medics", and an unturned Window among them is never singled out.

## 8. Tooltips

**Built for map cells.** Hover or move the keyboard cursor to inspect visible people, current conditions, property and utilities. The action menu uses the same fixture preview. Green brackets mark a passage opening and red brackets mark one closing. A cyan boundary shows visible spill tiles a drain can clear or the visible reach of an evacuation announcement. Red marks show tiles affected by a hydrant or vent. Hidden connections do not propagate a forecast. The last observed terrain stays on screen in fog, without a live tooltip.

Doors, curtains, sliding shelves, hatches, bridges and draining spills animate when the squad witnesses the change. Picking and pathfinding use the new grid immediately.

Further tooltip detail proposed for the full interface includes the following.

- **Units:** side, HP and armour, AP and carryover, statuses with turns left, facing, loadout, watch.
- **Down units:** unconscious or bleeding out, turns left, "Stabilise" or "Restrain" if a squad unit can.
- **Civilians:** state (calm, afraid, evacuating, witness, press), faction if any. Never anything that tells a Window apart.
- **Map parts:** kind, material, HP, owner and value, embedded system, what it does when broken, cover it gives (full or half), whether it blocks sight or movement. Gas tanks in fire show their cook-off fuse ("Explodes next round").
- **Surfaces and clouds:** water, electrified water, fire, steam, and later oil, burning oil and foam (ADR 0010 amendment), with what each does to a unit and to movement.
- **HUD items:** scrutiny band and thresholds, press clock, turn order entries.

## 9. Undo

- **Backspace undoes the active unit's last move,** as long as nothing new was learned. A mission is a seed plus a command log, so undo is the replay without the last command.
- A move can be undone only if it revealed no new cell, unit or civilian, drew no roll (a watch shot it triggered rolls), and the turn has not passed. Attacks, throws, breaks, evacuations, stabilise and restrain cannot be undone.
- Undone commands stay in the playtest record, marked undone, so a bug report still replays what the player did.
- With undo for moves, moves need no confirm click. The confirms that remain are the rule-driven ones: area harm to civilians and attacks on civilians (section 1).

## 10. Overview and settings

- **Overview** (M): the camera zooms to fit the whole map, top-down, with the viewed level drawn and squad, known enemies, civilians, exits and placed charges marked. Click a spot to move there and close it. A corner minimap waits for bigger maps.
- **Settings.** Key rebinding is built. Enemy turn speed, edge scrolling and camera speeds remain proposals.

## Campaign and objective feedback

The city brief names the objective. The dossier gives the building, neighbourhood, floors, exact section, invitation, deadline and any visiting faction. Mail links to the same property. In battle, use city floor numbers in the turn strip and put the objective, progress and section name above scrutiny. Gold arrows mark targets and exits. Show the remaining evidence floors, terminal or return floor, and the current floor of a rescue target. Match the lift labels, such as F67 above street level and B26 below it. The results identify the operation. The game resumes the selected campaign automatically. A write failure leaves a visible warning until a save succeeds.

## Key map

**Keyboard navigation is built.** Enter starts the tile cursor on the active agent. Arrows take orthogonal steps aligned to the camera, so every tile is reachable even at a diagonal camera angle. Floor keys move the cursor vertically. Enter opens the tile actions, arrows select and Enter confirms. Esc returns to the cursor, then to camera control. Hold Alt on a destination for sight. The binding editor uses up and down to select a row, left and right to change pages and Enter to start capture.

**Shortcut keycaps are built.** City controls, Playtests, mission panels and filing choices use the same [keycap component](../../crates/game/src/keycap.rs). Each shortcut takes its current key from the [binding registry](../../crates/game/src/controls.rs). The caption stays separate, so rebinding updates the key and a literal bracket remains a single key. Click-only actions have no keycap.

The ivory Fira Sans Bold label sits on a dark petrol key with a raised lower edge. Wider names such as Backspace expand the key. Arrows and mouse buttons use drawn symbols. A plus sign means hold the key while clicking or scrolling. “Then” means press the keys in sequence. The compact style saves space in help and smaller windows. Hover lights the rim in mint, pressing fills the key, and disabled shortcuts stay dim. The parent button owns the click. Keycaps only display input and add nothing to saves or recordings.

The [mission controls decision](../decisions/0034-section-operations.md) covers the interaction and restart behaviour.

| Action | Default |
| --- | --- |
| Move or use the primary action | Left click |
| Inspect property, compare actions, break a rail or drop | Right click |
| Operate a fixture / use stairs or a lift | F / X |
| Shove / direct map shot, including at a rail | R + click / Shift + click |
| Preview sight | Hold Alt |
| Quick, Standard, Aimed / Guard | 1, 2, 3 / G |
| Turn / delay / end turn | Q and E / T / Space |
| Cycle visible enemies / focus agent / objective | Tab / Y / O |
| Start tile cursor / open actions / confirm | Enter |
| Move cursor or select action | Arrows |
| Pan / rotate / zoom | WASD or arrows / Z and C / wheel or minus and equals |
| Select floor / automatic cutaway | Ctrl-wheel, PageUp and PageDown or comma and period / Home |
| Controls / log / log pages | H / L / left and right brackets |
| Mute / steady lighting | V / N |
| Close a panel or open the mission menu | Esc |
| Change keys / restart from the menu | B / R followed by Enter |

The city map uses 1 to 4 for immediate dispatch, I for the selected incident, L for landmarks, M for correspondence and B for headquarters. Left and right page through the active panel. Esc returns to the map. Space waits on the map and Enter debriefs a finished mission. Opening a file allows dispatch only when the active case belongs to that property.

Proposed for the rest:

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

- **Withdrawal:** no rule yet (ADR 0028 lists it). When it exists: a button, the exit cells outlined, and a warning listing who would be left (down units, gear).
- **Backpack items** (ADR 0024): each gets its own verb and preview when built.
- **Knacks** (ADR 0029): each knack is a new verb with its own button, key and preview, shown only on soldiers who have it.
- **Squad sight and spotting** (ADR 0029, Spotter): a target seen only by another unit would need its own marker.
- **Enemy watch AI:** the danger markers in section 1 wait for it.

## Open questions

- Should the political preview show exact standing changes ("-2 Caisson"), or only owner and value, keeping the exact price for the results screen?
- Should undo exist on every difficulty?
- Should the captive choice be forced at the debrief, or always deferrable to the city layer as proposed?
- Is a second click enough for area harm to civilians, or should it be a held key so it can't be done by a double click?
