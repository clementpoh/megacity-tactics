# 0027: Unconscious, bleeding out and captives (provisional)

- Status: proposed (every open question answered by Clement on 2026-12-16 and 2026-12-17; see "Review" at the end)
- Date: 2026-12-16

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

The [capture amendment](#capturing-enemies-2026-12-23) records what is built for enemies. The [campaign roster decision](0037-campaign-soldiers.md) records the subset implemented on 2026-12-20. The [civilian casualty amendment](0028-rules-consistency-fixes.md#implementation-status) implements HP, stabilisation, wake and death for civilians. Remaining proposals are tracked in the [rules ledger](../design/implemented.md).

[ADR 0039](0039-founding-squad-and-recovery.md#scope-and-consequences) covers the future recovery of missing agents. The playable roster still uses [ADR 0037](0037-campaign-soldiers.md).

## Context

When this proposal was written, zero HP removed a unit from battle and civilians had no HP. Clement asked on 2026-12-16 for a state between fine and dead: unconscious, like X-COM's stun.

Several parts of the design already lean on it:

- **Capture.** Research is evidence-driven (ADR 0016), as captures were in X-COM: Apocalypse. A live captive is better evidence than a body, and ADR 0022 lists capture as a way to get gear. PR 21 (equipment, ADR 0024) names a stun baton "for taking captives" and puts "stun and restraint" on its later list. The story canon lists stun batons and nets among the city's conservative weapons.
- **The cover-up.** A death is a bigger story than a sighting, because the body is evidence (tactical.md, "Civilian harm"). Melee is quiet (ADR 0024). A takedown that leaves no body fits the agency's job.
- **Witnesses and Windows.** Witnessing needs sight (ADR 0008). Windows turn on their first horror sighting and share their sight with every enemy (ADR 0021).
- **The squad is the game.** Soldiers carry stories (mental exposure). Instant death at 0 HP gives no chance to save one.

What it must fit: one HP pool shown as pips, no floating numbers (PR 19); no randomness beyond the shot roll (ADR 0023); statuses with fixed durations (ADR 0009); one unit per cell.

## Decision

### 1. Two states below standing: unconscious and bleeding out

A unit or civilian at 0 HP is **down** rather than removed, in one of two states:

- **Unconscious.** Out of the fight, but in no danger. It wakes after `WAKE_TURNS` (3) of its own turns with `WAKE_HP` (1), standing up on its cell at the end of the third skipped turn, as a knocked-down unit does (ADR 0009).
- **Bleeding out.** Dying. It dies at the end of its `BLEED_OUT_TURNS`th (3) skipped turn unless someone stabilises it first, which makes it unconscious.

Both states:

- **Skip turns.** The unit keeps its place in the initiative order and its turns pass with no AP, so its timers count in its own turns, like knockdown.
- **See nothing.** A down unit has no sight: it does not count for the squad's fog of war, does not trigger or keep a watch, and does not witness. A down Window shares nothing (ADR 0021).
- **Hold their cell.** The body stays on its cell and nothing else can stand there, so one unit per cell still holds. (Stepping over bodies is a later question, with carrying.)
- **Are fragile.** Any lethal damage to a down unit kills it. Non-lethal damage restarts an unconscious unit's wake count (keeping someone down without restraints).
- **Are shown,** not counted: the model lies down, with a countdown of pips for wake or bleed-out. Exact numbers go in the combat log (PR 19).

Knocked down (ADR 0009) stays as it is: a one-turn stumble at full HP that never takes a unit out of the fight.

### 2. Every hit is lethal or non-lethal, from one HP pool

Each source of damage is tagged **lethal** or **non-lethal**. Both take HP from the same pool. What happens at 0 depends on the hit that took the last point:

| Last hit | Squad unit | Human enemy | Civilian | Creature or horror |
| --- | --- | --- | --- | --- |
| Non-lethal | Unconscious | Unconscious | Unconscious | Unconscious (amended 2026-12-22, below) |
| Lethal | Bleeding out | Dead | Bleeding out | Dead |

- **Non-lethal sources:** the stun baton (melee, secondary slot), and the unarmed strike a soldier with a sidearm still has (ADR 0024). Later: nets, stun gas.
- **Lethal sources:** knives, guns, strays, burning, blasts (PR 23). Electrified water keeps knocking down (ADR 0009); it is not damage.
- **Human enemies die from lethal damage** rather than bleed out, so fights stay short and the AI has no rescues to plan. Taking one alive is a choice made with the baton.
- **Squad units and civilians bleed out,** so the player always gets a chance to save them.
- **Creatures and horrors** are knocked out like anyone else. Originally they were immune unless their kind allowed it; see the amendment below.

No randomness is added: whether a hit downs a target is decided by its damage, as now.

#### Amendment (2026-12-22): every enemy can be captured

Clement (2026-12-22): "you should be able to capture all of the enemies, that's one of the things that made apocalypse interesting". This replaces the default immunity he agreed to on 2026-12-17.

- **The unconscious rules apply to every enemy with hit points** (Clement, the same day). A non-lethal last hit leaves it unconscious, and Restrain makes it a captive. There is no research gate, special item or separate rule per kind. This includes Silt, which the original text ruled out.
- **What varies is the fight, not the rule.** A Bulwark has to be reached from behind and a Shepherd's anchors broken first, because that is how they are fought anyway. The [roster check](../design/research.md#live-specimens) goes through each kind.
- **Proposed: a restrained Silt stops drying** (ADR 0020). An unconscious one does not, because its skipped turns count.
- **Seep, Folds and the Regard are not units,** so nothing here applies to them. The first two are recovered as samples. The Regard is the sleeper looking and cannot be held.
- **Proposed: captives need room.** Live creatures are held in the headquarters Containment room, which has few places.

Alternatives drafted and dropped the same day: a separate method for each kind, which asked the player to memorise recipes; shutting a creature into a small space, which failed on the generated maps because most pools are already small and almost no room is sealed; and restraining a creature with no step left to take, which worked on the maps but added a second capture rule that the first one makes unnecessary.

### 3. New commands

- **Stabilise** (`STABILISE_AP` 2): a squad unit next to a bleeding-out squad unit or civilian makes it unconscious. It still wakes as usual.
- **Restrain** (`RESTRAIN_AP` 1): a squad unit next to an unconscious enemy makes it a **captive**: it stays down for the rest of the mission and no longer wakes. No item is needed in the prototype; restraints as a belt item can come with loadouts.
- **Finishing** a down enemy is an ordinary attack with a lethal weapon, which kills it.

### 4. The end of the mission

- **The battle is won** when no enemy is standing, and lost when no squad unit is: down units do not keep a mission going.
- **If the agency holds the field,** everyone down comes home with the squad, as dropped gear does (ADR 0024): bleeding-out squad units are saved (wounded; recovery time is for the city layer), unconscious enemies become captives, down civilians are handed to the medics.
- **If the squad loses or withdraws,** down squad units are lost. (Withdrawal and carrying are later.)

### 5. What a captive is worth

- **Evidence.** A captive is a recovered item for research (ADR 0016), worth more than a body: it opens an interrogation project as well as what the body would. A captured Window is the strongest evidence the first act can give.
- **Politics.** A captive faction agent belongs to someone. Holding one is the agency detaining a faction's people; returning one earns standing with its faction, as returning a Vatborn body does with Amarant (enemies.md). The costs are for the faction design, not this record.

#### Amendment (2026-12-17): selling captives (proposed)

Clement (2026-12-17): captives can be sold or traded to factions, for example for research, and not only Windows: every captured horror. Any horror that can be knocked out (section 2) can be sold.

- **Civilians are never captives** (Clement, 2026-12-17). The squad can knock a civilian out (section 6) and restrain one, which keeps it down for the rest of the mission so it cannot wake, flee into view or witness. But it never counts as a captive: at the end it goes to the medics and is released (section 4), and it cannot be kept, ransomed or sold. Restraining adds no harm beyond the knockout, which already counted as deliberate harm. This includes a Window that has not turned: to the agency it is still a civilian, so it goes back to the city still hidden.
- **Every captive has the same fates after the mission:** keep it (for research), give or sell it back to its owner, or sell or trade it to another faction. A horror has no owner, so it can only be kept or sold. A living Window is never returned to its family (ADR 0021).
- **A sale works like sharing a finished project** (ADR 0016): for funding, standing, or a trade such as a faction's gear or research. The faction knows what it is buying.
- **Selling a horror** (agreed in principle; the costs below are proposed, following existing rules):
  - The buyer learns part of the truth, as with shared findings, which moves it toward an ending family.
  - The sleeper gets an eye inside the buyer: a sale raises spread, as selling horror-derived tech does ([Story](../design/narrative/story.md#research-and-technology)), and the buyer may start its own unknown research on it.
  - A captive sold before its research (interrogation, autopsy) finishes takes those projects with it; selling afterwards costs nothing in research.
  - Buyers differ: Amarant and Panorama pay well, Skyward pays best and does the most harm, Pax would rather seize one than buy it. Prices are faction data.
- **Human captives** (Clement, 2026-12-17: yes, and they can also be given or sold back to their own faction):
  - **Give back:** standing with its faction, as section 5 says.
  - **Sell back (ransom):** funding from its faction, and less standing than giving it back (proposed).
  - **Sell to someone else:** an agent sells for what it knows, not for the horror, so it costs no spread and hands the buyer leverage over the agent's faction. If the owner learns of it, it costs more standing than giving the agent back would have earned (proposed).

### 6. Knocking out a civilian

A civilian who is unconscious when a horror happens does not witness it. Knocking one out on purpose is a takedown of a member of the public, so it counts as deliberate harm (tactical.md), as shooting an unturned Window does (ADR 0023). It trades a horror witness for an assault complaint, which is a smaller story but not free. Accidental knockouts (a non-lethal area weapon, later) count as accidental harm. A civilian who bleeds out and dies counts as a death, at the full cost.

### 7. Prototype weapons

| Weapon | Slot | AP | Damage | Kind |
| --- | --- | --- | --- | --- |
| Knife | Secondary | 2 | 4 | Lethal (unchanged) |
| Stun baton | Secondary | 2 | 3 | Non-lethal |
| Unarmed strike | (always) | 2 | 2 | Non-lethal |

Working, against a pump-station enemy with 8 HP assuming every attack lands, as on a flank:

- Knife: 8 / 4 = 2 hits, 4 AP, one turn. It dies.
- Baton: 8 / 3 = 2.67, so 3 hits, 6 AP, one and a half turns. It goes down, and restraining it costs 1 AP more: 7 AP in all, against 4 for the kill.
- Unarmed: 8 / 2 = 4 hits, 8 AP, two turns.

So taking a captive costs nearly twice the AP of a kill and keeps a soldier in melee for an extra turn. A captive that is left unrestrained wakes 3 of its turns later with 1 HP, one baton hit from going down again.

The prototype squad would keep the knife; one soldier carries a baton instead, so the mission can test capture. Civilians would get `CIVILIAN_HP` (3), needed anyway once strays can hit them (ADR 0023).

## Options considered

**How stun works**

1. **One HP pool, each hit lethal or non-lethal** (recommended). One bar of pips, one number in the preview, and the hit that took the last point decides. A captive comes in hurt, which is fine at this level of abstraction.
2. **A separate stun track, as in X-COM.** Stun damage adds up apart from HP, and a unit goes out when stun reaches its current HP; stun drains every turn. More faithful, and a stunned enemy wakes unhurt, but it doubles the health display and every preview, and the drain is one more tick to test.
3. **Stun as a status only.** A baton hit knocks down (ADR 0009) and any knocked-down enemy can be restrained. Fewest rules, but capture becomes a one-hit trick, and nothing comes between knocked down and dead.

**What lethal damage does to the squad**

1. **Bleeding out for 3 turns, saved by stabilising** (recommended). Gives a rescue to play for, and death stays real.
2. **Instant death at 0,** as now. Simplest and harshest.
3. **Always unconscious, dead only when finished** (Phoenix Point style). Kind, but takes the weight off losing a soldier.

**Waking**

1. **Fixed 3 turns, wake with 1 HP** (recommended). Exact for replays, and restraint matters.
2. **Down for the rest of the mission.** Simpler, but then restraint is pointless and a squad unit knocked out is as gone as a dead one for the fight.

**Carrying bodies**

1. **No carrying in the prototype** (recommended). Holding the field brings everyone home, which is all the prototype needs.
2. **Carry now:** pick up a down body (1 AP), both hands full (no main weapon), moves at double cost. Needed later for withdrawal and civilian rescue, not for one mission that is won or lost.

## Decided picks

Clement's answers, all taking the recommended pick:

1. **Stun model:** one HP pool, every hit lethal or non-lethal (2026-12-16).
2. **Squad at 0 from lethal damage:** bleeding out for 3 turns, saved by stabilising (2026-12-17).
3. **Who bleeds out:** squad units and civilians; human enemies hit lethally die (2026-12-17).
4. **Waking:** after 3 turns with 1 HP (2026-12-17).
5. **Restraint:** a 1 AP command, no item needed in the prototype (2026-12-17).
6. **Carrying** was deferred on 2026-12-17. The civilian exception below was adopted on 2026-12-21.
7. **Knocking out civilians:** allowed; it stops them witnessing and counts as deliberate harm (2026-12-17).
8. **Creatures and horrors:** immune unless their kind allows it; turned Windows can be knocked out (2026-12-17). Replaced on 2026-12-22: every enemy can be captured (section 2 amendment).

**Why 1 HP on waking.** With one HP pool, an unconscious unit is at 0 HP: the hits that put it down used up all its HP. Waking does not heal it, so it gets back only `WAKE_HP` (1) to be standing at all. That keeps the rule simple and means a captive left unrestrained wakes one hit from going down again. A soldier who was knocked out comes back fragile too; healing is for medkits (later) or the city layer between missions.

## Civilian transport (2026-12-21)

An agent can reach someone in time to stop bleeding but leave them on a burning tile. First aid extinguishes the person. The floor can reignite them on the next civilian phase. Two actions give the squad a way to change that outcome. Squad casualties and captives still stay in place.

- **Pull back** moves an agent one step directly away from an adjacent downed civilian on the same floor and moves the patient onto the vacated tile. Charge the normal step plus 1 AP. Both destinations must be clear of fire and live water. Normal corner, rail, obstruction, movement and reaction rules apply. Neither pulling nor lifting stops bleeding.
- **Pick up** costs 1 AP. A single downed civilian shares the carrier’s position and remains exposed to blasts and fire. A carrier can move, use doors and lifts, turn, delay, stabilise their passenger, hand them over or extract. Carrying doubles step and lift costs. A teammate can still give first aid. A passenger who bleeds out frees the carrier’s hands.
- **Set down** costs 1 AP and requires a free, safe, reachable adjacent tile on the same floor. A stabilised passenger counts down to one phase remaining, then wakes on the ground at the next civilian phase. If the carrier falls, another agent can take or pull the patient. If the carrier dies, the patient stays on the vacated tile.
- **Evacuate patient** hands the passenger over for free when the agent stands on an exit. A trial departure includes that handover. A passenger can still be bleeding. Only bystanders count toward the evacuation objective. A carried press member stays on the witness roll and the crew cannot be dispatched again. The Last Tram settles receipts at handover.
- The rules amend ADRs 0008, 0012, 0028, 0043 and 0044. Campaign journal 14 and tactical recording 16 share the new commands. A passenger records the carrier ID in the state hash only while attached. Previous recordings have no passengers and retain their original hashes.

## Capturing enemies (2026-12-23)

Clement (2026-12-23) asked for capture to be built, starting with knocking out and restraining enemies in a mission. This section records what the game now does and where it differs from the text above.

- **Subdue** is the baton hit: the ordinary melee roll, 2 AP, 3 damage, non-lethal. A hit that takes the last hit point leaves the enemy unconscious. Another hit on an unconscious enemy restarts its wake count. It works on every enemy kind, and a Bulwark's front plate stops it as it stops a knife.
- **Restrain** costs 1 AP next to an unconscious enemy and keeps it down until the mission ends.
- **Every agent carries the baton as well as the knife until loadouts exist** (Clement, 2026-12-23). Section 7 gives it to one soldier in place of the knife. There is no loadout to choose that soldier with, and fixing it to one agent would leave squads without that agent unable to capture anyone. The unarmed strike waits for loadouts too, because an agent with a baton has no use for it. Loadouts now exist: the baton takes the secondary slot, and an agent without a knife has the unarmed strike. Fights with the old issue keep both weapons.
- **A restrained Silt stops drying,** as section 2 proposed. An unconscious one still dries out, and dies if it runs out of turns.
- **An unconscious Stoker** neither heals nor vents. It starts again if it wakes.
- **A plain click never kills an unconscious enemy.** It restrains one within reach. Killing it takes the Melee or shot order from the tile menu.
- **The mission report lists who was taken alive:** every enemy down when the squad holds the field, restrained or not (section 4). A captive counts as a defeat for the Daybook, and costs its owner nothing in property loss.
- Knocking out civilians (section 6) and what happens to captives after the report both followed, below.
- Campaign journal 29 and tactical recording 28 add the two orders. An enemy's down state enters the state hash only while it is down, so earlier recordings keep their hashes.

## Captives after the mission (2026-12-23)

Clement (2026-12-23) asked for the agreed ideas that were not built yet. This section records how section 5 and its amendment work in the campaign. Five rules fill gaps in the text above: the places, a gunman's employer, Amarant's claim on its grafts, the owner learning of a sale, and putting horrors down. Clement confirmed all five on 2026-12-24. All numbers are placeholders.

- **Keep is the default.** A filed report brings every captive to headquarters. The other choices are orders given there at any time between missions, one captive at a time. They are final.
- **Places.** Captives live in the Containment room, which has four places once it is restored and none before. A 2×2 creature takes two. While there are more captives than places, the Bureau can neither wait a day nor launch a mission, so the player has to decide.
- **Owners.** A gunman is a hired hand. The employer is the faction with the worst relations with the owner of the address, leaving out the Senate and the crew that visited. The mission seed breaks ties. Vatborn and Bulwarks are House Amarant's property, as [research.md](../design/research.md#technology-by-creature) already treats their bodies, so they can be returned or ransomed too. Silt, Windows and Stokers have no owner and can never be returned.

| Choice | Open for | Funds | Standing with the owner | Other effects |
| --- | --- | --- | --- | --- |
| Keep | everyone | none | none | A horror adds 1 spread a day where it was caught and 1 lab exposure |
| Return | owned captives | none | +4 | none |
| Ransom | owned captives | base price | +1 | none |
| Sell a person | the owner of the raided address | 2 × base | −5 | no spread and no loss of secrecy |
| Sell a horror to House Amarant or Panorama | horrors the buyer does not own | 1.5 × base | −5 if owned | Secrecy −3, spread +5 in the buyer's home district |
| Sell a horror to Skyward | horrors | 2 × base | −5 if owned | Secrecy −3, spread +10 in Skyward's home district |
| Put down | horrors | none | none | Frees the place. The body still serves a study |

- **Hired hands since journal 41** ([ADR 0053](0053-armed-groups.md), confirmed by Clement on 2026-12-24): their group pays the ransom, with no standing, and a return waits until a statement has named the employer.
- **Base prices:** gunman 10, Silt 10, Window 15, Stoker 20, Vatborn 20, Bulwark 30.
- **The owner always learns of a sale to someone else.** Section 5 says "if the owner learns of it"; a hidden roll would make the price impossible to judge.
- **A faction with Reserved terms buys nothing,** but still takes its own people and property back. Pax never bids for a horror.
- **Putting a horror down** comes from [research.md](../design/research.md#live-specimens). People cannot be put down.
- **An unfinished study leaves with its captive.** The retained Vatborn and the first captured Stoker are the laboratory's samples. Returning, ransoming or selling one before its study is filed closes the study. A finished study stays.
- **The Vatborn's custody question stays in the debrief** ([ADR 0047](0047-vatborn.md)). Taken alive, a Vatborn that is returned there never reaches the cells. One that is kept needs a place like any other captive.
- Interrogations and the second finding from a live specimen [followed](#questioning-captives-and-knocking-out-civilians-2026-12-24).
- **Not built:** buyers moving toward an ending, trades for gear or research, and breakouts.
- Campaign journal 30 records each choice. Reports filed under earlier versions keep their results: their captives were listed and let go.

## Questioning captives and knocking out civilians (2026-12-24)

Clement (2026-12-24) asked for the two agreed rules that were still missing, and restated the limit on them: only enemies can be taken home, held, sold or questioned, while a civilian can be knocked out during a mission as deliberate harm and is always released at the end. Sections 5 and 6 did not say how questioning works or what it gives. The rules below fill those gaps. Clement accepted them for now on 2026-12-24. All numbers are placeholders.

### Questioning a person

- **Asking a gunman who hired them** costs one day and nothing else. It needs a restored Containment room, and the gunman has to stay until the day is over. Letting them go first ends it.
- **The answer is a statement** against the employer, once for each raid, because everyone on a raid was hired for the same job.
- **A statement is used once, or held.** Showing it to the owner of the raided address earns +4 standing with them and costs −5 with the employer. Selling it back to the employer pays 10 funds, the same as a gunman's ransom, and costs −2 standing. A faction with Reserved terms buys nothing back.
- **Handing back someone who has talked** earns +2 instead of +4. Their employer knows what they knew.

### Watching a creature alive

- **It is a second stage of the same study.** The study has to be finished and the Laboratory open. It has a study's usual price: 10 funds, one day, 5 spread where the creature was caught and 1 lab exposure. The creature has to stay until it is done. Each kind has one finding, and it is permanent.

| Creature | Finding |
| --- | --- |
| Window | Every open case says how many Windows are there, hidden or turned |
| Silt | Every open case says how many Silt are there |
| Stoker | Its heat follows the city's power draw: a clue to the tap |
| Vatborn | A statement against House Amarant, which the Senate would like to see. It works like a gunman's, but showing it also costs 3 secrecy, and Amarant pays 20 to have it back |

- **The Window and Silt findings changed.** The draft named the district of the next case. New cases are only decided on the day they open, so a named district would have been a promise the game could break. A count at each open case is always true and helps choose a squad.
- **The Bulwark has no finding yet.** The draft command tone makes a Bulwark lose a turn, but only one Bulwark appears in a campaign, so there would be no second one to use it on.
- Findings say what a creature does and never what it is ([ADR 0051](0051-unexplained-horror.md)).

### Knocking out a civilian

- **Subdue** works on an adjacent civilian: 2 AP with a baton, at the 80% chance a shove has. A hit always knocks them out, since the baton does 3 damage and a civilian has 3 HP. It is offered only in the tile menu, with its price, and never on a plain click.
- **It is deliberate harm,** charged once a person: 2 scrutiny and 20 base cover-up, as for a shove. A miss harms nobody.
- **They see nothing while they are down.** They wake after three civilian phases. Bystanders who see the takedown run, as from any other blow.
- **Restrain** costs 1 AP next to an unconscious civilian, keeps them down until the mission ends and adds no further harm. They are then released, and never reach headquarters. This includes a Window that has not turned.

Campaign journal 37 records questions and statements, and tactical recording 34 the two orders. Earlier saves and recordings have neither, so they replay unchanged.

## Field stims (2026-12-24)

House Amarant's field stim gets a downed agent up in the field, as the research web lists for C8. The numbers are placeholders and the details are Claude's choices, open to review:

- **1 AP, one use, on an adjacent agent who is bleeding or unconscious.** They are up at once with 4 HP and act on their next turn.
- **It is not a cure.** They still count as downed, so they need days to recover after the mission.
- **It works on the squad only.** Civilians and enemies keep their own rules.
- **Two bodies cannot stand on one tile,** so it is refused while somebody else is there.
- **Treating someone who is bleeding counts as a save** for the Medic knack and the shared memory, like first aid.

## Consequences

- **Unit state.** `Unit` gains a life state (standing, unconscious with a count, bleeding out with a count, captive), an enum rather than flags, covered by the state hash. Today's `remove` on death stays for the dead; down units stay in the unit list.
- **Damage carries a kind.** Melee and shot resolution pass lethal or non-lethal; weapons gain the tag (ADR 0024's weapon table).
- **Sight.** Fog, watch, witnessing and Window shared sight skip down units. One helper (`can_see`) so the four cannot disagree.
- **Outcome.** `Battle::outcome` counts only standing enemies; results gain captives and saved soldiers.
- **Civilians.** Civilians gain HP and a down state. This lands together with ADR 0023's civilian hits, and extends ADR 0008.
- **Golden values.** Missions that end with every enemy dead are unchanged, except that a squad unit at 0 now bleeds out instead of vanishing. The golden replay moves if any squad unit reaches 0 in it.
- **Tests.** Scenarios for: a baton taking an enemy down, not killing it; waking after 3 turns at 1 HP; lethal damage on a down unit killing it; stabilising before the third turn saving a soldier and missing it losing one; restraint stopping the wake; an unconscious civilian not witnessing; a down Window sharing no sight; the battle ending when every enemy is down; and a property test that a down unit never gets AP.

## Review (2026-12-16 and 2026-12-17)

Clement chose the stun model on 2026-12-16: one HP pool, with every hit lethal or non-lethal (option 1 under "How stun works"). On 2026-12-17 he said yes to the recommended pick for every other open question (see "Decided picks"). The numbers stay placeholders.

## Proposed amendment (2026-12-17)

[ADR 0028](0028-rules-consistency-fixes.md#implementation-status) records the adopted civilian consequences of injury, fire and first aid.
