# Decision records by topic

[Design guide](../design/README.md) · [Open decisions](../design/open-questions.md) · [Implementation and tests](../design/implemented.md)

Each architecture decision record (ADR) keeps its original number and history. Follow the status and dated amendments in the record. A later decision can narrow the playable scope without replacing the broader design.

## Campaign and consequences

For current dispatch, filing and payment rules, read 0033, 0035 and 0038 together. The [Continuity Charter](0062-continuity-charter.md) adds an optional campaign and a pausable day clock. Hourly simulation in 0002 remains a longer-term direction.

[0002 City time and fixed ticks](0002-real-time-city-on-fixed-ticks.md) · [0015 First day-based campaign](0015-minimal-city-layer.md) · [0033 Addresses and restoration](0033-city-sites-and-restoration.md) · [0012 Scrutiny and press](0012-scrutiny.md) · [0035 Mission consequences and disclosure](0035-mission-consequences.md) · [0038 Funding, secrecy and spread](0038-campaign-pressure.md) · [0042 Tiered policing](0042-tiered-policing.md) · [0049 Independent field teams](0049-independent-field-teams.md)

[Design](../design/campaign.md) · [Rules and tests](../design/implemented.md#campaign-and-consequences)

## Story

[0051 Keep the horror partly unexplained](0051-unexplained-horror.md) sets what research, revelations and endings may explain.

[Design](../design/narrative/story.md#what-stays-unexplained)

[0053 Gangs and private forces](0053-armed-groups.md) names the hired groups the squad fights and hides who paid them.

[0056 Raids the Bureau starts](0056-raids-the-bureau-starts.md) lets the squad raid any building for gear or evidence, at a price with its owner. [0057 Friends and allies](0057-friends-and-allies.md) sets out what friendly and allied factions give the Bureau, and what an alliance costs. [0058 More gear from every faction](0058-more-gear-from-every-faction.md) gives each faction one item for anyone and one for friends.

[Design](../design/armed-groups.md)

## Squad and headquarters

Use 0037 for the playable roster and earned knacks. See 0033 for room restoration and 0016 for research.

[0017 Headquarters and outposts](0017-headquarters-and-outposts.md) · [0027 Downed units and captives](0027-unconscious-bleeding-out-and-captives.md) · [0029 Progression model](0029-soldier-progression.md) · [0037 Campaign soldiers and knacks](0037-campaign-soldiers.md) · [0016 Research and evidence](0016-research-structure.md) · [0024 Equipment and loadouts](0024-equipment-and-loadouts.md) · [0022 Enemy gear and supply](0022-enemy-gear-and-procurement.md)

[0039 Founders and recovery](0039-founding-squad-and-recovery.md) · [0048 Bureau personnel](0048-bureau-personnel.md) cover the standalone opening, current roster and future campaign.

[0054 A changed worker takes the missing founder's place](0054-changed-worker.md) ends the forced loss of Tomas and sets how people the horror has changed behave.

[0050 The Catalogue](0050-catalogue.md) shares one set of facts between the in-game encyclopedia and a generated rules reference.

[Design](../design/soldiers.md) · [Rules and tests](../design/implemented.md#squad-and-headquarters)

## Turns and perception

Follow an activation from initiative to movement, personal sight, squad knowledge and the enemy response.

[0003 AP, initiative and Delay](0003-ap-carryover-and-initiative.md) · [0007 Sight and movement](0007-line-of-sight-and-movement.md) · [0011 Diagonals](0011-diagonal-movement.md) · [0019 Facing and sight arcs](0019-facing-and-sight-arcs.md) · [0013 Fog and enemy sight](0013-fog-of-war-and-enemy-sight.md) · [0014 Civilian routines and patrols](0014-idle-civilians-and-patrolling-enemies.md) · [0009 Statuses](0009-statuses.md)

[Design](../design/tactical.md) · [Rules and tests](../design/implemented.md#turns-and-perception)

## Combat and civilians

Use 0040 for the current targeting interface. See 0035 and 0036 for specific consequences adopted from the wider proposals in 0028.

[0023 Ranged combat, cover and Guard](0023-ranged-combat-cover-and-watch.md) · [0040 Targeting and forecasts](0040-tactical-targeting.md) · [0008 Civilians and witnesses](0008-prototype-civilians-witnesses-and-standing.md) · [0025 Fear and evacuation routes](0025-civilians-flee-violence-and-noise.md) · [0052 Kneeling](0052-kneeling.md) · [0028 Proposed consistency fixes](0028-rules-consistency-fixes.md)

[Design](../design/interface/tactical-ux.md) · [Rules and tests](../design/implemented.md#combat-and-civilians)

## Maps and terrain

Start with 0034 for the six contracts and section controls. Use 0036 for interactions, displacement and falling, and 0055 for collapse.

[0032 Room assembly and floors](0032-map-generation.md) · [0034 Section operations and controls](0034-section-operations.md) · [0004 Tile destruction](0004-tile-destruction-on-3d-grid.md) · [0010 Surfaces](0010-surfaces.md) · [0026 Tanks and blasts](0026-gas-and-water-tanks.md) · [0036 Interactive terrain and falling](0036-interactive-terrain-forced-movement-and-falling.md) · [0055 Collapse and easy breaking](0055-collapse-and-easy-breaking.md)

[Design](../design/tactical.md#maps-and-destruction) · [Rules and tests](../design/implemented.md#maps-and-terrain)

## Creatures

The roster describes the intended acts. Current studies and campaign encounters have narrower rules.

[0018 Creature roster](0018-non-human-enemy-roster.md) · [0020 Silt](0020-silt-water-only-movement.md) · [0021 Windows](0021-windows-turning-and-shared-sight.md) · [0041 Multi-tile creatures](0041-multi-tile-creatures.md) · [0046 Bulwark study and breach](0046-bulwark.md) · [0047 Vatborn study and escape](0047-vatborn.md) · [0059 Borer](0059-borer.md) · [0060 Husk](0060-husk.md) · [0061 Murmuration](0061-murmuration.md)

[Design](../design/enemies.md) · [Rules and tests](../design/implemented.md#creatures)

## Standalone missions

The shared picker and checkpoint tests sit under 0044. The three trials have separate settlement rules.

[0043 East Ward](0043-east-ward-trial.md) · [0044 The Last Tram](0044-last-tram.md) · [0045 The Dry Ledger](0045-dry-ledger.md)

[Design](../design/campaign.md#standalone-playtests) · [Rules and tests](../design/implemented.md#standalone-missions)

## Engineering

These records cover the engine, verification and simulation boundaries.

[0001 Rust and Bevy](0001-rust-and-bevy.md) · [0005 Engineering checks](0005-enforce-with-tools-before-rules.md) · [0006 Simulation boundaries](0006-simulation-boundaries.md)

[Engineering guide](../../AGENTS.md) · [Rules and tests](../design/implemented.md#engineering)

## Visual direction

These records describe intended art and landmarks. The individual designs remain provisional.

[0030 Art direction](0030-art-direction.md) · [0031 Faction landmarks](0031-faction-landmarks.md)

[Design](../design/art-direction.md)
