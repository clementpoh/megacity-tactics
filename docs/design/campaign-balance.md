# Campaign balance

Run from the repository root. The first command produces one CSV row per seed and policy. The second prints a Markdown comparison and rejects duplicate seeds, incomplete policy groups and mixed horizons.

```sh
cargo run -p sim --example campaign_balance -- 100 25 1 > balance.csv
python3 scripts/summarize_campaign.py < balance.csv
```

Arguments are seed count, days to play and first seed. Omit them for the same defaults. Use `1 25 42` to investigate seed 42. These runs use the simulation crate directly, leave campaign saves alone and never launch Bevy.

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

If a mission is unresolved after 30 rounds or 1,000 orders, the driver discards the attempted launch and waits a day in the original campaign. A stall is neither a loss nor a win. The wait can let a case expire. A grounded day means nobody was ready. Starting seeds match across policies, but launching draws from campaign randomness and inquiries affect available districts. Later cases can diverge.

## Reading the figures

- Funding and standing are final values. Standing sums the Bureau's relations across factions. The CSV also reports Watershed standing separately as `water`.
- Debt days count negative end-of-day balances. Suppression, claims and cuts count funds spent or lost. The grant applies every day, including mission days.
- Heat sums all districts at the end. Peak heat is the largest single district reading after daily decay. Inquiries and exposés count openings.
- HQ completion day counts elapsed days, with zero for an incomplete headquarters. Rooms count openings. Damage is property value. Witnesses count people once per mission without the press cost multiplier.
- Deaths are permanent roster losses. Wounds count recoveries, so one agent can appear several times. The CSV separates hires, days grounded and stalls for each objective.

- Secrecy is the final city value. Public counts campaigns at zero. Mean spread sums the four districts per campaign, then averages those sums. The three threshold columns count campaigns in which any one district reached the threshold at least once. The CSV includes final worst district, peak district, payments actually received, aid hires and money paid for recruits.

## Campaign pressure run on 2026-12-20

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
