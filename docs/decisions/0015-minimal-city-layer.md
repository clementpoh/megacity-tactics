# 0015: A minimal city layer for the prototype

- Status: proposed
- Date: 2026-12-12

## Context

ADR 0012 built district heat in `sim`, but nothing kept it between missions: R restarted the same mission cold, no clock advanced, and an exposé or inquiry had no effect because funding and standing lived nowhere. Scrutiny, cover-ups and Station Zero all need a place outside a mission. Clement asked for a minimal city layer to test whether heat carrying over is fun.

The design (README.md, "Core loop") calls for a city in pausable real time with triage of incidents, four core resources (funding, standing, secrecy, spread), and about 7 districts whose names, count and owners are still open. The "fun to the end" principles ask for a short campaign and abstract logistics.

## Decision (proposed, for playtesting)

Build the smallest loop that makes heat matter: districts, incidents to choose between, days passing, and heat's fallout acting on funding and on where the agency may work. Everything else in the city layer waits.

**Placeholder districts.** Four, following the ring sketch in world.md; names and owners are placeholders, not decisions:

| Key | District | Owner |
| --- | --- | --- |
| 1 | Hub | Wellspring Authority |
| 2 | Reservoir ward | Watershed Conservancy |
| 3 | Terrace ward | House Amarant |
| 4 | Market ward | the prototype map's unnamed owner |

The original prototype sent every district to Pump Street. [ADR 0033](0033-city-sites-and-restoration.md) supersedes that rule. The incident's address now selects the map and its host faction. District heat, deadlines and inquiries still apply.

**Incidents and triage.** Two incidents are open at the start. A seeded draw assigns each new case to an open district with no active incident. An incident is either requested by the owner (more damage tolerated, ADR 0008) or uninvited. It waits 2 days; left that long, the owner deals with it its own way and the agency loses 3 standing with them.

**The clock.** Days pass on the player's command, not in real time: Space waits a day, and a mission takes a day. Each day heat decays by 1 (ADR 0012), the senate pays a grant of 10, inquiries count down, stale incidents go to their owners and the city attempts to open a new incident. On even-numbered days it attempts a second one under [ADR 0038](0038-campaign-pressure.md). Both take the usual two days to expire. The clock still counts city ticks (hours), so a pausable real-time clock can drive the same day later without changing the rules.

**Debrief.** Apply host standing, outside compensation, disclosure and heat before advancing the day. [ADR 0035](0035-mission-consequences.md) sets the three prices and the host invitation thresholds.

**Fallout made real.**

- **Exposé (Panorama, heat 12):** the senate cuts 60 funding. It does not touch secrecy, since ADR 0012 says scrutiny never lowers secrecy by itself.
- **Inquiry (Pax Mutual, heat 18):** the district is closed to the agency for 3 days, the mission's own day included. No incidents open there for the agency (Pax Mutual handles them), and staying out lets the heat fall. This is ADR 0012's "staying out of the district (for example handing incidents to Pax Mutual)" turned into a consequence.

**Resources.** Funding starts at 200 and may go negative. Work orders require available funds. Standing with each host affects future invitations. See [ADR 0038](0038-campaign-pressure.md) for victory payments, Senate aid, citywide secrecy and district spread.

All numbers are named constants in `crates/sim/src/city.rs`.

## Reasons

- Incidents give the player a reason to go to one district rather than another, so heat creates a real choice ("send someone quiet, that district is hot") instead of a number on a screen.
- Funding is what a cover-up is paid with, so the heat multiplier finally costs something.
- An inquiry that closes a district is a consequence the player feels in triage, not just a resource tick, and it is how ADR 0012 said heat falls.
- Days on command rather than real time keep the prototype small; the rules are tick-based, as ADR 0002 requires, so real time is a presentation change later.

## Alternatives considered

- **Real-time clock now.** Closer to ADR 0002, but needs speed controls and auto-pause on every new incident for no new rule to test. Deferred.
- **Any district, any time, no incidents.** Simpler, but the player would always choose the coolest district and heat would never bite.
- **Exposé lowers secrecy.** Contradicts ADR 0012.
- **Inquiry costs standing with Pax Mutual.** Pax Mutual owns no district here, so it would be a number with no consequence yet.

## Open

- Whether 4 districts are enough to make triage interesting, or the design's ~7 is needed.
- Ignoring a case adds 5 spread under ADR 0038.
- ADR 0035 gives the player three disclosure choices.
- What negative funding does.
- Campaign length and the calendar anchors (bicentennial day 30) are not wired in.
- [ADR 0034](0034-section-operations.md) adds a campaign journal alongside tactical replays.

## Amendment (2026-12-25): the map shows the day and the wards

Clement asked how to make the city feel alive and picked two steps. Neither changes a rule.

- **A day passes on screen.** Waiting still advances the campaign at once. The map then plays a short night and points out each new case. Any key skips it. This gives some of the pace of a running clock without the speed controls and pauses of ADR 0002, which stays the later direction.
- **Wards show their condition.** Spread, heat and an inquiry change the streets, houses and vehicles, at the same thresholds that change missions. The numbers stay on the panel, and the map adds nothing hidden.

[The campaign guide](../design/campaign.md#watching-a-day-pass) has the details.

## Implemented (2026-12-12)

- `crates/sim/src/city.rs`: `Campaign` (`wait`, `launch`, `debrief`), placeholder roster, events and refusals. Tests in `crates/sim/tests/city.rs`, including properties: the same seed and choices give the same campaign, funding is fully accounted for by grants, victory payments, compensation, cover-ups and exposés, and closed districts never have incidents.
- `crates/sim/src/prototype_map.rs`: `prototype_map_owned_by` and `prototype_mission` fight the prototype map in any district.
- `crates/game/src/city.rs`: the city map, a full-screen panel. 1 to 4 answer an incident, Space waits a day, Enter on the results screen debriefs and returns to the city. `BattlePaused` stops battle input while the map is up.
