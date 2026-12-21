# Soldiers

[Design guide](README.md) · [Campaign](campaign.md) · [Knack catalogue](knacks.md) · [Rules and tests](implemented.md#squad-and-headquarters)

The roster, rescue, Aim, Toughness, mode proficiency and earned knacks are playable. [ADR 0037](../decisions/0037-campaign-soldiers.md) defines this subset of the [wider progression design](../decisions/0029-soldier-progression.md). Values are tunable.

## In the campaign

**B** opens the roster. Hire a green agent for 40 funding without spending the day. Four agents start ready, with space for two more. S1 to S4 identify today's first four ready agents in joining order. A smaller squad can still answer a case. With an empty roster and less than 40 funding, headquarters offers [Senate aid](../decisions/0038-campaign-pressure.md). Accept one rookie immediately for −3 Senate standing and the next victory payment, or wait for a regular hire.

A downed agent holds their cell but cannot see or complete objectives. They bleed out after three of their own skipped turns. Further lethal damage can kill them sooner. Stabilising from melee reach costs 2 AP. Normally the patient wakes at 1 HP after three more skipped turns. A [Medic](knacks.md#playable) wakes them immediately.

A win saves anyone still down. A loss leaves them behind. Standing survivors return even after a failed contract. Everyone who went down and came home needs two days of recovery. An agent wounded on day 1 misses days 2 and 3 and returns at full HP on day 4. Death permanently removes the agent.

Debrief awards growth once to returning agents and reports gains after caps, along with recovery or loss. A restart discards pending progress.

## Stats

Recruits start at zero. These two stats grow through field work. AP and initiative stay fixed.

| Stat | Does | Grows from | Cap |
| --- | --- | --- | --- |
| Aim | Adds to every shot's hit chance, shown as its own line in the preview | Shots that hit a standing enemy (+1 per 2 hits, at most +4 a mission) | +30 |
| Toughness | Adds to max HP | Missions survived (+1 each) | +10 |

A qualifying hit damages a standing enemy. Reactions and strays count toward Aim. One unpaired hit carries forward until a mission or career cap discards excess credit. Melee, misses and damage to civilians, allies or property earn nothing.

With the same carbine in half cover, a recruit’s Standard chance is 75 − 20 = 55%. A veteran at the Aim cap reaches 75 − 20 + 30 = 85%. Full Toughness raises starting HP from 10 to 10 + 10 = 20.

## Mode proficiency (Phase 4A)

Every agent starts with zero in Quick, Aimed and Guard. A direct hit that damages a standing enemy earns one percentage point in the mode used. Guard earns credit when the reaction hits. Standard shots improve general Aim alone. A stray that hits another enemy still counts toward Aim but gives no mode credit.

Each mode can gain up to two points per mission and ten over a career. The debrief shows the gain followed by the new total, for example **Guard +1 (3/10)**. Headquarters shows the three current bonuses for each agent, including reserves. Only returning agents keep gains. A restart discards all pending credit.

Apply the matching bonus alongside Aim before the 5–95% limit. An agent with Aim +3 and Quick +2 has a Quick chance of 55 + 3 + 2 = 60% in the open at optimal range. With Guard +1, the same agent has a reaction chance of 75 + 3 − 15 + 1 = 64% under the same conditions. Aimed can hit the ceiling in the open, so its bonus matters most when other modifiers reduce the chance.

## Knacks (Phase 4B)

Open **B → Knacks** or press **Right** at headquarters to see progress. **Left** returns to the roster. Each agent keeps the first three knacks they earn. The deed that reaches its threshold first takes the last slot, even if two milestones occur on the same mission. If the same hit completes both Deadeye and Anatomist with one slot left, the rarer Anatomist milestone takes priority. A returning agent gets the new ability at debrief and uses it automatically on their next deployment.

The [knack catalogue](knacks.md) lists each playable ability, its milestone and effect, followed by proposals and early ideas.

Deeds keep counting beyond the mode proficiency limits. If an agent starts a mission with three Quick hits and scores three more, they reach 3 + 3 = 6 for Quickdraw while gaining at most two Quick percentage points. Strays and independent evacuations give no knack credit. A restart discards pending deeds.

## Principles

These goals include the wider design for staff and mental exposure.

- **You get better at what you do,** as in X-COM: Apocalypse. No menus and no class picker: a soldier's role comes from how the player used them.
- **Veterans clearly outgrow the enemies they started against.** Clement, 2026-12-17: enemies feeling weaker over time is fine, because it feels earned. New threats stay hard because they come as new kinds with new rules, not as bigger numbers (see [Fun to the end](narrative/campaign-structure.md#fun-to-the-end)).
- **Growth also comes as verbs.** Besides stats, soldiers earn knacks: new things they can do.
- **Personal histories.** Follow individual soldiers across deployments. The [original headquarters proposal](../decisions/0017-headquarters-and-outposts.md) models scientists and engineers as salaried pools.
- **The veteran is the most capable and the most fragile.** Contact with the horror teaches fastest and wears soldiers down (mental exposure, its own ADR later).

## Recruits, wounds and death

The [campaign rules above](#in-the-campaign) cover hiring, recovery and permanent loss. The following extensions remain proposals.

- **Backgrounds.** A former Pax Mutual officer, Caisson diver, Amarant orderly or garden-district marshal could start closer to a relevant knack.
- **Reflex.** The proposed third stat adds initiative for Guard hits at one point per two hits, up to two per mission and six over a career. The comparison with veteran initiative in [ADR 0029](../decisions/0029-soldier-progression.md) assumes this change.
- **Catch-up through research.** The proposed [Training doctrine project](research.md#starting-projects-6) doubles credit below half a stat’s cap. For Aim, 15 points would take 15 qualifying hits instead of 30. At an assumed four hits per mission that is four missions instead of eight. The design keeps training in the field.

## Open

- Whether a later project should let recruits start with some stats (for example a licensed Pax Mutual academy secondment).
- Whether AP grows too (proposed no: longer turns).
- Unlearning a knack to make room for another (perhaps at the Amarant clinic).
- Whether backgrounds carry politics, such as an ex-Pax officer who still reports to Pax Mutual.
- Ranks or titles for flavour only.
- Mental exposure's rules (separate ADR).
