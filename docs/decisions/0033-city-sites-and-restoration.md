# 0033. Incident addresses and headquarters restoration

- Date: 2026-12-19
- Status: Implemented for playtesting. Costs, timings and district assignments are provisional.

## Context

A district can contain several independent institutions. Sending every incident to Pump Street made the Senate, Wellspring and the Reserve interchangeable in play. The player should be able to inspect a property, understand who called and see where the squad will arrive. The founding office also needs a visible use for campaign funding and time.

## Decision

Keep the four districts, two-day response window and daily clock from [0015](0015-minimal-city-layer.md). Heat and inquiries apply across a district. Standing for a mission or a missed call applies to the property owner. Each damaged part and embedded utility still has its own owner.

The campaign chooses a free district and uses the same seeded draw to select a building and area. About one third of selections go to numbered properties so their greater count does not crowd out civic sites. A building file retains the last case, day, outcome and reported damage for this campaign. A later incident rebuilds its grid.

| Property | Areas |
| --- | --- |
| Senate of Daymark | Assembly chamber, public concourse, archives |
| Wellspring Authority | Crown observatory, control hall, underground substation |
| Founders' Reserve | Banking hall, administrative floor, vaults |
| Watershed Conservancy | Reservoir, treatment works, aqueduct |
| House Amarant | Glasshouse, research laboratory, cultivation terraces |
| Pax Mutual | Security offices, detention centre |
| Panorama | Broadcast studio, transmission deck |
| Skyward | Cathedral nave, Canopy access gallery |
| Caisson Syndicate | Assembly halls, maintenance tunnels, excavation site |
| Hub plaza | Shared civic plaza with Senate and Reserve property |
| Market hall | Pump Street |
| Numbered buildings | Residential tower, factory, hospital or shop arcade with local entrances and service bays |

The nine headquarters contribute 24 areas. Two civic sites and 453 numbered lots bring the total to 479 areas across 464 properties. [ADR 0034](0034-section-operations.md) gives each area two sections. A mission uses a 24 × 24 grid with [one to five floors](0032-map-generation.md#playable-floors). A mission recording now includes a location key. Version 1 recordings still start on Pump Street. Missing or unknown version 2 addresses fail replay.

| District | Service area and people on the new layouts |
| --- | --- |
| Hub | Two conduits, wet paving and a water main. Three bystanders and two staff. |
| Reservoir | Flooded walk, two mains, a conduit and Silt in the water. Two bystanders and four staff. |
| Terrace | Gas and water beside timber. Five residents move around their home cells. Two staff work nearby. |
| Market | Two gas lines, a conduit and timber. Seven people follow local routines and two staff work nearby. Pump Street keeps its original population and utilities. |

Staff usually work on the first balcony. In single-storey sections they work beside a dry aisle.

Dossiers, correspondence and the landmark tour share the registry. The latest city update supplies the mail. Only an open case permits deployment. The clock advances on waiting or debriefing. City animation, reading and ordering work leave deadlines alone.

## The inherited office

The first playable part of [0017](0017-headquarters-and-outposts.md) gives the office one crew. The [nine-room cutaway](../design/campaign.md#headquarters) starts with Dispatch, the briefing room, the infirmary and the evidence office open. The three centre rooms report existing campaign information without spending funds or adding staff assignments. The archive remains sealed. Only the four rooms below take work orders. Work is charged once on approval. The workshop reduces subsequent two-day jobs to one day.

| Room | Cost | Days | Requires |
| --- | ---: | ---: | --- |
| Quarters | 50 | 1 | — |
| Workshop | 70 | 1 | — |
| Laboratory | 90 | 2 | Quarters |
| Containment | 110 | 2 | Laboratory |

## Consequences

The player can let a mission day pay for construction time, or wait and risk losing a case. The ledger reflects the same funding balance as cover-ups and grants. The rendered rooms show which work has finished. Campaign saves now preserve work orders and completed rooms (ADR 0034). Persistent damage, staffing, research and leasing outposts remain future work.
