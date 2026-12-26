# 0039. The founding squad, withdrawal and reclamation

- Date: 2026-12-20
- Status: Accepted design direction. The investigation and disappearance are playable in the standalone Morning Shift section. The Orchard Row evacuation remains available separately. **New Campaign** carries the opening through HQ, the inspector case, Two Taps, The Third Shift, The Returnees and The Early Ward. The later reclamation arc remains unbuilt. Chapter pacing, examples and tuning remain open for playtesting. [ADR 0054](0054-changed-worker.md) (2026-12-24) replaces the scripted loss of Tomas in every new campaign. Older campaigns keep the rules below.

## Context

During the hospital and tram exercises, the player wanted to secure evidence, send a wounded agent home, attempt two rescues and ask two institutions for help. A single order to leave the map makes those decisions mutually exclusive. Using victory alone to decide who comes home also loses the difference between a completed evacuation and control of the site.

The campaign opens with a search for five workers. Seeing a colleague return as an antagonist gives the squad a personal reason to keep looking. Establish the disappearance before the rescue order so every rescue the player attempts can succeed. A permanent, unknowable penalty for bringing someone back would encourage abandoning veterans.

## Decision

1. Open with [The Morning Shift](../design/opening-chapter.md). Six authored colleagues deploy together. One disappears during the tutorial and later opposes the squad. Their allegiance and ultimate fate remain open. Any further losses are avoidable. Preserve their service identities while letting the player rename them and shape their skills, relationships and fates. The five missing workers remain an independent lead.
2. Resolve the contract, the people who reached safety and control of the field separately. Allow [individual extraction](../design/recovery.md#leaving-the-section), carrying a downed colleague at a movement cost, and automatic recovery on a held field. A confirmed death is permanent. Keep a missing person's case open.
3. Several factions can assist concurrently under their own orders. Check availability, access, standing, interests and prior commitments for each. Disclose costs and conflicts before acceptance. Extra Bureau deployments require exceptional prior arrangements.
4. Keep one history for each missing person across later sightings, rescues, captivity and return. A compromised former agent can recur as an antagonist. Genuine survivors can also return. Show observations and allow investigation. Never announce a hidden diagnosis through the roster.
5. Make [reclamation](../design/recovery.md#reclamation) reliable once the necessary research, care and recovery are complete. A restored person keeps their career. A distinct creature wearing someone's appearance cannot establish what happened to the original. The distinction gives no licence to undo a successful cure.

## Opening and deployment sizes (2026-12-21)

This replaces the fully avoidable opening loss and the four-person limit after the tutorial. Script one disappearance before the player can attempt a rescue. Keep the founder missing and preserve their history. Tomas is the working name for the missing technician. A successful rescue or treatment stands, even if it changes the finale. No forced death, escape or second disappearance.

Six is the [ordinary limit](../design/soldiers.md#deployment-size). Five can return from the opening, with four ready if one needs treatment. A new hire can fill the sixth place while Tomas’s case remains open. Plan for up to eight on major operations and up to twelve in two squads of six on exceptional operations. Both larger formats need separate trials.

## Tomas and the inspection crew (2026-12-21)

*Replaced by [ADR 0054](0054-changed-worker.md) on 2026-12-24.* Tomas can be the final opponent if he is free to act and opposes the player’s chosen resolution. The sleeper remains the underlying threat. Preserve alternate confrontations and acknowledge which founders survived. His motives and the possibility of reconciliation are open.

This revises the earlier promise that all six could reunite through treatment. Reclamation still reliably restores a compromised person’s independent judgement. Ordinary recovered agents can return to service. Tomas may exercise that judgement by refusing to rejoin. Give the player evidence of his intentions before asking them to commit scarce resources on the assumption that he will return.

One of the five inspectors is beyond reach before the tutorial starts. Offer a [later rescue](../design/opening-chapter.md#the-missing-inspector) with its own outcome. The identity, testimony and timing in the chapter outline are trial material. Neither this rescue nor capturing Tomas is required for an ending.

## Connected opening prototype (2026-12-21)

Keep ordinary campaigns and both standalone exercises. A new [connected campaign](../design/opening-chapter.md#play-the-connected-campaign) shares the guided walk and fixed search checkpoint. The investigation has no branching mechanical outcome. Restart it at the platform until **Take command**. From that point campaign journal 17 records the opening choice and replays the search through the campaign dispatch boundary. Tactical recording 19 records the staffed search and the impact rules together. Earlier version 18 files keep the rules recorded in their layout. Keep service IDs and validate the vacant second badge before settlement.

Use the registry’s Amarant frontage at Orchard Row in Terrace ward as the host for the requested evacuation. Use the authored two-level map. Apply normal filing, growth and recovery once. Keep the gallery result, radio finding and filing in the case file. No city time passes before the player reaches HQ. Start recovery immediately so the two missed days are days 1 and 2. The first calls open after settlement and get the ordinary response window. This avoids penalising a player for learning the investigation or spending extra rounds on rescues.

Reserve one normal day-one call for J. Okoro at Caisson’s tunnels. A meal signature is available even without the optional radio. Track the rescue against Tomas’s record independently of his disappearance, squad survival and the four other inspectors. Only confirmed evacuation grants the testimony. Treat neglect and failed rescue as distinct unresolved outcomes. Keep Tomas out of recruit capacity, the memorial and routine district recovery. Ordinary additional losses use the existing field rules. The longer interview and confrontations beyond the first sighting remain design proposals.

## Title screen

Agreed 2026-12-22. Start at a dusk view of Daymark so the player can reach the founders without command-line flags. **New Campaign** reserves a fresh numbered slot for The Morning Shift. **Continue** uses the most recently modified campaign journal in `saves/`. **Load Campaign** lets the player choose one. Both validate the selected journal by replay before enabling autosave. A missing or rejected selection leaves the player at the menu.

Agreed 2026-12-24. **New Campaign** first shows a short briefing taken from the [spoiler-free introduction](../design/introduction.md): the city and its factions, how a campaign works, then the first file and the founders. It can be skipped. The slot is reserved when the player begins, so backing out leaves no save. The command line `--opening` start goes straight to the tram stop.

Settings and developer playtests can run without opening a journal. Preserve direct campaign, opening, standalone and replay commands for testing. See [persistence](0034-section-operations.md#persistence).

## Scope and consequences

The [investigation](../design/opening-chapter.md#playable-investigation) shares the Orchard Row map and tactical recording format. The conversation guides ordinary moves. Lead order and case notes are local to the introduction and confer no campaign knowledge. The lift scene separates the six-person investigation recording from a five-person search recording. The checkpoint keeps founder numbers stable and both stairs open. It disables the lift. Squad sight starts the evacuation order and earlier rescues count. The duty radio is optional. The report lists individual departures and the fate of anyone left behind. The separate evacuation exercise starts from its original state.

The playable baseline remains [0037](0037-campaign-soldiers.md) and [0038](0038-campaign-pressure.md). The ordinary start retains four starters. Both starts retain emergency hiring. New dispatches, The Last Tram and the five-person search allow individual extraction and a separate decision to finish. The first open case in a district returns as a patient on the next campaign deployment there. More complex leads and returns remain planned.

For the future campaign this decision replaces the group rally proposal and the assumption in [0027](0027-unconscious-bleeding-out-and-captives.md) that every downed agent left behind is permanently lost. It retains [0024](0024-equipment-and-loadouts.md)'s distinction between carried items and a recovered field. It settles the cure question in [0021](0021-windows-turning-and-shared-sight.md) for recoverable humans. While the sleeper's link remains active, the person cannot safely return to a family or squad.

Do not infer that every missing person becomes a Window, or that every recurring opponent follows ordinary Window behaviour. The [chapter trials](../design/opening-chapter.md#playtest-the-chapter) should work with only the scripted disappearance, with additional losses and after a wipe. Preserve the actual actor, carrier, item and recipient in replays and saves. A reload cannot duplicate an evacuee, collect a second favour or change someone's fate.

## The first sighting (2026-12-22)

[Two Taps](../design/opening-chapter.md#two-taps) follows the inspector case in the connected campaign. Preserve each inspector’s identity, evidence and last known status. Okoro’s testimony depends on rescue. A manifest and the lift log provide an independent route for replacement teams. Tomas opens a civilian escape route before trying to take the log. Give the squad time to follow him, secure the evidence and intervene. Preserve custody, evidence and the trail independently of evacuation success. An unanswered call can recur. No later appearance after a played sighting is assumed here.

Use the existing opening report and service history to derive the five records. Campaign journal 22 preserves older dispatch schedules before offering the new lead. Tactical recording 23 distinguishes the authored concourse and its lead from a routine evacuation at the same address. The lift feed makes Tomas visible behind glass. Keeping him outside the public floor lets the player follow or stop him without adding a squad seat or an escort objective.

## Below — The Third Shift

Carry the trace, ledger and custody from Two Taps into a [B42 rescue](../design/opening-chapter.md#below--the-third-shift) as route access, location knowledge and a change in Tomas’s behaviour. Keep an emergency route for a team with no leads. Respect custody and let a free Tomas act on the clock. Players can both save Das and secure the roll. A local readout preserves the discovery even if Tomas gets the original. Record confirmed evacuation or death even on a failed contract. No automatic diagnosis or return to service follows from a time stamp.

Campaign journal 25 keeps B42 out of previous dispatch histories. Tactical recording 26 stores the starting leads so that the entrance, gate and staff gallery replay consistently.

## The Returnees

After filing B42, deliver one [ward report](../design/opening-chapter.md#the-returnees). Allow two further city days with the original roll and three otherwise. The delay is provisional. Choose the account from confirmed rescues, even if the mission failed. Use a separate incident if neither inspector is safe. Preserve the rescue, the evidence and Tomas’s status. An observation permits a voluntary baseline assessment. It cannot diagnose a connection, remove a squad member from duty or settle allegiance.

## The Early Ward

Offer [the hospital evacuation](../design/opening-chapter.md#the-early-ward) after the ward report regardless of laboratory progress. Use a confirmed returnee or the separate porter. Let the nurse count towards the evacuation. Preserve each patient's outcome, the door record and custody independently of success. Amarant gains custody only by a visit to its desk. Award +2 standing once if any patients actually reach safety. Keep Tomas outside this incident.

Journal 28 defers the call until after earlier recorded dispatches and records screening. Tactical recording 27 stores the ward patient and replays movement and station visits through battle commands.

## Civilian care

After screening, start ordinary care for trauma, monitoring for exposure and isolation for an active link. Only a linked evacuee can receive [suppression therapy](../design/research.md#suppression-therapy). Leave care with the chosen custodian. Patients are outside the captive system. Neither screening nor therapy resolves the [changed worker](0054-changed-worker.md) or applies to agents.

For the prototype, one HQ order pays 10 funds for care. After one city day the patient stabilises under continuing supervision. Staff maintain therapy without repeat orders. The original diagnosis, custody and isolation persist. Permanent reclamation remains future work. Campaign journal 66 records the order. The tactical recording format is unchanged.
