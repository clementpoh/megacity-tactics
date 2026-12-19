# 0034. Section operations, faction deployments and campaign saves

- Date: 2026-12-19
- Status: Implemented for playtesting. Assignments, sizes, scores and thresholds are provisional.

## Why

A megacity headquarters may occupy hundreds of floors. The player needs a recognisable destination and a short tactical problem there. An unanswered case should also give other institutions time to act. The consequences must survive closing the game.

## Scale

Build on [the city registry](0033-city-sites-and-restoration.md). Resolve each incident to a district, neighbourhood, property, functional area, floor pair and named section. The property and section key deterministically recover the address. The same spatial section can host different objectives on future visits. The last report stays with the property.

Each of 479 areas contributes a front and service section, giving 958 playable sections across 464 properties. A section spans 24 × 24 cells and two adjacent floors. Service sections use a receiving passage and a rotated interior. The original Pump Street remains the front section of Market hall. Negative floors are below street level. Outdoor sections cover a short stretch of public space. The entry lift, extended walkways, rooms and neighbouring windows beyond the grid are scenery. Only the grid determines play.

These are fixed plans with address-specific variations. The room assembly and layout archive in [ADR 0032](0032-map-generation.md) remain proposals.

## Access and architecture

Civic halls, gardens, industrial works, residences and arcades share five sets of furnishings and circulation plans. The entrance fixes the squad position and opening camera. One agent looks back towards the lift. Public and service approaches use opposite sides for the upper return. Two lobby stairs and a third stair at the far end connect the levels. The private box, suspended path, gantry, shared landings and bridge give these routes different footprints. Patrols follow side and rear aisles. A member of staff works above the far approach. The ward determines utility runs and population.

The exception is the original Pump Street front section. Its single stair serves an office deck. The pump station roof blocks sight and has no access. The separate delivery lane uses the arcade plan. Preserve the front grid and its original starting actors for replay tests.

Only the grid determines where the squad can travel. The brass edge separates it from adjoining rooms, shafts and building fronts. The near wall and ceiling above the cutaway disappear as the camera rotates. Rails and furnishings on the grid belong to the cell that carries them. Off-grid details have no effect on visibility or movement.

## Faction activity

A wait or debrief advances the clock. After expired cases close, outside factions bid for remaining cases in district order, before a new case opens. Each faction has one team. The host cannot bid. The winner sends two people and becomes available again two days after dispatch.

Add 8 for an objective matching the faction's remit, 4 for its home district and the current relationship with the host. Add 7 for Panorama or Pax when district heat reaches the press threshold. Break ties by the greatest remainder of day plus faction number modulo ten. Relationships are symmetric and clamped to −4 through +4. A visit by the Reserve, Panorama or Skyward costs one point with the host. Other visits add one. This is separate from the Bureau's standing.

If the Bureau deploys, visiting personnel appear in the section. They can leave and witness events. Amarant medics and Caisson stewards start one resident moving towards safety. Panorama brings a reporter who follows the civilian press rules. The other teams send faction staff. If the case expires, the host takes charge and the normal missed-case penalty applies. The property file records who attended.

## Contracts

The opening incident draw also selects a contract. Keep it through launch, restart and debrief. Select the nearest free dry cell to the room or landing named by the plan, within the intended level and reachable from the squad entry. Exclude exits and occupied cells. Put one evidence site on each floor. Service terminals are upstairs and public terminals are downstairs. Seals stay on the lower floor. The objective is part of the battle, and progress contributes to its replay hash.

| Contract | Completion |
| --- | --- |
| Combat | Clear the section of enemies |
| Rescue | Staff member C20 leaves via an exit |
| Investigation | A squad member steps on each of two evidence cells. Either order and different agents are allowed. |
| Containment | A squad member occupies the seal at two consecutive round ends. An empty round resets progress. |
| Infiltration | The first agent to reach the terminal returns to the west exit. Losing that agent fails the mission. |
| Evacuation | Three bystanders leave. Self-evacuation counts. Press do not. |

The squad can win a non-combat mission with enemies present. Clearing the section alone leaves its other objectives outstanding. Squad loss ends the operation. Debrief uses the existing report, funding, standing and district heat rules.

## Persistence

The binary opens a single campaign file, defaulting to `saves/campaign.json`. Use `--campaign <path>` to choose another. Rendering examples and headless tests opt in explicitly. Autosave writes a temporary sibling, syncs it and renames it into place after successful strategic decisions and tactical command batches. The last complete file remains available if writing fails. A warning appears while saving fails.

Version 1 of the campaign journal starts from the prototype campaign's fixed seed. Reapply waits, funded work orders and completed attempts through the simulation. Recompute reports from the recorded tactical commands. An active attempt includes its district, section key, objective, visiting faction, commands and state hash. Restore explored terrain separately. Restart replaces only the current attempt. Loading checks assignment and battle hashes before enabling saves. Invalid or unsupported files stop loading.

Tactical JSONL recordings are independent. Version 3 adds the objective and visiting team to the location recorded by version 2. Version 1 uses Pump Street. Older recordings require matching simulation rules and starting hashes. Serialization stays in the game crate.

## Tradeoffs

Loading cost increases with campaign history. Use one writer per slot and the same game build. Changes to campaign generation will need a migration or a new format version. The save retains mission history while a new incident starts with a fresh grid. The three [city proposals](../design/city-proposals.md) are outside this implementation.
