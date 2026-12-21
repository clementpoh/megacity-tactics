# Megacity Tactics — design

_Last updated 2026-12-21. These files are the source of truth for game design; edit them here._

The design is split by topic:

| File | Covers |
| --- | --- |
| [README.md](README.md) | Vision and pillars, tone, art direction, the player, the core loop |
| [world.md](world.md) | The city, world and history, the enclaves, Founding Day, off-world colonies |
| [factions.md](factions.md) | Factions, key characters, relationships, agendas, the faction web, minor organizations |
| [Playtests](../../README.md#playtests) | Full standalone missions, decision checkpoints and how to switch between them |
| [evidence.md](evidence.md) | Proposal for retaining, inspecting, researching and sharing evidence at headquarters |
| [dry-ledger.md](dry-ledger.md) | Tunnel investigation, a private shift list and a reward decided at filing |
| [last-tram.md](last-tram.md) | Standalone arcade evacuation, a named worker and a press deadline |
| [east-ward.md](east-ward.md) | Standalone hospital rescue, competing requests, individual departures and the morning edition |
| [tactical.md](tactical.md) | Tactical layer, maps and destruction, witnesses, collateral and civilians |
| [ux.md](ux.md) | Tactical UX: hover previews (hits, blasts, noise), health and callouts, watch, captives, undo, tooltips (draft) |
| [art-direction.md](art-direction.md) | Art direction (draft): civic neoclassical futurism and bureaucracy, strata, palette, paperwork UI, how the horror breaks the order |
| [enemies.md](enemies.md) | Non-human enemies: the roster by act, creatures, large enemies |
| [fittings.md](fittings.md) | Measured furniture dimensions, worktop sockets and wear surfaces |
| [equipment.md](equipment.md) | Weapons, armour and items: slots, wear, throwing, ammunition, the armoury and recovery |
| [research.md](research.md) | The research web: projects, what each needs, gear owners (draft) |
| [opening-chapter.md](opening-chapter.md) | The Morning Shift, a standalone evacuation at Orchard Row |
| [story.md](story.md) | The threat, research and technology, campaign structure, story arc, pacing |
| [knacks.md](knacks.md) | Earned abilities, milestones and proposed knacks |
| [soldiers.md](soldiers.md) | Campaign roster, rescue, recovery and progression, plus proposed knacks |
| [campaign-balance.md](campaign-balance.md) | Headless campaign comparison, measured results and limitations |
| [city-proposals.md](city-proposals.md) | Deferred proposals for damage, infrastructure and horror progression |
| [open-questions.md](open-questions.md) | Open questions and risks |

## Vision and pillars

A squad-based tactical game set in one domed megacity, in the spirit of X-COM: Apocalypse. The player runs a small agency fighting a cosmic-horror threat while depending on rival factions that run the city, so every mission is also a political act.

- **A city worth saving.** The megacity is bright, working and hopeful. The horror matters because there is something to lose.
- **Missions are politics.** Where you fight, what you break, who sees it and who gets the credit all move faction relations.
- **Knowledge has a cost.** Research is how the truth comes out, and learning it is dangerous.
- **One horror, three faces.** The threat appears within people, below the city and beyond the dome, revealed in that order.
- **Tactical at heart.** The squad layer is the main game; the city and research layers feed it.

Inspirations: X-COM: Apocalypse (single city, faction relations, manufacturing for sale), Phoenix Point (faction-owned tech, adaptive enemies, Lovecraftian horror), and the X-COM tradition of research as story.

## Tone

The tone is an optimistic city under strain, and the clash between that optimism and cosmic horror is the game's theme. Cosmic horror works best when ordinary life looks intact, so the horror shows as cracks in something that seems fine.

- **Look:** layered by era, in four strata. The deeper the player goes, the older and stranger the architecture, so the art direction carries part of the three-act reveal.
    1. **Garden city** (AF 120 to 200): spires and mid-levels; solarpunk, green and lit by the Canopy's made daylight.
    2. **Founding city** (AF 0 to 120): the upper undercity; monumental concrete megastructures in a stripped classical style, buried when the garden city rose over them.
    3. **The Veil facility** (pre-collapse): the programme site the founders built on; clean, clinical and older than the founding.
    4. **The deep** (before the collapse): what the earlier civilization left around Station Zero, at a scale that is not human.
- **Why optimism:** it gives the player something to protect, and it sets the game apart from the many dystopian megacities.
- **The turn:** the hopeful city slowly becomes a lie the player helps maintain (see the cover-up under The player).

## Art direction

The overall style is futurist neoclassical civic grandeur filled with bureaucracy: a civic monument that turned into an office. Strata, palette, faction looks, the paperwork interface and how the horror breaks the order are in [art-direction.md](art-direction.md) (draft, ADR 0030).

- **City.** Use *X-COM: Apocalypse* as the reference for a civic, inhabited future. Give the garden districts planted terraces, colorful transit signage, and broad, clean architectural forms. Let older concrete infrastructure emerge at the lower levels. Early horror can appear in full daylight, among places people still use every day.
- **Squad.** Draw on *Phoenix Point* for practical, modular field gear. Use slightly stylized proportions, distinct helmet profiles, and broad armor color blocks that read from the tactical camera. Check these shapes and colors with movement, selection, and terrain overlays visible.
- **Horror.** Use *Phoenix Point*'s organic forms as a reference for creatures. Give each threat a recognizable silhouette and movement. A Window can pass for a commuter until it turns, then let a sudden change in timing and posture make it unsettling. [Enemy roster](enemies.md)

## The player

The player runs a small agency that is funded by the senate but needs cooperation from factions that distrust each other. It cannot stay neutral: every action favors someone.

- **Origin.** The senate believes it is founding a new agency, the Bureau of Civic Assurance ("Assurance"), but it quietly reactivates a dormant founding-era office whose charter names it the Office of Civic Continuity. The agency inherits that office's charter, an undercity headquarters and a sealed archive it cannot open at first. In act 2 it learns that its predecessors ran the original cover-up and maintained the Veil.

- **Missions are the politics.** Each operation has stakes: whose district it is in, whose property is damaged, who takes credit, and which faction quietly asked for it to go a certain way.
- **The cover-up dilemma.** The agency decides what the city learns. Suppressing the truth keeps the city stable while the horror spreads; disclosing it causes panic and empowers whichever faction exploits it.
- **Funding.** Senate money plus whatever the agency earns by manufacturing and selling gear (see [Research and technology](story.md#research-and-technology)).
- **Bases.** Provisional (ADR 0017). One headquarters plus a few leased outposts, with staff housing kept abstract:
    - **The headquarters** is the inherited founding-era office in the undercity. The agency expands it by digging down, unsealing or restoring rooms: labs, workshop, quarters, containment. Deeper rooms are older and larger but closer to the horror, so containment belongs deep, and digging down runs alongside the archive's reveal.
    - **Playable today.** Commission one room at a time from the restoration ledger. Dispatch is open from the start. The archive stays sealed. Staff, research and outposts remain future work.
    - **Leased outposts** (2 or 3, placeholders such as a lab annex at the University, a Caisson workshop or an Amarant clinic ward) speed research, manufacturing or recovery. The landlord sees what the agency works on there, so findings leak to it, and it can evict the agency when standing drops.
    - **Staff are pools, not people.** Quarters cap headcount. Scientists and engineers cost salaries, which is how research and manufacturing draw on funding; scientists also take exposure from work on the unknown. No individual needs to manage.
- **Raids.** Factions that turn hostile or become compromised can be raided, at a political cost.

## Core loop

The city layer runs in pausable real time, as in X-COM: Apocalypse, and missions are turn-based. Under the hood the simulation advances in fixed ticks (for example, one per in-game hour), so it stays as simple to build and test as discrete turns.

```mermaid
flowchart TD
    C["<b>City clock runs</b><br/>Factions act, systems shift, the horror spreads"]
    I["<b>An incident or request arrives</b><br/>The game auto-pauses so you can decide"]
    T["<b>Triage and prep</b><br/>Pick what to answer and what to leave; pick the squad"]
    M["<b>Tactical mission</b><br/>Turn-based; the city clock stops"]
    F["<b>Fallout and cover-up</b><br/>Witnesses, collateral, standing; suppress or disclose"]
    W["<b>Agency work</b><br/>Research, manufacturing, recruiting and recovery progress as time runs"]
    C --> I --> T --> M --> F --> C
    C -.- W
```

Triage is the heart of the loop: there are more incidents than squads, and anything ignored plays out without the player, handled by a faction its own way or left to grow.

- **Prototype city layer.** Four districts share a building registry. Each incident names a property and an area, stays open for two days and affects standing with the host. Heat and inquiries span the district. A wait or a debrief advances the day and any headquarters work. See [ADR 0033](../decisions/0033-city-sites-and-restoration.md).
- **Mission consequences.** The Senate grants 5 each day. Victory pays 20 above 40 secrecy and 10 at or below it, based on secrecy at dispatch. Each even-numbered day can open a second two-day case. When deadlines coincide, the squad can answer only one. At +6 standing a host invites the Bureau on future cases. At −6 it refuses cooperation. Damage to other owners can incur compensation. After a mission the player can pay to suppress accounts, release a selective report or publish at the cost of district heat. [ADR 0035](../decisions/0035-mission-consequences.md) gives the prices, thresholds and settlement order.
- **Secrecy and spread.** Selective disclosure and publication of witness accounts reduce secrecy across Calyx. Earlier press, wider panic, competing faction teams and Senate hearings follow. At zero secrecy the campaign continues in public. Missed calls and defeats increase local spread. Investigation and containment reduce it. Neglect changes encounters and case selection. See [ADR 0038](../decisions/0038-campaign-pressure.md) for thresholds, emergency recruitment and enemy investigation.
- **Playable operations.** Cases now specify a neighbourhood, property, floor range, section and objective. Outside teams can join before the deadline and pursue local goals. Residential, retail, clinical, industrial, administrative and utility sections can use [seeded room assembly](../decisions/0032-map-generation.md). Shutters, consoles, lifts and steam vents affect routes and sight. Save files preserve decisions and active missions across launches. [ADR 0034](../decisions/0034-section-operations.md) describes the current rules. [Persistent damage, connected infrastructure and building-level horror progression](city-proposals.md) remain proposals.
- **Time controls:** pause, several speeds, and auto-pause on new incidents, finished research and faction offers.
- **Core resources:** funding (senate money plus sales), standing with each faction, secrecy (how much the city knows), and spread (how far the horror has reached, per district). Kept to four so the game doesn't become a spreadsheet. Scrutiny (how many eyes are on a district, see [Tactical](tactical.md#witnesses-collateral-and-civilians)) decays on its own and is never spent, so it is a condition rather than a fifth resource.
