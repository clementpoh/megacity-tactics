# Chapter one — The Morning Shift

**[Continuity Charter · Careers and care](continuity-charter.md#careers-and-care)** — Agent isolation and reclamation become available after the opening. Treatment of hospital patients follows the separate rules below.

[Design guide](README.md) · [Playable study](#playable-orchard-row-study) · [Civilian rescue](tactical.md#civilian-harm) · [Founders](#the-founding-squad) · [Missing inspector](#the-missing-inspector) · [The changed worker](#the-changed-worker)

*Campaign outline for a first playtest. [ADR 0039](../decisions/0039-founding-squad-and-recovery.md) records the agreed direction. The script, routes, names, timings and subsequent case order are drafts. New Campaign starts the connected opening.*

> **Bureau of Civic Assurance · Incident 001**
>
> Orchard Row, Garden District · Irrigation gallery
>
> Five members of a Caisson inspection crew failed to return from the morning shift. Building management reports no equipment faults. The access log records five departures at 06:42. None of the five reached home.
>
> **From the shift supervisor**
>
> They signed out my lift key. I collected it from the hook myself this morning. The key was still warm.

By the end of the chapter the player should know a place in Daymark, recognise someone who is missing and have made a decision about who gets to know what happened. Leave the explanation of the sleeper and the Bureau's old charter for later.

## The changed worker

**Agreed and built 2026-12-24** ([ADR 0054](../decisions/0054-changed-worker.md)). No founder is taken. One of the five missing workers comes back changed, and each campaign casts Silva, Yip or Bell from its seed. Okoro and Das stay as the two who can be rescued. The finale is not built.

| Scene | What the player sees |
| --- | --- |
| [The empty lift](#2-the-empty-lift) | Tomas taps twice and the car comes up empty. Tomas stays with the team and everyone searches. The lift stops responding. |
| Starting squad (proposed) | Sera, Tomas, Imani and Vale. Ren and Cass are the first two people you can hire. |
| [Okoro's testimony](#the-missing-inspector) | "Someone held the door. I didn't look back." |
| [Two Taps](#two-taps) | The lift log identifies the worker. Following the signal, copying the ledger and holding the lift are separate choices. |
| [The Third Shift](#below--the-third-shift) | A captive worker's badge opens the gate. If free, the worker opens the gate and later takes the roll. |
| Headquarters | **Crew file** lists the five names. The worker's own entry carries sightings, evidence and custody. |

**Why four (proposed).** Fewer turns in the first mission, fewer names to learn at once and two free places to hire into. In [scripted openings](playtests/campaign-results.md#four-founders-on-2026-12-24) a player who lost someone could still hire back to six on day one.

**How the changed worker behaves.** They tap twice, hold doors open for people and clock in at 06:42. They never say what they want or why. The map marks the next action, so the player can plan around it. The habits are planted in the first mission, where the lift recording has a worker tapping twice.

**Older campaigns.** A campaign saved before this change keeps the version where Tomas vanished in the lift and took the worker's place in every later scene. If it had not yet taken command at Orchard Row, it starts the new opening instead.

## Which opening can I play?

The [investigation](#playable-investigation) and [Orchard Row study](#playable-orchard-row-study) are standalone sections. Neither changes your campaign. To carry the search into the city, start a separate campaign below. The [longer chapter](#incident-001) includes proposed scenes.

## Play the connected campaign

Run `cargo run` and choose **New Campaign**. A short [briefing](introduction.md) on the city, the work and this first file comes before the tram stop and can be skipped. Choose **Continue** to resume the most recent journal or **Load Campaign** to pick another. To specify the path directly, run `cargo run -- --opening saves/morning.json` from the repository root. A fresh filename starts at the tram stop. Repeat the command to resume. The game refuses an ordinary campaign at that path. The standard `--campaign` loader also recognises an existing connected save.

1. **Investigate.** Follow the [two leads](#playable-investigation) in either order. Quitting during the guided investigation returns you to the platform. **Take command** creates the first tactical checkpoint. The four founders keep badges 1 to 4 until filing. The search now saves orders and remembered terrain as you play.
2. **File once.** Evacuating the arcade never accounts for a missing worker. The [usual filing rules](campaign.md) apply to the Amarant site at Orchard Row in Terrace ward. A bill enables all three choices. Otherwise just file. The opening pays the ordinary victory fee on a win and applies costs, standing, secrecy, heat, fallout and spread. It spends no city day and earns no daily grant.
3. **Review the team.** Day one opens at HQ. The roster keeps returned founders and their growth. A wounded returnee misses days 1 and 2 and is back on day 3. Check the memorial for confirmed deaths and the district search list for missing colleagues. The five missing workers share a **Crew file**, with the search and optional radio findings. They occupy no post and cannot appear as routine patients. With no ready team you can hire, seek aid if eligible or wait.
4. **Choose a call.** Two cases open with their full two-day windows. Press **Esc** to leave HQ. **4** reviews the Caisson tunnels in Market ward. **Enter** sends the selected squad. Any team can rescue J. Okoro, including a replacement crew that missed the radio. The competing call and the wait action remain available. From this point, waiting and ordinary debriefs each advance one day.

5. **Follow the investigation.** From day four, check Market ward for [Two Taps](#two-taps). Open **B** and choose **Crew file** to review the five names.
6. **Go below.** Watch Market ward for [The Third Shift](#below--the-third-shift). Bring Das home and compare the clock with the names in the file.
7. **Check the ward report.** Look for [The Returnees](#the-returnees) at HQ after the B42 filing.
8. **Answer the hospital call.** [The Early Ward](#the-early-ward) opens in Terrace ward. Recover patients for [screening](research.md#diagnostic-screening).

**Scripted walkthrough, 2026-12-22.** The [game test](../../crates/game/tests/morning_shift.rs) takes the register first, crosses the lift checkpoint, evacuates the arcade, brings all four agents home, files once and rescues Okoro. It reloads before and after filing, during the second dispatch and after each interaction in Two Taps. It then secures the B42 roll, reloads, rescues Das and checks both safe inspectors and the worker’s custody. It plays the whole chapter a second time as an older campaign that lost Tomas. A standalone run rescues Das after the worker takes the roll. The [replacement squad tests](../../crates/sim/tests/two_taps.rs) cover the manifest, an expired call, the last lift, the B42 emergency and both outcomes at the clock. The [scenario tests](../../crates/sim/tests/orchard.rs) cover the radio, an abandoned search, a replacement dispatch, an expired lead and mixed casualty reports. The route script has full map knowledge. The time budgets below and whether a new player understands the choices still need a human playtest.

## Playable Orchard Row study

Run `cargo run -- --section orchard` to play this section outside the campaign.
The four agents start at the west tram stop. The two stairs and the inspection
lift connect the concourse to the irrigation gallery. A gap in the deck
beside the queue gives a view of the pool once the steam clears. Moving the
queue early can avert a sighting. The console beside the pool renews the
screen. Both stairs have dry routes to the service exit.

The [six paintings](../../art/concepts/morning-shift/README.md) guide the
architecture and clothing. The three amber lamps identify the lift on both
levels. Inspect the log, trolley, lift, radio and five pairs of shoes by
hovering or opening the tile menu. The study uses the shared character rigs,
with changes to clothing and accessories. The tram is scenery.

The ordinary evacuation objective is active from the first turn. Three safe
bystanders complete it, even if everyone stays upstairs. Stabilise a bleeding
bystander for 2 AP. Use the patient’s menu to pull them back or pick them up.
A carrier can hand a patient over on any of the three exits. If fewer than
three bystanders survive, the mission fails. The five missing
workers remain unaccounted for. The separate Morning Shift study adds the case file, dialogue, lift outage and individual extraction.

For a repeatable visual check, run
`cargo run --example calyx_landmarks_check -- /tmp/orchard 1440 810 orchard`.
Frames 0000 and 0007 show normal play at deployment and after riding the lift.
Frames 0001–0006 reveal terrain for comparison with the paintings. They leave
hidden people and creatures under the ordinary visibility rules.


## Playable investigation

Run `cargo run -- --section morning-shift`. Meet the four founders on the
concourse. Click a numbered marker or an action, or use **1** and **2**.
**Enter** takes the first option. **Esc** restarts the introduction.

Interview the supervisor or inspect the public register first. Show Tomas
the lift key and ask Vale for the individual badge times. Sera walks to the
log. Once the team has both clues, send Tomas over. Listen for the two taps
on the service recording. **2** plays them again. The dialogue also describes
the sound. The green cord, crew names and exact second are draft details.

Tomas calls the inspection lift and the doors open on an empty car. Read the
missing-crew file at your own pace. **Take command** starts the search with
all four agents. Sera and Tomas are beside the lift. Imani and Vale are at
the tram stop. The lift's shutters are down on both floors. Nobody can walk or
see through them. The pool is still in view over the open edge of the
concourse. The gallery is drawn as a sunken court. Retaining walls run
down either side from the street, and a dim floor shows its depth before
anyone has seen it. The dim floor never shows the pool or who is there. Restarting the search returns here. **Replay investigation**
on the file starts the introduction again.

Use **O** to find either stair and **X** on the landing to go downstairs.
Once an agent is below, **O** points to the pool. Move beside the duty desk
to log the radio exchange. The first squad sighting of the Silt frames it
once and changes the order to evacuation. **Y** returns to your active agent.
Use **O** to cycle through exits. Move alongside bystanders and click to
evacuate them. People already safe count. The search stays open even with
three safe until the squad makes contact.

The two tactical recordings cover the walk to the landing and the search
respectively. The lift sequence plays between them. The report separates
bystanders, each agent’s fate, the lift and the five missing workers. Extract individually, carry downed colleagues out or recover the field when clear. Only the [connected campaign](#play-the-connected-campaign) continues to HQ. The first sighting continues in [Two Taps](#two-taps).

For a visual check, run
`cargo run --example calyx_landmarks_check -- /tmp/morning 1280 720 morning-shift`.
Frames 0000–0005 follow the supervisor first. Frames 0006–0008 show Tomas
calling the lift, the empty car and the file. Frames 0009–0011 show the
four-person deployment, duty radio and first sighting.

## The founding squad

Hand-select the founders from the [same character system](personnel.md#the-founding-six) that generates later hires. Four of them play the first mission. Ren and Cass are the first two applicants, at the ordinary price. All six are field certified. Reserve the introductory exchanges for them while keeping every ability and type of personal story available to later hires. Default appearances can vary. Let the player rename them. In later scenes use their current names, actual experiences and relationships. Their work determines their specialisations.

| Working name | Background and temperament | First moment |
| --- | --- | --- |
| Sera | Former Pax officer, pragmatic | Asks who signed for the building after the night shift. |
| Tomas | Caisson technician, familiar with the service levels | Recognises the supervisor's old brass lift key. |
| Imani | Amarant orderly, attentive to people in a crowd | Walks a commuter out of the lift queue and learns when the doors last opened. |
| Vale | First posting, eager to help | Reads out five departures with the same timestamp to the second. |
| Ren | Municipal surveyor, methodical | Applies on day one. |
| Cass | Garden marshal, reassuring | Applies once Ren has joined. |

Show these moments where the action happens. Any agent can examine the log or assist a bystander. If the named agent is elsewhere, show the relevant fact in the case file. Never require a particular speaker to survive. The director issues orders through the Bureau and has no scripted reaction.

**Nobody is lost by script.** Every squad loss in the first mission is avoidable, and the best immediate outcome is all four founders home. A new hire can deploy straight away, so two hires make [six](soldiers.md#deployment-size).

Show each person's status in the first roster view. The Bureau starts with six funded posts and four people in them. Show candidates and the option to restore Quarters for three more posts. Keep names attached to service records across injury, absence and recovery.

## Incident 001

### The route

Use a hand-authored Orchard Row irrigation section for this test. A planted concourse sits above a maintenance gallery. Both ends of the concourse remain public. A service exit below makes it possible to get out without returning through the crowd.

| Upper concourse | Lower gallery | What connects them |
| --- | --- | --- |
| West tram stop, public exit and supervisor | Dry landing and duty desk | West stair |
| Central market, lift queue and public logs | Inspection lift, pump room and standing water | Lift and an open sightline through the grille |
| East garden, stallholders and public exit | Return corridor, steam control and service exit | East stair |

The lift connects the queue directly to the pump room. Both stairs remain usable after it fails. Give the player a clear view of the return routes before anyone goes below. The grille and the steam screen make the cost of exposing the lower gallery legible from above.

### 1. A working morning

The Canopy has just brightened. A porter is rolling tubs of orange trees out for Founding Day. The tram announces a school stop. Merchants complain that the inspection crew has left the lift in service mode again. In the last service recording a worker taps twice on the lift button. Tomas does the same when he calls it. The supervisor explains that the first press used to stick.

Begin at the tram stop. Let the player approach the supervisor or send Sera to the public log first. Give Tomas time to recognise the key and share the lift recording. Keep the squad together for this short introduction. Hold back the combat explanation until there is a threat.

### 2. The empty lift

In a short scripted scene, Tomas calls the inspection lift to check the mechanism. Two taps. The car comes up from the gallery and the doors open. Nobody is inside. The lift stops responding.

Open a case file for the five missing workers, then give the player control of all four agents. Tomas refuses to ride it, so the player learns that the lift is out without losing anyone. Both stairs are open. The player can move the queue, send colleagues downstairs to follow the signal or keep the team together.

### 3. The discrepancy

The public log says everyone left at 06:42. The service record shows several empty journeys between 06:42 and the Bureau’s arrival. Downstairs, five sets of dry shoes sit side by side at the edge of a flooded room. The duty radio plays the same exchange twice, down to a cough between words. Then a different voice answers.

> **Service channel** · We're almost finished. We'll be up shortly.
>
> **Supervisor** · I trained under that man. He retired twelve years ago.

Log the discrepancy automatically when the desk is examined. The radio gives the player a reason to keep looking. No dialogue choice or second request to cross-check the names is needed.

### 4. First contact

The first visible creature is a Silt in the flooded gallery. Show its quick dart through water and slower crawl onto the walkway. The first dry turn gives a warning. A second dry turn kills it unless it reaches water first. A commuter on the concourse has a view through the grille when the screen clears. The officer beside the lift can move people away while the lower team investigates.

Use [ordinary Window rules](../decisions/0021-windows-turning-and-shared-sight.md). A hidden Window must witness the horror and still be present at round end to turn. No pre-turned enemies arrive in the opening. If evacuation, positioning or steam prevents the sighting, honour that success. Carry the first possible turn forward to a later crowded search. Never reveal which commuter was susceptible in the debrief.

### 5. Get people out

When the squad first sees the Silt, replace the search prompt with a public evacuation order. Keep the duty desk accessible as an optional lead if the squad went straight to the pump room. Both stairs and the lower service exit remain usable. Keep the five workers’ case open for a later operation.

For the trial, get three bystanders out using the existing evacuation count. Count anyone already safe, including people moved before contact. Seed enough eligible bystanders even if one turns. State clearly that these are people in the arcade. The five workers are still missing.

If someone has gone ahead, let a colleague stay with them or take a nearby exit. Demonstrate [individual extraction](recovery.md#leaving-the-section) when someone first reaches safety. If an agent goes down, offer the existing stabilisation action and preview the slower carry route. If nobody falls, skip that lesson. All four agents can get out.

### 6. The first file

Show what actually happened in three short lines before the costs. For example, after a successful rescue:

> **Public evacuation** · Three bystanders safe.
>
> **Bureau personnel** · Four returned. The inspection lift came up empty, then stopped answering.
>
> **Caisson enquiry** · Five workers unaccounted for. The departure log is disputed.

Offer the existing filing choices only when a bill exists. Give a quiet completion the ordinary File action. Apply [funding, secrecy and spread](../decisions/0038-campaign-pressure.md) once. Correspondence reflects the selected account. The log alone cannot prove what happened to anyone.

## First hours in Daymark

Use these as paper-test time budgets, not measured completion times or timers in play. The proposed path totals 40 + 15 + 35 + 15 + 40 + 35 = **180 minutes**. Let events determine what the player sees. A long rescue never causes a tutorial deadline to expire.

| Elapsed play | Focus | One decision worth teaching |
| --- | --- | --- |
| 0–40 min | The Morning Shift | Split the team across two levels or keep everyone close to an exit. |
| 40–55 min | First filing, roster and city | Choose what to disclose. Review injuries and the crew file. Introduce Ren and Cass as the first applicants. |
| 55–90 min | Second dispatch, another search | Follow the first reliable lead or answer a competing call. Preview who may arrive and what neglect costs. |
| 90–105 min | First return to headquarters after a discretionary dispatch | Compare a room restoration with hiring or holding funds. Review automatic findings and choose which project uses scarce lab time. |
| 105–145 min | A private request, then a competing claim | Try [The missing night shift](political-missions.md#playtest-1--the-missing-night-shift). Let the player bring evidence home without giving it to either party. |
| 145–180 min | A familiar face | A lead brings the squad to a service concourse. Put a name to one of the missing and decide how much to risk to stop them. |

**Access and teaching differ.** Keep day-one [starting research](research.md#starting-projects-6) available in the campaign design. Introduce it when the first useful choice arises. If the player already started a project, show its progress. Headquarters restoration and hiring are available at the first city visit. None requires a tutorial purchase. The prototype supports restoration and hiring today. The [heat organ study](research.md#heat-organ-study) is playable. Staffing and starting projects are still future work.

**The city starts moving.** For the campaign trial, open competing calls after the introductory operation settles, with their full response windows. Let a short visit to headquarters cost no extra day. Subsequent waits and debriefs advance the ordinary campaign clock. The example cases are opportunities, never a mandatory sequence. If the hospital goes unanswered, use the next relevant case to introduce conflicting requests.

## The missing inspector

One inspector is already beyond the playable gallery when the Bureau arrives. Leave all five workers unaccounted for in the first report. Never offer an unreachable rescue marker, charge a loss for the inspector or count an arcade evacuation as finding a worker. A later case gives the player a real chance to bring that person home.

**Playable lead.** J. Okoro appears in the day-one rescue. Getting the inspector out closes one of the five entries, even if the squad subsequently fails to come home. Only then does HQ quote Okoro about someone holding the door. A failed rescue leaves Okoro unconfirmed. An expired call records local handling. Both outcomes keep the five open and preserve the manifest lead. The longer interview below is proposed.

**Story detail.** J. Okoro is already listed at 06:42:17. A later Caisson manifest records Okoro signing for a meal on a maintenance level after the supposed departure. The signature gives the Bureau a place to look even if the squad missed the duty radio. The supervisor can recognise the handwriting. A replacement team can compare it with the original shift sheet.

**After a successful rescue**, close Okoro’s entry and keep the other four open unless accounted for separately. Record who helped. In a draft interview (not built), Okoro asks to see the departure log. The supervisor reads out the time beside each name. Okoro stops her at the fifth.

> We didn’t leave together. Someone held the door for me. Two taps, and it stayed open. I didn’t look back.

That gives the player a habit to look for later. It names nobody and gives no reason. It establishes only what Okoro saw and heard. If the rescue is missed, the service manifest can still lead to the next site. Keep the testimony exclusive to a survivor who gives it.

## Who comes back?

| Opening outcome | First follow-up | Later recognition |
| --- | --- | --- |
| All four return fit | Compare the last lift journey with the crew list. | The lift log identifies the changed worker. The supervisor can identify another worker separately. |
| One returns wounded | Show the treatment date alongside the open lift enquiry. | Three are ready. Ren and Cass can help follow the first lead. |
| Someone goes missing | Check last known exits and faction transfers separately. One person may already be in a clinic. | An agent who goes missing is an ordinary survivor to find, never the changed worker. |
| A founder died | Preserve the death in the service file. | Never bring the dead founder back for a reveal. |
| Nobody is available | Show recovery dates, hiring and emergency Senate aid when eligible. Test the missing-person capacity rule before allowing this branch. | A replacement can compare a service badge or recorded voice with the original file. |

## Two Taps

From day four, the next free Market ward call in the connected campaign takes the squad to a Caisson service concourse. If a call expires, a later manifest gives another chance. A rescued Okoro remembers someone holding the door. Without testimony, use the meal signature and the service recording. A replacement team can complete the case.

For a standalone run with a replacement squad use `cargo run -- --section two-taps`. Use **O** to cycle markers. Step on the gold lift bay. Two taps. The lift log identifies the worker as Silva, Yip or Bell. From inside the glazed staff passage they open the east gate, giving the stranded passengers a short way out. Evacuate three people. The five names have their own **Crew file**. Saving commuters never closes those files.

The worker moves one bay at each round end. They take the departure ledger at the archive and leave through the far lift after the last bay. Use the active agent’s menu at a marked bay. Right-click the agent or press **Enter** twice. Gold follows the worker, blue marks the archive and red marks the far lift. **Follow signal** traces their destination to B42. **Secure ledger** copies the evidence before they reach it. **Hold lift** stops them in the passage and recovers the ledger if they have it. Each action costs 1 AP. The trace, evidence, custody and evacuation are independent. The team can achieve all four, withdraw early or lose contact. The ledger establishes a later sighting of P. Das, leaving the inspector missing.

A secured worker stays in custody. The investigation continues in [Below](#below--the-third-shift). [Reclamation](recovery.md#reclamation) remains planned. The bicentennial remains the climax of Act 1.

## Below — The Third Shift

Caisson has lost voice contact with the crew at the bottom of the excavation. Only the time clock still answers. On B42 a worker in a clean coat is checking the same joint for the third time.

> P. Das · “I can come up when the morning shift gets here.”

**Connected case.** Leave a city day between the sighting in Two Taps and the next available Market ward call. If the squad never made contact, an emergency can bring them below from day eight. Expired calls can return. The emergency leaves the first encounter available if nobody has seen the worker.

| What came home | What changes underground |
| --- | --- |
| Lift signal | The squad knows the west service entrance through the partition. |
| Departure ledger | Mark Das’s inspection post immediately. Otherwise find the west time desk or search the floor. |
| Worker in custody | Their badge opens the east gate from the start. They remain at HQ. |
| Worker seen and still free | They cross the staff gallery, open the east gate after three rounds and take the master roll after seven unless the squad reaches it first. |
| No sighting | The gate can be opened on site. The southern route and desk remain available. |

**Field orders.** Find and evacuate P. Das. Step onto the west desk to look up the assignment or onto the north clock bay to preserve the master roll. Each shows all five inspectors clocking in at 06:42 every morning since Orchard Row. If Okoro is safe, the register has continued to record a person already home. The desk keeps a duplicate readout even if the master roll leaves. Preserve what was read, who took the original and Das’s fate independently at debrief. A rescue never clears the other crew entries. The sign-ins are evidence of an anomaly. Diagnosis and treatment come later.

**Standalone playtest.** Choose **Below — The Third Shift** in Developer Playtests or run `cargo run -- --section third-shift`. The worker is free and the team has neither the signal nor the ledger. Press **O** to cycle markers. Blue marks the desk, red the clock, gold the assigned post and green the exits. Check whether the player understands that the clock deadline affects the original roll alone. The seven-round timing still needs a human playtest.

## The Returnees

**Playable follow-up to B42.** Count from the first city day shown after filing. Advance two more days with the master roll or three without it. A wait and an ordinary debrief both advance the clock. The original lets the Bureau match the time sooner. A duplicate preserves the sign-ins. If the worker took the roll, they have the only original.

If Das came home, a hospital orderly finds P. Das standing at a blank wall at 06:42.

> “I’ll let the others out first.”

The orderly asks which lift Das means. The wing has never had one.

| Who came home | First report |
| --- | --- |
| Das and Okoro | Das waits for a lift. Across town Okoro hears two taps and steps aside to let the crew out. |
| Das alone | The orderly reports the blank wall. |
| Okoro alone | Okoro hears two taps at home and holds the front door for an empty landing. |
| Neither | A Caisson night porter returns from a different service tunnel and waits at a bricked-up lift. The original five files keep their recorded outcomes. |

Read the note in correspondence or press **B** for HQ and **1** for **The Returnees**. Once the lab is ready, **Enter** orders the assessment. **Esc** returns to HQ. The [optional assessment](research.md#exposure-assessment) compares a second observation with the first. The case stays available while other work continues. Leave the question of who is still connected open, including the changed worker. A healthy-looking returnee can be genuinely rescued.

## The Early Ward

**Playable follow-up.** From the day after The Returnees arrives, watch for a free call in Terrace ward. An expired call can return. Once you file a mission the case closes. The lab can wait until after the rescue.

> “All three asked me to hold the door. There’s no handle on this side.”

At 06:42 three patients leave their beds and walk towards the sealed service entrance at House Amarant's hospital. C20 is Das if rescued, otherwise Okoro if rescued, otherwise the night porter. A nurse, C23, stays by the beds. The changed worker has no part in this dispatch.

- **Evacuate three of the four.** Get beside a patient and order evacuation to interrupt the walk. Panic and injuries still apply. Keep an eye on the flooded corner. You can stay to get the fourth person out.
- **Press O to cycle markers.** Step on blue at the sealed entrance to read the call log. The call came from inside. Keeping that record saves one day of screening.
- **Decide custody.** The Bureau keeps care by default. Step on the gold desk to commit to Amarant care. The hospital gives +2 standing for taking charge of one or more evacuated patients. Access to its records takes one extra day.
- **Leave by green or secure the field.** Only patients who actually evacuated can be screened. The nurse counts towards the contract alone. A failed contract still preserves individual rescues. Check **The Returnees** at HQ for the record and [screening](research.md#diagnostic-screening).

**At HQ.** Check the findings in The Returnees. If the linked patient got out, [suppression therapy](research.md#suppression-therapy) can help them give an account. At 06:42 they stay in bed and ask for breakfast. The link remains active.

**Standalone playtest.** Choose **The Early Ward** under Developer Playtests or run `cargo run -- --section early-ward`. Das is present. The standalone run ends at debrief. Check whether players understand the gold desk commits them to a transfer before they step on it.

## Playtest the chapter

1. Ask what the lift scene told the player before giving the rescue order. After Two Taps, ask what the worker will do next. If players cannot say, show the habit more clearly. Repeat with the queue cleared early and left in place. Saving all four agents and three bystanders must be possible without foreknowledge.
2. Repeat with a separated agent, a carried passenger and an early extraction. Ask who got home, who saw the horror and what remains unknown before showing the report.
3. Test four fit survivors, three ready with one wounded, disappearances and nobody available. Fill the roster before bringing a missing agent into care. Verify a route to another deployment and to treatment without losing a recruit or requiring a specific speaker.
4. Skip the suggested second case and decline both hospital offers. Check that the changed worker can still surface through another lead. Try rescuing only the inspector, securing only the worker, securing both and missing both. Check the five crew entries individually. A secured worker stays in custody. Test a finale with the worker free and another with them in custody.
5. Record actual time spent before the first consequential order, on safe return journeys and reading headquarters prompts. Ask which colleague the player remembers and which decision they would change. Revise the sequence before turning these estimates into pacing targets.
