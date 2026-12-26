# Campaign balance

[Design guide](../README.md) · [Current campaign rules](../campaign.md) · [Reading the figures](#reading-the-figures) · [Pacing decision](#why-adopt-both-changes) · [What to playtest](#what-to-playtest) · [Dated results](campaign-results.md)

The [field team retest](campaign-results.md#field-team-retest-on-2026-12-22) separates the effects of cover and independent responders. The [earlier trial](campaign-results.md#withdrawal-and-recovery-on-2026-12-22) follows the squad from dispatch through individual extraction and later recovery. Earlier trials stopped at the primary objective. These runs measure a scripted squad. [Human playtests](#what-to-playtest) can tell us whether the choices are clear.

For matched missions and the budget after losing four agents, use the [replacement trials](replacements.md). For the title menu’s New Campaign, use [the connected first fifteen days](first-act.md). The two studies have different starts, priorities and deadlines.

For the proposed loss of the Bureau’s charter, see [two quarters of Senate votes](senate.md).

## Run the comparison

The trials use the four-agent map start available through `--campaign`. They skip the title menu’s [Morning Shift opening](../campaign.md#starting-a-campaign) and its founder casualties. Use the same seeds, horizon and five policies for each group. The schedule and fee rules are in [ADR 0038](../../decisions/0038-campaign-pressure.md). Run from the repository root. Output goes to the ignored playtest folder. Use new filenames to keep earlier results.

```sh
mkdir -p playtests
cargo build --release -p sim --example campaign_balance
for group in original overlap current
do
  cargo run --quiet --release -p sim --example campaign_balance -- 100 25 1 "$group" > "playtests/$group.csv" 2> "playtests/$group.log" || exit 1
  python3 scripts/summarize_campaign.py < "playtests/$group.csv" || exit 1
done
```

For the [matched filing comparison](campaign-results.md#filing-policies-on-2026-12-22), append `filings` after the variant. It replaces the five standard policies with five that share Discreet’s dispatch, tactics, withdrawal, hiring and construction. Every seed starts identically. Subsequent missions can differ when filing changes district access or resources.

```sh
cargo run --quiet -p sim --example campaign_balance -- 20 25 1 current team filings > playtests/filings.csv 2> playtests/filings.log
python3 scripts/summarize_campaign.py < playtests/filings.csv
```

Discreet suppresses, Selective pays half and Transparent publishes. Cash maximises next-morning funds after all fallout. Confidential maximises funds while keeping secrecy above 40 if possible, otherwise favouring highest secrecy then funds. Ties favour suppression, then selective, then publication. A zero bill always gets the routine filing. The standard policies and `filings` retain the earlier undirected prices as controls, without testimony standing or support.

For the [campaign recipient retest](campaign-results.md#campaign-recipients-on-2026-12-23), use the same seeds and dispatch policy with `recipients`. Compare its output with the separate `filings` run above.

```sh
cargo run --quiet -p sim --example campaign_balance -- 20 25 1 current team recipients > playtests/recipients.csv 2> playtests/recipients.log
python3 scripts/summarize_campaign.py < playtests/recipients.csv
```

The first five policies repeat Suppress, Pax, Panorama, Senate or Publish whenever there is testimony. With injuries alone the three recipient policies pay the ordinary selective price. RoutedCash and RoutedConfidential use the two funding rules above, breaking ties in the listed order. They know the current forecast and assign no value to unused future help. `lead_heat` counts heat avoided. `witness_credit` and `senate_cover` count actual savings. `stipends` is already included in payments. These are totals across a policy’s seeds.

Arguments are seed count, days, first seed, pacing cohort, trial variant and optional filing comparison. The default is `100 25 1 current team`. The example runs the simulation without opening a window or accessing campaign saves. It writes one CSV row per seed and policy. The summariser rejects duplicate seeds, incomplete groups, mixed horizons, mixed cohorts and mixed variants. It checks the roster and cover totals. The simulator reconciles the day and funding balance for each row.

| Cohort | Calls at day end, subject to capacity | Victory fee before withholding |
| --- | --- | --- |
| `original` | One each day | 20 |
| `overlap` | One each day plus one on even days | 20 |
| `current` | Same as overlap | 20 above 40 secrecy, otherwise 10 |

### Matched comparisons

Run the five policies with the same seeds in each variant. These controls only change what the example does. The ordinary campaign, standalone sections and opening remain unchanged.

```sh
mkdir -p playtests
for variant in team first-out skip-fourth pre-cover pre-teams pre-escape pre-guns pre-unrest pre-loadouts pre-issue pre-spread pre-collapse pre-spills research sharing licensing bureau captives raids raid-gear raid-papers raid-weekly packs loans
do
  cargo run --quiet --release -p sim --example campaign_balance -- 20 25 1 current "$variant" > "playtests/$variant.csv" 2> "playtests/$variant.log" || exit 1
  python3 scripts/summarize_campaign.py < "playtests/$variant.csv" || exit 1
done
python3 scripts/test_summarize_campaign.py
```

| Variant | Difference from the ordinary scripted team |
| --- | --- |
| `team` | Finish or fail the primary task, then recover colleagues and leave together where possible. |
| `first-out` | On a contested withdrawal, skip pickups and abandon the site on the first squad action after someone extracts. Still secure a held field. This is a deliberate stress test. |
| `skip-fourth` | Wait on days 4, 8, 12 and so on even when a squad and a case are available. Hiring and construction continue. |
| `pre-escape` | Keep the historical case sequence without the Vatborn escape for the trial horizon. |
| `research` | Each morning, start every project the Bureau can afford after keeping the price of a recruit, armour first. Then issue the best armour that slows nobody. |
| `bureau` | Do what `research` does. Also lease the Caisson workshop and the Amarant clinic, and hire one engineer, scientist and medic, each time keeping the price of a recruit ([ADR 0017](../../decisions/0017-headquarters-and-outposts.md)). |
| `captives` | Do what `bureau` does, but restore the whole office first. Then hold a gunman whenever Containment has a free place, whether or not the squad caught one. Nobody raids the office. |
| `raids` | As `captives`, with [raids on the office](../headquarters-raid.md). The squad defends every time. |
| `sharing` | As `research`, and sell each finding for funds on the day it is filed, to whoever has the best standing. |
| `licensing` | As `sharing`, but license the Bureau's own inventions instead of selling them. |
| `pre-spills` | Keep maps without oil, gas leaks and sprinklers ([ADR 0010](../../decisions/0010-surfaces.md#built-oil-foam-and-gas-leaks-2026-12-25)). The other `pre-` variants do the same. |
| `packs` | As `team`, with the two [medical packs](../equipment.md#what-you-can-play) in the stores worn by two agents. They treat a neighbour who is missing 4 HP or more, before anything but first aid. |
| `raid-weekly` | As `team`, and [raid](../campaign.md#raids) for gear on every seventh day. |
| `loans` | As `team`, and take every [loan](../armed-groups.md#a-respectable-front-evenhand-household-credit) that Evenhand offers. |
| `raid-gear`, `raid-papers` | As `team`, and raid for gear or evidence whenever a building can be raided, before answering any case. |
| `pre-goods` | Give the [Ferrymen](../armed-groups.md#ferrymen) no crate, so they fight like anyone else. The other `pre-` variants do the same. |
| `pre-collapse` | Keep sturdy furniture and glass, and raised floors that never fall ([ADR 0055](../../decisions/0055-collapse-and-easy-breaking.md)). The other `pre-` variants do the same. |
| `pre-spread` | Start every squad in the old packed block instead of [spaced pairs](../soldiers.md#deployment-size). The other `pre-` variants do the same. |
| `pre-issue` | Keep one street pistol on every patrol, with nobody already turned, no armed residents and no gear lost or captured ([ADR 0022](../../decisions/0022-enemy-gear-and-procurement.md)). The other `pre-` variants do the same. |
| `tallymen`, `sumpers`, `ferrymen`, `quiet-hours`, `old-garrison` | Every patrol that belongs to a [group](../armed-groups.md) comes from this one, so its behaviour can be measured alone. Compare each with `ordinary`. |
| `ordinary` | Every patrol that belongs to a group comes from the Old Garrison without its charge, which fights like anyone did before the groups. Until 2026-12-25 `old-garrison` meant this. |
| `pre-breach` | As `team`, with no charge for the Old Garrison. |
| `pre-husk` | As `team`, with no [Husks](../../decisions/0060-husk.md). |
| `pre-murmuration` | As `team`, with no [Murmurations](../../decisions/0061-murmuration.md). |
| `pre-borer` | As `team`, with no [Borers](../../decisions/0059-borer.md). |
| `pre-signature` | As `team`, but late patrols leave their [employer's item](../patrol-gear.md) at home. |
| `pre-loadouts` | Give every agent the old issue: carbine, knife and baton, with no vest or belt. |
| `pre-unrest` | The old issue. Keep people standing in a hazard and never count who fled ([ADR 0028](../../decisions/0028-rules-consistency-fixes.md)). The earlier variants do the same. |
| `pre-guns` | Also keep the unarmed patrols and civilians who never hide. The other `pre-` variants below do the same, and so does `pre-escape`. |
| `pre-teams` | Keep tier priority and occupant lists with the earlier civilian escorts, before independent field teams. |
| `pre-cover` | Use the earlier escorts without tier priority or occupant lists. Pax can still attend and open inquiries. |

The scripted squad carries its starting steam canisters and never throws one, so these trials say nothing about belt items. It never takes dropped gear either. The stores still gain and lose what the end of each mission brings, which only matters to `research`, `sharing` and `licensing`, the variants that issue scarce armour.

The scripted squad returns the Vatborn body on victory and counts the fee in payments. Compare `pre-escape` with `team` to measure how the new incident affects later calls.

Compare `pre-guns` with `pre-unrest` to measure what a pistol on the patrol changes, `pre-unrest` with `pre-loadouts` for the price of a fleeing crowd, `pre-loadouts` with `pre-issue` for the starting vest, `pre-issue` with `team` for better equipped patrols, `team` with `research` for research and its armour, `research` with `sharing` for selling what it finds, `sharing` with `licensing` for weekly fees against a sale, `research` with `bureau` for staff and outposts, and `captives` with `raids` for raids on the office. Give that last pair 40 days, because the script restores Containment late if at all.

Compare `pre-cover` with `pre-teams` to study coverage. Compare `pre-teams` with `team` to study independent responders. Comparing the two endpoints changes both rules.

Use revision `dbc490e` with `100 25 1 current` to reproduce the last automatic endings. For the earlier navigation study use `332438f` with the three numeric arguments only.

## What the agents do

Every strategy restores Workshop, Quarters, Laboratory, then Containment as funds and the work crew permit. Active strategies first hire up to four roster members if affordable. Missing colleagues leave vacancies. Wounded members keep their places. An empty roster takes Senate aid when eligible. Returning colleagues can put the team above four. All ready agents deploy up to the campaign limit. They use [the campaign roster](../soldiers.md) and take one incident per day when possible, choosing the earliest deadline and breaking ties by district ID.

| Policy | Mission behaviour | Debrief |
| --- | --- | --- |
| Passive | Wait every day | No missions |
| Aggressive | Take a legal standard shot before closing or advancing the objective | Suppress |
| Discreet | Prefer adjacent melee, pursue the objective and use ranged attacks only in combat contracts | Suppress |
| Transparent | Same tactical orders as Discreet | Publish |
| Political | Prioritise Watershed Conservancy properties, then use Discreet orders | Selective |

Since the amphibious Silt update, the Aggressive scout skips a shot if the visible miss forecast puts the marked rescue worker at risk. The earlier dated results used the previous shooting policy.

The simulation starts each ordinary mission through `Campaign::start_operation`, including a located colleague in that district when available. The script uses the only available filing, Suppress, when the cover-up cost is zero.

The script attempts adjacent stabilisation first. It starts with the squad’s visible terrain, updates terrain as scouts explore, remembers last seen enemy positions and searches the edges of known terrain. It uses the squad's sight for people, public objective markers and the cost and legality checks for the next step. It can attempt a stair before seeing the landing. It does not use a complete floor plan to route to the objective. It moves a lead agent for single-person tasks, approaches civilians from an orthogonal neighbour, and uses the normal enemy turn planner. It sends commands through replay, including normal rolls and refusals. A refused order stops the run with the mission and order for diagnosis. The script does not plan specialised actions like Watch or manage reserves proactively.

Each scout remembers occupied cells when turning away and rechecks them when visible or when the search runs dry. It prioritises unexplored stairs toward the goal and avoids repeated searches through disconnected galleries. The named courier returns even if another agent has resumed duty. On infiltrations the lead agent can use a known lift in passing once each way for 1 AP per ride, towards the marked floor. A stranded courier can ask a nearby visitor to evacuate. After giving the rescue order, the lead agent clears the staircase so the escort can descend.

When the objective is complete or impossible, the squad secures the field if no enemies remain. Otherwise agents head for the marked exits. The nearest free agent approaches each uncarried patient, including the public recovery marker, and attempts to carry them out. This is a local decision. A blocked route, a casualty or multiple patients can still leave someone behind. The squad does not prioritise districts to recover missing colleagues.

## Diagnosing stalls

If a mission is unresolved after 30 rounds or 1,000 orders, the driver discards the attempted launch and waits a day in the original campaign. A stall is neither a loss nor a win. The wait can let a case expire. A grounded day means nobody was ready. Starting seeds match across policies, but launching draws from campaign randomness and inquiries affect available districts. Later cases can diverge.

For every completed or stalled attempt the driver replays all recorded commands from the exact initial dispatch, including the recovery target, and verifies the final state hash. A mismatch fails the run. For a stall, it also continues the attempt separately for up to 60 rounds or 2,000 orders in total. This does not change the scored wait. Standard error contains one line per stall with the campaign seed, policy, day, pacing, continuation outcome, site, mission seed, objective, primary completion flag, marker routes, order count, hash and command log. `continuation=None` means the second limit was also reached.

For example, run `cargo run --quiet --release -p sim --example campaign_balance -- 1 4 10 original` and inspect the Aggressive entry on day 4. Use the same build. These are diagnostic logs for the campaign example. The game's `--replay` expects a tactical recording instead.

Route checks run after the scoring deadline. They compare the actual terrain with current occupants and the squad's remembered terrain. They never supply the planner with hidden information. A rescue marker is normally occupied by the person being rescued. An open route to a marker cannot establish whether a civilian can reach a safe exit or whether combat permits the move.

## Reading the figures

- Funding and standing are final values. Standing sums the Bureau's relations across factions. The CSV also reports Watershed standing separately as `water`.
- Debt days count negative end-of-day balances. Suppression, claims and cuts count funds spent or lost. The grant applies every day, including mission days.
- Heat sums all districts at the end. Peak heat is the largest single district reading after daily decay. Inquiries and exposés count openings.
- HQ completion day counts elapsed days, with zero for an incomplete headquarters. Rooms count openings. Damage is property value. Witnesses count people once per mission without the press cost multiplier.
- Deaths are permanent roster losses. Wounds count recoveries, so one agent can appear several times. The CSV separates hires, days grounded and stalls for each objective.
- Extracted and secured count deployed agents brought home via an exit or by holding the field. Left counts new missing cases. Found counts settled missions with a recovery patient, including repeat encounters. Returned and patient deaths resolve earlier cases. Final missing = left − returned − patient deaths. Deaths include patient deaths. Final roster + missing + deaths = four starters + recruits.
- Pax sent counts city assignments, including incidents the Bureau never answers. Pax present counts settled missions with Pax assigned. Listed counts missions with an occupant contract. Fulfilled means that person evacuated by any means. Pax listed and Pax fulfilled restrict those counts to missions shared with Pax.
- Skipped counts deliberate waits with an available dispatch. Witness filings count reports with a witness charge above the injury bill. Construction counts funds spent when work starts, including unfinished rooms.
- Secrecy is the final city value. Public counts campaigns at zero. Mean spread sums the four districts per campaign, then averages those sums. The three threshold columns count campaigns in which any one district reached the threshold at least once. The CSV includes final worst district, peak district, payments actually received, aid hires and money paid for recruits.
- A conflict day starts with at least two cases due that day. Expired counts all cases left unanswered. Wins under alarm count victories starting at 40 secrecy or below, including those owed to the Senate.

## Why adopt both changes

The [2026-12-20 pacing trials](campaign-results.md#campaign-pacing-trials-on-2026-12-20) tested overlapping deadlines and a lower victory fee under alarm. The figures below come from that comparison, before the later navigation fixes.

**Competing calls made triage matter.** With navigation held constant, 1 day in 10,000 had competing deadlines before the change. With the second opening, 3,775 / 10,000 = 37.75% did. In the latter group, 229 / 400 = 57.25% of active campaigns reached outbreak conditions at least once, up from zero. The schedule also increased expired cases from 167 to 4,249. These are substantial consequences for a squad that wins most missions. Check in play whether a player can protect a chosen district without feeling that the others are predetermined losses.

**The lower fee narrowed the advantage of publishing.** Holding the new schedule fixed, the Transparent policy had 743 victories under alarm. Its payments fell from 48,960 to 41,530, a difference of 7,430 = 743 × 10. Median final funding fell from 155 to 95 and debt rose from 2 to 9 campaigns out of 100. Discreet finished at a median of −100 with 80 in debt in both groups. The median funding gap narrowed from 155 − (−100) = 255 to 95 − (−100) = 195. The cut makes disclosure costlier while leaving a strong financial incentive to publish. No active policy other than Transparent recorded a win under alarm. The comparison measures whole campaigns, including knock-on effects on hiring and later encounters. It cannot predict how often a human will switch filing choices.

## What to playtest

1. Start a fresh slot. Wait once to see two **Due today** markers. After day 2, look for the next pair and decide which loss of standing or spread you can afford.
2. Before disclosing witness accounts near 40 secrecy, compare the fee for the completed mission with the warning about the next one. Check that the payment change is understandable before filing.
3. Try the [previously stalled cases](campaign-results.md#exit-and-search-retest-on-2026-12-21) under player control. Record whether a civilian can take a dry route, whether a visitor blocks the landing, and whether the player can find another staircase. Compare the routes with the campaign logs before changing any maps.
4. After a rescue, check whether the player can tell who is still on site, what abandoning them means and where to find them on a later visit. Ask the player to predict the roster and the next day's budget before filing.
