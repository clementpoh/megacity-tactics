# Tactical UX

[Design guide](../README.md) · [Controls](controls.md) · [Built features](#built-so-far) · [Hover preview](#hover-preview) · [Tactical rules](../tactical.md) · [Interface proposals](proposals.md)

This page covers what the player sees before and after an action. Check the [rules ledger](../implemented.md) for implementation coverage.

## Principles

- **Preview before commit.** Every click should be readable before it is made: where the unit goes, what it costs, what it breaks, and who it frightens. Because every mission is a political act, the preview shows the political cost too: whose property, which city system, which civilians, how much noise.
- **The sim decides, the UI asks.** Every preview comes from the same sim call the command uses (`Battle::check`, `Battle::reach`, `Battle::route`, `ranged::shot_preview`, and later the blast and noise helpers), never from a separate estimate, so a preview can't disagree with the result. ADR 0023 relies on this: the hit chance shown is the number the roll uses.
- **The preview never leaks hidden information.** It shows only what the squad could know. An unturned Window looks and previews exactly like any civilian (ADR 0021), so a preview never says who *would* flee or turn, only who is in range. Enemies out of sight are not counted.
- **What changed, not how much.** No floating damage numbers (Clement, 2026-12-14). Callouts name changes of state; exact numbers live in the combat log.
- **Presentation state stays in the game crate** (ADR 0006): hover, selection, the log's page, the camera and settings never touch `sim`.
- **Contextual actions.** A plain click handles common actions. Right-click reveals the choices for the tile. The help panel (H) lists current battle shortcuts.

## Built so far

- **Exit markers.** When the objective is complete or no longer possible, **O** cycles through exits on ordinary deployments and in the Morning Shift search. A courier who leaves through the wrong exit is safe but cannot finish the task.
- **Individual departure.** Open the active agent’s menu to extract on an exit, recover a clear field or abandon a contested one. The warning previews the actual order on a copy of the battle. It names passengers, lists agent outcomes on closure and flags unfinished work and open Tram requests. Cancel with Esc or right-click. Changing missions invalidates the preview.
- **Group evacuation.** When an agent with Usher can order an adjacent civilian to leave, hovering over that civilian shows the group size and AP cost alongside their condition.
- **Live water.** If a terrain hit would electrify water under a visible part of a Bulwark, the preview includes its value once in the property loss.
- **Agent rescue.** Use an adjacent casualty’s menu to carry them. Bleeding continues. The route preview includes doubled movement costs. Use the carrier’s menu for first aid or an empty adjacent tile for **Set down**.

- **Level controls:** Ctrl-wheel, PageUp and PageDown step the viewed level. Comma moves up and period moves down. The up and down buttons at the left of the turn order do the same with a click, and dim at the top and bottom floors. A map with one level has no buttons. From the automatic view, the first step counts from the active agent's floor. Levels above the selected floor are hidden.
- **Reach overlay:** reachable tiles are filled by AP left: a full green tile for 3 or more, a faint yellow one for 1 to 2 and a hollow red one for 0. Solid frames mark what the agent can attack, break or evacuate.
- **Solid markers** ([`paint.rs`](../../../crates/game/src/battle_view/paint.rs)). Everything drawn over the map is a filled shape with a dark edge, so it reads at any zoom and on pale floors. Only the squad's own pointers show through scenery.
- **Move preview on hover** (`hover.rs`): the route and the AP left, checked step by step against the sim. Steps through oil are marked on the route.
- **Shot preview on hover** (ADRs 0023 and 0040). Show the weapon the click will use, hit chance, damage, AP, what a miss can hit, and the target's health and armour pips. A down target is marked Down. Click an enemy to compare actions. Shift-click still acts directly on a visible wall or prop. Shift-click a down enemy finishes them and says "Kills (deliberate)". Shift-click a civilian says "Civilian: deliberate harm, +2 scrutiny" and asks for a second click.
- **Combat log** from the sim's event list (`sim::events`, `combat_log.rs`): the last 6 lines, L to expand, [ and ] to page.
- **Facing arc** of the active unit (ADR 0019); Q and E turn it for half an AP.
- **Fog of war** (ADR 0013): enemies out of sight are hidden. Seen terrain, bodies and dropped gear are remembered.
- **HUD panels:** turn order, AP, refusal reasons, scrutiny, press clock and witnesses; Delay, End turn, Focus, Help and Log buttons; a legend.
- **Camera** supports pan, zoom and rotation. See [camera focus](#camera-focus) for agents and objectives.
- **Local controls** have cyan studs. Hover for the action and AP cost. Use F alongside the control or X on a stair or lift pad. The view follows the agent between floors. Hover over an entrance object or initial objective position in sight to inspect what was left behind.
- **Paced enemy turns** (350 ms per command, with [faster settings](#camera-follow)) and a confirmed restart in the Esc menu.

### Tactical action icons

The tile menu, targeting panel, footer, controls and battle key bindings share one set of pictograms. Names stay visible alongside the icons. Costs align on the right, and shot choices keep their hit chances and current shortcut. Narrow windows stack footer labels below the icons and shortcuts. The full button accepts a click.

The menu chooses each symbol together with its action. A hidden bridge, hatch or utility line gets a neutral toggle until the squad can see the other end. Evacuating a civilian, handing over a patient and extracting an agent have distinct symbols.

Edit [the SVG sheet](../../../art/ui/tactical.svg) and run `python3 scripts/export_icons.py` to export [the shared white mask](../../../crates/game/assets/ui/tactical.png). The game loads the PNG directly. [The icon tests](../../../crates/game/src/battle_view/icons.rs) check the named cells, transparent margins and battle binding coverage.

### Turn order states

Each unit in the turn order shows its states as [square tags](../art-direction.md#symbols-and-crests), with the turns or reactions left beside them. Point at a unit to read the names and any extra detail, such as the AP needed to stand.

## Hover preview

The preview shows what a click would do, using the current battle state each frame. The panel uses a lower corner away from the cursor. The map shows the route and affected areas.

### Move

- **Built** under [ADR 0040](../../decisions/0040-tactical-targeting.md). Hover to preview the route and remaining AP. Hold Alt over the agent or destination for a blue outline of known sight, an arrival arrow, visible civilians and shot chances. A dashed line marks sight alone. One amber bar at an edge indicates a half-cover part, two indicate full cover. The shot preview accounts for corners and adjacent attackers.
- **Built: Guard warning.** Steps that a visible enemy on Guard covers turn red with a ring at each one, and the panel says "May draw a Guard shot" with the enemy's number. A guard the squad cannot see is never hinted at. The AP left assumes such a shot misses.
- **Steps past the unit's AP** are drawn red, and the cell shows "Not enough AP".

### Shoot a unit

The live panel shows the current modifiers, target HP, damage, AP, the consequences of a miss and the extra scrutiny from gunfire. Green dots mean open, amber dots mean covered. Red dots stop at a visible obstruction. A solid tracer appears only in flight. Dashed blue means the squad has sight but the selected agent cannot take the shot. A legal hover turns the model and raises its arms. Facing in the simulation changes only after a command succeeds.

**Built.** Click a visible enemy or use **Tab** to cycle through enemies in squad sight. Each large enemy appears once, even if only one corner is visible. The cutaway keeps the floor beneath each visible part of the creature. The panel compares **1 Quick**, **2 Standard** and **3 Aimed** side by side, with **4 Sidearm** for an agent who carries one, using the selected agent and target. Each activation starts in Standard. Hover previews a choice without selecting it. Number keys, arrows and clicks select. Enter, the Confirm button or a second click on the chosen option commits it. Esc and right-click cancel. A disabled option explains why it cannot be used. Corner marks flag possible impacts.

The live [hearing preview](#noise-fear-and-scrutiny) counts visible listeners. This example also shows the proposed noise radius in tiles.

```text
Carbine   61%   2 AP
  accuracy 75 | range -10 | half cover -20 | height +10 | aim +6
  Miss hits: Caisson wall, 12 HP (water main)
  Noise: gunfire, 8 tiles, 5 civilians in range | +1 scrutiny this round
```

- Parts come from the sim's shot preview, extended to return the breakdown, not just the total: accuracy, range, cover, the watch penalty, height (ADR 0023) and aim (ADR 0029). A clamped total says so ("clamped to 95").
- **What a miss could hit (built).** Show the part that absorbs a covered miss. In the open, mark the distinct visible first contacts along eight possible paths. Group them by type, including allies and civilians. Hidden contacts stay out of the log and tracer.
- **Cannot shoot** reasons in the panel before the click: "Out of sight: turn first (0.5 AP)", "Out of range (8)", "Steam in the way".
- **Next to an enemy**, melee and shove appear alongside the shot choices when applicable. Selecting the enemy alone never spends AP.

### Break a wall or prop

[ADR 0012](../../decisions/0012-scrutiny.md) settled the political preview. Show owner and value on hover and the exact standing change in the results.

**Built.** Shift-hover a visible wall or prop to preview the Standard hit chance, AP, material, HP before and after, owner, standing with that owner, and utility. When the part would break, outline observed effects and show the known property loss, releases, people in the area and scrutiny. A release that sets off another tank outlines the second area and says "Chain: 2 tanks". Shift-click commits the shot. Plain clicks keep their adjacent interaction.

### Throw or place

**Built.** Right-click a tile and choose the throw or the charge, or select the item on the loadout strip and point at the target. The preview outlines the area, lists who is in it and the damage, parts that break, systems released and chains, and fire cells. Throws need a visible cell in range, land exactly and roll nothing. Walls stop the blast or cloud. Esc or right-click puts the item away.

### Placed charges

**Built.** After an agent places a charge, the cells its blast reaches stay washed in orange behind a dashed edge until it goes off. The mission panel says whose turn sets it off, and whether that is this round or the next. Only cells in sight are marked.

### Civilians in a blast

**Built.** An order that would hit civilians with a blast, or bring a floor down with them on it or under it, asks before it goes ahead. The first click or Enter changes nothing. The panel then reads "2 civilians in danger · choose again to go ahead", and a second click on the same order gives it. Pointing at or selecting something else withdraws the question. With no civilians in danger, one click is enough.

This covers placing a breaching charge, and shooting or striking a part that would explode. Only civilians in sight count, so the question never reveals anyone. A charge goes off a turn later, so the count is of who stands there now. Steam harms nobody and asks nothing. A miss that sets something off is an accident and does not ask either.

### Civilians and down units

**Built.** Hover or select a civilian for an evacuation order. The preview names their state and the exit they would take. A bleeding agent shows a countdown and a stabilisation prompt when reachable. A [Medic](../knacks.md#playable) sees the immediate revival effect. A plain click on an unconscious enemy restrains them; it never finishes them, and it never attacks a civilian. Shift-click does either, with the warning above. Dropped gear on the same or a neighbouring cell shows "Pick up, 1 AP". The default click still does not take it. See [rescue and recovery](../soldiers.md#in-the-campaign).

**Civilian rescue is playable.** Hover or use the tile menu to inspect a visible civilian. The person lies down at zero HP. The upper right panel shows the three most urgent visible patients, with bleeding ahead of stable cases and a count of any others. The deadline includes current fire exposure. Click an adjacent bleeding civilian or choose **Stabilise** in the menu for 2 AP. The combat log records visible changes, including stabilisation, waking and death.

A coral cross and corner marks flag a bleeding patient. Mint marks a stable patient. Fire danger takes priority over the wake countdown. Open the patient’s menu with right-click or the keyboard cursor to pull them back or pick them up. The carrier’s panel shows the civilian ID and double movement cost. Open the carrier’s menu for treatment or to evacuate the patient on an exit. Select an adjacent free tile to put them down. The last-departure preview includes the passenger.

See [civilian harm and transport](../tactical.md#civilian-harm) for costs and deadlines.

### Health on the unit

**Built.** [Pips](../../../crates/game/src/battle_view/pips.rs) float over each unit in sight, one per hit point in rows of ten, green for the squad and coral for enemies. Lost health leaves a dark pip. The pips wait for a shot to land before they change.

- **Down units** swap health for a countdown: red pips for the turns left to stabilise them, grey for the turns until they wake. A restrained unit shows the restraint symbol alone.
- **Statuses** such as burning, prone and marked sit above the pips as the symbols the turn order uses, with the turns left.
- **Armour** has its own row of small open squares above the health pips, one per point. Spent points go dark.
- **Civilians** show pips only when they are hurt, burning or down.
- **Footsteps** that a [listening headset](../helmets.md#on-screen) picks up show as a footprint symbol alone, on the wearer's turn. It is the same for everyone who could have made them.

### Callouts

**Built.** A [stamped word](../../../crates/game/src/battle_view/callouts.rs) appears over the place where something changed state and fades within two seconds. It never carries a number, and nothing out of the squad's sight gets one. The words include:

- **Combat:** Miss, Hit cover, Stray, Blocked, Armour holds, Armour gone, On guard, Prone, Down, Knocked out, Bleeding out, Stabilised, Restrained, Awake, Killed, Slammed, Fell, Dried out.
- **Fire beside a down unit.** The countdown pips the fire is about to take off flash gold.
- **Map:** Breached, Destroyed, Railing gone, Main burst, Tank burst, Conduit cut, Explodes, Chain, On fire, Electrified, Steam.
- **People:** Witness in purple, Panic, Fled, Hurt, Press arrives.

A unit that is hit, falls and dies in one action gets one stamp, for the gravest change. An explosion speaks for the parts it flattens, and a fire is announced where it starts, not as it spreads.

### Refused actions

A click that would be refused shows its reason from `explain` before the click, not after.

## Combat log

**Built.** The [combat log](../../../crates/game/src/combat_log.rs) records numbers and outcomes, including bleeding, stabilisation, revival, waking, death, restraint, fled civilians and deliberate civilian harm. A blast that takes two or more tanks adds "Blast chain". Newly frightened civilians add a fear count. New civilian harm is split into accidental and deliberate. An unseen shot the squad can hear adds "Gunfire to the north" and does not move the camera. [The event cue tests](../../../crates/game/tests/event_cues.rs) check that every sim event the squad can see adds exactly one line, that no line appears without an event (apart from the civilian, trial and hearing lines the game still reads from the state), and that the log never names an enemy moving, guarding, fighting or falling out of sight.

## Camera focus

Press **Y** to focus the active agent or **O** to cycle objective markers. Both select the corresponding floor. A resumed squad turn centres on the current agent. Unseen upper floors cannot intercept clicks.

### Camera follow

**Built.** The [camera glides](../../../crates/game/src/battle_view/follow.rs) to each agent as their turn starts, and to each enemy action the squad can see when it is not already near the middle of the view. A watch shot pauses on the shooter, then the target. Something the squad cannot see never moves the camera. The player can pan away at any time. A mission keeps its own opening shot.

Hold **Space** during an enemy turn to skip through it. The mission menu (**Esc**) sets enemy turns to normal, fast or instant, turns the following on or off, and sets edge scrolling and the pan and ease speeds. Those choices are kept in `saves/settings.json`. A shot the squad can see is always played in full, at any speed.

### Overview

**Built.** Press **M** to see the whole map from above, one floor at a time. Agents are discs, enemies in sight are diamonds, civilians in sight are small dots, objectives are hollow rings, charges are crosses, and known exits are gold squares. The floor keys change floor. Click a spot to go there, or press **M**, **Esc** or right-click to return to the same view. Enemy turns wait while it is open.

## Guard (Watch in ADR 0023)

- **Built.** Hover Guard to check the AP cost and area. The amber dashed line follows the visible boundary within the agent's front arc and range. Turn with Q or E first.
- Click Guard or press G to pay for one standard shot and end the activation. A gold eye and boundary show the watch until it runs out, the agent becomes incapacitated or their next turn starts. [Sentinel](../knacks.md#playable) permits a second reaction.
- Enemy movement pauses at the step that triggers a reaction. The log shows the reacting agent, target, chance and result.
- Some patrols are drilled to hold a lane on Guard. A red dashed area shows the ones in sight, and [routes warn about them](#move).

## Kneeling

- **Built.** Press K or click Kneel to go down on one knee, and the same key or button to stand. Hover the button for the costs and effects.
- The pose has one knee on the floor. The automatic crouch beside cover stays a shallow hunch and has no effect on shots.
- A kneeling agent has a Kneeling state tag. The shot breakdown lists "Kneeling +10" for the shooter. Nothing forecasts an enemy's shot yet, so the −15 against a kneeling agent appears only in the button's hint.
- Route costs include standing up.

## Noise, fear and scrutiny

Gunfire can frighten civilians and draw enemies toward the noise. Every 2 civilians who flee off the map add 1 scrutiny ([ADR 0028](../../decisions/0028-rules-consistency-fixes.md)). The scrutiny panel shows how many fled and what that added, how far off the next band is, and how many civilians are hurt, harmed on purpose or dead.

**Civilian colours.** Orange marks someone running in fear who has not seen a horror. Green is someone the squad sent out, and purple is a witness. Fear spreading through a crowd shows as orange moving outward.

- **Hearing preview.** Amber dashes mark the possible reach of gunfire, crashes and explosions in the preview. Each floor of separation costs four tiles of hearing distance. Count visible civilians and enemies once across overlapping areas. An unturned Window looks like any other civilian. The preview never predicts who will flee.
- **Scrutiny change on hover.** The panel shows what the act would add: "+1 gunfire (first shot this round)", or "+0 (already fired this round)", "+2 system burst", "+2 deliberate harm". Civilians who would flee and leave are not counted ahead, since that depends on the civilian phase.

## Mission results

**Built.** The report shows collateral, witnesses, injuries, scrutiny, standing, recovery and losses. Civilian harm is split into accidental and deliberate. Restrained civilians are counted as released to medics, without naming anyone. It lists Aim, Reflex and Toughness gains, mode proficiency and [knack progress](../soldiers.md#knacks-phase-4b). A mint **One away** label flags a new chance to earn an individual or shared Knack on the next deployment. Open the [HQ shortlist](../knacks.md) with **B → 3** to see the deed and reward. Gear lost or recovered is listed without provenance. Captives are settled at [headquarters](../campaign.md#captives). The [filing choices](../campaign.md#filing-and-payment) forecast the consequences before commitment. See [proposed debrief additions](proposals.md#mission-results).

## Tooltips

**Built for map cells.** Hover or move the keyboard cursor to inspect visible people, current conditions, property and utilities. A unit shows AP, facing, and a squad loadout. A down unit offers Stabilise or Restrain when a squad unit can reach them. A map part shows cover, whether it blocks sight or movement, and what breaking it does. A gas tank or oil barrel cooking in fire says "Explodes next round" once the next cook would destroy it. Civilian state and faction are shown, and an unturned Window looks like any other civilian. Surfaces and clouds name what they do to a unit and to movement. Hovering scrutiny or the press clock shows the band thresholds and the arrival rule. A turn-order entry already spells that unit's states while the pointer is over it. The action menu uses the same fixture preview. Green brackets mark a passage opening and red brackets mark one closing. A cyan boundary shows visible spill tiles a drain can clear or the visible reach of an evacuation announcement. Red marks show tiles affected by a hydrant or vent. Hidden connections do not propagate a forecast. The last observed terrain stays on screen in fog, without a live tooltip.

Doors, curtains, sliding shelves, hatches, bridges and draining spills animate when the squad witnesses the change. Picking and pathfinding use the new grid immediately.

## Campaign and objective feedback

The city brief names the objective. The dossier gives the building, neighbourhood, floors, exact section, invitation, deadline and any visiting faction. When the place has been painted, its picture lies beside the dossier. Mail links to the same property. In battle, use city floor numbers in the turn strip and put the objective, progress and section name above scrutiny. Gold arrows mark targets and exits. Show the remaining evidence floors, terminal or return floor, and the current floor of a rescue target. Match the lift labels, such as F67 above street level and B26 below it. The results identify the operation. The game resumes the selected campaign automatically. A write failure leaves a visible warning until a save succeeds.

## Earned abilities

The first two sets of [playable knacks](../knacks.md#playable) modify existing actions automatically. Six of the [streetcraft knacks](../knacks.md#streetcraft) add their own order to the context menu, and Judo adds one for each direction. Load Bearer marks supports on the map during the agent’s turn: orange if a floor falls without it, blue if others share the load. Match the icon on the headquarters page to the action preview. Spotter marks new contacts for teammates and leaves a last observed position in fog. The mark alone cannot grant sight. Movement, rescue, city and pair orders use the same menu and icons. For Traffic Warden, pick the exit by its coordinates. [Uncanny impressions](../knacks.md#unsettling-veterans) appear on the map during the agent’s turn and never provide targeting sight.
