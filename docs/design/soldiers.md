# Soldiers

[Design guide](README.md) · [Campaign](campaign.md) · [Knack catalogue](knacks.md) · [Rules and tests](implemented.md#squad-and-headquarters)

The roster, rescue, Aim, Toughness, Reflex, mode proficiency, [Veteran AP training](#veteran-ap-training) and earned knacks are playable. [ADR 0037](../decisions/0037-campaign-soldiers.md) defines this subset of the [wider progression design](../decisions/0029-soldier-progression.md). Values are tunable.

## In the campaign

**B** opens the roster. Hire a green agent for 40 funding without spending the day. The ordinary campaign starts with four ready agents and space for two more. The [connected opening](opening-chapter.md#play-the-connected-campaign) starts the city clock with up to four founders. Ren and Cass are the first two applicants. S1 to S6 show the ready agents in joining order. Squad review opens when more than four are ready or a personal rescue comes in. Use **Dossier → Choose squad** to review any ordinary case. Select one to six ready people in deployment order. See [A call from the tunnels](personnel.md#a-call-from-the-tunnels). With an empty roster and less than 40 funding, headquarters offers [Senate aid](../decisions/0038-campaign-pressure.md). Accept one rookie immediately for −3 Senate standing and the next victory payment, or wait for a regular hire.

**Names and portraits.** The six founders have their own names and portraits. Regular files 0001 through 0048 each have a distinct first name and portrait. From file 0049 onward, repeated first names include the service number in squad lists, starting with “Mara 49”. Applications can skip file numbers when the day advances.

An applicant keeps the same face from their first offer through squad review, duty, debrief, recovery and the memorial. Reordering the team changes the slot number. New hires get unused faces first. Once all 48 have served, the Bureau reuses faces from closed files before those of current or missing colleagues. The assignment follows the service record and survives reloading.

A downed agent holds their cell but cannot see or complete objectives. They bleed out after three of their own skipped turns. Further lethal damage can kill them sooner. Stabilising from melee reach costs 2 AP. Normally the patient wakes at 1 HP after three more skipped turns. A [Medic](knacks.md#playable) wakes them immediately if they have a tile to themselves. A carried patient can be stabilised but must be set down before waking.

Extraction and field recovery bring agents home even on a failed contract. On contested ground a living colleague left behind becomes missing. The roster lists their last district. On the next dispatch there, **O** cycles to the oldest open case as well as the objective. Carry the patient out or recover the field. Leaving them again keeps the case open. A confirmed death closes it permanently.

A recovered colleague keeps their service ID and pre-mission skills. They return in original joining order even when replacements have filled the hiring limit. They earn no practice for the rescue mission. Everyone who went down and came home needs two days of recovery. The [clinic outpost](campaign.md#staff-and-outposts) takes a day off for everyone, and each medic takes a day off for one agent. An agent wounded on day 1 misses days 2 and 3 and returns at full HP on day 4. Death permanently removes the agent.

**Field team.** The debrief shows portraits in deployment order with each agent’s outcome, recovery time and actual gains after caps. Gold Knack icons mark new awards. A fraction beside an icon shows progress towards the next threshold. A helper’s row names the colleague they stabilised or the person they guided to safety. A missing colleague from an earlier case has a separate search result.

Filing awards growth once to returning agents and records [who helped whom](relationships.md#what-the-player-sees). Restarting discards pending progress.

## Stats

New applicants start with +3 Aim, +1 Toughness or +1 Reflex. Ren and Cass start without a bonus. Aim, Toughness and Reflex grow through field work. Veterans can [train their AP](#veteran-ap-training). Open **File** to see all [five attributes](personnel.md#playable-files).

| Stat | Does | Grows from | Cap |
| --- | --- | --- | --- |
| Aim | Adds to every shot's hit chance, shown as its own line in the preview | Shots that hit a standing enemy (+1 per 2 hits, at most +4 a mission) | +30 |
| Toughness | Adds to max HP | Missions survived (+1 each) | +10 |
| Reflex | Adds to initiative, so the agent acts earlier in the round | Guard shots that hit a standing enemy, and enemy melee attacks that miss the agent (+1 per 3 of either, at most +1 a mission) | +3 |

A qualifying hit damages a standing enemy. Reactions and strays count toward Aim. One unpaired hit carries forward until a mission or career cap discards excess credit. Melee, misses and damage to civilians, allies or property earn nothing.

With the same carbine in half cover, a recruit with zero Aim has a Standard chance that is 75 − 20 = 55%. A veteran at the Aim cap reaches 75 − 20 + 30 = 85%. Full Toughness raises starting HP from 10 to 10 + 10 = 20.

One or two quick reactions carry over to the next mission, like the unpaired hit for Aim. The Reflex cap includes the +1 that some applicants start with. The fastest enemy has initiative 8 and ties go to the squad, so at the cap the first five places act before it and the sixth, at 4 + 3 = 7, does not.

## Deployment size

**Ordinary cases allow six.** Larger operations remain proposals. The mission sets how many can go. The roster tells you who can go today. Show both at dispatch. Count a field-certified specialist in the same way as any other agent.

| Operation | Places | What the player decides |
| --- | ---: | --- |
| Ordinary case | Up to 6 | Take the available team or hold people back for other duties. Keep early cases viable with four. |
| Major operation | Up to 8 | Use extra hands where the site has simultaneous demands, such as two evacuation routes. |
| Exceptional operation | Up to 12 | Plan for two squads of up to six on one map, with separate entry points and responsibilities. |

An operation can proceed below capacity. The Bureau still needs to employ the people it sends. [Hiring and funded posts](recruitment.md#growing-the-bureau) determine how large a roster the player can sustain. The [matched trial](playtests/campaign-results.md#four-five-or-six-agents) covered four through six only. The larger operations need their own maps and playtests.

**Where they start.** The squad enters in pairs with a gap between everyone. Whoever acts first stands at the front and the slowest bring up the rear, so a point of Reflex can move someone forward. Nobody starts where an enemy is already looking. The Morning Shift keeps its own positions.

## Founders and missing agents

A new campaign opens with [four founding colleagues](opening-chapter.md#the-founding-squad) on one search, and two more are the first to apply (proposed). Everyone can come home. Their backgrounds are authored. Names, appearance, skills, relationships and outcomes can vary. [ADR 0039](../decisions/0039-founding-squad-and-recovery.md) retains individual service records through [absence, capture, rehabilitation and return](recovery.md#a-missing-persons-case). Recovered agents can return to duty. A confirmed death is permanent. The empty lift, first filing and inspector rescue are playable. Renaming and reclamation remain planned.

## Veteran AP training

File ten returns to become a Veteran. From the next deployment, train by spending AP in a single turn and coming home. A failed case still counts if the agent returns. Each qualifying mission advances the current stage once, regardless of how many turns qualify. Progress appears at debrief and in the personnel file.

| Stage | Spend in one turn | Further qualifying returns | AP maximum | AP per fresh turn |
| --- | --- | ---: | ---: | ---: |
| Newly recognised Veteran | — | 0 | 6 | 4 |
| Endurance I | More than 4 AP | 3 | 7 | 4 |
| Endurance II | At least 6 AP | 3 | 8 | 4 |
| Conditioning | At least 6 AP | 5 | 8 | 5 |

The earliest possible completion is return 10 + 3 + 3 + 5 = 21. For example, save 2 AP and take a fresh 4 to spend 6 in one turn. Spending 3 on each of two turns gives no credit. Delay keeps the same turn and spending total. A tonic can fund qualifying actions. A flash penalty and a partner acting out of turn give no credit. Restarting discards pending progress.

The bonuses apply from the next dispatch, including the opening turn. A conditioned Veteran carrying 2 AP receives 5 more for 7. With 4 left they reach the cap of 8 instead. Training takes no Knack slots and requires no extra orders at headquarters.

## Mode proficiency (Phase 4A)

Every agent starts with zero in Quick, Aimed and Guard. A direct hit that damages a standing enemy earns one percentage point in the mode used. Guard earns credit when the reaction hits. Standard shots improve general Aim alone. A stray that hits another enemy still counts toward Aim but gives no mode credit.

Each mode can gain up to two points per mission and ten over a career. The debrief shows the gain followed by the new total, for example **Guard +1 (3/10)**. Headquarters shows the three current bonuses for each agent, including reserves. Only returning agents keep gains. A restart discards all pending credit.

Apply the matching bonus alongside Aim before the 5–95% limit. An agent with Aim +3 and Quick +2 has a Quick chance of 55 + 3 + 2 = 60% in the open at optimal range. With Guard +1, the same agent has a reaction chance of 75 + 3 − 15 + 1 = 64% under the same conditions. Aimed can hit the ceiling in the open, so its bonus matters most when other modifiers reduce the chance.

## Knacks (Phase 4B)

Open **B → Knacks** or press **Right** at headquarters to see progress. Use **Right** to move through Combat, Fieldwork, Streetcraft, Movement, Rescue, City, Uncanny and the Pairs pages. **Left** goes back towards the roster. Each agent keeps three ordinary knacks, including a [job skill for applicants from day 15](knacks.md#how-many-each-agent-keeps). Agents start with one uncanny slot and gain a second after ten returns. The deed that reaches its threshold first takes the last slot, even if two milestones occur on the same mission. If the same hit completes both Deadeye and Anatomist with one slot left, the rarer Anatomist milestone takes priority. A returning agent gets the new ability at debrief and can use it on their next deployment.

The [knack catalogue](knacks.md) lists all 55 abilities with their milestones and effects. Five belong to pairs and use no individual slots.

Deeds keep counting beyond the mode proficiency limits. If an agent starts a mission with three Quick hits and scores three more, they reach 3 + 3 = 6 for Quickdraw while gaining at most two Quick percentage points. Strays and independent evacuations give no knack credit. A restart discards pending deeds.

## Principles

These goals include the wider design for staff and mental exposure.

- **You get better at what you do,** as in X-COM: Apocalypse. No menus and no class picker: a soldier's role comes from how the player used them.
- **Veterans clearly outgrow the enemies they started against.** Clement, 2026-12-17: enemies feeling weaker over time is fine, because it feels earned. New threats stay hard because they come as new kinds with new rules, not as bigger numbers (see [Fun to the end](narrative/campaign-structure.md#fun-to-the-end)).
- **Growth also comes as verbs.** Besides stats, soldiers earn knacks: new things they can do.
- **Personal histories.** Follow individual soldiers across deployments. The [original headquarters proposal](../decisions/0017-headquarters-and-outposts.md) modelled scientists and engineers as salaried pools. [ADR 0048](../decisions/0048-bureau-personnel.md) replaces those pools with individual staff. A [first payroll](campaign.md#staff-and-outposts) is playable.
- **The veteran is the most capable and the most fragile.** Contact with the horror teaches fastest and wears soldiers down (mental exposure, its own ADR later).

## Recruits, wounds and death

The [campaign rules above](#in-the-campaign) cover hiring, recovery and permanent loss. From day 15 a generated applicant brings one knack from their old job. The following extensions remain proposals.

- **Backgrounds.** A former Pax Mutual officer, Caisson diver, Amarant orderly or garden-district marshal could start closer to a relevant knack.

### Training doctrine

**Playable** as a [research project](research.md#what-you-can-research). S6 follows [ADR 0029](../decisions/0029-soldier-progression.md). After completion, each qualifying deed counts double towards a stat while it is below half its ceiling. Keep the mission limits. The Bureau retains the project after staff losses. It grants no qualification, extra course credit or second knack deed. Mentorship cannot multiply the award again.

For Aim, the accelerated rate ends at +30 ÷ 2 = +15. Starting at zero, two qualifying hits give 2 × 2 ÷ 2 = +2 Aim with doctrine or 2 ÷ 2 = +1 without it. At an assumed four hits each mission, the +4 mission limit permits reaching +15 in four missions with doctrine or eight without it. The [replacement trials](relationships.md#playtest-the-replacement-squad) should measure actual progress.

## Open

- Whether a later project should let recruits start with some stats (for example a licensed Pax Mutual academy secondment).
- How long trained Veterans spend on a turn and whether extra recovery makes losses too easy to avoid.
- Whether backgrounds carry politics, such as an ex-Pax officer who still reports to Pax Mutual.
- Ranks or titles for flavour only.
- Mental exposure's rules (separate ADR).
