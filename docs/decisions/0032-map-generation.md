# 0032. Generating a section of Calyx

- Status: Proposed generator. Section scale agreed for the prototype.
- Date: 2026-12-19

## Context

Calyx is a vertical megacity. A single hospital may occupy dozens of floors. Placing a whole hospital in a tactical parcel makes both the building and the surrounding city feel small. The player should recognise the address on a return visit and understand where the rest of the building goes.

## Decision

Give the campaign a stable hierarchy of district, neighbourhood, property, floor range and section. A dispatch selects a small playable section at that address. Keep two local levels on a 24 × 24 grid for the first implementation. Level zero may mean floor 47, a public terrace or a basement. A larger building gets more sections. Increasing its strategic size should never force longer walks on the tactical grid.

For example, a Reservoir ward incident might lead to North Intake, the Conservancy, floors 47–48, east filtration gallery. The squad arrives from a service lift. A pump room, inspection aisle and gallery stair fit in view. Two doors continue to other wings. An outdoor incident might instead cover one end of a pedestrian bridge or the corner of a market street.

## Assembly proposal

Keep three tiers of authored pieces. The hierarchy above chooses the site before assembly begins.

| Piece | Owns | Example |
| --- | --- | --- |
| Section plan | Local floor footprint, shafts, entry, exits, continuing corridors, system runs and room slots | East filtration gallery |
| Room or span | One compatible slot with typed connections, tenant and function | Meter room, waiting bay, bridge span |
| Fixture | Local furnishing or service point on an authored socket | Counter, inspection console, planter |

A slot cannot swallow an entire building. Join matching doorways, stairs and service connections. Permit rotation or reflection only when the author marks it safe and it preserves connections and frontage. The presentation can extend the view past the boundary with another bank of windows, a lift lobby or a receding walkway. Off-grid scenery has no movement, sight, damage or ownership cells. Exits remain explicit grid cells.

### Address and incident

Derive the structural selection from a stable site key and campaign seed. Reserve an independent stream for incident variation. An incident can change objectives, personnel, furniture and temporary obstructions without moving the stair or changing the neighbourhood. Neither stream consumes tactical rolls. An operation spanning several sections would need explicit transitions and separate rules for time, evacuation and reporting. Defer that work.

Start from a compatible objective socket, then place entry, civilian routes and faction personnel. A generic farthest-room rule gives poor rescues and repetitive investigations. Validate each contract on its own terms.

| Contract | Required provision |
| --- | --- |
| Rescue | A specific person with a working route out |
| Investigation | Accessible evidence positions |
| Containment | A defensible location and a feasible hold interval |
| Infiltration | An approach to a restricted point and a way back |
| Evacuation | Enough eligible civilians and reachable exits |
| Combat | Reachable opponents and approaches |

### Politics and utilities

Bind host, tenant, public and utility roles separately. The host may differ from the district's dominant faction. A municipal conduit belongs to its operator even when it crosses a privately owned wall. Keep shared ownership where the design calls for it, particularly public spaces. A small private office can have just one landlord. Requiring two non-utility owners in every room would manufacture disputes.

Carry local water, power and gas runs through the plan and into rooms. The generator does not simulate a city network. Continuing pipes and facade details beyond the crop are visual. Persistent damage, connected services and horror progression require separate decisions.

### Validation and fallback

Use the battle's own pathfinding, standability and sight rules. Check unique valid spawns, connected ports and level changes, civilian escape routes, required entry and objective routes and each contract's conditions. Test initial civilian sight against the intended witness setup. Require relevant owners and service access when specified by the plan. Check that a faction deployment cannot occupy the only entry or displace a required actor.

Retry up to eight deterministic variants, then use a validated fixed version of the same section and contract. Refuse an unsupported request explicitly. Test every fixed fallback, then use property tests over seed, address and contract. Include a revisit test that changes the incident while keeping the floor and structural connections stable.

### Data and replay

Keep generation in dependency-free Rust in `sim`. A possible authoring format is an ASCII level per file, plus metadata for connectors, roles, slots, legal orientations and objective sockets. Parse embedded files with checked errors. Fixed set pieces such as Station Zero use the same validation with no random selection.

Record the resolved address, section version, contract, bindings, room choices, orientations and fixture placements with the starting hash and command log once procedural assembly ships. Campaign saves must also preserve or reproducibly rebuild deployments and the active mission. A seed alone does not preserve old layouts when the selection algorithm changes. Reject an unavailable piece version or mismatched hash explicitly.

## Delivery and open questions

1. Use fixed sections first. Retain Pump Street as a regression fixture, including its existing simulation and golden replay checks.
2. Prototype one interior and one outdoor plan with compatible rooms, validation and fixed fallbacks.
3. Compare traversal time, civilian routing and visual continuity before expanding the kit. Measure whether two local levels suffice for shafts and terraces.

The remaining questions concern authoring format, retry budget and which operations merit linked sections. This proposal changes no runtime code.
