# 0012: Scrutiny, the public attention that ordinary chaos draws

- Status: accepted (2026-12-12, with the press threshold of 6 and its travel delay; see "Review" at the end)
- Date: 2026-12-11

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

ADR 0010 decided that only horror events make witnesses, and that ordinary chaos (fire, floods, electrified streets) should "draw attention" instead, without saying how. The design used "attention" in two senses:

- Public and media interest after visible chaos (ADR 0010, tactical.md).
- The sleeper's attention: research "draws the horror's attention", energy cells carry an "attention cost", and the earlier civilization's world was hollowed out by it ([Story](../design/narrative/story.md#the-sleeper), world.md).

These need different mechanics. The design also keeps the core resources to four (funding, standing, secrecy, spread) so the game does not become a spreadsheet, and the "fun to the end" principles rule out busywork.

## Decision (provisional, for playtesting)

Agreed with Clement on 2026-12-11.

**Names.** The public kind is called **scrutiny**. "Attention" means only the sleeper's attention, which is not a separate meter: it is part of what drives spread, since the minds that understand the sleeper are its eyes.

**What scrutiny is.** How many eyes are on a district, not how much they know. Scrutiny never reveals the truth and never lowers secrecy by itself. It makes the next leak in that district costlier.

| | What it measures | Raised by |
| --- | --- | --- |
| Witnesses | The truth leaking | Line of sight to horror events |
| Scrutiny | How many people are watching | Visible chaos and long missions |
| Exposure | Mental damage to a person | Horror, research, harsh orders |
| Sleeper's attention (part of spread) | The entity noticing the city | Witnesses, research, drawing on the tap |

**Raised by visibility, not by value.** A burst system, rounds of burning fire, outages, gunfire in public and a mission that runs long raise scrutiny. Who owns the damaged part stays collateral's job, and collateral alone moves standing, so damage is never counted twice.

**During a mission: a press clock.** Mission scrutiny accumulates from events and rounds. At a threshold, a Panorama drone or news crew arrives at the map edge and moves toward the chaos. Press units are mobile civilians whose sightings count double. Steam and other sight blockers stop them like any other civilian; shooting a drone is collateral against Panorama and adds scrutiny.

**After a mission: district heat.** Mission scrutiny adds to the district's scrutiny, which decays on the city clock. It has three effects only:

- Witness cover-up costs in that district are multiplied.
- Missions there start with press and crowds present.
- At high scrutiny, Panorama runs an exposé or Pax Mutual opens an inquiry into the agency.

**Lowered by** time, staying out of the district (for example handing incidents to Pax Mutual), or spending a media favor. No action exists only to lower scrutiny, and it is never spent like a currency, so it does not count as a fifth core resource.

**Prototype scope.** Only the in-mission part, with no city state: mission scrutiny in bands, shown on the results screen as a multiplier on witness cover-up cost. Press units and district heat come later. Starting numbers, all named constants and placeholders:

- System burst: +2. Each round a fire burns: +1. Each round past a grace of 6 rounds: +1.
- Bands: Low 0 to 2 (×1), Medium 3 to 5 (×1.5), High 6 or more (×2).
- Worked example: a water main burst (+2), a fire burning 3 rounds (+3) and an 8-round mission (8 - 6 = +2) total 7, which is High. Three witnesses at 5 each cost 3 × 5 = 15 at Low and 3 × 5 × 2 = 30 at High.

The ×1.5 band is computed in integers (cost × 3 / 2), as `sim` bans floating point.

## Reasons

- Splitting the two senses keeps both clear: the sleeper's attention is about knowledge, which is what spread and witnesses already model; scrutiny is about eyes.
- Keeping scrutiny out of secrecy respects the decision that only horror reveals the truth, while still making chaos cost something on the cover-up.
- Counting visibility rather than value keeps it from duplicating collateral and standing.
- Per district keeps triage geographic ("send someone quiet, that district is hot"). City-wide loses that; per faction duplicates standing.
- The press clock adds pressure to finish fast without making turns slower, as the "fun to the end" principles ask.

## Alternatives considered

- **Mission-only scrutiny** with no city state: cheapest and keeps exactly four resources, but chaos never follows the player. This is the prototype scope, not the end state.
- **City-wide scrutiny:** one number, simpler, but loses geography.
- **Per-faction scrutiny:** duplicates standing.
- **Chaos lowers secrecy directly:** contradicts ADR 0010's witness rule.

## Open

- Whether press units are fun, or a chore to manage.
- Whether per district is too fine-grained for about 7 districts, and the decay rate.
- Later idea: chaos as a cover story. "A gas main blew" could make witnesses cheaper to dismiss while scrutiny rises and the owning faction takes the blame.
- Whether the senate budget vote reads city-wide scrutiny. (Answered: the [Senate review](../../crates/sim/src/city/senate.rs) reads standing, wins, secrecy, debt and district spread.)

## Implemented (2026-12-11, prototype scope)

- `crates/sim/src/scrutiny.rs`: the placeholder numbers, the bands and the cover-up cost (base 5 a witness, public and faction witnesses alike; x1.5 is computed as x3 / 2).
- `SimState::scrutiny` counts events through `replay::apply`: +2 for every destroyed part that releases a city system, and +1 for every round that ends with fire anywhere on the map. The state hash covers it once it is non-zero.
- Interpretation to confirm: "each round a fire burns" is counted once a round however many cells burn, since fire spreads cell by cell and a per-cell count would grow with the map rather than with how visible the chaos is.
- `results::mission_report` adds one per round past round 6 and reports the total, the band and the cover-up cost. The battle HUD shows scrutiny live, and the results screen shows the band and cost.
- Not built: press units, district heat, and scrutiny from gunfire, outages or civilians fleeing.

## Implemented (2026-12-12): the press and district heat

Built at Clement's request ("finish scrutiny"). Every number is a placeholder in a named constant; the choices marked "to confirm" are interpretations of the decision above, not changes to it.

**The press** (`civilians.rs`, "The press"; `replay::call_press`).

- A news crew of `PRESS_CREW` = 2 arrives once the mission's scrutiny reaches `scrutiny::PRESS_ARRIVES` = 3, the start of the medium band. The replay layer checks after every command, so the crew arrives the moment the clock runs out. To confirm: the threshold.
- The crew stands on the free exits nearest the chaos, one each. With every exit taken it tries again after the next command.
- Press are civilians with `Role::Press`. They never flee, refuse evacuation orders (`BattleError::Press`), and stay on site while mobile. An agent can carry a downed crew member to an exit under [ADR 0027](0027-unconscious-bleeding-out-and-captives.md#civilian-transport-2026-12-21). This preserves testimony and the record of the crew’s arrival. Each civilian phase they walk up to `CIVILIAN_STEPS` tiles toward the nearest chaos (a hazard cell or any unit), never into a hazard, and hold a gap of `PRESS_STANDOFF` = 4 tiles from it: they approach to that gap and never close inside it (it was 3, the edge of the band, until Clement asked for a slight gap). To confirm: the gap of 4, and units count as chaos, so a quiet mission that hit the clock by running long still draws the crew to the fight.
- They witness through the same line of sight as everyone, so steam hides a horror from them. A press witness counts `PRESS_WEIGHT` = 2 in the cover-up cost; the report lists press witnesses apart (`MissionReport::press_witnesses`).
- The battle HUD says when the press is on site, the map draws them as tall thin posts, and the results screen lists press witnesses.

**District heat** (`heat.rs`).

- `DistrictHeat` keeps each district's heat and the city clock. `record_mission` adds what a mission drew (`MissionReport::heat_added`: its own scrutiny, without the heat it started with), and `advance` loses `DECAY_PER_DAY` = 1 for every 24 hours. One high-band mission keeps the press coming to its district for about four in-game days. To confirm: the decay rate (listed as open above).
- A mission starts from its district's heat (`SimState::district_heat`, set by `SimState::mission`). To confirm: heat counts toward the mission's scrutiny, so it raises the band, and with it the cover-up multiplier, rather than being a second multiplier on top. This caps the multiplier at x2 and makes "missions start with press" fall out of the same press clock: a district at 3 or more has the press on site from the first turn.
- Fallout: climbing past `EXPOSE_AT` = 12 runs a Panorama exposé, and past `INQUIRY_AT` = 18 opens a Pax Mutual inquiry. Each fires once per climb and re-arms when the heat cools below its line. To confirm: an exposé first and an inquiry at higher heat, rather than one or the other.

**Stubbed or not built.**

- ~~No city layer owns a `DistrictHeat`~~ and ~~fallout has no effect~~: now built by the minimal city layer (ADR 0015, proposed). Heat carries between missions, days pass on command, an exposé cuts funding and an inquiry closes the district. The clock is still not real time.
- Missions in hot districts do not yet start with extra crowds: maps have a fixed civilian list.
- Drones: only crews on foot. Shooting a drone (collateral against Panorama, more scrutiny) needs civilians that can be attacked.
- Media favors that lower heat remain open. Every two civilians who flee off the map add 1 scrutiny ([ADR 0028](0028-rules-consistency-fixes.md)). Under [interactive terrain](0036-interactive-terrain-forced-movement-and-falling.md), the first shut-off of each line adds 1 scrutiny. Reopening or cycling that line adds nothing.

## Review (2026-12-12)

Accepted by Clement on 2026-12-12. The interpretations marked "to confirm" above are confirmed: fire counts once a round however many cells burn; squad and enemy units count as chaos the press walks toward; district heat adds to the mission's scrutiny rather than multiplying it again; fallout escalates from an exposé to an inquiry; heat decays steadily by the day.

One change: **the press takes longer to arrive.** Clement chose both a higher threshold and a travel delay.

- The crew is dispatched when the mission's scrutiny reaches `PRESS_ARRIVES` = 6, the start of the high band (was 3).
- It reaches the map some rounds after it is dispatched, and the HUD counts the rounds down. The hotter the district, the faster it comes (Clement): the delay is `PRESS_TRAVEL_ROUNDS` = 3, less one round for every `HEAT_PER_ROUND_SAVED` = 2 heat the district started with, and never under 1 round. So heat 0 or 1 gives 3 rounds, heat 2 or 3 gives 2, and heat 4 or 5 gives 1.
- A mission that starts at or above the threshold from district heat has the press on site from the first turn, as before.

Built 2026-12-12. `SimState::press_due` holds the round the crew arrives on, set when scrutiny first reaches the threshold and covered by the state hash once set. The crew arrives after the command that starts that round. `scrutiny::press_travel` gives the delay (`PRESS_MIN_TRAVEL` = 1 is the floor), and the HUD reads `scrutiny::press_rounds_left` for its countdown. The numbers in "Implemented (2026-12-12)" above that say the press arrives at 3 are superseded by these.

## Decided 2026-12-15: the political preview shows owner and value, not the exact standing change

The hover preview for a wall or prop shows whose property it is and its value (for example "Caisson, value 3"). It does not show the exact standing change ("-2 Caisson"). Reason: showing the exact cost before a breach lets a player tune every wall against a faction's standing, which turns the political layer into a spreadsheet. The exact price is shown on the results screen, after the consequence is known. The number that moves standing is unchanged: collateral alone moves standing, as above. This is presentation, so the preview wording can change without a rule change.

## Current accounting (2026-12-19)

[ADR 0035](0035-mission-consequences.md) supersedes the earlier implementation notes on gunfire and cover-ups. Count one point for a round with shots or two with any blast. Each injured civilian adds one point, doubled for press. The final round still incurs applicable event charges. A mission ending in round six completes inside the grace period. Disclosure affects district heat at debrief. Under [ADR 0038](0038-campaign-pressure.md) witness disclosure also lowers city secrecy. The press threshold drops from 6 to 4 at 70 secrecy and to 0 at public knowledge. Scrutiny bands stay fixed.
