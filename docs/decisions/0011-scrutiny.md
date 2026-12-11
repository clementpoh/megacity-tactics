# 0011: Scrutiny, the public attention that ordinary chaos draws

- Status: proposed
- Date: 2026-12-11

## Context

ADR 0010 decided that only horror events make witnesses, and that ordinary chaos (fire, floods, electrified streets) should "draw attention" instead, without saying how. The design used "attention" in two senses:

- Public and media interest after visible chaos (ADR 0010, tactical.md).
- The sleeper's attention: research "draws the horror's attention", energy cells carry an "attention cost", and the earlier civilization's world was hollowed out by it (story.md, world.md).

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
- Worked example: a water main burst (+2), a fire burning 3 rounds (+3) and an 8-round mission (8 - 6 = +2) total 7, which is High. Three witnesses at a base cost of 10 cost 3 × 10 = 30 at Low and 3 × 10 × 2 = 60 at High.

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
- Whether the senate budget vote reads city-wide scrutiny.
