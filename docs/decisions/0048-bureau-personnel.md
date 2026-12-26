# 0048. One personnel system for the Bureau

- Date: 2026-12-20
- Status: Accepted design direction. A first payroll was built 2026-12-24. The recruitment economy, training schedule and treatment variants are proposed for playtesting.

## Why

A scientist can be the most exposed person in the Bureau. An engineer may be the person the player most wants to send on a rescue. Anonymous staff counts cannot tell us who took a risk, whose absence delayed the work or what became of a veteran after a career change. Giving only founders authored personal events would also remove much of the story as the original squad dwindled.

## Decision

- Give every professional employee a persistent identity. Founders use hand-selected entries in the same system as generated recruits. Both can build relationships, earn abilities, disappear, return and have individual endings. General administrative support can stay abstract. See [personnel](../design/personnel.md).
- Separate profession, expertise, field certification and today's assignment. A certified specialist can take an ordinary squad place under direct player control. A deployment replaces headquarters work for that period. Restore normal duties automatically when eligible. Do not require a daily staffing round.
- Use Strength, Aim, Reflex, Toughness and Resolve with visible, bounded starting variation and common ceilings. Expertise comes from practice and training in specific disciplines. There is no general Intellect multiplier. Preserve earned knacks and the common AP budget, apart from [Veteran AP training](0037-campaign-soldiers.md#veteran-ap-training).
- Keep the equipment slots fixed (seven since helmets, six when this was written). Strength mitigates movement costs for burdens, including a carried colleague. Anyone able to act can attempt a rescue. No item weights, extra slots or absolute Strength requirement.
- Distinguish temporary stress, persistent exposure and an active connection. Resolve helps with distress. It cannot guarantee safety. Apply the same principles to field and laboratory contact. Retain [0039](0039-founding-squad-and-recovery.md)'s dependable cure and career continuity.

## What this changes

This replaces the anonymous professional pools in [0017](0017-headquarters-and-outposts.md) and [0029](0029-soldier-progression.md), the latter's identical starts and field-only development, and the assumption in [0024](0024-equipment-and-loadouts.md) that bulk costs are identical for everyone. Keep the fixed slots, growth by use and the authored six-person opening. Each recruit can reach the same ceilings through the same opportunities. No private potential rolls.

The [current campaign](0037-campaign-soldiers.md) still uses its soldier roster, deployment of up to six ready agents, training by deeds and [Senate aid](0038-campaign-pressure.md). The existing [heat organ study](../design/research.md#heat-organ-study) still records laboratory exposure. Preserve the rules of earlier journals. Do not invent a patient for a legacy lab entry.

## Campaign personnel

Keep the four prototype starters and current offer rotation. [Personnel files](../design/personnel.md#playable-files) reconstruct pre-service facts from the campaign seed and service ID. Treat the v1 tables, draw order, residential address order and prototype seed as journal data. Preserve the old generator if a future version changes established facts. Keep personnel draws independent of city and battle rolls.

Each new applicant splits two points between Strength and Resolve and receives one tactical bonus. Draw from Aim +3, Toughness +1 and Reflex +1 with one extra entry for prior experience. The lift and ward jobs favour Toughness, dispatch and power work favour Reflex, and water inspection and sound archiving favour Aim. The four hand-picked prototype starters keep their historical combat values and split three points between Strength and Resolve. This preserves opening missions and existing recordings. These are trial exchanges. Strength and Resolve have no gameplay effect yet. Reflex affects initiative from the first activation and [grows in the field](0029-soldier-progression.md#reflex-2026-12-25) since 2026-12-25.

## Personal rescues and service history

A procedural recruit should be able to change who matters on a mission. Use one introductory call to make that visible early. The first new hire queues a rescue at the previous employer. Use the next daily incident slot when that ward is free, with the ordinary deadline, stance, outside response and political consequences. Keep existing incidents and closures intact. The Caisson call uses the maintenance tunnels. Later rescue calls can name a matching employee's reference or childhood friend without changing where the case occurs. Keep one target per call and retire the individual connection from this selection after resolution or expiry.

Open squad review when more than four agents are ready, on explicit request or for a named rescue. Commit one to six distinct, ready service IDs in deployment order under the [deployment limits](../design/soldiers.md#deployment-size). Validate the entire choice before spending the incident or drawing a mission seed. Cancelling leaves the campaign unchanged. In the tunnels a deployed former employee can identify the service lift from the opening plan. This marker grants no sight, access privilege or change to movement.

Use the ordinary staff rescue objective. Credit the outcome to the team and record whether the linked employee was deployed. Record unconfirmed and locally handled outcomes separately. Keep the dated service entries even after roster loss. Keep each employee’s original service ID when the same deployment slot passes to someone else.

Journal v15 adds appointments to the [v14 civilian health rules](0028-rules-consistency-fixes.md#implementation-status). Older hires keep zero tactical bonuses and their original incident schedule. Record the chosen service IDs and the linked employee on current dispatches. Reconstruct contact names, cases and service entries from the campaign and validate the assignment and tactical hashes on restore. Standalone tactical recordings carry the deployed soldiers. The names of their contacts are campaign information.

## Institutional progression and relationships

The [personnel roadmap](../design/personnel.md#personnel-roadmap) brings field practice, personal history, Bureau knowledge and professional careers together. A deed may explain a personal memory and count once towards an individual's field milestone. Shared knowledge does not consume a knack slot. Instruction belongs to professional work. Keep these consequences visible through the ordinary briefing, squad selection, files and debrief, following the Pax playtest.

Agreed direction, 2026-12-21. Veterans can accumulate expertise, knacks and trusted colleagues at the same time. Making their combined advantages essential would make a late loss hard to recover from. Keep confirmed findings, completed research and access to instruction with the Bureau. Give later applicants credible experience and prior acquaintances, common ceilings and a route to useful work even if every founding employee is gone. Retain the researched catch-up rule in [0029](0029-soldier-progression.md).

Use [shared memories](../design/relationships.md) to explain trust through specific actions. A relationship can be one-sided. Avoid daily upkeep, permanent bonuses for pairing veterans and penalties for choosing a different team. The first playable effect is an offer to help on a later rescue involving the helper’s contact. Show one available volunteer, choosing the most recent qualifying case and then the lowest service ID. Leave the suggested team unchanged.

At debrief, record each successful stabilisation once per helper and patient pair per case. For a named rescue, credit a direct order only when the target reached an exit and the rescue succeeded. Automatic recovery and indirect evacuations identify no helper. Show the same entry in both files using permanent IDs from the deployment and the contact's record. If both employees survive, the beneficiary trusts the helper, even if the beneficiary stayed at headquarters. This grants no extra field progress. Restarting an attempt discards its events.

Service commendations, 2026-12-23. Derive each ribbon once from filed service entries, preserving the first qualifying day and site. First Responder recognises stabilising three distinct colleagues by permanent ID. Lifesaver recognises either stabilising a colleague who returned from that case or directly evacuating a named contact. Veteran recognises ten returns from deployment, including failed cases. Credit only the actor, independently of trust. Preview new ribbons at debrief and keep them in personnel files and service records after a loss. The ribbons require no separate journal entry.

On 2026-12-26 we tied a second uncanny slot to the same ten filed returns. The agent must still earn the ability. Starting on day 15, the late replacement benchmark, generated field applicants bring [one ordinary knack from prior work](../design/knacks.md#how-many-each-agent-keeps). It counts towards three. Keep the original founders, fees, aid terms, draw order and stat bonuses unchanged. Show the knack before hiring. Journal v72 marks appointments using this rule so previously hired staff keep their original records across upgrades.

The [HQ memorial](../design/personnel.md#recognition-and-the-memorial) opens the original service record for each permanent loss. Show the last verified act of help when one exists. Under [0039](0039-founding-squad-and-recovery.md), keep missing and recovering employees in their own cases. A failed civilian rescue cannot establish a death.

Campaign journal v15 includes assistance in battle hashes. Validate v2–14 attempts against their original hashes before upgrading. Reconstruct help only where replayed orders and identities establish it. Standalone tactical recordings store the starting hash and orders. Assistance begins after dispatch.

## Still to test

Check whether players recognise the volunteer’s reason after several unrelated cases. Test tactical viability separately from the cost of rebuilding. Add mentorship through professional courses when instruction exists. Leave shared knacks outside the initial trust trial.

[Recruitment and training](../design/recruitment.md) gives one playable-on-paper budget, course schedule and staffing plan. [Exposure](../design/personnel.md#stress-exposure-and-compromise) sets out how to test controlled adaptation. Prices, starting ranges, Strength relief, professional knack slots, staffing limits and which manifestations treatment can preserve are open.

## Payroll, 2026-12-24

Proposed and built. The first professionals the Bureau can employ, with the smallest version of the [recruitment trial](../design/recruitment.md). Every number is a placeholder.

| Profession | To sign | A week | What each one does |
| --- | ---: | ---: | --- |
| Engineer | 45 | 3 | The Bureau's own projects and copied gear take a day less |
| Scientist | 60 | 4 | Creature studies and new technology take a day less, and laboratory work causes 2 less spread |
| Medic | 45 | 3 | One agent wounded on each case is back a day sooner |

- **A person, not a number.** One applicant for each profession at a time, with a name, a past and a permanent file number from P001. The seed and the file number fix who they are, as they do for agents. Applicants change every three days. Someone who has left does not apply again.
- **Posts.** Each Quarters has room for three, so Quarters built below the house now have a use. Field agents keep their own six places.
- **Effects.** They add up, and no project takes less than a day. A project keeps the date it was given when someone joins or leaves. There are no daily assignments.
- **Pay.** Wages build up in sevenths and are paid every seventh day with the [rent](0017-headquarters-and-outposts.md#amendment-2026-12-24-leases-in-play-proposed-built). Letting someone go stops future pay, and what they have earned is still due. The bill can put the Bureau in debt, and nobody leaves because of it.
- **Field agents draw no wage.** The trial budget gives them 2 a week. Charging it would take money from every campaign, including those that never hire anyone, so it waits for a decision.

Professionals cannot deploy yet. Field certification, courses, mentors, and exposure recorded against the person who did the work remain as designed above.
