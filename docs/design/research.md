# Research web

**[Continuity Charter · Studies and workshop](continuity-charter.md#studies-and-workshop)** — The charter adds a parallel study list and a workshop queue alongside the original research screen.

[Design guide](README.md) · [Case boards](#case-boards) · [Sharing a finding](#sharing-a-finding) · [Heat organ study](#heat-organ-study) · [Technology by creature](#technology-by-creature) · [Gear suppliers](#who-owns-which-gear) · [Project counts](#count)

**Playable today** · [Twenty-five HQ projects](#what-you-can-research), [exposure assessment](#exposure-assessment), [diagnostic screening](#diagnostic-screening), [suppression therapy](#suppression-therapy), [Vatborn tissue](#vatborn-tissue) (U3), [Heat organ study](#heat-organ-study) (U8), the [case boards](#case-boards) and [sharing a finding](#sharing-a-finding).

**Wider design** · [ADR 0016](../decisions/0016-research-structure.md) establishes the evidence web, starting projects, sharing and archive. This page owns the draft project list, dependencies and gear suppliers. Names, counts and parents are provisional. [Story](narrative/story.md#research-structure) covers the revelation boards' place in the story.

## What you can research

**Playable.** Open headquarters with **B** and select **Research**. The page lists what is open, what it costs and what it gives. A project that nothing has opened yet is not shown or hinted at. Clement agreed on 2026-12-24 to build this part of the web. The prices, the split between rooms and the exact effects below are placeholders that fill gaps in this page.

| # | Project | Opens | Needs | Funds | Days | Gives |
| --- | --- | --- | --- | ---: | ---: | --- |
| S3 | Lean composites | Day one | | 30 | 2 | 3 composite vests: 4 armour points against the vest's 3 |
| S4 | Signals | Day one | | 20 | 2 | New cases wait one day longer |
| S5 | Home-made charges | Day one | | 30 | 2 | [Charges of the Bureau's own](#home-made-charges) for every belt |
| S6 | Training doctrine | Day one | | 20 | 2 | Below half a stat's cap, Aim credit and Toughness count double |
| C1 | Carbine pattern | Day one | Workshop | 40 | 3 | Marksman rifles for everyone |
| C2 | Quiet rounds | C1 | Workshop | 40 | 3 | Suppressed pistols for everyone |
| C3 | Plate pattern | Day one | Workshop | 50 | 3 | Plate for everyone |
| C4 | Cell pattern | First Pax cell carbine, bought or captured | Workshop | 40 | 3 | Cell carbines for everyone |
| C8 | Field stims | First Amarant field stim, bought or captured | Workshop | 40 | 3 | Field stims for every belt |
| C9 | Sedative darts | C8 | Workshop | 40 | 3 | Sedative pistols for everyone |
| C10 | Drone pattern | First Panorama spotter drone, bought or captured | Workshop | 40 | 3 | Spotter drones for every backpack |
| U1 | Window autopsy | First Window | Laboratory | 10 | 1 | A Window in the crowd is marked once an agent can see it |
| U5 | Silt sample | First Silt | Laboratory | 10 | 1 | Flooded cells where Silt wait are marked, wherever they are |
| U7 | Gut stone | First Borer | Laboratory | 10 | 1 | A Borer on its feet is marked through any number of walls |
| U10 | Husk tissue | First Husk | Laboratory | 10 | 1 | The tiles a shell in sight will walk next are marked |
| U11 | Flock dissection | First Murmuration | Laboratory | 10 | 1 | An Aimed shot that hits scatters the whole flock |
| U12 | Plate graft | First Bulwark | Laboratory | 10 | 1 | An Aimed shot does full damage through the front plates |
| H2 | Linked sights | S4 + U1 | Laboratory | 60 | 4 | A chosen shot can use a teammate's view |
| H9 | Sealed suit | S3 + U5 | Laboratory | 60 | 4 | 2 suits: 4 armour points, and live water does not knock the wearer down |
| H11 | Bulwark plate | C3 + U12 | Laboratory | 60 | 4 | 2 suits: 6 armour points and plate's hold against shoves, without its slower steps |
| H4 | Heat cell | C4 + [Heat organ study](#heat-organ-study) (U8) | Laboratory | 60 | 4 | Cell carbines never run out of shots |
| H5 | Cutting rig | S5 + U7 | Laboratory | 60 | 4 | 2 [rigs](#cutting-rig) that open a wall without a blast |
| H6 | Muscle grafts | C8 + [Vatborn tissue](#vatborn-tissue) (U3) | Laboratory | 60 | 4 | An operation for any agent. [Details](#muscle-grafts) |
| H8 | Last stand | C9 + U10 | Laboratory | 60 | 4 | 2 [doses](#last-stand) that keep a fallen agent fighting for two turns |
| H10 | Flight harness | C10 + U11 | Laboratory | 60 | 4 | 2 [harnesses](#flight-harness) for leaping over things |

- **The research sheet has three pages:** gear and training, creatures, and new technology. Each names how much is waiting on the next.
- **The engineers finish one project at a time.** Creature studies run beside them. A leased [outpost](campaign.md#staff-and-outposts) can add a second bench.
- **C1 and C3 are open on day one** because the Bureau already owns a rifle and a suit of plate. C4, C8 and C10 appear once it has had the item, even if it was lost since. A maker that has turned hostile refuses to sell, so keeping a Vatborn's body against House Amarant's claim can put its field stim out of reach until relations recover.
- **The first body opens the study.** Kill or capture the creature and win the mission. A Bulwark leaves plate fragments even where House Amarant claims the body.
- **A captive can be the only sample.** Letting the only one go before its study is finished ends the study. Another captive of the same kind takes its place.
- **Studies and new technology have the laboratory's usual price:** 1 lab exposure and up to 5 spread in the district the sample came from.
- **Linked sights** lets an agent shoot someone behind them or beyond steam if a teammate sees the target, the bullet has a clear path and the gun reaches. Reaction shots never use it.
- **What the squad knows is fixed when it leaves.** Work that finishes during a mission helps the next one.

Every creature in the game now has a study and a technology. The Bureau can [raid for evidence](campaign.md#raids). The archive is still sealed. [Live findings](#live-specimens) are, for the Window, Silt, Stoker and Vatborn.

### Home-made charges

**Playable.** Clement asked on 2026-12-26 for the studies of the Borer, the Husk and the Murmuration and the gear they lead to. This project and the next three sections come from that. The effects come from the web below. Every number and limit is Claude's choice, open to review, and [ADR 0016](../decisions/0016-research-structure.md#implementation-note-2026-12-26-the-borer-the-husk-and-the-murmuration) lists the reasons.

A home-made charge is placed like Caisson's, for 1 AP on a wall or prop beside the agent, and goes off at the start of their next turn. It does the same 20 damage to what it is fixed to. The rest is less controlled: 6 damage to walls and props and 4 to anyone within 2 tiles, where Caisson's reaches 1. There is no limit on how many the squad can carry. The Breacher [knack](knacks.md) still shapes it.

### Cutting rig

**Playable.** A backpack. For 2 AP it opens the wall, door or prop beside the wearer completely, or a raised floor beside or under them. There is no blast, so nobody beside it is hurt and nothing beside it breaks. It is heard only close by. It can be used every turn, and the owner is billed for each part as usual. Founding-era alloy doors are not in the game yet, so it opens none.

### Last stand

**Playable.** A belt item that works by itself. When its wearer drops to 0 HP they stay up at 0 HP and take two more turns of their own. Then they go down and bleed like anyone else. Further hits do not put them down sooner. A medical pack can heal them before that, and then they stay up. Each dose works once and is used up.

### Flight harness

**Playable.** A backpack with 3 leaps a mission. A leap costs 2 AP and lands on any free floor tile within 4 steps, on the same level or one up or down where there is open air. It crosses gaps, water, fire, props and people, but never a wall, a closed door or a floor. The take-off is loud, and an enemy on Guard can shoot at the wearer as they land. A kneeling agent, or one carrying somebody, cannot leap.

### Muscle grafts

**Playable.** Clement agreed on 2026-12-24 to give the remaining creatures their technology. The effects come from [H6](#hybrid-15); the operation, its price and House Amarant's answer are Claude's choices, open to review.

Once H6 is finished, an agent's file offers the operation for 15 funds. It takes 3 days off duty, is permanent and can be done once for each agent. The agent must be fit for duty.

- **Plate costs them nothing extra to walk in.**
- **They carry a person at their ordinary pace,** not at double cost.
- **Their shoves push two tiles.** Heavy targets move one tile instead of refusing to budge.
- **House Amarant finds out.** Standing with it falls by 3, once, on the day the research is finished. Its letter says why.

## Case boards

**Playable, still proposed.** Clement agreed on 2026-12-24 to build the revelation boards. Every number here is a placeholder, and [ADR 0016](../decisions/0016-research-structure.md#implementation-note-2026-12-24-case-boards) lists the gaps that the build had to fill.

Open headquarters with **B** and select **Case board**, or press **Enter** at the Evidence office on the tour. Each act has one board with five questions. Pick a question, then the evidence that answers it, and select **Check**.

| Act | The board asks | It opens |
| --- | --- | --- |
| 1 | What connects these cases? | On day one |
| 2 | What is under the Hub? | When the first board is finished |
| 3 | What happened outside? | When the second board is finished |

**Where evidence comes from**

- **Win an Investigation** to recover a document, or **a Rescue** to hear somebody's account. Each one bears on a question that nothing on file can answer yet, starting with the current board.
- **Finished studies** count: Window autopsy, Silt sample, Plate graft, Gut stone, Husk tissue, the heat organ, Vatborn tissue and the Early Ward screening. A stabilised patient can also give an [interview](#suppression-therapy).
- **Watching a live Stoker** ([live specimens](#live-specimens)) answers a question about the power draw in act 2.
- **The records stack** below headquarters answers a question in act 2, once dug.
- **The post** brings a document the current board lacks every 30th day, so a board can always be finished.

**What a check costs**

- By default staff check one link at a time. In a charter campaign independent links run together. Each takes one day and no funds.
- A right link answers the question for good.
- A false lead adds 1 lab exposure and 5 spread in the district the evidence came from. The evidence stays on file, and that pair cannot be checked again.

**What a finished board gives**

- The answer, in plain words about what happened and who did it. Beside it stand two signed accounts of what it means and one fact that fits neither. They stay on file for the rest of the campaign.
- Investigation and Containment wins clear 3 more spread for each finished board, up to 9.
- Starting with the next mission, each requested win in the matching contract earns +2 standing with the host. The Source covers Rescue, Wellspring covers Containment and Outside covers Investigation. All three rewards last. A loss, raid or uninvited visit earns no bonus.
- The next act’s board, if one remains.

The questions and evidence are written in `city/hud/files/board.rs`. [Scripted campaigns](playtests/campaign-results.md#case-boards-on-2026-12-24) show how long the boards take.

## Sharing a finding

**Playable.** Trade a finished project to a faction for something the Bureau needs now, and take the risk of what they do with it. Every number is a placeholder, and [ADR 0016](../decisions/0016-research-structure.md#implementation-note-2026-12-24-sharing) lists the gaps that the build had to fill.

Open headquarters with **B**, select **Research**, then **Share** beside a finished project. Vatborn tissue and the heat organ have theirs under **Field evidence**. Pick who gets it, then what to ask for. The page shows what each choice changes before you commit.

| Track | Funds | or standing | or gear | or a licence |
| --- | ---: | ---: | --- | --- |
| Our own work | 10 | 2 | 1 piece | 3 funds a week |
| Gear we can copy | 20 | 4 | 1 piece | no |
| Creature studies | 20 | 4 | 1 piece | no |
| New technology | 30 | 6 | 2 pieces | 10 funds a week |

- **One faction pays for each finding.** The Bureau keeps everything the finding gave it.
- **A licence pays every 7 days,** starting 7 days after you sign. It overtakes the sale price in the fourth week. Only the Bureau's own inventions can be licensed, not a copied pattern or a creature study.
- **A licence ends for good** when its holder sells the finding on or falls to −6 standing. You cannot trade that finding again, and the holder's patrols keep what they learned.
- **Gear is what that faction makes:** marksman rifles from the Founders' Reserve through Greaves Ordnance, suppressed pistols and later cell carbines from Pax Mutual, field stims from House Amarant, plate from the Caisson Syndicate and sealed suits from the Watershed Conservancy. The others make nothing the Bureau can carry, and nobody offers what the Bureau can already make for itself. The cheapest kind comes first.
- **A faction at −6 standing or below will not trade.**

**What can go wrong**

- **Their patrols use it.** The gunman on any patrol that faction pays for can carry the rifle, wear the suit or hold a lane on Guard. Bring them down and the gear is yours. A patrol [hides who hired it](armed-groups.md#who-sent-them), so gear that only one faction had from you gives the client away.
- **They may sell it on.** After 3 days there is a 50% chance, or 20% at +6 standing or better. It goes to the faction they get on with best, whose patrols can then use it too.
- **News of the horror gets out.** Each faction that learns a creature study or a new technology costs 3 secrecy. If it is sold on, spread also rises by 10 in the second buyer's home district.
- **Its owner minds.** Passing on a copied pattern costs 5 standing with the maker. So does telling anyone what is in a Vatborn or a Bulwark, with House Amarant.

[Scripted campaigns](playtests/campaign-results.md#selling-every-finding-on-2026-12-24) show what selling everything does.

## Exposure assessment

**Playable case study.** [The Returnees](opening-chapter.md#the-returnees) supplies an observation at 06:42, even when the squad recovered no records. The file stays at HQ. With Quarters and the Laboratory restored, open **The Returnees** and select **Assess exposure**. The preview shows 10 funds, one day, one point of lab exposure and the increase in Market ward spread (5, capped at 100). The project draws on the same staff and risks as the tissue studies.

A wait or ordinary mission debrief delivers a baseline by mail. The staff compare a second morning with the first, using separate accounts when both inspectors came home. The result establishes a recurring time and behaviour. The cause remains unknown. The assessment and screening belong to the case file, outside the provisional count of technology projects.

## Diagnostic screening

**Playable for civilians.** With a baseline on file and at least one patient evacuated from [The Early Ward](opening-chapter.md#the-early-ward), use **B → 1 → Screen patients**. The one order covers every evacuated patient. It costs 10 funds and adds 1 lab exposure and 5 spread in Terrace ward, capped at 100. Allow one day plus one if the door log is missing and one if Amarant has custody. The preview gives the actual duration and spread change.

A wait or a mission filing advances the work. Read the results in correspondence or at HQ. Trauma receives ordinary care. Staff monitor exposure and isolate anyone with an active link. These arrangements begin automatically. The lab makes no finding about the changed worker or anyone left inside.

## Suppression therapy

**Playable for civilians.** When a screened patient has an active link, open **B → 1 → Suppression therapy**. The order names the patient. It costs 10 funds once and takes one city day. The Bureau or Amarant continues caring for the same patient. Either can administer therapy even if the laboratory closes. There is no further spread or lab exposure.

The next morning the patient can describe what they heard. Read the interview in correspondence or on the [case board](#case-boards). It offers another way to answer a question in Act Two. Other evidence remains available if the linked patient never made it out.

The patient stays stable while receiving care in isolation. Staff maintain suppression automatically. The link persists. [Reclamation](recovery.md#reclamation) and screening the squad are future work.

## Vatborn tissue

**Field evidence at HQ** follows the case from Isolation Wing custody to the laboratory. It links only cards the Bureau has earned. After U3, an active packing bay call adds the advance warning and a link to its dossier. That link disappears when the case closes. The finding stays on file. The [Catalogue](interface/catalogue.md) records learned facts. Inspecting, passing on and preserving arbitrary documents remain [proposed](evidence.md).

Win the [Isolation Wing escape](../decisions/0047-vatborn.md#isolation-wing-escape) and keep the body when filing. The Bureau stores the sample until you restore Quarters and the Laboratory. Open HQ and select **Study Vatborn tissue**. Pay 10 funds, add 1 lab exposure and raise Terrace ward spread by 5, capped at 100. The office previews the actual increase.

One wait or regular mission debrief completes U3. The lab reports that House Amarant grows Vatborn from harvested horror tissue. The finding stays on file. It adds a warning about the plates and electrified water to the [Bulwark briefing](../decisions/0046-bulwark.md#packing-bay-breach) before deployment. With Field stims it opens [Muscle grafts](#muscle-grafts).

## Heat organ study

**U8 is playable in Phase 4C.2.** The Bureau recovers its first sample after a successful Stoker case. A cleared Combat site yields tissue from the remains. On an Investigation the evidence sites contain shed tissue, so the squad can leave the creature alive. Recovery still works if the organ was disabled. The sample stays in storage until the player commissions the study.

At headquarters, restore Quarters and the Laboratory. **Study heat organ** spends 10 funds, adds 1 researcher exposure and raises the source district’s spread by 5, capped at 100. The preview shows the resulting spread before commitment. Exposure is recorded on the lab file. Staff illness and breaches remain future work.

One wait or a mission debrief completes the project. All later teams recognise the organ with a single observer, including new hires. The file takes no Knack slot. The discovery of heat without fuel is a lead for future power research. [ADR 0016](../decisions/0016-research-structure.md)

## Count

The draft contains 6 + 4 + 13 + 15 + 15 = **53 projects**, including U3 and U8. Twelve of them (U11 to U15 and H9 to H15) were added after 2026-12-22 so that every creature leads to a technology. The tables below describe the intended web. The ordinary campaign has 27 projects including U3, U8 and the twenty-five under [What you can research](#what-you-can-research). The [charter](continuity-charter.md#studies-and-workshop) adds the other 26 codes as trial orders. Several of their effects differ from the design tables below. The separate [exposure assessment](#exposure-assessment), [diagnostic screening](#diagnostic-screening) and [suppression therapy](#suppression-therapy) are available through the case file.

| Track | Projects | How they appear |
| --- | --- | --- |
| Starting | 6 | Open on day one, needing time and money only |
| Archive | 4 | A linear spine of cipher stages; the first is open on day one |
| Conventional | 13 | The agency licenses, trades for or captures a faction's item |
| The unknown | 15 | A recovered item arrives |
| Hybrid | 15 | One finished conventional, starting or archive project plus one finished unknown project |
| **Total** | **53** | 6 + 4 + 13 + 15 + 15 |

At any time the queue shows only what is open. What a project needs is shown once it has appeared, not before.

## Who owns which gear

Each gear family has one owner, so a loadout says whom the agency depends on. [Makers and sellers](equipment.md#makers-and-sellers) lists who makes each item. Six owners:

| Owner | Family | Supply lever |
| --- | --- | --- |
| Greaves Ordnance (arms manufacturer) | Ballistics, vests | Magazines and vest repairs are bought from them |
| Pax Mutual | Energy kit (on Wellspring cells), restraint, suppressed weapons | Licence; the Wellspring also meters the cells |
| Caisson Syndicate | Breaching and engineering, plate armour | Charges, tools and plate come through crews |
| House Amarant | Medicine and biotech | Licence; Amarant sees who was treated |
| Panorama | Drones and broadcast | Licence; Panorama sees what the drones film |
| Watershed Conservancy | Pumps, foam and its crews' sealed suits | Licence; supply follows the water ration |

The Wellspring Authority owns no gear family. It holds a bigger lever: every energy weapon runs on its cells, and it controls the city's power and gas.

## Starting projects (6)

Open on day one. Human tech, so they cost only time and money.

| # | Project | Gives |
| --- | --- | --- |
| S1 | Forensics | More evidence recovered per mission |
| S2 | Cordon and crowd kit | Smoke canisters, barriers and loudhailers that cut witnesses |
| S3 | Lean composites | The agency's own armour, using less mine metal: no outside supply needed, but weaker than plate |
| S4 | Signals | Earlier incident warnings from Pax and Panorama traffic |
| S5 | Home-made charges | Breaching charges without Caisson supply, with a bigger, less controlled blast |
| S6 | Training doctrine | Green soldiers learn faster: below half a stat's cap, each qualifying deed counts double (ADR 0029, [soldiers.md](soldiers.md)) |

## The archive (4)

| # | Stage | Needs | Gives |
| --- | --- | --- | --- |
| A1 | Cipher I | Open on day one | The office's founding records; who the Caretaker was |
| A2 | Cipher II | A1 | The charter: the agency is legally keeper of the Veil |
| A3 | Cipher III | A2 | The Veil's failing plant and the "temporary" tap: the Wellspring's sunset clause |
| A4 | Cipher IV | A3 | Schematics to restore the founding plant: one route to Sever |

Whether A3 and A4 wait for an act, not only time, is open.

## Conventional (13)

A project appears when the agency first gets the family's item by any route (ADR 0022): licensed, traded for or captured. Finishing it lets the agency make that item itself, which ends the dependency on its owner but angers the owner if it finds out. Then the family's second project appears, which adds a verb.

| # | Project | Family | Appears when | Gives |
| --- | --- | --- | --- | --- |
| C1 | Carbine pattern | Ballistics | First Greaves gun | The agency makes its own guns and magazines |
| C2 | Quiet rounds | Ballistics | C1 | Shots that raise no gunfire scrutiny, for less damage |
| C3 | Plate pattern | Armour | First Caisson plate | Heavy armour made and repaired at home |
| C4 | Cell carbine | Energy | First Pax cell weapon | A ranged shot that electrifies water |
| C5 | Stun baton | Restraint | First Pax baton | Melee knockdown, for taking captives (ADR 0027) |
| C6 | Shaped charges | Breaching | First Caisson charge | Breaks one wall with no blast on the far side |
| C7 | Shoring kit | Engineering | C6 | Props up a damaged wall or floor; useful now that floors can fall ([ADR 0055](../decisions/0055-collapse-and-easy-breaking.md)) |
| C8 | Field stims | Medicine | First Amarant medkit | Gets a downed soldier up in the field (ADR 0027) |
| C9 | Sedative darts | Biotech | C8 | A ranged stun, so captives can be taken without melee |
| C10 | Spotter drone | Drones | First Panorama drone | Sight from a cell no soldier stands on |
| C11 | Feed jammer | Broadcast | C10 | The [jammer](equipment.md#what-you-can-play) Panorama sells already stops cameras near its wearer. This would go further: it stops the press crew's footage airing; lowers end-of-mission scrutiny |
| C12 | Foam projector | Foam | First Conservancy foam unit | Puts out fire and leaves a foam barrier |
| C13 | Portable pump | Pumps | C12 | Drains or moves flood water |

## The unknown (15)

Each needs a recovered item, and costs researcher exposure and the sleeper's attention. Mostly knowledge: reveals, weak points and clues. Findings say what a creature does and how to use it, never fully what it is ([What stays unexplained](narrative/story.md#what-stays-unexplained)).

| # | Project | Recovered item | Gives |
| --- | --- | --- | --- |
| U1 | Window autopsy | A Window's body | A tell that marks unturned Windows a soldier can see |
| U2 | Corrupted footage | Panorama footage from an Afterimage | Afterimages form where someone witnessed a horror, and last as long as that witness is on the map. Why is not known; the start of mental exposure |
| U3 | [Vatborn tissue](#vatborn-tissue) | Retained body. Lab records proposed | Amarant is growing things from harvested horror |
| U4 | Deep recording | A Caisson crew's recording | The sounds below are regular, and older than the city: an act 1 clue |
| U5 | Silt sample | The first Silt killed | Flooded cells where Silt are waiting show on the map |
| U6 | Seep sample | A contained Seep sample | Seep shows on the map along mains and conduits |
| U7 | Gut stone | A Borer's gut stone | Founding-era alloy: a lead to the Veil facility |
| U8 | [Heat organ](#heat-organ-study) | Recovered Stoker tissue | All teams recognise the organ on sight. Heat without fuel points toward independent power. |
| U9 | Fold survey | Survey data that doesn't match the map | Folds have anchors, and anchors can be found |
| U10 | Husk tissue | Husk tissue | What the founders saw outside: a clue to the third revelation |
| U11 | Flock dissection | A Murmuration's lead bird | One bird steers each flock. The squad can pick it out, and killing it scatters the rest |
| U12 | Plate graft | A Bulwark's body or Amarant lab records | An Aimed shot from the front can find the gap between the plates |
| U13 | Keelworm segment | A severed segment | The floor it will break through next is marked a round early |
| U14 | The Regard debrief | The account of a soldier it looked at | Its next sweep is shown a round ahead |
| U15 | Shepherd remains | The Shepherd's body, or an anchor broken off it | The Fold was part of its body. Nobody can say how: a clue to what lives outside |

Every kind in the [roster](enemies.md#shape-of-the-roster) has a project here, and each one leads to a [technology](#technology-by-creature). U4 is the exception the other way round: it comes from a recording, not a creature.

## Hybrid (15)

One finished conventional, starting or archive parent plus one finished unknown parent. Each one lets the squad do something new or gives it clearly better gear. The strongest and most dangerous tech, and factions split on whether it should exist.

| # | Project | Parents | Gives |
| --- | --- | --- | --- |
| H1 | Memory haze | S2 Cordon kit + U2 Corrupted footage | A cloud that blurs witnesses' memories: the first step to Blind it |
| H2 | Linked sights | S4 Signals + U1 Window autopsy | A soldier can shoot at any enemy a teammate sees, if the shot itself is clear |
| H3 | Living wiring | C10 Spotter drone + U6 Seep sample | Work doors, valves and lifts from a distance, along the pipes and cables that join them |
| H4 | Heat cell | C4 Cell carbine + U8 Heat organ | The agency's own power cell; ends the Wellspring dependency |
| H5 | Cutting rig | S5 Home-made charges + U7 Gut stone | Cuts through a wall or floor with no blast. Opens founding-era alloy doors in the Veil facility |
| H6 | Muscle grafts | C8 Field stims + U3 Vatborn tissue | A soldier carries one bulky item with no movement cost and shoves a tile further, with exposure; Amarant is furious |
| H7 | Paired doors | S1 Forensics + U9 Fold survey | Two placed anchors. Walk through one, come out of the other |
| H8 | Last stand | C9 Sedative darts + U10 Husk tissue | A soldier at zero HP fights on for two turns before going down |
| H9 | Sealed suit | S3 Lean composites + U5 Silt sample | Live water does not knock the wearer down, so the squad can electrify water it is standing in |
| H10 | Flight harness | C10 Spotter drone + U11 Flock dissection | The jetpack for the [backpack slot](equipment.md#in-the-fight): up or down a level, or across a gap |
| H11 | Bulwark plate | C3 Plate pattern + U12 Plate graft | The best armour in the game: at least as strong as heavy plate, without the bulk that slows the wearer |
| H12 | Regrowth | C8 Field stims + U13 Keelworm segment | A soldier who takes no damage for a turn regains 1 HP. Wounded soldiers return to duty sooner |
| H13 | Pinning gaze | S6 Training doctrine + U14 The Regard debrief | A soldier spends the turn staring and an enemy in view loses its own. The sleeper notices: spread rises |
| H14 | Personal shield | C4 Cell carbine + U15 Shepherd remains | Absorbs every hit until its charge runs out, once a mission |
| H15 | Replacement Veil source | A3 Cipher III + U10 Husk tissue | A Veil that doesn't need the tap: the other route to Sever |

## Technology by creature

Clement (2026-12-22) asked that every creature the squad captures or dissects lead to researchable technology. The first set felt weak to him, so it was redrawn on 2026-12-23 from his example: a Bulwark should lead to better materials and better armour. The set is a proposal. Linked sights, Sealed suit, Bulwark plate, Heat cell and Muscle grafts are playable.

**What makes the creature dangerous names the field it opens.** A player who has fought it should be able to guess what studying it will give.

| Creature | What the player remembers | Field | Technology | Study |
| --- | --- | --- | --- | --- |
| Window | One sees you, they all know | Sensors | H2 Linked sights | U1 |
| Afterimage | It exists because someone remembers it | Memory | H1 Memory haze | U2 |
| Murmuration | It flies over the walls | Flight | H10 Flight harness | U11 |
| Vatborn | It throws people | Strength | H6 Muscle grafts | U3 |
| Bulwark | Nothing gets through the plates | Materials | H11 Bulwark plate | U12 |
| Silt | It lives in the water | Protective suits | H9 Sealed suit | U5 |
| Seep | It runs through the city's pipes | Control systems | H3 Living wiring | U6 |
| Borer | It comes through the wall | Digging | H5 Cutting rig | U7 |
| Stoker | It burns without fuel | Energy | H4 Heat cell | U8 |
| Keelworm | Cut it and the pieces live | Healing | H12 Regrowth | U13 |
| Fold | A doorway leads somewhere else | Space | H7 Paired doors | U9 |
| The Regard | Being looked at damages the mind | Mind | H13 Pinning gaze | U14 |
| Husk | It dies and keeps walking | Survival | H8 Last stand, H15 Replacement Veil source | U10 |
| Shepherd | Nothing hurts it while the Fold is up | Shielding | H14 Personal shield | U15 |

- **It takes two halves.** The study teaches the squad something about the creature, then becomes one parent of the technology. The other parent is a finished human project.
- **A body or sample is always enough.** The technology never requires a live capture. Afterimages, Folds and the Regard leave no body, so their footage, survey or debrief takes its place.
- **Only the first of each kind opens the study.** Later bodies can be sold, or returned where someone owns them.
- **Owned bodies are a choice.** Returning a Vatborn or Bulwark to House Amarant earns standing instead of the study. Another body, or Amarant's lab records, can still open it later.

### Live specimens

Clement, 2026-12-22: every enemy can be captured alive, using the ordinary [unconscious rules](../decisions/0027-unconscious-bleeding-out-and-captives.md#amendment-2026-12-22-every-enemy-can-be-captured). The findings and containment limits below are proposed.

A live specimen opens the same study as a body, plus a second finding from watching it alive. This is the interrogation project of [ADR 0027](../decisions/0027-unconscious-bleeding-out-and-captives.md#5-what-a-captive-is-worth), extended to creatures. It is a second stage of the same study, so it adds nothing to the count.

**One rule for everything with hit points.** If the hit that takes the last point is non-lethal, the creature is unconscious instead of dead. A soldier next to it can then restrain it before it wakes. The squad can wear it down with guns first and finish with a baton or an unarmed strike.

What differs is the fight that leads up to that last hit, and the player learns that by fighting the creature at all:

| Creature | What makes the last hit hard | Live finding |
| --- | --- | --- |
| Window (built) | Nothing special: it has a human body | How many Windows are at each open case, hidden or turned |
| Afterimage | Only some soldiers can see it, and a lethal hit lets it return | The event as it really happened, whatever the public footage shows |
| Murmuration (built, without the finding) | It is fast, and only the last bird can be caught | A flock ignores a soldier who has not moved this round |
| Vatborn (built) | It throws whoever stands next to it | Who made it: proof against House Amarant, to trade, file or hold |
| Bulwark | The plates stop hits from the front | The command tone: once a mission, a Bulwark loses its turn |
| Silt (built) | One lethal hit kills it, and it dies if left to dry out | How many Silt are at each open case |
| Borer (built, without the finding) | Its hide holds until live water or a fall puts it down | Its tunnels: one hidden way into an undercity site |
| Stoker (built) | It heals until water or a hit to its organ stops it | Its heat follows the city's power draw: a clue to the tap |
| Keelworm | It has to be cut short first | Which shafts it uses, marked on undercity maps |
| Husk (built, without the finding) | A lethal last hit leaves the walking shell; a non-lethal one leaves it whole | What it keeps walking toward: a clue to what happened outside |
| Shepherd | It cannot be harmed until its anchors break | The call that Husks follow: once a mission, turn them away |

**Three entries in the roster are not creatures with hit points.** They are not knocked out, and need no capture rule:

- **Seep** is a growth in the wall. The contained sample the squad cuts out is already alive. Live finding: it grows toward the tap, a bearing on Station Zero.
- **A Fold** is a place. The squad can carry its anchor out unbroken instead of destroying it. Live finding: where the other door leads, a second way into one site.
- **The Regard** is the sleeper looking, not a thing that can be held. Its study comes from the debrief alone, so it has no live finding.

- **The squad has to hold the field.** Large bodies cannot be carried out, so a withdrawal leaves them behind.
- **Live is harder than dead.** The last hit has to be a weak one from the next cell, and the quick kills are ruled out: electrified water kills Silt and a Bulwark.

**Holding them.** Live creatures go to the headquarters Containment room, which must be restored first. It has few places, and large creatures take more than one, so the player chooses what to keep. Each creature held adds researcher exposure and daily spread. Without a free place, a captured creature is killed for its body or sold. Selling it before the study finishes loses the study, as ADR 0027 already says. The places, daily costs, sales and lost studies are [built](campaign.md#captives) for the creatures in the prototype. So is the [second finding](../decisions/0027-unconscious-bleeding-out-and-captives.md#watching-a-creature-alive), except the Bulwark's.

## What the draft shows

- **The ending gates are reachable.** Blind it starts at H1. Sever has two routes, A4 and H15. Ending the Wellspring dependency is H4.
- **Act 1 has enough work.** S1 to S6, A1 and A2, the conventional projects from early deals, and the studies whose creatures or recordings can turn up in act 1 (U1 to U5, U8, U11 and U12) give up to 19 projects before act 2.
- **Restraint and medicine both feed captives** (ADR 0027), so knocking creatures out at range or with a baton needs a Pax or Amarant deal, or stolen gear. An unarmed strike is non-lethal too, but slow.

## Open

- Whether A3 and A4 wait for an act as well as time.
- How an owner finds out that the Bureau copied its gear, when the Bureau tells nobody. [Sharing the pattern](#sharing-a-finding) already angers it.
- Whether factions should want different findings. Today every faction pays the same.
- Whether hybrids that need act 3 evidence (H7, H8, H13 to H15) arrive too late to matter.
- Whether 53 is too many for a short campaign. Trimming conventional second projects that nothing depends on (C2, C7, C11, C13) would leave 49.
- Whether H12 arrives with enough campaign left to use it, since it comes from the act 2 set piece.
- Whether H8 and H12 overlap too much, since both keep a hurt soldier in the fight.
- What each technology costs to use. Exposure or spread is named only where it is part of the idea.
- Whether four Containment places and the daily costs of holding a creature feel right, and whether one can break out.
- Whether the wake count (3 turns) gives enough time to restrain a creature without making capture free.
