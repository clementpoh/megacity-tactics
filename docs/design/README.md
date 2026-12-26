# Daymark: The Slumbering City — design

*Working title*

You run the Bureau of Civic Assurance in Daymark. Saving a district can cost you the cooperation of the people who run it. The prototype asks whether those consequences change which mission you take tomorrow.

New to the project? Start with the [one-page introduction](introduction.md), which has no spoilers. This guide does.

## Core loop

**Choose a case → deploy → attempt the objective → file a report → face the next day.** Waiting also advances the day. The [campaign guide](campaign.md) follows one decision through its costs and consequences. For the intended game beyond the prototype, start with [the vision](#vision-and-pillars) and [the longer campaign](campaign.md#longer-term-direction).

## Find a topic

| Question | Start here | Related detail |
| --- | --- | --- |
| How can I play through to an ending? | [Continuity Charter](continuity-charter.md) | [Trial decisions](../decisions/0062-continuity-charter.md) |
| What will a day cost? | [Campaign](campaign.md) | [Deferred city systems](city-proposals.md) |
| How did the campaign perform in trials? | [The first fifteen days](playtests/first-act.md) · [Replacement squads](playtests/replacements.md) · [Senate votes](playtests/senate.md) · [Balance and methods](playtests/campaign-balance.md) | [Dated results](playtests/campaign-results.md) |
| What ends a mission? | [Six contracts](tactical.md#section-objectives) | [Tactical rules](tactical.md) |
| How do I control the squad? | [Controls and keycaps](interface/controls.md) | [Tactical previews and feedback](interface/tactical-ux.md) · [Interface proposals](interface/proposals.md) |
| Where would players look up a rule? | [Rules reference](reference.md) (current numbers, **spoilers**) · [The Catalogue](interface/catalogue.md) (in-game cards, partly built) | [Tactical previews](interface/tactical-ux.md) |
| Who comes back stronger? | [Soldiers and recovery](soldiers.md) | [Knacks](knacks.md) · [Knack trials](playtests/knacks.md) · [Equipment design](equipment.md) |
| Who founded the Bureau? | [The founding squad](opening-chapter.md#the-founding-squad) | [Recovery and reclamation](recovery.md) · [The changed worker and the finale](narrative/campaign-structure.md#the-changed-worker-and-the-finale) **(spoilers)** |
| How would the Bureau grow? | [Personnel roadmap](personnel.md) | [Recruitment and careers](recruitment.md) · [Shared memories](relationships.md) |
| What can we learn from a creature? | [Enemies and field studies](enemies.md) | [Vatborn tissue](research.md#vatborn-tissue) · [Heat organ study](research.md#heat-organ-study) · [Research web](research.md#count) |
| How do I start with the founders? | [The Morning Shift campaign](opening-chapter.md#play-the-connected-campaign) | [Standalone Orchard Row](opening-chapter.md#playable-orchard-row-study) · [Civilian rescue](tactical.md#civilian-harm) |
| Which political choices can I try? | [Playtests and checkpoints](../../README.md#playtests) | [Campaign recipients](campaign.md#who-gets-the-testimony) · [The Glasshouse files](playtests/disclosure.md) · [East Ward](playtests/east-ward.md) · [The Last Tram](playtests/last-tram.md) · [The Dry Ledger](playtests/dry-ledger.md) |
| What do friends and allies give us? | [Friends and allies](alliances.md) (playable) | [Factions](factions.md) · [Standing today](campaign.md#what-carries-forward) |
| What else could we buy? | [More gear to buy](gear-range.md) (playable) | [Equipment](equipment.md#makers-and-sellers) |
| What could patrols carry later on? | [Signature gear for patrols](patrol-gear.md) (three of nine built) | [Enemy gear](enemies.md#enemy-gear) |
| What if they come to our office? | [Raids on the headquarters](headquarters-raid.md) | [Staff and outposts](campaign.md#staff-and-outposts) |
| Should agents wear helmets? | [Helmets](helmets.md) (playable) | [Equipment](equipment.md#in-the-fight) |
| Who gets help first? | [Pax Mutual and tiered policing](policing.md) | [Glasshouse evacuation](policing.md#the-glasshouse-evacuation) · [Independent field teams](factions.md#independent-field-teams) |
| What did the paper trials explore? | [Political missions](political-missions.md) | [Tactics references](tactics-inspirations.md) |
| What if we kept the evidence? | [Headquarters evidence proposal](evidence.md) | [Research and story](narrative/story.md#research-structure) |
| Who are the gangs, and who pays them? | [Gangs and private forces](armed-groups.md) **(spoilers)** | [Enemy gear](enemies.md#what-you-meet-now) · [Captives](campaign.md#captives) |
| Who runs Daymark and what are they hiding? | [World](world.md) · [Factions](factions.md) | [Story and endings](narrative/story.md) · [Acts and calendar](narrative/campaign-structure.md) **(spoilers)** |
| Which visuals are finished? | [Art and animation coverage](art-coverage.md) | [Repeat the review](art-coverage.md#repeat-the-review) |
| How should a place look and read? | [Art direction](art-direction.md) · [Reviewing a location](art-direction.md#reviewing-a-location) | [Glasshouse study](fittings.md#glasshouse-visual-study) · [Senate study](fittings.md#senate-visual-study) · [Caisson study](fittings.md#caisson-visual-study) · [East apartments study](fittings.md#east-apartments-visual-study) · [Pump Street study](fittings.md#pump-street-visual-study) · [East Ward study](fittings.md#east-ward-visual-study) · [Factory study](fittings.md#factory-visual-study) · [North Intake study](fittings.md#north-intake-visual-study) · [Wellspring study](fittings.md#wellspring-visual-study) · [Reserve study](fittings.md#founders-reserve-visual-study) · [Panorama study](fittings.md#panorama-visual-study) · [Caisson depths](fittings.md#caisson-depths-visual-study) · [House Amarant](fittings.md#house-amarant-visual-study) · [Entrance audit](playtests/entrances.md) · [Landmarks](factions.md#headquarters) · [Fitting dimensions](fittings.md) · [Terrain audit](playtests/terrain-audit.md) |

## How to read the design

- **Playable scope.** The [rules ledger](implemented.md) connects each rule to code and tests. Check the individual row for **Built**, **Partly** or **Not built**. A standalone study can be built without appearing in the campaign.
- **Decisions.** The [decision records](../decisions/README.md) explain intent, trade-offs and amendments. Read the later, narrower record for a prototype exception. An accepted design can still await implementation. A proposal can have a playable experiment.
- **Unresolved choices.** [Open questions](open-questions.md) tracks proposals and playtest questions. The topic pages own the detailed designs. Scripted runs can check outcomes and replay, while pacing and player understanding need human feedback.

## Where to update a rule

Keep the explanation in its topic page and link to it from other topics. Record the reason for an agreed rule change in the relevant ADR. When code or coverage changes, update the matching ledger row and its test. Keep observations from dated runs in the [campaign results](playtests/campaign-results.md) or [terrain audit](playtests/terrain-audit.md), so an old result cannot be mistaken for a current rule.

## Vision and pillars

A squad-based tactical game set in one domed megacity, in the spirit of X-COM: Apocalypse. The player runs a small agency fighting a cosmic-horror threat while depending on rival factions that run the city, so every mission is also a political act.

- **A city worth saving.** The megacity is bright, working and hopeful. The horror matters because there is something to lose.
- **Missions are politics.** Where you fight, what you break, who sees it and who gets the credit all move faction relations.
- **Knowledge has a cost.** Research is how the truth comes out, and learning it is dangerous.
- **One horror, three faces.** The threat appears within people, below the city and beyond the dome, revealed in that order. The player learns how to fight it and never fully [what it is](narrative/story.md#what-stays-unexplained).
- **Tactical at heart.** The squad layer is the main game; the city and research layers feed it.

Inspirations: X-COM: Apocalypse (single city, faction relations, manufacturing for sale), Phoenix Point (faction-owned tech, adaptive enemies, Lovecraftian horror), and the X-COM tradition of research as story.

## Tone

Daymark is an optimistic city under strain. Ordinary life should look intact long enough for the player to recognise what the horror threatens.

- **Look:** layered by era, in four strata. The deeper the player goes, the older and stranger the architecture, so the art direction carries part of the three-act reveal.
    1. **Garden city** (AF 120 to 200): spires and mid-levels; solarpunk, green and lit by the Canopy's made daylight.
    2. **Founding city** (AF 0 to 120): the upper undercity; monumental concrete megastructures in a stripped classical style, buried when the garden city rose over them.
    3. **The Veil facility** (pre-collapse): the programme site the founders built on; clean, clinical and older than the founding.
    4. **The deep** (before the collapse): what the earlier civilization left around Station Zero, at a scale that is not human.
- **Why optimism:** it gives the player something to protect, and it sets the game apart from the many dystopian megacities.
- **The turn:** the hopeful city slowly becomes a lie the player helps maintain (see the cover-up under The player).

## Art direction

The overall style is futurist neoclassical civic grandeur filled with bureaucracy: a civic monument that turned into an office. Strata, palette, faction looks, the paperwork interface and how the horror breaks the order are in [art-direction.md](art-direction.md) (draft, [ADR 0030](../decisions/0030-art-direction.md)).

- **City.** Use *X-COM: Apocalypse* as the reference for a civic, inhabited future. Give the garden districts planted terraces, colorful transit signage, and broad, clean architectural forms. Let older concrete infrastructure emerge at the lower levels. Early horror can appear in full daylight, among places people still use every day.
- **Squad.** Draw on *Phoenix Point* for practical, modular field gear. Use slightly stylized proportions, distinct helmet profiles, and broad armor color blocks that read from the tactical camera. Check these shapes and colors with movement, selection, and terrain overlays visible.
- **Horror.** Use *Phoenix Point*'s organic forms as a reference for creatures. Give each threat a recognizable silhouette and movement. A Window can pass for a commuter until it turns, then let a sudden change in timing and posture make it unsettling. [Enemy roster](enemies.md)

## The player

The player runs a small agency that is funded by the senate but needs cooperation from factions that distrust each other. It cannot stay neutral: every action favors someone.

- **Operational identity.** Daymark knows the Bureau of Civic Assurance as “Assurance”. Staff and authorised contacts use **VIGIL** on internal files and over the radio. The motto is *So that the city may sleep.* The [founding archive](narrative/story.md#the-founding-secret) gives those words a second meaning.
- **Origin (story spoilers).** The senate believes it is founding a new agency, the Bureau of Civic Assurance, but it quietly reactivates a dormant founding-era office whose charter names it the Office of Civic Continuity. The agency inherits that office's charter, an undercity headquarters and a sealed archive it cannot open at first. In act 2 it learns that its predecessors ran the original cover-up and maintained the Veil.
- **Missions are the politics.** Each operation has stakes: whose district it is in, whose property is damaged, who takes credit, and which faction quietly asked for it to go a certain way.
- **The cover-up dilemma.** The agency decides what the city learns. In the [playable campaign](campaign.md#what-carries-forward), suppression protects secrecy at a financial cost. Unanswered incidents and defeats let the horror spread. The story explores which factions exploit the truth.
- **Agency work.** [Headquarters](campaign.md#headquarters) is the Bureau’s inherited office. [Faction headquarters](factions.md#headquarters) are properties in the city. The first [staff and outposts](campaign.md#staff-and-outposts) are playable, and the [longer-term plan](campaign.md#longer-term-direction) goes further.
