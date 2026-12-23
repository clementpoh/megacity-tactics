# The campaign

[Design guide](README.md) · [Rules and tests](implemented.md#campaign-and-consequences) · [Balance trials](playtests/campaign-balance.md)

## Starting a campaign

On the title screen **New Campaign** starts the [Morning Shift campaign](opening-chapter.md#play-the-connected-campaign) with the founders. Its first filing settles the search before the city clock starts. Day one opens at headquarters with survivors, Tomas’s file and two competing calls. One is a rescue for J. Okoro. All later dispatches use the daily schedule below.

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

A new campaign starts with two cases. Each new case has a two-day window. After expiry and the regular opening, the city tries a second opening at the end of each even day if a district is available. For example, two cases opened at the end of day 2 are playable on days 3 and 4. If both remain on day 4, only one can be answered. A missed call costs 3 standing with its host and adds 5 local spread.

## What carries forward

| Measure | Scope | Why it matters |
| --- | --- | --- |
| Funding | Bureau | Starts at 200. A daily grant of 5, victory fees, hires, office work and report costs share the balance. |
| Standing | Bureau with each faction | At +6 or higher a host requests help. At −6 or below entry is uninvited. Between them the seed decides. The invitation locks when the case opens. |
| Scrutiny | Current mission | Starts with district heat. Public disruption can call the press and raises the price of suppression. [Civilian and press rules](tactical.md#witnesses-collateral-and-civilians) |
| Heat | District | New mission scrutiny and disclosure add heat. Crossing 12 costs 60 funding. Crossing 18 closes the district for three days including the mission day. Heat falls by 1 each day after crossings. |
| Secrecy | Whole city | Starts at 100. Disclosing witness accounts makes the press arrive sooner and can reduce future fees. At zero the campaign continues in public. |
| Spread | District | Persists as heat fades. Defeat adds 10. Investigation wins remove 5 and containment wins remove 10. Other wins stop the case without reducing spread. |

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

## Headquarters

Press **B** to see VIGIL. The restoration ledger and staff list flank the office. Choose **Tour** or press **Enter** to see the whole cutaway. Use the arrows to visit Dispatch, the sealed archive and the four rooms below. **Esc** returns to the ledger. Looking around leaves the campaign clock alone.

At Dispatch a cup of tea still steams beside an envelope and stamp. The Bureau’s paper tick covers part of the old crest. Brass keys hang beside it. Once the Workshop and Containment open, steam rises from the kettle and bubbles move past the gauges. These details give the office a rhythm while the campaign clock is stopped.

Crates and dust sheets mark rooms awaiting work. A ladder and work light appear when the crew arrives. The furnishings and lamps change when the room opens. After [The Morning Shift](opening-chapter.md#play-the-connected-campaign), look for a folded blanket and photograph on Tomas’s bunk in the restored Quarters. Below Containment, the sealed lift hints at deeper floors. It has no controls or work order. The [office studies](../../art/concepts/README.md#vigil) show the architectural references.

Dispatch starts open. One crew restores rooms as days pass. The Workshop shortens later two-day jobs. Quarters unlock the Laboratory, which unlocks Containment. The [restoration table](../decisions/0033-city-sites-and-restoration.md#the-inherited-office) gives costs and durations. The archive stays sealed.

A successful Stoker case can supply tissue for the [heat organ study](research.md#heat-organ-study). From day 4, the first free Terrace ward slot after personal introductions can bring a [Vatborn escape](../decisions/0047-vatborn.md#isolation-wing-escape). A win lets you return the body for payment and standing or keep it for [U3](research.md#vatborn-tissue). The [evidence file](evidence.md) explores what keeping a mission document might mean later.

## Standalone playtests

Open [Playtests](../../README.md#playtests) from the city to try a full mission or jump to a decision. The campaign stays paused. These cases allow individual departures and play after the main objective. Their receipts and morning editions stay within the attempt.

| Case | Decision to compare |
| --- | --- |
| [East Ward](playtests/east-ward.md) | Return a sealed register or send a copy that survives suppression. |
| [The Last Tram](playtests/last-tram.md) | Leave after three departures or stay for Mira. The two requests can both pay. |
| [The Dry Ledger](playtests/dry-ledger.md) | Send the list to earn Caisson’s favour or withhold it, win and file quietly for the Senate. |

The [Orchard Row study](opening-chapter.md) runs separately with the ordinary evacuation objective.

## Longer-term direction

[ADR 0002](../decisions/0002-real-time-city-on-fixed-ticks.md) describes pausable real time over fixed simulation ticks. The intended city clock offers several speeds and pauses on new incidents, finished research and faction offers. Missions remain turn-based. Funding, faction standing, secrecy and district spread are the four core resources. Scrutiny is a condition that the player cannot spend. The longer campaign also envisages squad selection, [manufacturing and sales](narrative/story.md#research-and-technology), and [persistent city systems](city-proposals.md).

- **Bases.** [Proposal for the full campaign](../decisions/0017-headquarters-and-outposts.md). One headquarters plus a few leased outposts would support the agency. Staff housing would stay abstract.
    - **The headquarters** is the inherited founding-era office in the undercity. The agency expands it by digging down, unsealing or restoring labs, a workshop, quarters and containment rooms. Deeper rooms are older and larger but closer to the horror, so containment belongs deep, and digging down runs alongside the archive's reveal.
    - **Leased outposts** (2 or 3, placeholders such as a lab annex at the University, a Caisson workshop or an Amarant clinic ward) speed research, manufacturing or recovery. The landlord sees what the agency works on there, so findings leak to it, and it can evict the agency when standing drops.
    - **Individual staff.** [ADR 0048](../decisions/0048-bureau-personnel.md) replaces the original staff pools with individual employees. [Recruitment and training](recruitment.md) explores the cost of maintaining those posts.
- **Raids.** Factions that turn hostile or become compromised can be raided, at a political cost.
