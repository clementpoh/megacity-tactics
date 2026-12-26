# Replacing a veteran squad

[Design guide](../README.md) · [Personnel questions](../relationships.md#playtest-the-replacement-squad) · [Campaign balance](campaign-balance.md) · [Dated results](campaign-results.md#replacement-squads-on-2026-12-25)

Two experiments separate experience from affordability. The first gives every squad four places on the same case. The second counts how long it takes to fill those places after losing everybody.

## Reproduce the trials

Run from the repository root. The [driver](../../../crates/sim/examples/replacements/main.rs) accepts a trial, seed count and first seed. Use fresh filenames for a later run.

```sh
mkdir -p playtests
for trial in field recovery
do
  cargo run --locked -p sim --example replacements -- "$trial" 48 1 > "playtests/$trial.csv" || exit 1
  python3 scripts/summarize_replacements.py < "playtests/$trial.csv" || exit 1
done
```

The [summary](../../../scripts/summarize_replacements.py) rejects duplicate or unmatched cases and incomplete campaign days. The driver replays orders, checks each state hash and report, and reconciles each recovery day's funding with grants, hires, wages, net settlement and exposé cuts.

Both trials use the ordinary four-agent campaign and the [campaign simulator](campaign-balance.md#what-the-agents-do). Run each comparison twice. The **quiet** script prioritises the objective. The **loud** script uses the simulator’s aggressive policy. The filing policy stays the same between them. A script still playing after 60 rounds or 2,000 orders closes the case at its next squad activation. It uses Secure when it holds the field and Abandon otherwise. The CSV flags these deadline results as withdrawals and retains them in all totals.

## Four places on the same case

Start Training doctrine on day one. Advance by waiting, then copy the first available rescue and investigation from day 15 onwards, failing the run if either is absent by day 60. Waiting creates unusually high district pressure. These are stress cases. A player who answers calls will see a different city.

For each case take four consecutive applicant files starting on the dispatch day. Use the same people in the same seats with ordinary starting equipment. Only the lineup changes in the copied mission plan. All three teams get the same completed research, conditions, mission seed, site and objective.

- **Veterans** receive the ordinary growth from ten prior returns with two qualifying hits each, through the service rules. That adds ten Aim points before the cap and brings Toughness to its ceiling.
- **Mixed** gives that experience to alternate seats, swapping which pair on odd and even seeds.
- **New** uses the original applicants. They share no previous service.
- **No training** repeats New with the S6 briefing removed to measure its effect on the first debrief.

These profiles isolate stat growth. From the December 26 rules onward the same four applicants bring their [occupational knacks](../knacks.md#how-many-each-agent-keeps) to each team. Simulated prior returns here have no filed history, so they grant no Veteran ribbon or second uncanny slot. No team gets extra personal history, specialist proficiency or hand-picked equipment. The simulation has no requirement for a particular pair of colleagues. The trial measures whether the script can complete these cases. It cannot prove that every possible layout is solvable.

Record the primary objective separately from a win. A completed objective still needs somebody home or the field secured. Report the terminal round for all attempts, deaths and missing people separately, and total Aim and Toughness gained by returnees. An early defeat can shorten a mission.

## Veteran AP training

Run `cargo run --release --locked -p sim --example replacements -- endurance 48 1` to compare the four stages. Use the same cases and scripts as the field trial. Each agent gets the same ten returns of ordinary stat growth, job Knack and equipment in every arm. Assign Veteran eligibility and 0, 3, 6 or 11 qualifying returns to isolate the AP change.

On 2026-12-26, 48 seeds × 2 cases × 2 policies gave 192 deployments per stage, 768 in total.

| Stage | Wins | Median rounds | Dead | Missing |
| --- | ---: | ---: | ---: | ---: |
| Newly recognised | 188 | 14 | 45 | 33 |
| Endurance I | 188 | 14 | 45 | 32 |
| Endurance II | 188 | 14 | 43 | 30 |
| Conditioning | 187 | 12 | 20 | 16 |

Conditioned squads finished sooner on 136 matched cases, tied on 24 and took longer on 32. They lost 20 + 16 = 36 agents to death or disappearance compared with 45 + 33 = 78 for newly recognised Veterans. The change in recovery deserves testing with human players. Rounds alone cannot measure how long players spend choosing actions.

A separate 30-day observation followed each returning agent in the [connected campaign](first-act.md), using the Knack study’s two strategies and seeds 1–20. Across 20 × 2 = 40 runs there were 3,432 individual returns. The counts below include anyone who reached a stage, even if lost later.

| By day 30 | Discreet | Loud | Combined |
| --- | ---: | ---: | ---: |
| Veteran | 76 | 91 | 167 |
| Endurance I | 61 | 71 | 132 |
| Endurance II | 8 | 39 | 47 |
| Conditioning | 0 | 8 | 8 |
| At least 21 returns | 6 | 42 | 48 |

Only six agents using discreet orders reached the minimum 21 returns for Conditioning, compared with 42 using loud orders. The difference in completed training reflects opportunities as well as spending. Among the eight who completed it, the earliest completion was return 23 and the median was return 27.5.

## Paying for the next team

The [recovery driver](../../../crates/sim/examples/replacements/recovery.rs) starts Training doctrine on day one. Restore Quarters that day and the Workshop on day two unless the comparison omits them. Sign an engineer on day two when specified. Wait on both days and lose the starting four on day three. Publish that loss.

For a confirmed loss the script uses the roster tests’ controlled defeat without extraction. It checks the four memorial entries. The separate missing case uses live withdrawal and checks for four missing colleagues. These are deliberate starting conditions. They give no estimate of how often a player would lose a team. All subsequent deployments use live campaign extraction and recovery.

| Office | Difference at the loss |
| --- | --- |
| Keep | Both rooms and an engineer on payroll |
| Dismiss | Clone Keep after the loss and release the engineer. The fee has already been paid. |
| No hire | Both rooms, no professional signed |
| Defer Workshop | Quarters and an engineer, save the 70 construction cost |
| Reserve | No rooms or professional hires, keep the construction and hiring budget |
| Missing | Same spending as Keep, all four missing instead of confirmed dead |

Follow each branch for 14 days, starting on day four. Hire up to four roster members before dispatch using ordinary prices and Senate aid whenever eligible. The offer covers one hire when the roster is empty and funds are below 40. It costs three Senate standing and forfeits the next ordinary victory fee. Wounded colleagues retain their places. Use every ready agent, answer the earliest deadline and break ties by district ID. Wait if grounded or without a case. Concede any office raid. Publish when a bill is due, otherwise file for free. Make no further purchases, construction or staff appointments.

The summary gives the number reaching each milestone and the median elapsed days among those who reached it. Zero means the first morning after the loss. Four ready counts mornings after hiring. End four counts the next morning after the last settlement, before further hiring. Debt means negative funds then. Missed cases count incident expiries and the standing charged to their hosts. No speculative fee is assigned to a case the team never attempted. The CSV reports cumulative deaths and current missing colleagues, including the initial loss.
