# 0032. Generating a section of Daymark

- Status: Implemented for apartments, shop arcades, the Market hall delivery lane, hospitals, factories, administrative offices, control halls and substations. Other plans remain authored sections under [ADR 0034](0034-section-operations.md).
- Date: 2026-12-19

## Context

Daymark is a vertical megacity. A single hospital may occupy dozens of floors. Placing a whole hospital in a tactical parcel makes both the building and the surrounding city feel small. The player should recognise the address on a return visit and understand where the rest of the building goes.

## Decision

Give the campaign a stable hierarchy of district, neighbourhood, property, floor range and section. A dispatch selects a small playable section at that address. Keep the footprint at 24 × 24 cells. Choose the number of floors by the work people do in that section. Level zero may mean floor 47, a public terrace or a basement. A larger building gets more sections. Increasing its strategic size should never force longer walks on the tactical grid.

For example, a Reservoir ward incident might lead to North Intake, the Conservancy, floors 47–49, east filtration gallery. The squad arrives from a service lift. A pump room, inspection aisle and gallery stair fit in view. Two doors continue to other wings. An outdoor incident might instead cover one end of a pedestrian bridge or the corner of a market street.

## Playable floors

Pump Street used two floors to test switching levels. A stock corridor needs only one. Above the excavation, a sequence of gantries lets the player look down a shaft and choose where to cross. Keep the extra decks partial and offset so the volume between them stays visible. A section still covers a small part of its building.

| Area | Front | Service |
| --- | ---: | ---: |
| Shop arcade, Pump Street | 2 | 1 |
| Security offices, detention centre, civic plaza | 2 | 2 |
| Public concourse, archives, banking hall, administrative floor, residential tower, hospital, research laboratory, glasshouse, cultivation terraces, broadcast studio, control hall, vaults | 3 | 2 |
| Underground substation, treatment works, assembly halls, transmission deck | 3 | 3 |
| Aqueduct, Canopy access gallery, Crown observatory | 4 | 2 |
| Assembly chamber, cathedral nave, factory, reservoir, maintenance tunnels | 4 | 3 |
| Excavation site | 5 | 4 |

Across the registry, the counts from one to five floors are 115 + 362 + 361 + 119 + 1 = 958 sections. The area and wing fix the count independently of the campaign seed and contract. Local level zero is the lowest floor. The Senate chamber spans F67–70 and the clerks’ passage F71–73. Underground, the excavation spans B42–B38 and the service drift B46–B43. Outdoor sections can share a starting floor.

Record the level count with the resolved layout. A missing count in an older layout means two. A changed layout or starting hash requires the original build to replay that attempt.

## Playable room kits

Each new campaign draws its own seed. Older saves keep the fixed seed 1. Mix the campaign seed with the stable section key and draw four pieces using a private SplitMix64 stream. A slot occupies six by seven lower-floor cells, with a hall or lane connection on its inner edge and a service opening opposite. A centre aisle separates the slots. Apartment slots draw a studio, maisonette or shared flat. Street slots draw produce, bakery or textiles. Each piece includes a fitting socket. Flats, shops and offices use wood or metal, clinics use glass and production and plant rooms use metal. Reflect the rows only on these double-fronted pieces. Rotate the centre with the service plan. The authored shell retains the stairs, utility lines and bays.

The workplace kits use the same four slots. Draw the first bay, cycle through the other two jobs and repeat one job in the fourth bay. This preserves the full routine even when the seed changes. The original apartment and market draw order stays intact.

| Section | Three compatible rooms |
| --- | --- |
| Hospital | Ward, pharmacy, operating theatre |
| Factory | Cable winding, stamping, packing |
| Administrative offices | Records, clerks, registry |
| Control hall or substation | Switchgear, metering, distribution |

The compiled byte arrays in `assembly.rs` fix the dimensions. Check the port type and both openings, then use battle paths to check access to both ends of each connection, stairs, exits, occupants and objective markers. Check a dry route for each civilian, the visiting pair’s approach and its initial sight of patrols. Try up to eight candidates. The fixed fallback uses the same address and contract. The tests cover all six contracts on every fallback. Occupants can still block each other during play.

Record the campaign seed, kit version, ordered piece names, reflections and socket choices, plus the positions and links of interactive equipment. Slot order follows negative then positive x within each row, starting at negative y before the service rotation. Starting with version 4 recordings and version 2 campaign attempts, compare this layout and the starting hash before replay. An unavailable piece or incompatible layout stops loading. An old attempt on a formerly fixed workplace requires its original build when its recorded layout differs. See [ADR 0034](0034-section-operations.md).

## Assembly direction

Keep three tiers of authored pieces. The hierarchy above chooses the site before assembly begins.

| Piece | Owns | Example |
| --- | --- | --- |
| Section plan | Local floor footprint, shafts, entry, exits, continuing corridors, system runs and room slots | East filtration gallery |
| Room or span | One compatible slot with typed connections, tenant and function | Meter room, waiting bay, bridge span |
| Fixture | Local furnishing or service point on an authored socket | Counter, inspection console, planter |

A slot cannot swallow an entire building. Join matching doorways, stairs and service connections. Permit rotation or reflection only when the author marks it safe and it preserves connections and frontage. The presentation can extend the view past the boundary with another bank of windows, a lift lobby or a receding walkway. Off-grid scenery has no movement, sight, damage or ownership cells. Exits remain explicit grid cells.

### Lessons from the five fixed sections

Start from the way people use a space. A change of furniture alone leaves the same approach and the same route upstairs. Give each plan an entrance, a public route and a service route. Place staff landings and patrols with the circulation plan. Reserve the lift threshold, exit aisles and loading bays before placing decorative pieces. Verify that a second visit keeps the structure when the task or visiting faction changes.

| Example | Feature to preserve when composing rooms | Check |
| --- | --- | --- |
| Senate | Aisle between curved seating banks and a private box above | Keep a public passage from the delegates’ seats to the exits |
| Amarant | Planted beds, irrigation and a suspended path | A second evidence position can use the path |
| Caisson | A narrow gantry above service tunnels | The marked worker can reach a stair and an exit |
| Residential tower | Flats opening onto a shared corridor and landings | Doors connect the flats without forcing a route through furniture |
| Market | Stalls opening onto a single delivery lane | Keep the loading route open between stalls |

The fixed plans revealed two validation needs. A new landing can strand a staff spawn when its footprint shrinks. Added furniture can also erase the only difference between two loading bays. Check every occupied cell and compare resolved layouts independently of their keys. Keep intentionally inaccessible roofs separate from usable upstairs space.

Review the opening with ordinary fog and each floor cutaway from different angles. Rails follow deck edges. Near ceilings move out of the camera's way. The distant facade, lift sign and lighting should tell the player where they are even with the HUD hidden. None of these cues grants sight into unexplored cells.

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

1. Keep the five fixed sections as references for the generator. Preserve the original Pump Street front section and its golden replay separately from the delivery lane.
2. Prototype one interior and one outdoor plan with compatible rooms, validation and fixed fallbacks.
3. Compare traversal time, civilian routing and visual continuity before expanding the kit. Check time spent climbing and how easily players can follow routes through stacked galleries.

The remaining questions concern authoring format, retry budget and which operations merit linked sections. Expansion to other building types, separate tenant selection and linked sections remain open.
