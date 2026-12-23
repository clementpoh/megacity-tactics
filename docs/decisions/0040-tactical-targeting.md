# 0040. Tactical targeting and automatic cover

- Status: accepted through phase 4A, phases 4B and 4C proposed
- Date: 2026-12-19

## Decision

Make the current sight and cover rules legible before tuning them. Keep the integer sight trace in ADR 0007, facing in ADR 0019 and the directional cover and roll in ADR 0023. The squad can identify a target that the selected agent cannot engage. Show the reason and mark a blocker only when the squad can see it. A trace in the opposite direction must report the obstruction nearest that viewer.

The simulation supplies the shot modifiers, damage, AP, source of cover and the extra scrutiny from the noise alone. A forecast spends no AP, consumes no random draw and issues no commands to the live battle. For a destination, try the actual click sequence on a copy, then use the arrival facing and remaining quarter points. Restrict the forecast to current squad knowledge. A preview never expands fog memory.

Cover applies immediately and depends on the incoming direction. An idle off-turn agent crouches automatically beside any part that gives cover: a wall, glass, a prop or rubble (props and rubble added 2026-12-23). This is a visual cue. The agent keeps the same cell, facing and AP and gains no extra modifier. A broken wall leaves rubble, which still gives half cover, so the agent stays down. Aiming on hover also changes only the pose.

## Target selection and confirmation

Use a shared target panel for pointer and keyboard play. Clicking an enemy selects it. Tab cycles only enemies in current squad sight, and Y returns focus to the active agent. Display all three modes together with their target-specific chance and AP cost, including earned adjustments. Keep unavailable choices visible and explain the refusal. Include adjacent actions when relevant. Hover previews, while shortcuts and clicks select.

Opening a target carries the preferred mode forward as a suggestion. Clicking that mode once still selects it. A repeat click, the confirmation button or Enter commits the selected action. Esc and right-click cancel. Invalidate a stale panel if the mission or command revision changes. This protects against accidental orders and keeps preview, selection and cancellation out of replay. Direct clicks on terrain retain their existing behaviour.

## Phase two

Keep the centre sight test as the gate for targeting. Once sight is clear, measure how much of the target an adjacent part protects. Use integer rays to the centre and four points one third of a cell away on each axis. A single intersection gives half cover. Two or more give the material's full allowance. A corner touch alone counts for zero. A wall running beside an open lane used to catch misses even when it protected none of those points. This change lets the player see when the angle has opened up. See [ADR 0023](0023-ranged-combat-cover-and-watch.md) for ties and impacts.

Shift-hover a wall or prop to forecast a direct shot. Apply the same damage chain to a copy of observed terrain so a hidden tank cannot disclose itself through a second blast. Show changes to property, utilities, surfaces and people in the area. Separate the gunfire charge from extra scrutiny if the part breaks. For an exposed target, list distinct first contacts visible along the eight possible paths. A forecast ends when the path leaves current sight.

Old recorded `shoot` commands keep the three-neighbour rule and single draw. Standard unit shots use `shoot_exposure`, Quick and Aimed use `quick_shot` and `aimed_shot`, and new map shots use `terrain_shot` or `shoot_rail`. The [interactive terrain decision](0036-interactive-terrain-forced-movement-and-falling.md) requires one Standard accuracy roll. Recorded `shoot_part` commands remain automatic hits. A resumed journal can mix all of these.

## Phase three (2026-12-20)

A unit shot trades AP for accuracy. The carbine starts at 2 AP and 75%. Quick subtracts 0.5 AP and 20 percentage points. Aimed adds 1 AP and 15 points. Apply personal aim and the ordinary modifiers before clamping the final chance to 5–95%. The three modes deal the same damage.

| Key | Mode | Carbine AP | Base chance |
| --- | --- | --- | --- |
| 1 | Quick | 1.5 | 55% |
| 2 | Standard | 2 | 75% |
| 3 | Aimed | 3 | 90% |

Each activation starts in Standard. Selection is free and updates both the target and destination previews. Record only the chosen shot command. Aimed reduces risk by reducing misses. For an unmodified shot in the open, the chance of a miss falls from 100 − 75 = 25% to 100 − 90 = 10%. Each miss still follows ADR 0023, including damage to the protecting part. Direct map shots always use the standard cost.

**Guard** (G) issues the Watch command in ADR 0023. It prepays one standard shot and ends the activation. The reaction uses the post-step position and consumes its own hit draw and, on an uncovered miss, a direction draw. Guarding itself consumes neither. A gold eye and a dashed boundary show who is guarding and which known cells they cover.

Dots mark forecasts, short blue dashes mark squad sight alone and a solid tracer marks a shot in flight. Corner marks leave the contents of cells at risk visible. Keep the tactical camera during reactions so the player can see the mover, other agents and possible impacts together. Close camera cuts and additional material effects remain optional playtest ideas.

## Phase 4A (2026-12-20)

[ADR 0037](0037-campaign-soldiers.md) adds individual Quick, Aimed and Guard proficiency. Use the same earned bonus in the target preview, the Alt forecast and the roll. Guard shows its own modifier beside the reaction penalty. The proposed next steps are knacks earned by repeated deeds (4B) and research into creature anatomy (4C).

## Phase 4B (2026-12-20)

[Earned knacks](0037-campaign-soldiers.md) modify existing actions automatically. With Quickdraw the first Quick of each activation shows and costs 1.5 − 0.5 = 1 AP with a carbine. Sentinel allows Guard to react on a second qualifying step for the same payment. Medic and Usher change the rescue and evacuation previews.

## Phases 4B.1 and 4C.1

[Spotter](0037-campaign-soldiers.md) marks new contacts for teammates. Use the same bonus in previews and rolls. Display the last observed cell in fog and keep the standard visibility requirements for commands.

The [Stoker field study](../design/enemies.md#stoker-field-study) tests whether discovery changes the player's choices using the existing sight and Aimed commands. Two standing agents viewing the Stoker simultaneously expose its heat organ. A direct Aimed hit then disables healing and steam. Ordinary hits deal normal damage and leave organ function intact. A single-cell body isolates this test from multi-tile movement and collision. The dry-floor pulse stands in for the future heat system. Recording v10 identifies the study separately and replay reproduces its initial squad, organ state and transitions. Restart clears discovery. The study never writes campaign progress.

## Phase 4C.2 — campaign encounters

Through journal v12, Combat and Investigation assignments at spread 10 or above replace the first standard enemy with the one-cell Stoker. Keep its spawn, initiative and patrol. Mark the case in the city before dispatch. The tactical panel shows organ status only while the squad can see the creature.

Combat yields tissue from the remains. Investigation yields shed tissue at the evidence sites, preserving a route to [research](0016-research-structure.md) without clearing the section. Completed research exposes the organ for every future squad. Sight, command costs and the effect of an Aimed hit stay unchanged.

Journal v10 records Stoker encounters and lab orders. Reconstruct the squad’s knowledge from earlier decisions. Tactical recording v11 stores whether the organ was known for each campaign Stoker. Older attempts retain their patrols. The standalone study still starts with unknown anatomy.

## Phase 4C.3 — specialist knacks

[Deadeye and Anatomist](0037-campaign-soldiers.md) change the existing Aimed and Standard actions. Show the Deadeye adjustment alongside the original cover penalty. Use the same cover part for a miss. Show Anatomist when Standard can disable a working organ. Preserve the discovery requirement and the standalone study's original squad.

## Phase 4C.4 — multi-tile encounters

[ADR 0041](0041-multi-tile-creatures.md) expands new campaign Stokers to 2×2. The original study keeps its single cell. The large study adds a one-cell opening with room to break through. Select any visible cell of a creature or cycle to it once. A miss excludes the entire intended body. A different creature appears at most once in the risk count.

## Playtest sequence

1. Check whether players can explain a blocked shot, the chance on a legal one and the risk to nearby property. Compare the Alt forecast to the first hover after moving. Include corners, smoke from steam vents, stairs and upper floors.
2. Compare an open lane with a protected corner. Check that a direct shot and a miss into the same wall forecast the same property loss. Test stray warnings and hidden chains.
3. Compare the three modes from the same cell. Check the cost after moving, the risk of a miss near a utility, and the order of multiple Guard reactions to one step.
4. Compare the same agent before and after debrief. Check each mode independently and compare open and covered targets. Check the first Quick after Delay and count remaining Sentinel reactions.
5. In the Stoker study compare a normal hit, a disabled organ and temporary cooling by water. Check whether players understand the two-observer requirement and the colour change.
6. Compare the icons on the Knacks page with the preview before and after earning each specialist ability. Check an open cell, both cover grades and each organ state.
7. Compare both studies. Check the visible corner of a partly hidden creature, the floor outline and the path through the broken partition.
