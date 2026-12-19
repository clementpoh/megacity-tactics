# 0032: Map generation from plots, parcels and fixtures

- Status: proposed
- Date: 2026-12-19

## Context

The design gives map generation a single line (tactical.md, "Build approach"): "Maps are assembled procedurally from hand-made rooms and blocks, with a different kit per city layer and era stratum." Nothing else is decided. The code has one hand-built map, `prototype_map.rs`. Since ADR 0015, every incident in every district plays on that map, and `prototype_map_owned_by` only changes who owns the streets.

A campaign needs more than one map, but a map here does more work than terrain. Each one has to:

- **Carry the politics.** Every wall, line and tank has an owner, and collateral is counted from that owner (ADR 0008). A map where everything belongs to one faction makes collateral a number instead of a choice.
- **Put the systems in reach.** The prototype works because the water main, power conduit and gas line meet on one utility spine near the fight (ADR 0010, 0026). A random map that leaves the systems out of reach loses the environment game.
- **Control who sees what.** Witnesses depend on line of sight from civilians to horror events (ADR 0008). The prototype keeps the enemies out of every civilian's starting sight, so who witnesses depends on where the squad fights.
- **Stay deterministic.** A mission is a seed plus a command log (ADR 0005, AGENTS.md). The `sim` crate has no production dependencies, no floats and no unseeded randomness.
- **Stay readable.** Clement's guiding principle is that rules should be intuitive and natural. A player should be able to read a map and predict what a burst main or a gas tank will do.

Two well-known models exist:

- **UFO Defense (1994):** each terrain set has a pool of fixed 10 by 10 map blocks, and the map is a grid of randomly picked blocks.
- **XCOM 2 (2016):** a *plot* is the map's skeleton (streets, edges, size), it has *parcels* (slots) that get filled with hand-made buildings, and smaller procedural content pieces (PCPs) fill the gaps. Firaxis described this in the GDC talk "Plot and Parcel: Procedural Level Design in XCOM 2".

## Decision (proposed)

Generate maps in three tiers, all hand-made pieces put together by a seeded, validated assembly in `sim`.

### 1. The tiers

- **Plot.** The map's skeleton, made by hand: size, levels, streets, map edges, exits at the street ends, and the routes the city systems run along. A plot also marks **parcel slots** (rectangles with a level span and a street side) and **fixture spots**. Each plot belongs to one city layer: a *street crossing* or *market square* in the mid-levels, a *terrace edge* with walkways and drops in the spires, a *service junction* with shafts in the undercity.
- **Parcel.** A hand-made building or room that fills one slot: a market hall, a pump station, a clinic, an office deck, a substation. A parcel has doors on its edges. It can be rotated and mirrored to fit a slot, and every door has to open onto a street or onto another parcel's door. Parcels carry tags for their layer, stratum and role.
- **Fixture.** Something small placed on a fixture spot in a plot or parcel: market stalls, a gas or water tank, a kiosk, a planter, a parked hauler, a cluster of crates. Fixtures change cover and hazards without changing the layout.

The prototype map is one plot with its parcels fixed. Expressing it this way is the first build step, and the result has to equal today's grid cell for cell, so its golden replays still hold.

### 2. Inputs and output

`generate(request) -> Result<Mission map, Refusal>`, a pure function in `sim`:

- **Request:** the mission seed (drawn from the campaign, as now), the district (its owner and its other factions), the city layer and stratum, and the incident.
- **Output:** the `TileGrid`, plus the squad start, enemy spawns, civilian spawns and exits that `prototype_mission` sets by hand today.

The generator draws from its own stream, derived from the mission seed, so its draws never shift the battle's rolls.

### 3. Owners are roles, bound per district

A piece names **owner roles** instead of faction ids: `District` (the district's owner), `Utility(Water | Power | Gas | Oil)`, `Tenant` (another faction with a presence in the district, drawn by the seed) and `Public` (no owner). The generator binds roles to factions from the district. This generalises `prototype_map_owned_by`, which already swaps the district owner.

Validation (section 6) requires **at least two owners besides the utilities** on every generated map, so there is always someone else's property to weigh.

### 4. City systems follow the plot

System routes belong to the plot, because a main runs under the street and through several buildings. The plot marks spine walls and floor runs. The district decides what runs in them: Watershed water everywhere, Wellspring power everywhere, gas where the district has it, and the Caisson oil line in the undercity (ADR 0010 amendment). Parcels add their own systems, such as a market's gas line or a pump station's mains. Tanks are fixtures.

### 5. The incident picks the objective

Each incident kind needs an **objective parcel** with enemy spawns inside it, for example a derelict pump station for a nest, or a clinic ward for missing people (story.md, act 1). The generator places it first, in the slot farthest from the squad's entry street. It then fills the other slots and the fixture spots by weighted, tagged draws.

- The squad starts at a street exit.
- Civilians start on civilian spots marked in plots and parcels. Their count comes from the district's density.
- Enemies start out of every civilian's sight, as on the prototype map.

### 6. Validate, then retry or fall back

After assembly, `sim` checks the map with the code the battle already uses:

- every exit and every enemy spawn can be reached from the squad start (`path::find_path`);
- every civilian spawn can reach an exit;
- no enemy spawn is in a civilian's starting sight (`los`);
- at least one city system and at least two non-utility owners lie within reach of the objective (placeholder: 12 steps);
- every door connects, and no floor above level 0 lacks support (ready for collapse).

A map that fails is regenerated from the next value in the generator's stream, up to `MAPGEN_ATTEMPTS` (placeholder: 8) tries. If every try fails, the generator returns the plot's fixed fallback layout, which is checked in a test. A property test runs the generator over many seeds and requests and checks that every map passes validation, so a bad piece fails in CI, not in a playtest.

### 7. Pieces are data in plain text

Pieces live in text files under `crates/sim/data/maps/`, one per plot, parcel or fixture. Each level is drawn as ASCII with a legend, like the plan in `prototype_map.rs`'s doc comment, and a short header gives the tags, role names and door positions. `sim` reads them with `include_str!` and a small parser of its own, because `sim` takes no production dependencies (`scripts/check.sh`). A parse test reads every file.

### 8. Replays

A playtest file already records the owner, heat, seed and `start_hash`. A generated map adds the **layout** to it: the plot, each slot's parcel with its rotation, each fixture spot's fixture, and the role bindings. Replay rebuilds the map from the layout without generating it again. A change to the generator then never breaks an old replay. A change to a piece's file does, and `start_hash` reports it, as it does today.

### 9. Set pieces stay hand-made

Station Zero, HQ raids and other set-piece maps (story.md) are plots whose slots are all fixed. They use the same format and validation, but the generator draws nothing.

### Build order

1. The format and parser, and the prototype map re-expressed as one plot that equals today's grid. No behaviour change.
2. One mid-level plot with 3 or 4 slots and about 6 parcels for it. Seeded assembly, validation and fallback, plus the property test.
3. Owner roles bound by district, and one objective parcel per incident kind. The city layer launches generated maps.
4. More plots and kits for the other layers and strata, as art and story need them.

## Reasons

- **Hand-made pieces keep the politics designed.** Someone decides where the main runs and who owns the market. The generator only picks and arranges, so collateral, systems and sight stay the kind of choices the prototype was built to test.
- **Plots carry what crosses buildings.** Streets, exits and system runs span parcels, so they belong to the tier above them. A grid of fixed blocks, as in UFO Defense, can't run a main down a whole street.
- **Validation decides what judgment can't.** Reachability, witness setup and "something to break" are checked by code the battle already uses, and proptest runs that check on every change (AGENTS.md: enforce with tools before rules).
- **Repeated pieces are learnable.** The player learns what a pump station is like and can plan around it, which serves "intuitive and natural" better than layouts that are fully random.
- **Recording the layout keeps replays stable** while the generator changes often during development.

## Alternatives considered

- **A grid of fixed blocks (UFO Defense).** Simpler, but streets and systems can't cross blocks cleanly, and every block needs all four edges to match.
- **Fully procedural layout (rooms and corridors from rules).** The most variety, but ownership, system placement and sight lines become emergent and hard to design for. Hard to read in 3D as well.
- **One hand-made map per district or incident.** The best quality per map, but it needs dozens of maps for one campaign, and repeat visits play the same.
- **Replaying from the seed alone.** Smaller files, but every generator change would break every recorded playtest.

## Open (for Clement)

1. **The tiers.** Plot, parcel and fixture (recommended), a grid of fixed blocks, or a hand-made map per district.
2. **Places that persist.** Should a district keep its plot between missions, so the player comes back to the same street and only the parcels vary? Damage that lasts between missions would be a strong political idea, but it needs the city layer to store each map's state, so it is not proposed here.
3. **Size.** Generated maps at 32 to 48 cells across and 2 to 4 levels (tactical.md, "Verticality"), against 24 by 24 by 2 for the prototype. Bigger maps mean longer missions and more civilians to track.
4. **Rotation and mirroring.** Allowed for every parcel (recommended), or only for some parcels, where an orientation carries meaning (a facade on a terrace edge).
5. **The validation thresholds.** The 12-step reach and two non-utility owners are placeholders. Should the check also demand a horror event that some civilian *could* see, so witnessing is always possible?

## Consequences

- `crates/sim/src/mapgen/` (new): plot, parcel and fixture types, parser, assembly, validation. `prototype_map.rs` becomes a plot plus its spawns.
- `crates/sim/data/maps/` (new): the piece files.
- `crates/game/src/playtest.rs`: the file format records the layout (version bump).
- `city.rs`: incidents gain a kind, and districts gain a layer, stratum and tenant factions.
- Not built. Nothing changes in code until Clement accepts the ADR.
