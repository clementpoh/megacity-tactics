# 0016: Research structure: an evidence-driven web with revelation case boards

- Status: accepted for the evidence web, starting projects, sharing and the archive; the revelation case boards are playable and stay proposed until playtesting (see Decision)
- Date: 2026-12-12

## Context

[Story](../design/narrative/story.md#research-structure) already set three research tracks (conventional, the unknown, hybrid), that investigation in the field feeds research through recovered evidence, that the archive opens through a cipher project, and that hybrid tech unlocks endings (memory-dampening for Blind it, a replacement Veil source for Sever). Nothing said how projects connect. Clement asked what the tech tree should look like.

Three shapes were considered:

1. **A classic fixed tree:** every project and prerequisite visible from the start. Simple to read and build, but evidence could only speed projects up, which contradicts the canon that the field feeds the lab, and it is the most derivative of X-COM.
2. **An evidence-driven web:** projects appear when faction tech or recovered evidence arrives, as captures and artefacts did in X-COM: Apocalypse. Fits the canon. Its risk is a player stuck with no evidence.
3. **A case board:** no tree; missions drop clues, and the player links clues into questions that become projects. The most original, but it duplicates investigation and costs the most to design and balance, and players may get stuck or brute-force links.

## Decision (proposed)

Clement chose a middle path on 2026-12-12:

- **Day-to-day research is the web (option 2).** Conventional gear is mostly acquired by licence, trade or theft, with short lab work to reverse-engineer or upgrade it. Every unknown project needs a recovered item and costs exposure and the sleeper's attention. Every hybrid project has one conventional parent and one unknown parent, and gives new verbs rather than bigger numbers. The archive is a linear spine of 3 or 4 cipher stages.
- **Research is open from day one.** Clement asked (2026-12-12) that the lab have work before any evidence or faction deal: the agency has its own human starting projects (placeholders: forensics, cordon kit, lean composites, signals, home-built charges, the first cipher stage) that cost only time and money and can parent hybrids.
- **Proposed, not yet decided: the three revelations that gate the acts as case boards (option 3, small).** Built on 2026-12-24 ([how they work](#implementation-note-2026-12-24-case-boards)), and not accepted until playtesting shows they do not stall players. The one source, the Wellspring link and what happened outside are each a board of about 5 to 8 slots. Correct links fill it and advance the act; wrong links are false leads that cost time and exposure and can start a bad mission. Each slot accepts 2 or 3 pieces of evidence, and calendar anchors drop key clues as a backstop.
- **Sharing:** any finished project can be given to a faction for money or standing; the faction learns part of the truth, gains the tech and may sell it on (spread).

The details are in [Story](../design/narrative/story.md#research-structure), "Research structure". The project count (about 40), board size, gear families and hybrid examples are placeholders.

## Amendment — Bureau investigations

Accepted 2026-12-20 as design direction. The first sample and lab order are playable.

The [hospital paper playtest](../design/political-missions.md#the-register-in-bureau-custody) exposed two choices with an obvious answer. The Bureau could pursue every free lead at once. Making personal inspection a shortcut around laboratory work also assumed a director with a personal exposure risk.

Keep the [director undefined](../design/README.md#the-player). Staff carry out investigations and report through the case file. Automatically pursue independent routine leads using information the Bureau already has. Reserve orders for resource commitments, risk, disclosure and irreversible changes.

Adopt [Inspect, Research, Share and Preserve](../design/evidence.md#actions-can-follow-one-another) as compatible actions over time. Track the original, its condition and recipients' knowledge independently. Sharing evidence is possible before a project is complete. Rewards for sharing completed research remain separate. The proposed case boards and the archive cipher retain their existing status.

## Amendment (2026-12-22): technology from every creature (proposed)

Clement (2026-12-22): "you should be able to get researchable technology from each of the aliens you capture/dissect". The draft web had a study for nine of the fourteen kinds in the [roster](../design/enemies.md#shape-of-the-roster) and a technology for eight.

- **Every kind has one study and one technology.** The study gives a finding about the creature. The technology is a hybrid, so it still needs a finished human parent.
- **A body or sample is enough.** Kinds that leave no body use the evidence they do leave.
- **A live specimen adds a second finding** to the same study. Every enemy with hit points can be captured from the first meeting ([ADR 0027 amendment](0027-unconscious-bleeding-out-and-captives.md#amendment-2026-12-22-every-enemy-can-be-captured)).

- **The creature names the field** (Clement, 2026-12-23: the Bulwark "should lead to better materials technology and better armour"). What makes a creature dangerous decides what its technology is about. The first set, drafted the day before, was mostly gadgets with no clear link to the creature.
- **Better gear is allowed.** This relaxes the original rule for hybrids, "new verbs rather than bigger numbers". Better armour is a bigger number, but it should still change how the squad plays: Bulwark plate protects like heavy armour without slowing the wearer.

Alternatives: letting a study give its technology directly would save the new hybrids, but it drops the human half that ties research to the factions. Requiring a live capture for the technology would make the riskier fight compulsory, when it should be a choice.

The projects are listed in [Technology by creature](../design/research.md#technology-by-creature). The draft grows from 41 projects to 53. Vatborn tissue (U3) and the heat organ study (U8) are playable.

## Consequences

- If the case boards are adopted, most of their flavour lands on the story moments, for a fraction of their design work (a rough guess, not measured).
- The open question of what gates the acts leans further toward research; the anchors' clue drops are what stop stalling, and need playtesting.
- Investigation sites now supply evidence for the first study.
- The wider research web remains a proposal, apart from the projects below.

## Implementation note (2026-12-24): research that leads to gear

Clement agreed to build human research from day one and technology from captured creatures. Twelve projects join U3 and U8. [What you can research](../design/research.md#what-you-can-research) lists them. These choices fill gaps in this record and are open to review:

- **One engineers' project at a time.** Human projects and hybrids share the engineers. Creature studies run beside them, as U3 and U8 already do.
- **Rooms.** Starting projects need no room, conventional ones need the Workshop, and studies and hybrids need the Laboratory.
- **Two conventional projects open on day one,** because the Bureau already owns a rifle and a suit of plate. The design opens them on the first licensed, traded or captured item, and those routes are not built.
- **A finished pattern means the item never runs out.** It does not anger the item's owner yet. How an owner finds out is still open.
- **New armour is scarce.** Research makes 3 composite vests, 2 sealed suits and 2 suits of Bulwark plate.
- **A body opens the study without a custody choice,** a Bulwark's included. The Vatborn keeps its own choice.
- **Hybrids cost the same exposure and spread as a study.**
- **Linked sights never applies to reaction shots.** An agent on Guard still needs to see the target.
- **What a squad knows is fixed at dispatch,** like Stoker intelligence. Mission recordings and the state hash include it only when there is something to include, so older recordings replay unchanged.

**Live findings are built** for the Window, Silt, Stoker and Vatborn, with the [price and effects in ADR 0027](0027-unconscious-bleeding-out-and-captives.md#watching-a-creature-alive).

The Stoker's Heat cell and the Vatborn's Muscle grafts followed the same day, in the note below. S1, S2 and S5 wait for evidence and belt items.

## Implementation note (2026-12-24): Stoker and Vatborn technology

Clement agreed to give the creatures that had no technology one of their own. That is Heat cell (H4) for the Stoker and Muscle grafts (H6) for the Vatborn. Both needed a human half first, so the Pax cell carbine (C4) and the Amarant field stim (C8) are built with them. The picks come from the research web. How they work is Claude's choice and open to review:

- **C4 and C8 open on the first item the Bureau gets hold of,** as this record intended for conventional projects. Buying one is enough, and losing it afterwards does not close the project.
- **Heat cell removes the cell carbine's shot limit.** It does not end the Wellspring dependency yet, because cells have no recharge price yet.
- **Muscle grafts is a decision about a person,** made once for each agent in their file. It costs funds and days off duty and cannot be undone.
- **The Vatborn's own strengths are what the agent gets:** weight does not slow them, and they shove further.
- **House Amarant's anger is a single fall in standing** when the research is finished. Repeating it for each operation would punish the player for using what they paid for.
- **The operation adds no laboratory exposure of its own.** The project already has the usual price in exposure and spread.

Considered: grafts as a piece of armour, which any agent could put on and take off, so nobody would be changed by it. Grafts for the whole squad at once, which removes the choice.

## Implementation note (2026-12-24): case boards

Clement agreed to build the boards. [Case boards](../design/research.md#case-boards) describes play. This record left these points open, and the choices are open to review:

- **Five questions to a board, one board at a time.** The next act's board stays out of sight until the current one is finished. Evidence for it can arrive early and waits with the rest.
- **Winning an Investigation brings home a document and winning a Rescue brings home somebody's account.** Each bears on a question that nothing on file can answer yet, so no clue is wasted. Finished creature studies, the live Stoker finding, the Early Ward screening and interview, and the records stack under headquarters count too.
- **The evidence office checks one link a day, free of charge.** No room has to be restored. A pair that failed cannot be tried again.
- **A false lead costs 1 lab exposure and 5 spread** in the district the evidence came from. The spread is the price that matters today, because exposure has no effect of its own yet.
- **Every 30th day the post brings a missing document.** This stands in for the calendar anchors, which are not built.
- **A finished board begins the next act and makes later wins count for more.** Investigation and Containment wins clear 3 more spread for each finished board. No enemy, case or project waits for an act yet.
- **Host recognition, agreed 2026-12-25.** Let an act matter to the people asking for help. From the next mission onward, add 2 host standing on each requested win matching a completed board. The Source recognises Rescue, Wellspring recognises Containment and Outside recognises Investigation. Check the invitation recorded for the case. Apply the award once alongside ordinary standing, whatever the filing. A link completed that night cannot change the report just filed. Other contracts, defeats, raids and uninvited interventions earn nothing extra. The award persists across later acts. Tune `BOARD_STANDING` in `boards.rs`.
- **The screen never hints that the right evidence is already on file.**
- **A finished board shows two signed accounts and one fact that fits neither,** following [ADR 0051](0051-unexplained-horror.md). The act 2 board stops at the Wellspring. What the dome is for stays with the archive.

Two parts of the proposal are not built. A false lead does not send the squad on a bad mission, and Forensics does not flag false leads.

Alternatives: charging funds for a check would punish the players who are already short of money. Handing out documents at random would leave some campaigns with several answers to one question and none to another.

## Implementation note (2026-12-24): sharing

Clement agreed to build sharing: trading a finding to a faction for favour or gear, at some risk. [Sharing a finding](../design/research.md#sharing-a-finding) describes play. The decision above says what a faction gets, but not the terms. These choices fill the gaps and are open to review:

- **The Bureau is paid once for each finding.** Selling the same page to nine factions would make research a business. Several factions can still end up knowing it.
- **Gear is a third payment.** Only a faction that makes something scarce can offer it, and it gives its own make.
- **A licence is a fourth payment.** Clement asked on 2026-12-24 whether sharing should be more like licensing, or whether that would be too strong, and agreed to add it beside the others. One faction pays a third of the price every 7 days. Letting every faction hold a licence would pay up to nine times over. Only starting projects and new technology qualify, because the Bureau cannot license another maker's pattern, and a creature study is a secret rather than a product. The licence ends for good if the holder sells the finding on or stops dealing with the Bureau.
- **Any faction above −6 standing will trade.** Nobody has a special interest in a subject yet, so the choice turns on standing, on what the faction makes and on who hires patrols against whom.
- **"Gains the tech" means its patrols.** The gunman on a patrol that the faction pays for can use a shared rifle, suit or training. The rest of the patrol keeps the employer's kit, because a whole patrol in Bulwark plate would be a wall.
- **"May sell it on" is one roll after three days:** 50%, or 20% at +6 standing or better. It goes to whoever the faction gets on with best. The second buyer keeps it.
- **News of the horror costs 3 secrecy each time a faction learns it,** the same as selling a captive horror. A resale also adds 10 spread in the second buyer's home district. Sharing it once does not add spread, so a trusted friend is the safer choice.
- **An owner finds out at once.** Passing on a pattern copied from a faction's gear, or a study of an Amarant creature, costs 5 standing with its owner. This answers part of how an owner finds out. Copying the gear for the Bureau's own use still angers nobody.
- **Findings that a patrol cannot use and that do not touch the horror carry no risk.** These are Signals, Quiet rounds, Cell carbine and Field stims. The last three still offend whoever makes the original.

A faction's knowledge does not move it toward an ending yet, because endings are not built. The record of who knows what is kept for that.

Alternatives: letting every faction buy every finding would pay up to nine times. Fixed interests for each faction would give each one more character, but would need nine lists to balance before anyone has played it.

## Implementation note (2026-12-26): the Borer, the Husk and the Murmuration

Clement asked for the three studies and the gear they lead to. [What you can research](../design/research.md#what-you-can-research) describes play. The web gave each project one line, so these choices fill the gaps and are open to review:

- **Three projects come first.** Each technology needs a human project that was not built: Home-made charges (S5), Sedative darts (C9) and the Drone pattern (C10). S5 opens on day one. C9 follows Field stims. C10 waits for the first Panorama drone, as C4 waits for the first cell carbine.
- **Gut stone marks a Borer through walls.** The squad already hears it digging, so the study turns a sound into a place. A Borer that is knocked out is not marked.
- **Husk tissue marks the shell's next steps.** Nothing the squad carries hurts a shell. Knowing its path is what lets them lead it into fire or live water. The marks come from the same plan that the shell then follows.
- **Flock dissection rewards an Aimed shot.** Instead of a separate lead bird to click on, an Aimed shot that hits finds it, and the whole flock scatters. Other shots still take one bird.
- **Gut stone and Husk tissue are evidence** on the act 2 and act 3 boards. The flock's is not, because no question on a board concerns it.
- **The Cutting rig has no limit on uses.** It costs a backpack, 2 AP and a turn beside the wall. Being quiet is its point: a charge is cheaper but everybody hears it.
- **Last stand works by itself.** Choosing when to use it would mean pausing an enemy's turn. The turn in which the agent falls is not one of the two. Nothing cuts it short, since the web promises two turns, and it always ends in going down unless somebody heals them.
- **The Flight harness is a leap, not flight.** It has 3 uses, and it lands within 4 steps and one level. Guard shoots at the landing rather than the flight, as the squad's own Guard does with a Murmuration.
- **Two of each are made,** like the other suits and devices from this track.

The Replacement Veil source (H15) needs the archive and is not built. Neither are live findings for the three creatures, or the founding-era doors that the rig should open.

Alternatives: charging the rig with a few cuts a mission would have made it a second belt of charges. Letting the harness hover would make walls and floors matter less for the rest of the game.

## Phase 4C.2 — heat organ study

The [first project](../design/research.md#heat-organ-study) tests whether paying for knowledge changes the next encounter. A successful [Stoker case](0040-tactical-targeting.md) supplies one sample automatically. Keep the first source district. Further samples never replace the original or restart work. A defeat, a restarted attempt and the standalone arena grant no sample.

Order the study once in the restored Laboratory. Immediately charge 10 funds, record 1 lab exposure and add 5 spread in the source district, up to 100. A refused order changes nothing. One day of work completes on a wait or debrief. Send the finding through Bureau mail and brief all future dispatches. Existing assignments retain their original intelligence. Exposure has no further effect until staff rules arrive. Starting projects, sharing and the rest of the web are still proposals for implementation.

## U3 · Vatborn tissue

The [Isolation Wing escape](0047-vatborn.md#isolation-wing-escape) offers one body. Retaining it opens U3 in the office. Use the same Laboratory requirements, price, duration, exposure and local spread as the heat organ study. Each project has its own state and source. Exposure accumulates across studies. The U3 finding stays at headquarters and arrives by mail. Completing U3 also briefs the squad before the [Bulwark breach](0046-bulwark.md#packing-bay-breach). Alternative evidence from lab records and H6 remain proposals.

## Exposure assessment

Use the existing lab costs and one-day schedule for the [first exposure assessment](../design/research.md#exposure-assessment) after B42. The case report gives the lab its evidence and Market ward is its source. Keep the report and the baseline available at HQ after mail changes. This is a step in the recovery case, outside the draft technology count. Campaign journal 27 records the order. The report itself follows from prior dispatches and the day clock.

## Diagnostic screening

Require both the baseline and living evacuees for [civilian screening](../design/research.md#diagnostic-screening). Charge one laboratory order for the group in Terrace ward. Add one day to the usual one day for a missing door log and one for hospital records. Retain access under either custodian. For the prototype rotate trauma, exposure and active link across the three patient IDs using the campaign seed. The lab reports only on people evacuated and only once the order completes. Screening establishes care needs without explaining the phenomenon or deciding allegiance.

## Early Ward interview

[Suppression therapy](0039-founding-squad-and-recovery.md#civilian-care) is care by the custodian. It needs no separate laboratory work and adds no spread or research exposure. Once stable, the patient can give an account of the sound below the lift. File that account separately from the screening report with the same district of origin. It can answer the Wellspring board’s question about sound through the usual link test. Keep the other routes to that answer open.
