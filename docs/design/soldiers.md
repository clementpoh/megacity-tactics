# Soldiers

Provisional (ADR 0029, proposed; model chosen by Clement "for now" on 2026-12-17). How the agency's soldiers differ, how they grow, and what is lost when they fall. Every number here is a tunable placeholder.

## In the campaign

[ADR 0037](../decisions/0037-campaign-soldiers.md) records the playable subset and all tuning values. **B** opens the roster. Hire a green agent for 40 funding without spending the day. Four agents start ready, with space for two more. S1 to S4 identify today's first four ready agents in joining order. A smaller squad can still answer a case. With an empty roster and less than 40 funding, headquarters offers [Senate aid](../decisions/0038-campaign-pressure.md). Accept one rookie immediately for −3 Senate standing and the next victory payment, or wait for a regular hire.

Click a bleeding ally within melee reach to stabilise them for 2 AP. The countdown follows that ally's own skipped turns. A win saves anyone still down. A loss leaves them behind. An agent who went down on day 1 and came home misses days 2 and 3, then returns at full HP on day 4 with earned stats intact. A dead agent never returns.

Aim, toughness and mode proficiency grow at debrief. The report lists actual gains after caps, along with recovery or loss. The rest of this document describes the wider design, including proposals for reflex, backgrounds, knacks and research.

## Mode proficiency (Phase 4A)

Every agent starts with zero in Quick, Aimed and Guard. A direct hit that damages a standing enemy earns one percentage point in the mode used. Guard earns credit when the reaction hits. Standard shots improve general Aim alone. A stray that hits another enemy still counts toward Aim but gives no mode credit.

Each mode can gain up to two points per mission and ten over a career. The debrief shows the gain followed by the new total, for example **Guard +1 (3/10)**. Headquarters shows the three current bonuses for each agent, including reserves. Only returning agents keep gains. A restart discards all pending credit.

Apply the matching bonus alongside Aim before the 5–95% limit. An agent with Aim +3 and Quick +2 has a Quick chance of 55 + 3 + 2 = 60% in the open at optimal range. With Guard +1, the same agent has a reaction chance of 75 + 3 − 15 + 1 = 64% under the same conditions. Aimed can hit the ceiling in the open, so its bonus matters most when other modifiers reduce the chance.

## Principles

- **You get better at what you do,** as in X-COM: Apocalypse. No menus and no class picker: a soldier's role comes from how the player used them.
- **Veterans clearly outgrow the enemies they started against.** Clement, 2026-12-17: enemies feeling weaker over time is fine, because it feels earned. New threats stay hard because they come as new kinds with new rules, not as bigger numbers (see [Fun to the end](story.md#fun-to-the-end)).
- **Growth also comes as verbs.** Besides stats, soldiers earn knacks: new things they can do.
- **Soldiers are people; staff are pools.** Scientists and engineers stay salaried pools (ADR 0017). Soldiers are the individuals whose stories the player follows.
- **The veteran is the most capable and the most fragile.** Contact with the horror teaches fastest and wears soldiers down (mental exposure, its own ADR later).

## Stats

Three, each shown on the soldier's card:

| Stat | Does | Grows from | Cap |
| --- | --- | --- | --- |
| Aim | Adds to every shot's hit chance, shown as its own line in the preview | Shots that hit a standing enemy (+1 per 2 hits, at most +4 a mission) | +30 |
| Reflex | Adds to initiative | Watch shots that hit an enemy (+1 per 2, at most +2 a mission) | +6 |
| Toughness | Adds to max HP | Missions survived (+1 each) | +10 |

- Hits on civilians, the squad, down units or the map teach nothing.
- AP never grows: every soldier keeps the same pool, so turns stay short and comparable.
- Gains appear at the debrief, never mid-mission.
- Recruits start at 0 in every stat. No hidden rolls.

With the same carbine, a capped veteran hits a target in half cover 85% of the time where a recruit hits 55%, takes 7 pistol hits to go down instead of 4 (20 HP against 10), and acts before every prototype enemy. In the open both are near the 95% clamp (95% against 75%), so no shot is ever certain. Working in ADR 0029.

## Knacks (Phase 4B)

Open **B → Knacks** or press **Right** at headquarters to see progress. **Left** returns to the roster. Each agent keeps the first three knacks they earn. The deed that reaches its threshold first takes the last slot, even if two milestones occur on the same mission. If the same hit completes both Deadeye and Anatomist with one slot left, the rarer Anatomist milestone takes priority. A returning agent gets the new ability at debrief and uses it automatically on their next deployment.

The [knack catalogue](knacks.md) lists each playable ability, its milestone and effect, followed by proposals and early ideas.

Deeds keep counting beyond the mode proficiency limits. If an agent starts a mission with three Quick hits and scores three more, they reach 3 + 3 = 6 for Quickdraw while gaining at most two Quick percentage points. Strays and independent evacuations give no knack credit. A restart discards pending deeds.

## Recruits, wounds and death

- **Recruits** come from a small rotating list at headquarters and cost funding. Each has a background that gives a head start toward one knack: an ex-Pax Mutual officer, a Caisson diver, an Amarant orderly, a garden-district marshal (placeholders).
- **No training room.** Soldiers grow only in the field.
- **Catch-up is researched** (Clement, 2026-12-17). The starting project **Training doctrine** makes green soldiers learn faster: while a stat is below half its cap, each qualifying deed counts double. A recruit then needs 15 hits instead of 30 to reach +15 aim: about 4 missions instead of 8, at a guessed 4 hits a mission. It is starting project S6 in the [research web](research.md).
- **Wounds cost days, not growth.** A soldier saved from bleeding out (ADR 0027) sits out some days and keeps every stat and knack.
- **Death is permanent,** with everything the soldier had earned.

## Open

- Whether a later project should let recruits start with some stats (for example a licensed Pax Mutual academy secondment).
- Whether AP grows too (proposed no: longer turns).
- Unlearning a knack to make room for another (perhaps at the Amarant clinic).
- Whether backgrounds carry politics, such as an ex-Pax officer who still reports to Pax Mutual.
- Ranks or titles for flavour only.
- Mental exposure's rules (separate ADR).
