# The campaign

**[Continuity Charter · Start and dispatch](continuity-charter.md#start-and-dispatch)** — For the longer campaign, sign on the city map. The ordinary campaign and its balance trials use the rules below.

[Design guide](README.md) · [Rules and tests](implemented.md#campaign-and-consequences) · [Balance trials](playtests/campaign-balance.md)

## Starting a campaign

On the title screen **New Campaign** starts the [Morning Shift campaign](opening-chapter.md#play-the-connected-campaign) with the founders. Its first filing settles the search before the city clock starts. Day one opens at headquarters with survivors, the missing crew’s file and two competing calls. One is a rescue for J. Okoro. All later dispatches use the daily schedule below.

A fresh `--campaign` path starts on the map with four agents. Each new campaign draws its own seed, which decides its cases, applicants, generated rooms and mission rolls. The save keeps it, so reloading or restarting a mission never changes them.

## A day in Daymark

The player has time to read files, plan and order work. **Wait a day** and **file a mission report** are the two ways to advance the day. Time spent looking around the city or taking tactical turns does not run down another case’s deadline. The schedule below describes a fresh campaign. [Earlier saves](../decisions/0038-campaign-pressure.md) can preserve an older schedule through an active mission.

```mermaid
flowchart LR
    A["Review open cases"] --> B{"Deploy?"}
    B -->|Yes| C["Play one contract"]
    C --> D["File the report"]
    B -->|No| E["Wait a day"]
    D --> F["Advance work, recovery and deadlines"]
    E --> F
    F --> A
```

1. **Triage.** Check the property, host, contract, invitation and deadline. The Hub, Reservoir, Terrace and Market districts share a [property registry](../decisions/0033-city-sites-and-restoration.md). A district can contain several owners. A [visiting faction](factions.md#outside-teams-in-the-prototype) may arrive with its own priorities.
2. **Prepare.** Check [who is ready](soldiers.md#in-the-campaign), spend available funding at headquarters or keep it for claims and suppression. Review the suggested team or select one to six ready agents in deployment order.
3. **Deploy.** Each case uses one [section of a property](tactical.md#maps-and-destruction). The [contract](tactical.md#section-objectives) sets the win condition. Keep working after completion or extract. At least one agent must get home to win. The report records what happened even if the objective failed.
4. **File.** Compare the projected balance, standing, district heat and secrecy. Debrief settles the case and advances recovery, work and other deadlines. A building keeps its case history. A return visit rebuilds the terrain.

A new campaign starts with two cases. Each new case has a two-day window. Signals adds a day, and so does an [outpost](#staff-and-outposts) for cases in its own district. After expiry and the regular opening, the city tries a second opening at the end of each even day if a district is available. For example, two cases opened at the end of day 2 are playable on days 3 and 4. If both remain on day 4, only one can be answered. A missed call costs 3 standing with its host and adds 5 local spread.

### Watching a day pass

**Playable.** After **Wait a day** on the city map, the Canopy dims, windows light up and morning returns in about three seconds. The wards change in the dark. Each new case then gets about two seconds: the camera leans towards the property, a marker drops over it and the caption names it. Raiders at the office door arrive the same way. After a mission only the new cases are shown, because the squad spent the day in the field. Any key or click ends it at once and does nothing else. Waiting from the headquarters pages changes the date without leaving the page, and so does switching off **Title and map animation** in the title settings.

The campaign has already advanced when the lights go down, so skipping, closing the game or replaying a save gives the same day.

### Reading the map

**Playable.** An amber diamond stands over the property of every open case. Each ward also shows its own numbers, from the measures [below](#what-carries-forward):

| What you see | What it means |
| --- | --- |
| Fewer cars and people, greyer houses, dimmer windows | Spread is 10 or more |
| Almost nobody out, and the same cold window lit on some houses | Spread is 20 or more |
| Empty streets, dark houses and a whole column of cold windows on every one | Spread is 30 or more |
| Two press vans and a Pax patrol car | Heat has reached the level that brings the press to missions |
| Four press vans and three patrol cars | Heat is 12 or more |
| Red tape and barriers across the boulevards and the square | An inquiry has closed the ward |

The map only repeats what the ward panel says in numbers. It gives away nothing the panel does not.

## What carries forward

| Measure | Scope | Why it matters |
| --- | --- | --- |
| Funding | Bureau | Starts at 200. A daily grant of 10, victory fees, hires, office work and report costs share the balance. |
| Standing | Bureau with each faction | At +6 or higher a host requests help. It also [sells and leases for less](alliances.md), and from +12 it may ask to become an ally. Standing stops at +20 and −20. At −6 or below entry is uninvited. Between them the seed decides. The invitation locks when the case opens. |
| Scrutiny | Current mission | Starts with district heat. Public disruption can call the press and raises the price of suppression. [Civilian and press rules](tactical.md#witnesses-collateral-and-civilians) |
| Heat | District | New mission scrutiny and disclosure add heat. Crossing 12 costs 60 funding. Crossing 18 closes the district for three days including the mission day. Heat falls by 1 each day after crossings. |
| Secrecy | Whole city | Starts at 100. Disclosing witness accounts makes the press arrive sooner and can reduce future fees. At zero the campaign continues in public. |
| Spread | District | Persists as heat fades. Defeat adds 10. Investigation wins remove 5 and containment wins remove 10, plus 3 for each finished [case board](research.md#case-boards). Other wins stop the case without reducing spread. |

Patrols carry [better gear](enemies.md#what-you-meet-now) from day 6 and again from day 14.

At 10 spread a hidden Window can appear and Combat or Investigation can bring a [Stoker](enemies.md#stoker-field-study). At 20, flooding and Silt become possible. At 30 containment becomes more likely. See [campaign pressure](../decisions/0038-campaign-pressure.md) for the encounter conditions, press thresholds, outside teams and enemy investigation.

## Filing and payment

Before damage, a victory earns 10 host standing and a defeat loses 10. Outside claims follow the owner of each damaged part or utility. A requested mission costs one standing per full 50 in host damage, an uninvited one per full 20. Each other owner with losses of at least 100 receives one tenth of its losses rounded down. Claims apply under every filing.

An ordinary witness adds 5 and an accidental injury adds 10 to the base bill. A [deliberate shove injury](tactical.md#civilian-harm) costs 20 instead. A death replaces that person’s injury charge with 40 and costs 1 standing with the host. Press count twice for scrutiny and suppression. Scrutiny multiplies each subtotal by 1 at 0–2, 1.5 at 3–5 or 2 at 6 and above, rounding down. A zero bill gives a single **File** action.

| Filing | Share of bill paid | Extra district heat | City secrecy loss if witnessed |
| --- | ---: | ---: | ---: |
| Suppress | All | 0 | 0 |
| Selective disclosure | Half, rounded up | 1 | 3 |
| Publish | None | 3 | 9 |

An injury alone can produce a bill and disclosure heat without revealing a horror. For example, with 10 starting heat, 1 new scrutiny and one ordinary witness, suppression costs 5 × 2 = 10. Selective disclosure costs 5 but reaches 10 + 1 + 1 = 12 heat, triggering a 60 cut before decay. That costs 5 + 60 = 65 before other charges. See [settlement order](../decisions/0035-mission-consequences.md#settlement-order).

Secrecy **at dispatch** sets the victory fee. Above 40 it pays 20. At 40 or below it pays 10. At 20 or below, suppressing witness accounts on a win can cost a further 5. An outstanding [Senate recruit obligation](soldiers.md#in-the-campaign) takes the next victory payment first. Defeat pays no fee. The daily grant still arrives.

### Who gets the testimony?

**Playable in campaign debriefs.** With witness testimony, **2** opens three previews. Choose a recipient to file or use **Esc** to compare suppression and publication again. Injury-only reports keep all three prices without a recipient or a filing standing change. A recovered Vatborn’s custody stays provisional until you file.

| Filing | Who gets the evidence | Extra standing from filing | Help on the next mission |
| --- | --- | --- | --- |
| Suppress | The Bureau keeps the account private | Host +1 | None |
| Selective · 1 · Pax Mutual | Investigators get the source’s name | Pax +2, host −1 | Remove up to 2 new mission heat before threshold checks |
| Selective · 2 · Panorama | The story runs without naming the source | Panorama +2, host −2 | Cover up to 10 of the witness charge after pricing |
| Selective · 3 · Senate | A classified brief pays 10 immediately, even on defeat | Senate +2, Panorama −2 | Offset up to 30 of the next mission’s exposé cut |
| Publish | Horror testimony goes on the public record | Host −3, Senate −1 | None |

A [completed board](research.md#case-boards) earns the Bureau +2 standing with a host that requested and received help. Win a Rescue after The Source, Containment after Wellspring or Investigation after Outside. Each applies from the next mission onward, even if the case was already on the map. Squad review shows the opportunity and the filing preview includes the bonus. Filing still has its own political cost.

The host is the faction at the mission site. Add its response to the normal mission result. A referral to Pax on a Pax case gives +2 − 1 = +1. Custody shows the Amarant adjustment for the body alone. A final filing preview shows the host and every other faction whose balance changes, once each. It compares current standing with standing after settlement, including losses and any other calls expiring that day. Friendly, neutral and hostile labels mark threshold crossings. Existing invitations stay fixed. A concrete filing also previews clinic treatment, payday, late rent, an eviction and any work lost there, or a raid warning or arrival when applicable. Clinic notes affect future fees and hearings. They cannot lower the fee for the case just played. A Senate stipend is separate from the victory fee and any custody payment.

The next settled mission spends the offer, even on defeat or when it saves nothing. Waiting, restarting and reviewing the forecast leave it intact. The new offer starts after the old one settles. Pax cannot remove existing district heat or the extra filing heat. Panorama never covers injuries. For a bill of 30 including 21 in injuries, Selective charges 15, with 11 reserved for injuries after rounding. Panorama can pay only 15 − 11 = 4. A Senate brief cannot protect its own filing.

See [ADR 0035](../decisions/0035-mission-consequences.md#campaign-recipients) for settlement and [the comparison](playtests/campaign-results.md#campaign-recipients-on-2026-12-23) for the measured trade-offs. [The Glasshouse files](playtests/disclosure.md) preserve the earlier standalone experiment.

## Raids

You can raid any building in Daymark, unless an inquiry has closed its district. Click the building to open its file, then choose what the squad goes in for:

- **Take gear.** Reach the strongroom and bring that agent to the marked exit. The file shows what the owner keeps there.
- **Find evidence.** Search two places for papers. They give a [statement](#captives) against the owner and a clue.

Nobody asked you to come, so a raid earns no fee. These are the costs, shown in the file before you choose:

- **The owner's standing drops by 12,** whether the raid works or not. It drops by 6 if they are already hostile, or if you hold a statement against them. The raid uses that statement up.
- **District heat rises by 4,** on top of damage and witnesses. If that brings an inquiry, any open case in the district is lost.
- **Other cases keep counting down** while the squad is away.
- **The owner is on alert for 7 days.** None of its buildings can be raided until then.

The owner's own guards defend the building. They work for the owner directly, so a captured guard has nobody to name and going home earns you nothing.

A building with an open case has to be answered instead. [ADR 0056](../decisions/0056-raids-the-bureau-starts.md) has the reasoning and lists which details are still proposals.

## Headquarters

Press **B** to see VIGIL. The restoration ledger and staff list flank the office. Choose **Tour** or press **Enter** to see the whole cutaway. Each floor has three equal bays. Use the arrows to visit the nine rooms of the house in floor order, then descend through the levels you have dug. Left from the overview goes straight to the last stop. **Esc** returns to the ledger. Looking around leaves the campaign clock alone. Enter at Dispatch opens mail, at Quarters the staff skills, at the Workshop the work orders, at the Laboratory the field evidence and at Containment the captives, or the Catalogue when nobody is held. The archive stays closed. These are shortcuts to records, so a visit never hires anyone, spends funds or starts a project.

| Floor | Left | Centre | Right |
| --- | --- | --- | --- |
| Ground | Dispatch | Briefing room | Caretaker's office |
| Basement 1 | Quarters | Infirmary | Workshop |
| Basement 2 | Laboratory | Evidence office | Containment |

Open **Directory** on the ledger to check urgent cases, the next payroll and the current board. Use Operations for the map or mail, Personnel for hiring and records, Research for projects and evidence, Intelligence for case files, and Facilities for rooms and leases. Open **Applicant** to review the next field hire without paying. Hiring remains an optional HQ order. Dispatch needs no additional decision.

Dispatch and all three centre rooms are open on day one. The briefing room counts districts with active incidents, the infirmary counts agents still recovering and the evidence office counts creature files in the [catalogue](interface/catalogue.md). These rooms have no fees or assigned staff.

**Field evidence** on the ledger brings together the available tissue studies, earned creature cards and The Returnees. Ready tissue orders remain on the ledger. Open a filed U3 report while the packing bay call is active to follow its findings directly to the property file. The report reveals no future call.

At Dispatch a cup of tea still steams beside an envelope and stamp. The Bureau’s paper tick covers part of the old crest. Brass keys hang beside it. Once the Workshop and Containment open, steam rises from the kettle and bubbles move past the gauges. These details give the office a rhythm while the campaign clock is stopped.

Crates and dust sheets mark rooms awaiting work. A ladder and work light appear when the crew arrives. The furnishings and lamps change when the room opens. After [The Morning Shift](opening-chapter.md#play-the-connected-campaign), a campaign saved before 24 December 2026 that lost Tomas keeps a folded blanket and photograph on one bunk in the restored Quarters. Below Containment, the sealed lift hints at deeper floors. It stays shut: the crew digs its own way down, and the lift has no controls or work order. The [office studies](../../art/concepts/README.md#vigil) show the architectural references.

**Digging (proposed, built).** Below the restoration rows, the ledger can dig levels under the house one at a time with the same crew. Level 1 and 3 have three bays each; build a room there once the same room is open in the house. Every containment room adds the same number of places. Level 2 is a founding records stack and level 4 is the sealed archive door, which stays shut. The cutaway grows downward as levels are dug, and the ground floor's right bay is the Caretaker's office. A level joins the tour when digging finishes. Visit each bay on levels 1 and 3 from left to right. A bay shows whether it is empty, how long construction has left or which room is open. A finished room has the same shortcut as its counterpart in the house. The records stack and archive door each have one stop for inspection. See [the 2026-12-23 amendment](../decisions/0033-city-sites-and-restoration.md#amendment-2026-12-23-digging-down-proposed).

One crew restores the four basement rooms in the wings as days pass. The Workshop shortens later two-day jobs. Quarters unlock the Laboratory, which unlocks Containment. The [restoration table](../decisions/0033-city-sites-and-restoration.md#the-inherited-office) gives costs and durations. The archive stays sealed. Its door is at the fourth level you [dig](../decisions/0033-city-sites-and-restoration.md).

Open **Research** on the ledger for [the engineers' and laboratory's projects](research.md#what-you-can-research). Human projects are open on day one and lead to better armour, more of the scarce guns and an extra day's warning of new cases. The first Window, Silt or Bulwark brought down on a win opens its study.

Open **Case board** to work out what is behind the cases. Winning an Investigation or a Rescue brings home evidence, and staff ordinarily check one link a day. Signing the charter allows several checks on independent clues and threads. Each [finished board](research.md#case-boards) begins the next act and makes Investigation and Containment wins clear 3 more spread.

A successful Stoker case can supply tissue for the [heat organ study](research.md#heat-organ-study). From day 4, the first free Terrace ward slot after personal introductions can bring a [Vatborn escape](../decisions/0047-vatborn.md#isolation-wing-escape). A win lets you return the body for payment and standing or keep it for [U3](research.md#vatborn-tissue). From day 10 after that call ends, watch for the [Bulwark breach](../decisions/0046-bulwark.md#packing-bay-breach) at the Glasshouse packing bay. Completing U3 gives advance warning of the creature’s vulnerabilities. From day 8 one ordinary case in four has a [Borer](enemies.md#below), which digs through walls. From day 12 one in four of the rest has a [Husk](enemies.md#outside), which gets up again when it is killed. From day 5 one in four of the cases with neither has a [Murmuration](enemies.md#within), a flock that flies over walls. The [evidence file](evidence.md) explores what keeping a mission document might mean later.

After the B42 rescue attempt, [The Returnees](opening-chapter.md#the-returnees) adds a report to HQ. Keeping the original roll brings it forward one day. Restore the Laboratory to compare observations through the optional [exposure assessment](research.md#exposure-assessment). [The Early Ward](opening-chapter.md#the-early-ward) can appear independently of that order. Evacuated patients and a filed baseline together enable [diagnostic screening](research.md#diagnostic-screening). A patient with an active link can give an interview after [suppression therapy](research.md#suppression-therapy).

### Staff and outposts

Open **Staff and outposts** from the ledger. Both are optional, and both send a bill every seventh day.

**Staff.** Quarters make room for three professionals, and each Quarters built below the house adds three more. One engineer, one scientist and one medic apply at a time, and others apply every three days. An engineer or a scientist takes a day off each project of their kind, down to one day. A scientist also limits the spread that laboratory work causes. A medic has one wounded agent from each case back a day sooner. [ADR 0048](../decisions/0048-bureau-personnel.md#payroll-2026-12-24) has the prices.

**Outposts.** Lease up to two of three rooms:

- The **University annex** is a second bench for our own projects and new technology.
- The **Caisson workshop** is a second bench for our own projects and copied gear.
- The **Amarant clinic** has every wounded agent back a day sooner.

An outpost also gives us a day longer to answer new cases in its district. Its landlord reads whatever we finish there, as if we had traded it but without paying, and the clinic keeps notes on its patients at a cost in secrecy. A landlord warns at −3 standing and takes the room back at −6, along with unfinished work. [ADR 0017](../decisions/0017-headquarters-and-outposts.md#amendment-2026-12-24-leases-in-play-proposed-built) has the prices and the reasoning.

### Senate review

Open **HQ** and press **2** or choose the Senate button on the restoration ledger. The review shows the next vote, the last decision and the service target. **Esc** returns to the ledger. Mail carries a forecast after day 60 and a decision after day 90, repeating every 90 days.

Win at least one in three closed cases to pass. Defeats and expired calls count against that share. Raids and open cases do not count. The number of wins needed assumes no further defeats or expiries. For example, with 4 wins in 15 cases, winning the next 2 gives 6 in 17, enough to pass.

Below target, a hostile Senate can fail the Bureau over public alarm, debt on most days or outbreaks in most districts. Zero wins with expired calls and widespread outbreaks can fail a review even with Senate support. A failed review puts the Bureau **on probation** until it passes a vote. Each quarter starts fresh on cases and days in debt. Funding and operations continue through repeated failures. See [ADR 0038](../decisions/0038-campaign-pressure.md#quarterly-senate-review-and-probation-2026-12-25) for the thresholds and [the trials](playtests/senate.md) for the proposed consequences.

### Raids on the office

Holding a gunman, or copying a hostile faction's design, can bring raiders to the office with a day's warning. On the day, defend it or stand aside before anything else can happen. [When they come to the office](headquarters-raid.md) has the rules and what a raid can cost.

### Captives

Enemies [taken alive](tactical.md#downed-units-and-captives) come to headquarters when the report is filed. Open **Captives** from the ledger, or press Enter at Containment. Each one has a page that names who it is, who it belongs to and what keeping it costs, with a forecast beside every other choice:

- **Keep** it by doing nothing. Containment holds four once restored and nobody before that. Each containment room dug below adds four more. A Bulwark or a large Stoker takes two places. Each horror held adds 1 spread a day where it was caught and 1 lab exposure.
- **Return** it to its owner for standing, or **Ransom** it for funds and a little standing. A gunman can go back only once a captive from the same raid has [named who hired them](armed-groups.md#who-sent-them). Their own gang or company pays the ransom, which earns no standing. Vatborn and Bulwarks belong to House Amarant. Wild horrors belong to nobody and cannot be returned.
- **Sell** a gunman to the people they raided, or a horror to House Amarant, Panorama or Skyward. An owner always finds out. Selling a horror costs secrecy and raises spread in the buyer's home district. Skyward pays most and does the most harm.
- **Put down** a horror to free its place without a sale.
- **Ask who hired them** to have a gunman talk. It takes a day and gives one statement for the whole raid. They are worth less standing to their employer afterwards. This is how you prove who paid.
- **Watch it alive** to learn something a body cannot show. The creature's study has to be finished first. It costs 10 funds, a day, 5 spread and 1 lab exposure. Windows and Silt give a count at every open case, shown in its dossier.

A **statement** proves what a faction did. Open **Statements** from the ledger to show it to the faction that was wronged, sell it back to the one that did it, or hold it. Each can be used once. [ADR 0027](../decisions/0027-unconscious-bleeding-out-and-captives.md#questioning-captives-and-knocking-out-civilians-2026-12-24) has the prices.

If anyone has no place, the filing opens this page and the day cannot go on until you decide. An unfinished study leaves with the captive it was watching. [ADR 0027](../decisions/0027-unconscious-bleeding-out-and-captives.md#captives-after-the-mission-2026-12-23) has the prices and the reasoning.

## Standalone playtests

Open [Playtests](../../README.md#playtests) from the city to try a full mission or jump to a decision. The campaign stays paused. These cases allow individual departures and play after the main objective. Their receipts and morning editions stay within the attempt.

| Case | Decision to compare |
| --- | --- |
| [East Ward](playtests/east-ward.md) | Return a sealed register or send a copy that survives suppression. |
| [The Last Tram](playtests/last-tram.md) | Leave after three departures or stay for Mira. The two requests can both pay. |
| [The Dry Ledger](playtests/dry-ledger.md) | Send the list to earn Caisson’s favour or withhold it, win and file quietly for the Senate. |

The [Orchard Row study](opening-chapter.md) runs separately with the ordinary evacuation objective.

## Longer-term direction

[ADR 0002](../decisions/0002-real-time-city-on-fixed-ticks.md) describes pausable real time over fixed simulation ticks. The [charter clock](continuity-charter.md#start-and-dispatch) schedules whole days at three speeds and pauses on news. Hourly city events remain a proposal. Missions remain turn-based. Funding, faction standing, secrecy and district spread are the four core resources. Scrutiny is a condition that the player cannot spend. The charter trials include [manufacturing and sales](narrative/story.md#research-and-technology), and [persistent city systems](city-proposals.md).

- **Bases.** [Proposal for the full campaign](../decisions/0017-headquarters-and-outposts.md). One headquarters plus a few leased outposts support the agency. The first [staff and outposts](#staff-and-outposts) are playable. Staff housing would stay abstract.
    - **The headquarters** is the inherited founding-era office in the undercity. The agency expands it by digging down, unsealing or restoring labs, a workshop, quarters and containment rooms. Deeper rooms are older and larger but closer to the horror, so containment belongs deep, and digging down runs alongside the archive's reveal.
    - **Leased outposts** speed research, manufacturing or recovery, at the price of a landlord who sees the work.
    - **Individual staff.** [ADR 0048](../decisions/0048-bureau-personnel.md) replaces the original staff pools with individual employees. [Recruitment and training](recruitment.md) explores the cost of maintaining those posts.
- **Seizing a suspect.** [Raids](#raids) take gear or evidence today. Taking a named person is a later goal.
