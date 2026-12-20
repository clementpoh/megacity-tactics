# 0040. Tactical targeting and automatic cover

- Status: accepted through phase 4A, phases 4B and 4C proposed
- Date: 2026-12-19

## Decision

Make the current sight and cover rules legible before tuning them. Keep the integer sight trace in ADR 0007, facing in ADR 0019 and the directional cover and roll in ADR 0023. The squad can identify a target that the selected agent cannot engage. Show the reason and mark a blocker only when the squad can see it. A trace in the opposite direction must report the obstruction nearest that viewer.

The simulation supplies the shot modifiers, damage, AP, source of cover and the extra scrutiny from the noise alone. A forecast spends no AP, consumes no random draw and issues no commands to the live battle. For a destination, try the actual click sequence on a copy, then use the arrival facing and remaining quarter points. Restrict the forecast to current squad knowledge. A preview never expands fog memory.

Cover applies immediately and depends on the incoming direction. An idle off-turn agent beside a wall braces automatically. This is a visual cue. The agent keeps the same cell, facing and AP, gains no extra modifier and releases the pose if the wall breaks. Rubble can still grant half cover. Aiming on hover also changes only the pose.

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

## Playtest sequence

1. Check whether players can explain a blocked shot, the chance on a legal one and the risk to nearby property. Compare the Alt forecast to the first hover after moving. Include corners, smoke from steam vents, stairs and upper floors.
2. Compare an open lane with a protected corner. Check that a direct shot and a miss into the same wall forecast the same property loss. Test stray warnings and hidden chains.
3. Compare the three modes from the same cell. Check the cost after moving, the risk of a miss near a utility, and the order of multiple Guard reactions to one step.
4. Compare the same agent before and after debrief. Check each mode independently and compare open and covered targets. Later, test earned knacks and research revealing components of large creatures.

Phases 4B and 4C remain proposals. Values are starting points for comparison.
