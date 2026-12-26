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
| Laboratory | 60 | 2 | Quarters |
| Containment | 110 | 2 | Laboratory |

The [Laboratory trials](../design/playtests/campaign-results.md#laboratory-access-on-2026-12-26) led to a price of 60 on 2026-12-26. This also sets the price of another lab in a bay and makes repairs cost 30. Journal 69 preserves the price of orders already placed in older campaigns.

## Amendment 2026-12-23: digging down (proposed)

Proposed. Built in the simulation and the ledger on 2026-12-24 (`headquarters.rs`, journal version 34): digging, bays, the records stack, the archive door and containment places per room. The office cutaway shows the dug levels below the house and the Caretaker's office in the old archive bay (2026-12-24). The tour visits the bays, records stack and sealed archive door as the crew finishes each level (2026-12-25). Clement asked to keep the house as it looks in the [restored study](../../art/concepts/vigil/restored-v1-agy.jpg), move the sealed archive underground, and make the office extend much further below ground. The choices below that he has not made yet are marked as such and are easy to change.

- **The house stands in a hall.** The office keeps its building: its roofline, its three floors and its rooms. It stands on the floor of a founding-era undercity hall, with stripped classical concrete around and above it instead of sky. It is underground relative to the garden city, but reads as a building on its own street.
- **The archive moves to the bottom.** The ground floor's right bay no longer holds the sealed archive. It becomes the Caretaker's office, where the archive keys are kept (Clement, 2026-12-24, "for now").
- **Digging is the progression.** Below the house, the agency digs one level at a time, as a work order for the same crew, with a cost and days like a room. Each level is deeper, older, taller and plainer than the one above, so the finish wears back to bare founding concrete (ADR 0017: deeper means older and closer to the horror). The current four basement rooms keep their places in the house.
- **The player chooses what most levels become.** A dug level has bays, and the player assigns each bay a room type, such as more quarters, another workshop or a larger containment. This is the coordinator's recommendation, written as a proposal: Clement agreed to go ahead but has not picked between chosen and fixed levels.
- **A few levels are fixed story levels.** These come at set depths on the way down, for example a founding records stack that holds evidence and an old Veil maintenance gallery. The last of them is the sealed archive door.
- **Reaching the archive is not opening it.** Digging reaches the door; the archive's cipher research (ADR 0016) opens it. So the player sees the door long before act 2 and works toward it in two ways.
- **The sealed lift stays.** It runs down past the dug levels and hints at what lies below the archive.

Placeholder sizes to playtest: three bays a level; digging costs 60, 90, 120 and 150 and takes 1, 2, 2 and 3 days, shortened by the workshop like any job. A bay takes a room already open in the house, at that room's price. Each containment room holds the same number of captives. The archive door is at the fourth dug level (Clement, 2026-12-24, "for now").

Open: how many levels and story levels there are; whether deeper rooms are worth more (more containment places, faster research) or only cost more; whether the house's basement rooms move into dug levels.

## Consequences

The player can let a mission day pay for construction time, or wait and risk losing a case. The ledger reflects the same funding balance as cover-ups and grants. The rendered rooms show which work has finished. Campaign saves now preserve work orders and completed rooms (ADR 0034). Research, staff and leased outposts have been built since. After a raid, the cutaway shows which rooms were wrecked until repairs finish (ADR 0017). The campaign tracks damage by room. It does not preserve the position of each broken fitting.
