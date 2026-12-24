# 0022: Enemy gear and how the agency procures gear

- Status: faction issue accepted and built 2026-12-24, the rest proposed
- Date: 2026-12-13

## Context

ADR 0018 set the non-human roster: creatures escalate by kind, not stats. Clement pointed out (2026-12-13) that in X-COM enemy equipment changes too, and asked whether the agency can also procure gear legitimately. [Story](../design/narrative/story.md#research-and-technology) already says factions own human tech that the agency can license, trade for or steal, and that selling horror-derived tech spreads the horror.

## Decision (proposed)

Agreed in principle by Clement on 2026-12-13. The details are in `docs/design/enemies.md`, "Enemy gear".

- **People escalate by gear, creatures by kind.** Gear changes for human and half-human enemies only. One exception (ADR 0021, amended 2026-12-17): a turned Window keeps what the person was carrying and uses it badly. The horror never issues gear; Windows carry whatever the district's people carry.
- **Three sources of enemy gear:** faction issue (grows with that faction's power), the black market (what the agency sells comes back in enemy hands), and horror-derived kit in acts 2 and 3.
- **Every gear step adds a verb.** No damage-only tiers, in keeping with "Fun to the end".
- **The agency procures gear by license or purchase, by trade, or by theft or capture,** each with its own cost: funding and standing with supply that can be cut, findings that leak the truth, or no resupply and evidence against the agency.

## Options considered

- **X-COM-style damage tiers** (pistol, rifle, heavy) for enemies: familiar, but it is stat escalation, which "Fun to the end" rules out.
- **No enemy gear change:** simplest, but it loses the loot that feeds research and the link between the economy and the fight.

## Consequences

- Units need loadouts before any of this can be built; today every unit has the same melee attack. Each gear verb (smoke, breaching, electrifying, jamming) is a rule change with its own ADR when built.
- The city layer needs a record of what the agency has sold, so the black market can pass it on.

## Amendment (2026-12-24): faction issue, first version

Clement asked for "faction gear that improves over time" on 2026-12-24. The record above does not say who equips whom, or when, so Claude proposed the choices below and Clement agreed to them the same day. The numbers are placeholders.

- **The employer pays.** The faction on the worst terms with the raided place hired its patrol (never the Senate), the rule [ADR 0027](0027-unconscious-bleeding-out-and-captives.md) already uses for captives. The employer is fixed at launch, so a retry meets the same patrol.
- **The campaign day sets the grade.** Days 1 to 5 keep the one street pistol. From `HOUSE_DAY` (6) the gunman has the employer's kit. From `FULL_DAY` (14) the whole patrol wears the employer's protection. The city announces each change. The record above says gear grows with a faction's power, but the campaign has no such number, so the day stands in for it.
- **Four kits, one verb each.** Pax and Panorama drill their people: they keep the last shot for Guard and hold a lane when they only hear the squad. Skyward and the Reserve hand out marksman rifles. Wellspring, Watershed and Amarant hand out sealed suits, which ignore live water. Caisson hands out plate, which resists shoves and slows the wearer. Every item is one the agency already has ([ADR 0024](0024-equipment-and-loadouts.md)).
- **Still one gun on a patrol.** A second gunman from day 14 was built and measured. The scripted squad then lost 34% of its missions from day 14, against 6% with one street pistol and 20% as built, so it was taken out ([results](../design/playtests/campaign-results.md#better-equipped-patrols-on-2026-12-24)).
- **Scripted cases keep their own enemies:** the opening, the grafts, the Early Ward, the Third Shift, Two Taps and the standalone trials. So do dispatches saved by an earlier version.
- **Vests are a number without a verb.** They come with the last grade for the employers whose verb is a gun or a drill. This bends the rule above that better numbers never come alone.

Not built: the black market, horror-derived kit, smoke, breaching charges and jammers, picking up or bringing home enemy gear, and gear that follows a faction's power.
