# Campaign balance

[Design guide](../README.md) · [Current campaign rules](../campaign.md) · [Reading the figures](#reading-the-figures) · [Pacing decision](#why-adopt-both-changes) · [What to playtest](#what-to-playtest) · [Dated results](campaign-results.md)

The [2026-12-21 retest](campaign-results.md#rescue-and-evacuation-retest-on-2026-12-21) reduced scored waits across two seed groups from 24 + 24 = 48 to 21 + 17 = 38. All 38 missions finished in the diagnostic extension. The score still counts each as a wait. These runs measure the scripted squad. [Human playtests](#what-to-playtest) can tell us whether the choices are clear.

## Run the comparison

Use the same seeds, horizon and five policies for each group. The schedule and fee rules are in [ADR 0038](../../decisions/0038-campaign-pressure.md). Run from the repository root. Output goes to the ignored playtest folder. Use new filenames to keep earlier results.

```sh
mkdir -p playtests
cargo build --release -p sim --example campaign_balance
for group in original overlap current
do
  cargo run --quiet --release -p sim --example campaign_balance -- 100 25 1 "$group" > "playtests/$group.csv" 2> "playtests/$group.log" || exit 1
  python3 scripts/summarize_campaign.py < "playtests/$group.csv" || exit 1
done
```

Arguments are seed count, days, first seed and cohort. The default is `100 25 1 current`. The example runs the simulation without opening a window or accessing campaign saves. It writes one CSV row per seed and policy. The summariser rejects duplicate seeds, incomplete groups, mixed horizons and mixed cohorts.

| Cohort | Calls at day end, subject to capacity | Victory fee before withholding |
| --- | --- | --- |
| `original` | One each day | 20 |
| `overlap` | One each day plus one on even days | 20 |
| `current` | Same as overlap | 20 above 40 secrecy, otherwise 10 |

All three cohorts use the revised navigation. To reproduce the earlier driver on the same terrain, use revision `332438f` with the three numeric arguments only.

## What the agents do

Every strategy restores Workshop, Quarters, Laboratory, then Containment as funds and the work crew permit. Active strategies first replace permanent losses up to four agents if affordable. After a wipe they take Senate aid when eligible. They use [the campaign roster](../soldiers.md) and take one incident per day when possible, choosing the earliest deadline and breaking ties by district ID.

| Policy | Mission behaviour | Debrief |
| --- | --- | --- |
| Passive | Wait every day | No missions |
| Aggressive | Take a legal standard shot before closing or advancing the objective | Suppress |
| Discreet | Prefer adjacent melee, pursue the objective and use ranged attacks only in combat contracts | Suppress |
| Transparent | Same tactical orders as Discreet | Publish |
| Political | Prioritise Watershed Conservancy properties, then use Discreet orders | Selective |

Since the amphibious Silt update, the Aggressive scout skips a shot if the visible miss forecast puts the marked rescue worker at risk. The earlier dated results used the previous shooting policy.

The script attempts adjacent rescues first. It starts with the squad’s visible terrain, updates terrain as scouts explore, remembers last seen enemy positions and searches the edges of known terrain. It uses the squad's sight for people, public objective markers and the cost and legality checks for the next step. It can attempt a stair before seeing the landing. It does not use a complete floor plan to route to the objective. It moves a lead agent for single-person tasks, approaches civilians from an orthogonal neighbour, and uses the normal enemy turn planner. It sends commands through replay, including normal rolls and refusals. A refused order stops the run with the mission and order for diagnosis. The script does not plan specialised actions like Watch or manage reserves proactively.

Each scout remembers occupied cells when turning away and rechecks them when visible or when the search runs dry. It prioritises unexplored stairs toward the goal and avoids repeated searches through disconnected galleries. The named courier returns even if another agent has resumed duty. On infiltrations the lead agent can use a known lift in passing once each way for 1 AP per ride, towards the marked floor. A stranded courier can ask a nearby visitor to evacuate. After giving the rescue order, the lead agent clears the staircase so the escort can descend.

## Diagnosing stalls

If a mission is unresolved after 30 rounds or 1,000 orders, the driver discards the attempted launch and waits a day in the original campaign. A stall is neither a loss nor a win. The wait can let a case expire. A grounded day means nobody was ready. Starting seeds match across policies, but launching draws from campaign randomness and inquiries affect available districts. Later cases can diverge.

At the limit, the driver replays all recorded commands from the original mission plan and verifies the final state hash. A mismatch fails the run. It also continues the attempt separately for up to 60 rounds or 2,000 orders in total. This does not change the scored wait. Standard error contains one line per stall with the campaign seed, policy, day, pacing, continuation outcome, site, mission seed, objective, marker routes, order count, hash and command log. `continuation=None` means the second limit was also reached.

For example, run `cargo run --quiet --release -p sim --example campaign_balance -- 1 4 10 original` and inspect the Aggressive entry on day 4. Use the same build. These are diagnostic logs for the campaign example. The game's `--replay` expects a tactical recording instead.

Route checks run after the scoring deadline. They compare the actual terrain with current occupants and the squad's remembered terrain. They never supply the planner with hidden information. A rescue marker is normally occupied by the person being rescued. An open route to a marker cannot establish whether a civilian can reach a safe exit or whether combat permits the move.

## Reading the figures

- Funding and standing are final values. Standing sums the Bureau's relations across factions. The CSV also reports Watershed standing separately as `water`.
- Debt days count negative end-of-day balances. Suppression, claims and cuts count funds spent or lost. The grant applies every day, including mission days.
- Heat sums all districts at the end. Peak heat is the largest single district reading after daily decay. Inquiries and exposés count openings.
- HQ completion day counts elapsed days, with zero for an incomplete headquarters. Rooms count openings. Damage is property value. Witnesses count people once per mission without the press cost multiplier.
- Deaths are permanent roster losses. Wounds count recoveries, so one agent can appear several times. The CSV separates hires, days grounded and stalls for each objective.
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
