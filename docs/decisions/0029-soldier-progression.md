# 0029: Soldier progression: small stats by use, and knacks earned by deeds (provisional)

- Status: proposed (model chosen by Clement "for now" on 2026-12-17; see "Review" at the end)
- Date: 2026-12-17

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

The [campaign roster decision](0037-campaign-soldiers.md) records the subset implemented on 2026-12-20. The first playable knacks were Quickdraw, Sentinel, Medic, Usher, Spotter, Deadeye and Anatomist. Seven more followed on 2026-12-25, Breacher and Quiet hands among them. ADR 0037 defines their effects and takes precedence over the example list below. Remaining proposals are tracked in the [rules ledger](../design/implemented.md).

The [later personnel design](0048-bureau-personnel.md#what-this-changes) revises individual starting attributes, professional training and staff pools. [ADR 0037](0037-campaign-soldiers.md) describes progression in the current campaign.

## Context

Clement asked on 2026-12-17 for character progression: soldier stats and how they improve. The rules audit of the same day lists soldier stats as a missing tactical rule. Today a squad unit has HP (10) and initiative (9) set by the prototype map, and a shot's hit chance is the weapon's accuracy alone (ADR 0023). Nothing about a soldier persists between missions.

What it has to fit:

- **Fun to the end** ([Campaign structure](../design/narrative/campaign-structure.md#fun-to-the-end)): escalate by kind, not stats (enemies never scale with the squad); new tech gives new verbs, not bigger numbers; logistics stay abstract; a short campaign (20 to 30 hours, a guess). Phoenix Point's late game felt like a chore.
- **Intuitive and natural** (Clement, 2026-12-17): a rule should be guessable from the fiction.
- **One roll, shown exactly** (ADR 0023): every part of a hit chance appears in the preview. No hidden bonuses.
- **Determinism** (AGENTS.md): no randomness outside the seeded roll.
- **Staff are pools** (ADR 0017). Soldiers are where the game's people live: mental exposure "keeps the roster fragile and gives each soldier a story" (tactical.md).
- **Gear carries most numbers** (ADR 0024, proposed): weapons set accuracy, damage and AP; armour sets soak.
- **Bleeding out and being saved** (ADR 0027, proposed): soldiers can come home wounded.
- **Earned power is welcome.** Clement, 2026-12-17: he is fine with enemies feeling weaker over time, because it feels earned. So veterans should clearly outgrow the enemies they started against.
- X-COM: Apocalypse, the main reference, improved each agent's stats by what they did in a mission: hits raised accuracy, running raised stamina, kills raised health and bravery, with a training room for strength ([UFOpaedia](https://temp.ufopaedia.org/Combat_Experience_(Apocalypse))). Hits on friendly units counted too, which could be farmed.

## Options considered

1. **Stats grow by use** (Apocalypse). Several stats rise from what each soldier does. Natural and menu-free, but numbers become the main growth, which pulls against "escalate by kind", and use-based gains invite grinding unless capped.
2. **Ranks with ability picks** (XCOM, Phoenix Point). Experience fills a bar; each rank offers skills from a class tree. Gives verbs, but adds a build menu per soldier and per promotion, which is the kind of upkeep that made Phoenix Point's late game a chore, and classes are picked rather than earned.
3. **No stats; traits from events.** Gear sets every number. Soldiers differ only by scars and quirks earned from what happens to them (Darkest Dungeon's quirks, Into the Breach's pilots). The purest "by kind" fit, but little sense of a soldier getting better, so a veteran's death costs less.
4. **Stats by use, plus knacks earned by deeds** (recommended). Three stats grow from use, with caps high enough that a veteran clearly outclasses a recruit (first drafted with low caps; raised after Clement's ruling above). Repeating a deed unlocks a knack, a new verb, automatically. At most three knacks per soldier, so roles come from how each soldier was played. No menus.

**Why 4.** It keeps Apocalypse's "you get better at what you do", which is the most natural rule of the four, and adds verbs on top, which is what the fun-to-the-end rules ask for. Nothing is picked from a menu, so a large roster costs no upkeep. With raised caps it is close to option 1 plus knacks.

**Why the caps can be high.** "Escalate by kind" is about enemies: they never scale with the squad, and each act brings new kinds with new rules (Afterimages only exposed soldiers can see, the Regard that cannot be killed). Stats do not answer those rules, so a strong squad still meets new problems. Old threats getting easy is the reward, as Clement put it.

**What I'm less sure of.** Whether three stats are enough to tell soldiers apart; whether knacks unlocked by thresholds feel earned or arbitrary; and whether the catch-up research (section 4) is enough for late recruits not to feel hopeless. All need a playtest. The knack list below is a placeholder to show the shape.

## Decision (proposed)

### 1. Three stats

| Stat | What it does | Recruit | Cap | Grows from |
| --- | --- | --- | --- | --- |
| Aim | Added to the weapon's accuracy in every shot's hit chance, shown in the preview as its own part | 0 | `AIM_CAP` (+30) | +1 for every `AIM_HITS_PER_POINT` (2) shots that hit a standing enemy, at most `AIM_PER_MISSION` (4) a mission |
| Reflex | Added to initiative, so the soldier acts earlier in the round | 0 | `REFLEX_CAP` (+3) | +1 for every `REFLEXES_PER_POINT` (3) quick reactions, at most `REFLEX_PER_MISSION` (1) a mission. A quick reaction is a Guard shot that hits a standing enemy, or an enemy's melee attack that misses the soldier ([amended 2026-12-25](#reflex-2026-12-25)) |
| Toughness | Added to max HP | 0 | `TOUGHNESS_CAP` (+10) | +1 for every mission survived |

- **Only real fighting counts.** Hits on civilians, on the squad, on down units and on map parts teach nothing. That closes Apocalypse's friendly-fire farm, and finishing a down enemy is not practice.
- **Veteran AP training.** The original proposal kept AP fixed to limit turn length. On 2026-12-26 Clement chose [three stages of training after ten returns](0037-campaign-soldiers.md#veteran-ap-training). Extra recovery comes last because it affects every fresh turn.
- **Gains land at the debrief,** not mid-mission. Hit chances never change during a fight, and a replay of a mission never depends on its own outcome. The results screen shows each soldier's gains.
- **Recruits start equal.** No rolled stats: recruits differ by background (section 4), not by hidden luck.

**Working: how big a capped veteran is.** Prototype numbers: squad HP 10, initiative 6 to 9; pump-station enemies 8 HP, initiative 4 to 8, pistol 3 damage (ADR 0024 draft); carbine accuracy 75; half cover 20, full cover 40, watch penalty 15, clamp 5 to 95% (ADR 0023).

| Shot with a carbine, optimal range | Recruit (aim 0) | Veteran (aim +30) | Veteran's hits per recruit hit |
| --- | --- | --- | --- |
| Open target | 75% | 75 + 30 = 105, clamped to 95% | 95 / 75 = 1.27 |
| Half cover | 75 − 20 = 55% | 85% | 85 / 55 = 1.55 |
| Full cover | 75 − 40 = 35% | 65% | 65 / 35 = 1.86 |
| Watch shot at a target in half cover | 75 − 20 − 15 = 40% | 70% | 70 / 40 = 1.75 |

- So the gap shows most where it should feel earned: shooting into cover and on watch. In the open the 95% clamp caps the veteran, so no shot is ever certain; past +20 aim, extra aim only matters against cover, range or watch.
- **Toughness:** 10 HP against 20. Against a pistol (3 a hit), a recruit goes down on the 4th hit (3 × 3 = 9 < 10, 4 × 3 = 12 ≥ 10) and a veteran on the 7th (6 × 3 = 18 < 20, 7 × 3 = 21 ≥ 20). A veteran takes three more hits.
- **Reflex:** the six places in the squad start at initiative 9, 8, 7, 6, 5 and 4, and the fastest enemy has 8. At the cap they reach 12, 11, 10, 9, 8 and 7. A tie goes to the squad, so the first five act before every enemy and the sixth does not. Silt (3) and turned Windows (5) were already slower.
- **Time to cap:** aim needs at least 30 / 4 = 7.5, so 8 missions with 8 or more hits each; more often 12 to 15. Toughness needs 10 missions survived. Reflex needs 3 × 3 = 9 quick reactions over at least 3 missions. If a campaign has around 25 to 40 missions (a guess from 20 to 30 hours at 30 to 45 minutes a mission, not validated), a survivor from the start caps in the second half of the campaign.
- So act 1's enemies become easy for an act 3 veteran, which is the intent. Act 3's new kinds are not easier, because their rules are not about hit chance or HP.

### 2. Knacks: verbs earned by deeds

- A knack is a new action or a new way to use one. It is earned automatically when a soldier's career count of one deed reaches its threshold. The soldier's card shows progress ("Stabilised 2 of 3").
- **At most `KNACK_CAP` (3) knacks per soldier.** Once full, further deeds earn nothing new. So the soldier who always carried the charges becomes the breacher, and no one becomes everything.
- Deeds count only in a mission's real fighting, as stats do, and are counted from the battle's own record at the debrief.
- **Knacks add verbs, never a bare number,** as equipment does (ADR 0024).

Placeholder knacks, to show the shape:

| Knack | Earned by | The verb |
| --- | --- | --- |
| Medic | Stabilising 3 bleeding-out units (ADR 0027) | **Patch up:** stabilising leaves the unit standing with 1 HP instead of unconscious |
| Usher | Evacuating 6 civilians | **Herd:** one evacuation moves every civilian within 2 cells, not one |
| Breacher | Setting off 3 breaching charges | **Shaped charge:** the charge harms only the part it sits on, not units beside it |
| Quiet hands | Restraining 3 captives (ADR 0027) | **Takedown:** a melee attack from behind on an enemy that has not seen the squad knocks it unconscious in one blow |
| Spotter | 4 watch hits | **Spot:** one squadmate may shoot a target that only the spotter sees, at the watch penalty |

Every knack's AP cost and any exact numbers are for its own build step.

### 3. What persists, and what is lost

- **Death is permanent.** A dead soldier's stats and knacks are gone; their gear follows ADR 0024's recovery rules.
- **Wounds cost time, not growth.** A soldier who came home after bleeding out (ADR 0027) is out for a number of days (city layer, later) and loses no stat or knack.
- **Mental exposure is the counterweight,** in its own ADR. The intended link: contact with the horror is where soldiers learn fastest and where they are worn down, so the veteran is both the most capable and the most fragile. This record does not set exposure's rules.

### 4. Recruits

- Soldiers are individuals; scientists and engineers stay pools (ADR 0017). The roster is capped by quarters (ADR 0017).
- Recruits are hired from a small rotating list at headquarters for funding. Each has a **background** that gives a head start on one knack's count, not a stat: placeholders are an ex-Pax Mutual officer (watch hits), a Caisson diver (charges), an Amarant orderly (stabilisations) and a garden-district marshal (evacuations).
- No training room. Growth comes only from the field, so there is nothing to manage between missions.

**Catch-up comes from research** (Clement, 2026-12-17). With high caps, a recruit hired in act 3 starts far behind: 55% against 85% into half cover, 10 HP against 20. Rather than a rule that is always on, the agency earns the fix in the lab:

- **Training doctrine,** a starting project (human tech: time and money only, open on day one, ADR 0016). The agency writes its veterans' lessons into drills. Once it is finished, **green soldiers learn faster:** while a stat is below half its cap, each qualifying deed counts double (`GREEN_MULTIPLIER` 2). So 2 hits on a standing enemy give a recruit +2 aim instead of +1, until aim reaches +15; the per-mission limits still hold.
- **Working:** without the doctrine, +15 aim takes 15 × 2 = 30 hits on standing enemies; with it, 15 × 1 = 15 hits. At a guessed 4 hits a mission (not validated), that is 30 / 4 = 7.5, so 8 missions, against 15 / 4 = 3.75, so 4 missions. The per-mission limit (+4) is unchanged, so the doctrine helps most when a recruit gets fewer than 8 hits a mission, which is the usual case. Into half cover +15 aim gives 55 + 15 = 70%, closing half the gap to a veteran's 85% in half the missions.
- **Why research and not a default:** it makes catch-up a choice that competes for lab time with Forensics or the Cordon kit, so a player who keeps veterans alive can skip it. Apocalypse's accuracy gains also shrank as accuracy rose, so the effect itself is familiar.
- It is the sixth starting project, S6, in the research web (docs/design/research.md, from PR 25), making 6 starting projects and 41 in all.

### 5. What does not change

- One roll, shown exactly (ADR 0023): aim is one more named part of the hit chance.
- No floating numbers (PR 19): gains appear on the results screen and the soldier card.
- Enemies do not scale with the squad ([Campaign structure](../design/narrative/campaign-structure.md#fun-to-the-end)).

## Consequences

- **The campaign owns soldiers.** `city::Campaign` gains a roster of soldiers (stats, knack list, deed counts, days wounded). A mission builds its squad units from it: HP = base + toughness, initiative = base + reflex, and aim stored on the unit for the hit chance.
- **The battle records deeds.** The battle counts each squad unit's qualifying hits, watch hits, stabilisations, evacuations, restraints and charges. `MissionResults` reports them; the campaign applies gains at the debrief. Both are deterministic and covered by the replay hash where they touch battle state.
- **ADR 0023's hit chance gains a term,** the shooter's aim. Until this record is accepted, ADR 0023 stands as written.
- **Tests:** a property that no stat exceeds its cap and no mission adds more than its per-mission limit; scenarios for "2 hits on a standing enemy give +1 aim", "hits on civilians, the squad and down units give nothing", and "a fourth knack is never earned".
- **Not in the prototype milestone** unless Clement asks: the prototype has one mission and no roster. The cheapest test is a stub: give the four prototype soldiers fixed aim values and see whether the preview's extra part reads well.

## Open

- Whether a later project (for example a licensed Pax Mutual academy secondment, conventional track) should go further and let recruits start with some stats.
- Whether trained Veterans make turns too long. Track actions per turn as well as rounds per case.
- Whether a soldier can unlearn a knack to make room (for example at the Amarant clinic, factions.md).
- Whether backgrounds also carry politics (an ex-Pax officer still talks to Pax Mutual).
- Ranks or titles purely for flavour.
- Whether idle soldiers gain anything while the city clock runs (proposed: no).
- Mental exposure's own rules (separate ADR).

## Review (2026-12-17)

Clement chose option 4 as proposed, "for now": stats grow by use with the raised caps (+30 aim, +6 reflex, +10 toughness), knacks are earned automatically (at most 3), and late recruits catch up through the Training doctrine starting project. His rulings that shaped it: enemies feeling weaker over time is fine because it feels earned, and catch-up should come from research. The numbers stay placeholders, and the open items above stay open.

## Reflex (2026-12-25)

Clement chose a smaller Reflex that more people can earn. The first version gave +1 for every 2 Guard hits, up to +2 a mission and +6 over a career. It was never built.

- **Two ways to earn it.** A Guard shot that hits a standing enemy, or an enemy's melee attack that misses the soldier. So it does not belong only to people who sit on Guard.
- **Pace.** Three of either make one point, at most one point a mission. One or two left over carry to the next mission. Any beyond the limit are lost, as with Aim.
- **Cap.** +3, counting the +1 that some applicants start with. At +6 even the sixth place would reach 4 + 6 = 10, and turn order would stop mattering for a veteran squad.
- **What +3 still allows.** Ties go to the squad, so a full squad of five at the cap acts before today's fastest enemy. Only a sixth agent acts after it. A later enemy above 8 would act before some or all of them.
- **Training doctrine** doubles quick reactions while Reflex is below half its cap, so up to 1. The mission limit stays.

The pace has not been playtested.
