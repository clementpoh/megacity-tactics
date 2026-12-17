# 0029: Soldier progression: small stats by use, and knacks earned by deeds (provisional)

- Status: proposed (model awaiting Clement's pick; see "Options considered")
- Date: 2026-12-17

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Clement asked on 2026-12-17 for character progression: soldier stats and how they improve. The rules audit of the same day lists soldier stats as a missing tactical rule. Today a squad unit has HP (10) and initiative (9) set by the prototype map, and a shot's hit chance is the weapon's accuracy alone (ADR 0023). Nothing about a soldier persists between missions.

What it has to fit:

- **Fun to the end** (story.md): escalate by kind, not stats; new tech gives new verbs, not bigger numbers; logistics stay abstract; a short campaign (20 to 30 hours, a guess). Phoenix Point's late game felt like a chore.
- **Intuitive and natural** (Clement, 2026-12-17): a rule should be guessable from the fiction.
- **One roll, shown exactly** (ADR 0023): every part of a hit chance appears in the preview. No hidden bonuses.
- **Determinism** (AGENTS.md): no randomness outside the seeded roll.
- **Staff are pools** (ADR 0017). Soldiers are where the game's people live: mental exposure "keeps the roster fragile and gives each soldier a story" (tactical.md).
- **Gear carries most numbers** (ADR 0024, proposed): weapons set accuracy, damage and AP; armour sets soak.
- **Bleeding out and being saved** (ADR 0027, proposed): soldiers can come home wounded.
- X-COM: Apocalypse, the main reference, improved each agent's stats by what they did in a mission: hits raised accuracy, running raised stamina, kills raised health and bravery, with a training room for strength ([UFOpaedia](https://temp.ufopaedia.org/Combat_Experience_(Apocalypse))). Hits on friendly units counted too, which could be farmed.

## Options considered

1. **Stats grow by use** (Apocalypse). Several stats rise from what each soldier does. Natural and menu-free, but numbers become the main growth, which pulls against "escalate by kind", and use-based gains invite grinding unless capped.
2. **Ranks with ability picks** (XCOM, Phoenix Point). Experience fills a bar; each rank offers skills from a class tree. Gives verbs, but adds a build menu per soldier and per promotion, which is the kind of upkeep that made Phoenix Point's late game a chore, and classes are picked rather than earned.
3. **No stats; traits from events.** Gear sets every number. Soldiers differ only by scars and quirks earned from what happens to them (Darkest Dungeon's quirks, Into the Breach's pilots). The purest "by kind" fit, but little sense of a soldier getting better, so a veteran's death costs less.
4. **Small stats by use, plus knacks earned by deeds** (recommended). Three stats grow a little from use, with a low cap. Repeating a deed unlocks a knack, a new verb, automatically. At most three knacks per soldier, so roles come from how each soldier was played. No menus.

**Why 4.** It keeps Apocalypse's "you get better at what you do", which is the most natural rule of the four. The cap keeps the numbers to about one gear step (worked below), so escalation stays by kind. Growth past the cap comes as verbs, which is what the fun-to-the-end rules ask for. Nothing is picked from a menu, so a large roster costs no upkeep.

**What I'm less sure of.** Whether three stats are enough to tell soldiers apart, and whether knacks unlocked by thresholds feel earned or arbitrary in play. Both need a playtest. The knack list below is a placeholder to show the shape.

## Decision (proposed)

### 1. Three stats

| Stat | What it does | Recruit | Cap | Grows from |
| --- | --- | --- | --- | --- |
| Aim | Added to the weapon's accuracy in every shot's hit chance, shown in the preview as its own part | 0 | `AIM_CAP` (+15) | +1 for every `AIM_HITS_PER_POINT` (2) shots that hit a standing enemy, at most `AIM_PER_MISSION` (3) a mission |
| Reflex | Added to initiative, so the soldier acts earlier in the round | 0 | `REFLEX_CAP` (+3) | +1 for every `REFLEX_WATCH_HITS` (2) watch shots that hit an enemy, at most 1 a mission |
| Toughness | Added to max HP | 0 | `TOUGHNESS_CAP` (+3) | +1 for every `TOUGHNESS_MISSIONS` (2) missions survived |

- **Only real fighting counts.** Hits on civilians, on the squad, on down units and on map parts teach nothing. That closes Apocalypse's friendly-fire farm, and finishing a down enemy is not practice.
- **AP does not grow.** AP is the game's pacing unit (ADR 0003): a soldier with more AP takes longer turns and makes every preview harder to compare. Every soldier keeps the same pool.
- **Gains land at the debrief,** not mid-mission. Hit chances never change during a fight, and a replay of a mission never depends on its own outcome. The results screen shows each soldier's gains.
- **Recruits start equal.** No rolled stats: recruits differ by background (section 4), not by hidden luck.

**Working: how big a capped veteran is.**

- Hit chance (ADR 0023): carbine accuracy 75 against an open target at optimal range. A recruit hits 75%; a veteran with +15 aim hits 75 + 15 = 90%. Over two shots that is 2 × 0.75 = 1.5 expected hits against 2 × 0.90 = 1.8, so +20%.
- Behind half cover (placeholder penalty 20 in ADR 0023): 55% against 70%, so +27% hits. The clamp (95%) still holds, so no shot is certain.
- Toughness: 10 HP against 13. A pistol does 3 (ADR 0024 draft), so a recruit goes down on the 4th hit (3 × 3 = 9 < 10, 4 × 3 = 12 ≥ 10) and a veteran on the 5th (4 × 3 = 12 < 13, 5 × 3 = 15 ≥ 13): one more hit.
- That is roughly one gear step (a better carbine, a heavier vest), which is the intended ceiling: a veteran is better, not a different game.
- Time to cap: at 3 aim a mission at most, a soldier needs at least 15 / 3 = 5 missions to cap aim, more often 8 to 10. If a campaign has around 25 to 40 missions (a guess from 20 to 30 hours at 30 to 45 minutes a mission, not validated), a survivor caps aim around the middle of the campaign, and later growth is knacks only.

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

### 5. What does not change

- One roll, shown exactly (ADR 0023): aim is one more named part of the hit chance.
- No floating numbers (PR 19): gains appear on the results screen and the soldier card.
- Enemies do not scale with the squad (story.md).

## Consequences

- **The campaign owns soldiers.** `city::Campaign` gains a roster of soldiers (stats, knack list, deed counts, days wounded). A mission builds its squad units from it: HP = base + toughness, initiative = base + reflex, and aim stored on the unit for the hit chance.
- **The battle records deeds.** The battle counts each squad unit's qualifying hits, watch hits, stabilisations, evacuations, restraints and charges. `MissionResults` reports them; the campaign applies gains at the debrief. Both are deterministic and covered by the replay hash where they touch battle state.
- **ADR 0023's hit chance gains a term,** the shooter's aim. Until this record is accepted, ADR 0023 stands as written.
- **Tests:** a property that no stat exceeds its cap and no mission adds more than its per-mission limit; scenarios for "2 hits on a standing enemy give +1 aim", "hits on civilians, the squad and down units give nothing", and "a fourth knack is never earned".
- **Not in the prototype milestone** unless Clement asks: the prototype has one mission and no roster. The cheapest test is a stub: give the four prototype soldiers fixed aim values and see whether the preview's extra part reads well.

## Open

- Whether a soldier can unlearn a knack to make room (for example at the Amarant clinic, factions.md).
- Whether backgrounds also carry politics (an ex-Pax officer still talks to Pax Mutual).
- Ranks or titles purely for flavour.
- Whether idle soldiers gain anything while the city clock runs (proposed: no).
- Mental exposure's own rules (separate ADR).
