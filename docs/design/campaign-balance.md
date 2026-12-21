# Campaign balance

Use the same seeds, horizon and five policies for each group. The schedule and fee rules are in [ADR 0038](../decisions/0038-campaign-pressure.md). Run from the repository root. Output goes to the ignored playtest folder. Use new filenames to keep earlier results.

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

Every strategy restores Workshop, Quarters, Laboratory, then Containment as funds and the work crew permit. Active strategies first replace permanent losses up to four agents if affordable. After a wipe they take Senate aid when eligible. They use [the campaign roster](soldiers.md) and take one incident per day when possible, choosing the earliest deadline and breaking ties by district ID.

| Policy | Mission behaviour | Debrief |
| --- | --- | --- |
| Passive | Wait every day | No missions |
| Aggressive | Take a legal standard shot before closing or advancing the objective | Suppress |
| Discreet | Prefer adjacent melee, pursue the objective and use ranged attacks only in combat contracts | Suppress |
| Transparent | Same tactical orders as Discreet | Publish |
| Political | Prioritise Watershed Conservancy properties, then use Discreet orders | Selective |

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

## Rescue and evacuation retest on 2026-12-21

Two dispatches at `4eda983` still failed to finish in the 60-round extension. The scripted squad now changes how it handles stairs. The simulation, civilian movement, player controls, scoring deadline and fog rules are unchanged.

- **Residence, seed 109, Political, day 7.** With two of three people safe, the last 48 recorded moves by S2 alternated between (13, 4, 1) and (14, 4, 1). An agent without a target stepped off the landing to clear it, then went straight back to explore. The squad now makes that automatic sidestep only once per landing. On returning it resumes exploration.
- **Treatment, seed 183, Aggressive, day 4.** The fleeing staff member crossed floors as the scout approached. Chasing the changing marker kept reversing the scout's route. If the squad sees the fleeing worker on another floor and the scout cannot give the order, the scout waits one phase at a new sighting. An unchanged sighting allows the scout to advance again.

Both original missions now finish as wins within 30 rounds. `cargo test -p sim --test stalled` uses their original rosters and 14 other frozen dispatches. An earlier experiment waited for fleeing workers on the same floor too and cleared landings only for visible traffic. Both original cases passed, but three other missions stayed unresolved in the campaign run. The narrower approach below passed both checks.

Run the current cohort with `100 25 1 current` and `100 25 101 current` on each revision. Each row covers 500 campaigns and 100 seeds × 4 active policies × 25 days = 10,000 active days. The fifth policy waits every day.

| Seeds | Planner | Wins | Defeats | Waits at normal limit | Unresolved after extension |
| --- | --- | ---: | ---: | ---: | ---: |
| 1–100 | Previous | 9867 | 109 | 24 | 0 |
| 1–100 | Revised | 9870 | 109 | 21 | 0 |
| 101–200 | Previous | 9894 | 82 | 24 | 2 |
| 101–200 | Revised | 9902 | 81 | 17 | 0 |

Scored waits fell from 24 + 24 = 48 to 21 + 17 = 38. All 31 infiltrations, six rescues and one combat that ran late ended in wins during the separate extension. They still count as waits. Both 500-campaign CSVs matched on repeat. Earlier outcomes can change later dispatches. These figures measure the scripted squad and do not establish player difficulty.

## Infiltration return trips on 2026-12-21

The baseline at `6a455f2` reproduced the previous 500 campaigns byte for byte. Of the 34 late infiltrations, 31 couriers had reached the terminal and three were still searching for it. Ten returns were in Assembly service sections and six in Nave service sections. The courier retraced a long stair route even when passing a working lift.

The automated squad now takes a legal ride towards the marked floor when passing a remembered lift. The lobby lift connects levels 0 and 1. One ride per direction per infiltration prevents a repeated loop. There is no extra map reveal. Player movement, enemy behaviour, mission deadlines and campaign payments are unchanged.

Use `100 25 1 current` and `100 25 101 current` to repeat the two groups. Each row covers 100 seeds × 5 policies and 100 × 4 active policies × 25 days = 10,000 active days. The extended check cannot convert a scored wait into a victory.

| Seeds | Automated squad | Wins | Defeats | Waits at normal limit | Infiltration waits | Unresolved after extension |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1–100 | Stairs only | 9844 | 114 | 42 | 34 | 0 |
| 1–100 | Detour towards a known lift | 9861 | 112 | 27 | 17 | 2 |
| 1–100 | Passing lift on the return only | 9864 | 111 | 25 | 17 | 0 |
| 1–100 | Also clear old sightings on the current floor each round | 9876 | 97 | 27 | 20 | 1 |
| 1–100 | Passing lift once each way (adopted) | 9867 | 109 | 24 | 16 | 0 |
| 101–200 | Stairs only | 9865 | 82 | 53 | 45 | 5 |
| 101–200 | Passing lift on the return only | 9892 | 82 | 26 | 17 | 5 |
| 101–200 | Passing lift once each way (adopted) | 9894 | 82 | 24 | 15 | 2 |

The detour could send the courier upstairs after a ride and back down in the same lift. Clearing sightings every round left a hospital search unresolved. The second group exposed three hospital searches that still failed with return trips alone. Allowing a ride up solved those dispatches, so both groups informed the final choice.

Across 1,000 automated campaigns, infiltration waits fell from 34 + 45 = 79 to 16 + 15 = 31, a reduction of 48 / 79 ≈ 61%. Total waits fell from 42 + 53 = 95 to 24 + 24 = 48. Of these, 27 were returns, four terminal searches, 15 rescues, one combat and one evacuation. All but two ended in a win during the diagnostic extension. The Treatment rescue (seed 183, Aggressive, day 4) and Residence evacuation (seed 109, Political, day 7) also remained unresolved on the baseline.

Separately, replaying the original 79 late infiltrations with their original squads brought 19 + 33 = 52 under the normal limit. These include all 10 Assembly and six Nave cases in the first group and all three unresolved hospital searches in the second. The other 27 differ from the 31 waits in the full rerun because earlier wins change subsequent calls and rosters. `cargo test -p sim --test stalled` pins one dispatch each from Assembly, Nave and Hospital alongside the 11 earlier regressions. These results describe automated play only.

## Exit and search retest on 2026-12-21

On `a8573f3`, the current cohort reproduced all 11 missions that were still unresolved at the extended deadline. In eight rescues, the civilian changed the preferred exit on successive steps. For example, C20 walked from (17, 4, 1) to (16, 4, 1) and straight back. A safe path was available. [ADR 0025](../decisions/0025-civilians-flee-violence-and-noise.md) now keeps the destination until blocked. This affects civilians in new playable missions too.

Two hospital infiltrations and one Aqueduct evacuation exposed repeated searches under fog. The automated squad now rechecks previously occupied upper landings across rounds, retries known stairs towards unvisited floors and gives a lower priority to repeating the same search from the same cell. Only the campaign example uses that planner.

Run `cargo test -p sim --test stalled` to retry the original dispatches with their original squads. All 8 + 2 + 1 = 11 won within 30 rounds and 1,000 orders. Freezing these cases matters because winning an earlier mission can change a later dispatch.

The separate full rerun used `100 25 1 current` on both builds. Each run covers 100 seeds × 5 policies = 500 campaigns. The four active policies account for 4 × 100 × 25 = 10,000 days.

| Build | Wins | Defeats | Waits at the normal limit | Of those, unresolved at the extended limit |
| --- | ---: | ---: | ---: | ---: |
| a8573f3 | 9833 | 118 | 49 | 11 |
| Persistent exits and revised search | 9844 | 114 | 42 | 0 |

All 34 infiltrations, 7 rescues and 1 combat mission that ran over the normal limit won during the diagnostic extension. These 34 + 7 + 1 = 42 days remain scored as waits. A repeat run produced byte-identical CSV output. The remaining delays concentrate in infiltration. The economy was unchanged and the difference in debt between Transparent (14 of 100) and Discreet (76 of 100) remains substantial. Scripted outcomes measure these policies and seeds only.

| Policy | Runs | Median funds | In debt | HQ complete | Mean standing | Mean heat | Inquiries | Wins | Defeats | Stalls | Dead | Wounded |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 100 | 5 | 0 | 100 | -108.00 | 0.00 | 0 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | 100 | -35 | 64 | 24 | 217.90 | 105.70 | 534 | 2487 | 3 | 10 | 7 | 1 |
| Discreet | 100 | -105 | 76 | 35 | 209.41 | 57.37 | 385 | 2451 | 38 | 11 | 74 | 27 |
| Transparent | 100 | 85 | 14 | 79 | 210.19 | 84.39 | 472 | 2451 | 39 | 10 | 85 | 25 |
| Political | 100 | 19.5 | 41 | 50 | 208.46 | 70.59 | 389 | 2455 | 34 | 11 | 78 | 29 |

| Policy | Mean secrecy | Public | Mean spread | Reached 10 | Reached 20 | Reached 30 | Payments | Suppression | Cuts | Paid hires | Aid hires |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 100.00 | 0 | 180.00 | 100 | 100 | 100 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | 100.00 | 0 | 36.50 | 100 | 94 | 59 | 49740 | 35115 | 29880 | 6 | 0 |
| Discreet | 100.00 | 0 | 40.05 | 100 | 98 | 64 | 49000 | 38865 | 29280 | 34 | 1 |
| Transparent | 10.55 | 35 | 38.85 | 100 | 93 | 73 | 41400 | 0 | 31980 | 72 | 0 |
| Political | 63.88 | 0 | 39.65 | 100 | 95 | 49 | 49080 | 24351 | 28920 | 39 | 1 |

| Policy | Days with competing deadlines | Expired | Wins under alarm |
| --- | ---: | ---: | ---: |
| Passive | 1200 | 3600 | 0 |
| Aggressive | 998 | 1006 | 0 |
| Discreet | 1049 | 1059 | 0 |
| Transparent | 1020 | 1030 | 762 |
| Political | 697 | 1118 | 0 |

## Campaign pacing trials on 2026-12-20

The old 214-stall comparison predates interactive terrain. Rerunning the earlier planner on `332438f` gave 195 stalls. Use that as the navigation baseline. The next three groups use the same revised planner and build. Each group covers 100 seeds × 5 policies × 25 days = 12,500 days. The table below excludes the passive policy, leaving 400 active campaigns and 10,000 days per row. Threshold columns count campaigns where at least one district reached the given spread.

| Rules | Wins | Defeats | Stalls | Days with competing deadlines | Expired cases | Reached 20 | Reached 30 | Ended in debt |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Previous planner on 332438f | 9732 | 73 | 195 | Unmeasured | 287 | 2 | 0 | 201 |
| Revised planner, original schedule | 9812 | 112 | 76 | 1 | 167 | 1 | 0 | 203 |
| Overlapping deadlines | 9833 | 117 | 50 | 3775 | 4249 | 375 | 229 | 194 |
| Overlapping deadlines and alarm cut | 9833 | 118 | 49 | 3775 | 4248 | 375 | 229 | 201 |

### Navigation

Under the original schedule, stalls fell from 195 to 76, a reduction of (195 − 76) / 195 = 61.0%. Infiltration fell from 129 to 71 and rescue from 24 to 5. Containment, investigation, combat and evacuation accounted for the remaining 29 + 11 + 1 + 1 = 42 original stalls and none after the changes. Defeats rose from 73 to 112 as the planner completed more missions. This measures the behaviour of the automated squad.

Of the 76 replays, 67 ended in victory during the diagnostic extension. The five unresolved rescues were in the Plaza and its service wing. Four hospital infiltrations in seed 96 remained unresolved before reaching the terminal. No route check found disconnected terrain at the deadline. A blocked corridor, a hazard on the civilian route or an unexplored staircase can still prevent progress.

### Why adopt both changes

**Competing calls made triage matter.** With navigation held constant, 1 day in 10,000 had competing deadlines before the change. With the second opening, 3,775 / 10,000 = 37.75% did. In the latter group, 229 / 400 = 57.25% of active campaigns reached outbreak conditions at least once, up from zero. The schedule also increased expired cases from 167 to 4,249. These are substantial consequences for a squad that wins most missions. Check in play whether a player can protect a chosen district without feeling that the others are predetermined losses.

**The lower fee narrowed the advantage of publishing.** Holding the new schedule fixed, the Transparent policy had 743 victories under alarm. Its payments fell from 48,960 to 41,530, a difference of 7,430 = 743 × 10. Median final funding fell from 155 to 95 and debt rose from 2 to 9 campaigns out of 100. Discreet finished at a median of −100 with 80 in debt in both groups. The median funding gap narrowed from 155 − (−100) = 255 to 95 − (−100) = 195. The cut makes disclosure costlier while leaving a strong financial incentive to publish. No active policy other than Transparent recorded a win under alarm. The comparison measures whole campaigns, including knock-on effects on hiring and later encounters. It cannot predict how often a human will switch filing choices.

**Remaining stalls.** With both changes, 9,833 wins + 118 defeats + 49 stalls = 10,000 active days. All 49 replays matched. In the extension, 37 infiltrations and one rescue finished. Eight rescues, two hospital infiltrations and one evacuation remained unresolved. Six of the eight rescues were at the Plaza or its service wing. No static route check flagged disconnected terrain. The outstanding cases need a closer look at civilian routes and exploration under fog.

### Pacing trial results by policy (2026-12-20)

Each row covers 100 campaigns. Counts of cases, conflict days and payments are totals across those campaigns.

| Policy | Runs | Median funds | In debt | HQ complete | Mean standing | Mean heat | Inquiries | Wins | Defeats | Stalls | Dead | Wounded |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 100 | 5 | 0 | 100 | -108.00 | 0.00 | 0 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | 100 | -63.5 | 70 | 24 | 216.98 | 104.94 | 520 | 2483 | 4 | 13 | 9 | 2 |
| Discreet | 100 | -100 | 80 | 37 | 208.76 | 56.52 | 401 | 2448 | 39 | 13 | 82 | 28 |
| Transparent | 100 | 95 | 9 | 86 | 209.15 | 81.98 | 457 | 2449 | 42 | 9 | 94 | 24 |
| Political | 100 | 13 | 42 | 57 | 208.26 | 65.40 | 368 | 2453 | 33 | 14 | 76 | 30 |

| Policy | Mean secrecy | Public | Mean spread | Reached 10 | Reached 20 | Reached 30 | Payments | Suppression | Cuts | Paid hires | Aid hires |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 100.00 | 0 | 180.00 | 100 | 100 | 100 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | 100.00 | 0 | 36.75 | 100 | 93 | 52 | 49660 | 35365 | 30720 | 5 | 0 |
| Discreet | 100.00 | 0 | 39.95 | 100 | 99 | 63 | 48900 | 39190 | 28260 | 35 | 3 |
| Transparent | 11.62 | 27 | 39.75 | 100 | 94 | 67 | 41530 | 0 | 30600 | 80 | 1 |
| Political | 64.30 | 0 | 38.65 | 100 | 89 | 47 | 49040 | 24134 | 27900 | 48 | 1 |

| Policy | Days with competing deadlines | Expired | Wins under alarm |
| --- | ---: | ---: | ---: |
| Passive | 1200 | 3600 | 0 |
| Aggressive | 1007 | 1019 | 0 |
| Discreet | 1051 | 1063 | 0 |
| Transparent | 1037 | 1046 | 743 |
| Political | 680 | 1120 | 0 |

### What to playtest

1. Start a fresh slot. Wait once to see two **Due today** markers. After day 2, look for the next pair and decide which loss of standing or spread you can afford.
2. Before disclosing witness accounts near 40 secrecy, compare the fee for the completed mission with the warning about the next one. Check that the payment change is understandable before filing.
3. Try the unresolved cases under player control. Record whether a civilian can take a dry route, whether a visitor blocks the landing, and whether the player can find another staircase. Compare the routes with the campaign logs before changing any maps.

## Historical campaign pressure run on 2026-12-20

The [new rules](../decisions/0038-campaign-pressure.md) and a squad acting under fog were tested together. Seeds 1–100 with five policies and 25 days each give 500 campaigns and 12,500 campaign days. Each row covers 100 campaigns. Payments, suppression costs, cuts and hires are totals across the row.

| Policy | Runs | Median funds | In debt | HQ complete | Mean standing | Mean heat | Inquiries | Wins | Defeats | Stalls | Dead | Wounded |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 100 | 5 | 0 | 100 | -75.00 | 0.00 | 0 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | 100 | -110 | 78 | 18 | 241.07 | 93.31 | 603 | 2433 | 2 | 65 | 7 | 2 |
| Discreet | 100 | -87 | 71 | 53 | 238.36 | 47.00 | 292 | 2426 | 27 | 47 | 80 | 38 |
| Transparent | 100 | 135 | 7 | 83 | 239.16 | 67.46 | 417 | 2429 | 23 | 48 | 77 | 37 |
| Political | 100 | 29 | 40 | 56 | 233.47 | 63.52 | 369 | 2413 | 33 | 54 | 96 | 33 |

| Policy | Mean secrecy | Public | Mean spread | Reached 10 | Reached 20 | Reached 30 | Payments | Suppression | Cuts | Paid hires | Aid hires |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 100.00 | 0 | 125.00 | 100 | 100 | 100 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | 100.00 | 0 | 1.50 | 5 | 0 | 0 | 48660 | 31262 | 39360 | 4 | 0 |
| Discreet | 100.00 | 0 | 2.40 | 21 | 3 | 0 | 48460 | 33189 | 28860 | 37 | 4 |
| Transparent | 20.68 | 12 | 1.60 | 22 | 0 | 0 | 48580 | 0 | 33840 | 73 | 0 |
| Political | 71.29 | 0 | 3.45 | 29 | 1 | 0 | 48140 | 19217 | 31500 | 56 | 6 |

### What changed

- **Waiting takes the full test horizon.** Starting funds plus 25 grants less construction leave 200 + 25 × 5 − 320 = 5. Every passive run finished HQ on day 25, lost 75 standing and accumulated 25 × 5 = 125 spread across the city. All reached outbreak conditions somewhere.
- **Debt fell, with a strong incentive to publish.** Across 400 active runs the number ending in debt fell from 99 + 97 + 39 + 90 = 325 to 78 + 71 + 7 + 40 = 196. Discreet spent (33,189 + 28,860) / 100 = 620.49 per campaign on suppression and cuts. Transparent spent 33,840 / 100 = 338.40 and triggered 417 inquiries against 292. Twelve publishers reached public knowledge. A wider comparison should hold tactical orders and cases fixed to isolate filing effects.
- **Spread rarely reaches the later encounters during active play.** Only 3 + 1 = 4 of 400 active campaigns reached 20 in any district and none reached 30. Compare two simultaneous deadlines with the current one new call per day before adjusting monster attributes. This is a suggested experiment.
- **Field losses increased.** The 10,000 active days yielded 9,701 wins, 85 defeats and 214 stalls. There were 260 deaths, 110 wounded returns, 10 Senate recruits and no grounded days. The scripts hire before checking readiness. This does not establish how easily a human squad can recover.
- **Interpret stalls separately.** Of 214 stalls, 144 involved infiltration, 33 containment, 30 rescue and 7 investigation. Inspect courier return routes and blocked stairs before tuning mission difficulty. A stalled attempt becomes a wait, which can change later case selection. The previous script had complete map knowledge. Changes to perception, enemy behaviour, campaign rules and agent progression prevent attributing the difference to any one feature.

## Historical baseline on 2026-12-20

The following run predates ADR 0038. It used full map and occupant knowledge, a 15 grant, no victory payment and a base witness price of 10. Its observations describe those earlier rules.

Seeds 1 through 100, five policies and 25 days give 100 × 5 × 25 = 12,500 campaign days. Each row covers 100 campaigns. Debt and HQ completion count campaigns at the end. Inquiries, mission results and personnel outcomes are totals over the whole row.

| Policy | Runs | Median funds | In debt | HQ complete | Mean standing | Mean heat | Inquiries | Wins | Defeats | Stalls | Dead | Wounded |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 100 | 255 | 0 | 100 | -75.00 | 0.00 | 0 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | 100 | -445 | 99 | 6 | 249.14 | 56.15 | 362 | 2494 | 0 | 6 | 1 | 1 |
| Discreet | 100 | -332.5 | 97 | 4 | 247.29 | 24.12 | 89 | 2483 | 7 | 10 | 16 | 11 |
| Transparent | 100 | 15 | 39 | 71 | 247.29 | 43.71 | 256 | 2483 | 7 | 10 | 13 | 12 |
| Political | 100 | -180 | 90 | 13 | 243.45 | 36.52 | 203 | 2475 | 6 | 19 | 11 | 8 |

### Findings

**Waiting pays for every room.** The starting 200 plus 25 grants of 15 less room prices of 70, 50, 90 and 110 leaves 255. All passive runs finished construction after nine days. Ignoring 25 incidents at −3 each cost 75 combined standing. Standing alone may be too weak a reason to respond early.

**Suppression is expensive even when the squad wins.** Discreet and Transparent each won 2,483 cases. Discreet spent 55,715 on suppression and lost 17,040 to exposés, averaging (55,715 + 17,040) / 100 = 727.55 per campaign. Transparent lost 28,380 to exposés and spent zero on suppression, averaging 283.80. The difference is 443.75 before compensation, hires and construction. Publishing also produced 256 inquiries against 89. The first experiment should vary suppression cost and compare the same seeds, tracking debt and closures together.

**The scripted squad rarely needs reserves.** In 10,000 active campaign days the driver resolved 9,935 wins and 20 defeats. The other 45 attempts stalled, including 24 infiltrations, 19 rescues and 2 investigations. There were 41 deaths and 32 wounded returns. These numbers are a weak basis for tuning recovery. Test rescue under human play with obscured information, and check whether a veteran is worth risking a second agent to save.

**Favouring a host has a small measured effect here.** Political averaged 3,274 / 100 = 32.74 Watershed standing against Discreet's 3,147 / 100 = 31.47. The filing policy also differs, so a comparison with identical disclosure would help isolate the effect of case selection.

The run measures this prototype and this script. It does not establish an optimal human strategy. The two runs used different economies and different scouting policies.
