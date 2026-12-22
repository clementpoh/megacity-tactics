# 0034. Section operations, faction deployments and campaign saves

- Date: 2026-12-19
- Status: Implemented for playtesting. Assignments, sizes, scores and thresholds are provisional.

## Why

A megacity headquarters may occupy hundreds of floors. The player needs a recognisable destination and a short tactical problem there. An unanswered case should also give other institutions time to act. The consequences must survive closing the game.

## Scale

Build on [the city registry](0033-city-sites-and-restoration.md). Resolve each incident to a district, neighbourhood, property, functional area, floor range and named section. The property and section key deterministically recover the address. The same spatial section can host different objectives on future visits. The last report stays with the property.

Each of 479 areas contributes a front and service section, giving 958 playable sections across 464 properties. A section spans 24 × 24 cells and [one to five floors](0032-map-generation.md#playable-floors). Service sections use a receiving passage and a rotated interior. The original Pump Street remains the front section of Market hall. Negative floors are below street level. Outdoor sections cover a short stretch of public space. The entry lift, extended walkways, rooms and neighbouring windows beyond the grid are scenery. Only the grid determines play.

Apartments, shop arcades, the Market hall delivery lane, hospitals, factories, administrative offices, control halls and substations use [seeded room kits](0032-map-generation.md). The remaining sections have fixed plans with address-specific variations.

## Access and architecture

Civic halls, gardens, industrial works, residences and arcades share five circulation plans. The entrance fixes the squad position and opening camera. One agent looks back towards the lift. Public and service approaches use opposite sides for the upper return. In multi-level sections, two lobby stairs and a third stair at the far end connect the entry floor to the first balcony. The private box, suspended path, gantry, shared landings and bridge give these routes different footprints. Patrols follow side and rear aisles. A member of staff usually works above the far approach. In the Caisson tunnels the worker occupies a sheltered meter booth with its own fourth stair. The booth prevents an immediate sighting from solving the rescue. The stair shortens the route out. The ward determines utility runs and population.

Each higher gallery has two flights down. Offset the next pair of flights so no landing has stairs in both directions. This keeps X unambiguous and makes both sides of the well usable. Single-storey sections have no stairs or working lift and place staff beside an aisle.

The exception to the lobby plan is the original Pump Street front section. Its single stair serves an office deck. The pump station roof blocks sight and has no access. The separate delivery lane uses a single floor. Preserve the front grid and its original starting actors for replay tests.

Only the grid determines where the squad can travel. The brass edge separates it from adjoining rooms, shafts and building fronts. The near wall and ceiling above the cutaway disappear as the camera rotates. Rails and furnishings on the grid belong to the cell that carries them. Off-grid details have no effect on visibility or movement.

The renderer selects furnishings from the area, the local coordinates and the recorded room template. Each drawn part has one resolved model and orientation. The catalogue provides the wear surface and debris for that model. A cabinet can carry a crest and a different worktop without acquiring another grid cell. A change of dispatch can change the objects on the lift apron. Staff colours follow individual affiliation until a witness or evacuation state takes priority. These visual details add no commands, replay fields, cover or persistent property damage. See [tactical interiors](../design/art-direction.md#tactical-interiors-and-streets).

The area sets [floor spacing](../design/art-direction.md#vertical-scale) for both wings. The renderer uses that rise for terrain, actors, the camera, overlays and mouse picking. A stair winds within its existing cell and has one tread per tenth of a tile of rise. A lift follows a straight vertical path. The tactical distance between adjacent levels remains one grid step.

At the opening the camera frames the squad with all floors enabled. Cut obstructing upper tiles and tall extensions from the camera's view of lower-floor agents. Preserve the footing of visible occupants. Ignore cut tiles during picking, and restore the selected deck and those below on explicit focus. Page Up and Page Down step one floor at a time. Home restores automatic cuts after selecting a floor. These cuts never reveal unexplored terrain or change fog memory.

## Local controls

An active standing squad member spends 1 AP to operate a control on the same floor, underfoot or in one of the eight neighbouring cells. A diagonal through a closed corner is out of reach. [Interactive terrain](0036-interactive-terrain-forced-movement-and-falling.md) extends this rule to the new fixtures. Earlier recordings keep orthogonal reach. A shutter opens once, directly or from the reception console. The grid wall becomes floor without a damage charge. Sight and movement use that change immediately. The lobby lift connects only the first two floors. It moves an agent to the other pad, checks both landings and applies destination hazards. Ordinary walking routes still use stairs. A vent places steam on up to three eligible cells in the lobby row in front of it. Steam blocks sight for two environment ticks. A destroyed fixture loses its function. Refused interactions consume no AP. Pump Street front retains its original grid.

## Faction activity

A wait or debrief advances the clock. After expired cases close, outside factions bid for remaining cases in district order, before a new case opens. Each faction has one team. The host cannot bid. The winner sends two people and becomes available again two days after dispatch.

Add 8 for an objective matching the faction's remit, 4 for its home district and the current relationship with the host. Add 7 for Panorama or Pax when district heat reaches the press threshold. [ADR 0042](0042-tiered-policing.md) adds the premises bonus to the Pax bid. Break ties by the greatest remainder of day plus faction number modulo ten. Relationships are symmetric and clamped to −4 through +4. A visit by the Reserve, Panorama or Skyward costs one point with the host. Other visits add one. This is separate from the Bureau's standing.

If the Bureau deploys, visiting personnel appear in the section. They can leave and witness events. Amarant medics and Caisson stewards start one resident moving towards safety. Panorama brings a reporter who follows the civilian press rules. Under [ADR 0049](0049-independent-field-teams.md), visiting Pax officers take independent turns and can work alongside Amarant site security. The remaining teams send civilian staff. If the case expires, the host takes charge and the normal missed-case penalty applies. The property file records who attended.

During each civilian phase, ordinary panic, evacuation and press movement take priority. Each remaining visitor can take up to two dry steps toward the team’s goal. Teams stop work when no eligible member remains. Orders and movement use the same battle log as the squad. Status changes appear in the HUD and contribute to the simulation hash.

| Visitor | Local goal and response |
| --- | --- |
| Senate | Follow the lead agent or inspect rubble. An evacuation order while assigned redirects the inspectors to help. |
| Reserve | Follow the lead agent until damage gives the auditors a claim to inspect. |
| Wellspring | Reach the console to open the shutter. Inspect a utility instead if the route is already open or the console is gone. |
| Watershed | Inspect nearby standing water. |
| Pax | Prioritise the listed occupant. Start helping on arrival for paid evacuations with a listed occupant. Otherwise watch an exit until the squad orders an evacuation. |
| Panorama | The reporter follows the press rules. The other correspondent seeks a witness. |
| Skyward, Amarant, Caisson | Guide one additional civilian on the same level. Prefer residents, the injured or faction staff respectively. Amarant can guide injured bystanders already fleeing. |

Visitors never select the designated rescue worker for an escort. Guiding someone gives them an evacuation order. Only reaching safety counts toward evacuation. Filing a field report records team progress and leaves the existing debrief rules in place.

## Contracts

The opening incident draw also selects a contract. Keep it through launch, restart and debrief. Select the nearest free dry cell to the room or landing named by the plan, within the intended level and reachable from the squad entry. Exclude exits and occupied cells. Place evidence at the lowest and highest playable floors. On a single floor, use two distinct cells. Put service terminals at the top, public terminals at the entry level and seals at the entry level. The objective is part of the battle, and progress contributes to its replay hash.

| Contract | Completion |
| --- | --- |
| Combat | Clear the section of enemies |
| Rescue | Staff member C20 leaves via an exit |
| Investigation | A squad member steps on each of two evidence cells. Either order and different agents are allowed. |
| Containment | A squad member occupies the seal at two consecutive round ends. An empty round resets progress until both rounds have been scored. |
| Infiltration | The first agent to reach the terminal returns to the west exit. Losing that agent fails the mission. |
| Evacuation | Three bystanders leave. Self-evacuation counts. Press do not. |

The squad can win a non-combat mission with enemies present. Clearing the section alone leaves its other objectives outstanding. On new campaign dispatches, reaching a goal keeps the section live. The last standing departure, loss of all standing agents, field recovery or abandonment closes it. Winning requires the objective and at least one agent extracted or control of the field. The infiltration courier must reach the west exit. Leaving by another exit before delivery fails the task. Older attempts retain automatic endings.

The Morning Shift search in either mode also requires a sighting in the gallery or inspection of the cleared pool. Early civilian departures count toward the three. Contact persists even if sight breaks. The separate Orchard Row study retains its original evacuation ending. Debrief uses the existing report, funding, standing and district heat rules.

## Persistence

The [title menu](0039-founding-squad-and-recovery.md#title-screen) selects one campaign file before autosave starts. Use `--campaign <path>` to bypass the menu. Existing `saves/campaign.json` journals remain selectable. Rendering examples and headless tests opt in explicitly. Autosave writes a temporary sibling, syncs it and renames it into place after successful strategic decisions and tactical command batches. The last complete file remains available if writing fails. A warning appears while saving fails.

Version 4 of the campaign journal records disclosure choices (ADR 0035) and started from the prototype campaign's fixed seed. Reapply waits, funded work orders and completed attempts through the simulation. Recompute reports from the recorded tactical commands. An active attempt includes its district, section key, objective, visiting faction, commands, resolved layout, starting hash and final state hash. Version 1 journals require the earlier build. Save the last observed appearance of each explored cell separately. Version 3 journals use suppression for prior filings. Compatible version 2 journals are checked with their original state encoding and upgraded on save. Reconstruct their terrain from the command log, restricted to previously explored cells. Restart replaces only the current attempt. Loading checks assignment and battle hashes before enabling saves. Invalid or unsupported files stop loading.

**Amended 2026-12-22.** Each new campaign draws its own seed when its file is created, and version 19 of the journal stores it. The game crate draws it. The simulation only receives it. The connected opening keeps its authored mission and founders. Its seed varies the calls and applicants that follow. Earlier versions keep the fixed seed, and a version 19 journal without a seed is refused. Restarting a mission keeps the mission seed.

Tactical JSONL recordings are independent. Version 5 includes facing, status durations and delay history in the starting state hash. Version 4 adds the campaign seed, versioned layout, fixture bindings and interaction commands. Version 3 adds the objective and visiting team to the location recorded by version 2. Version 1 uses Pump Street. Older recordings require matching simulation rules and starting hashes. Serialization stays in the game crate.

## Tradeoffs

Loading cost increases with campaign history. Use one writer per slot and the same game build. Changes to campaign generation will need a migration or a new format version. The save retains mission history while a new incident starts with a fresh grid. The three [city proposals](../design/city-proposals.md) are outside this implementation.

## Mission controls

Right-click a visible cell for a menu of contextual actions. Enter starts a keyboard cursor at the active agent. The camera follows it across tiles and levels without changing squad sight. Enter opens the same actions, arrows select and Enter confirms. The arrows resume camera movement after leaving the cursor. Opening a remembered tile can offer a known route without disclosing its current contents. Property details appear alongside the choices. A plain click walks over a floor control, walks through an ordinary door or operates a blocking fixture where possible. Damaging a fixture requires a deliberate action. A rail is selected near its edge so the centre of the cell remains available. An adjacent opening is picked on the agent’s floor before considering the floor below.

Use the [shared bindings](../design/interface/controls.md) to keep frequent actions within reach of the camera keys. The mission menu requires confirmation before restarting because a stray key press could otherwise discard progress. It owns input until the closing frame finishes, including when results are visible. The city cannot debrief an attempt in response to a restart confirmation.

Keyboard overrides live in `saves/controls.json`. Conflict checks apply within each of the battle, city and mission menu contexts. Escape, Enter, pointer buttons and wheel directions stay fixed. Command logs contain the same simulation orders regardless of the binding or menu path. Opening a menu and previewing actions never issue an order.
