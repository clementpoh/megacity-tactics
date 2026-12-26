# When do agents earn Knacks?

[Design guide](../README.md) · [Knack catalogue](../knacks.md) · [Connected campaign](first-act.md)

## Search and uncanny deeds on 2026-12-26

On base `bd4d0c41`, we replayed each of 6,098 starts with both versions of the automated squad. Only the original result advanced the campaign. The revised squad remembers a captive as occupying a cell and removes that destination from its search. In long Combat cases with no current lead, it revisits distant areas of the entrance floor it has seen, spacing out repeat visits. The deadlines stay at 60 rounds or 2,000 orders.

Across 1,056 Combat starts, the revised squad finished all 117 previously timed-out cases before the deadline. Two other starts reached the deadline. These counts exclude office raids. Agent returns rose from 2,585 to 2,890 and civilian deaths rose from 53 to 59. A timeout can include active play.

We then ran `first_act 100 30 1 --knacks` with the revised squad. We compared the original deeds against the additional deeds in [the catalogue](../knacks.md#unsettling-veterans) using the same seeds and both playstyles. Each side advances its own 200 campaigns. Progress includes earners. Each agent counts once per campaign.

| Knack | Original progress | Original earned | Revised progress | Revised earned |
| --- | ---: | ---: | ---: | ---: |
| Cold Reader | 53 | 0 | 419 | 45 |
| Matador | 0 | 0 | 163 | 13 |
| Undertow | 0 | 0 | 924 | 84 |

With the extra deeds, one of 1,080 Combat cases reached the deadline. Across all tasks, 20 of 6,137 deployments did. Water Reader and Déjà Vu still led. Their share fell from 301 of 433 two-slot combinations (69.5%) to 261 of 468 (55.8%). The mission starts, agents and returns matched across both sets of deeds. These are scripted outcomes. The trials do not measure whether players find the new hints.

## Veteran slots and late recruits on 2026-12-26

With personal press contact, a second uncanny slot after ten returns and one occupational Knack for generated applicants from day 15, the same 200 campaigns produced 17,068 individual returns. All 822 Veterans opened their slot on the tenth return. Of the 700 who returned again, 330 filled it by day 30. Among those 330 the median was the seventeenth return. Water Reader and Déjà Vu made up 255 of the 330 combinations. The scripts favour these two encounters.

| Through day 30 | Discreet | Loud | Combined |
| --- | ---: | ---: | ---: |
| Veterans | 366 | 456 | 822 |
| Held two uncanny Knacks | 134 | 196 | 330 |
| Deployed with a job Knack | 552 | 225 | 777 |
| Of those, returned at least once | 268 | 166 | 434 |
| Filled three ordinary slots | 178 | 154 | 332 |

Both scripts together earned 24 of 55 through deeds. Another five appeared only through prior work among returning agents (Second Pair of Hands, Steady Voice, Plumber, Live Wire and Locksmith). Spotter came from both sources, with 61 earned and 67 brought from work. Of the 26 never held, Breakfall, Slipstream, Stay With Me, Counterweight and Cold Reader had partial progress. The other 21 saw none. The scripts skip several qualifying actions.

## Personal press contact on 2026-12-26

On base `1ec5ae69`, run the same seeds and orders twice, changing just the Press Liaison rule. Each column represents 200 campaigns. Under the new rule, a returning agent needs to have ended a turn beside a reporter. Winning and keeping the whole crew unharmed still matter.

| Through day 30 | Team credit | Personal contact |
| --- | ---: | ---: |
| Agents who returned | 1,593 | 1,594 |
| Some press credit | 1,543 | 965 |
| Press Liaison earned | 1,144 | 239 |
| Of those, discreet / loud | 550 / 594 | 79 / 160 |
| All ordinary slots filled | 434 | 317 |
| Median day of first ordinary award among earners | 4 | 13 |

The new rule makes the award less common than Traffic Warden (325), Last One Out (324) and Usher (323). The delay to a first award deserves a human playtest. These teams do not seek out reporters. Both builds had 5,123 wins including withdrawals, though individual careers can diverge.

Neither team earned 31 of 55 Knacks under the new rule. Breakfall, Slipstream, Second Pair of Hands, Stay With Me, Steady Voice, Counterweight and Cold Reader had some progress. The other 24 saw none. The December 25 trial below used an earlier city build, so use the matched columns above to measure the change.

## Findings on 2026-12-25

**Press Liaison usually arrives first.** Of 1,182 agents who earned an ordinary Knack, 1,141 earned Press Liaison on their first such debrief. For 995 it was the only ordinary award that day. Another 27 earned it later, for 1,168 in all. [Closing deeds](../../../crates/sim/src/battle/streetcraft.rs) gave every returnee credit for winning with the news crew unharmed. Three such wins earned it.

**Most returnees had space left.** By day 15, 174 agents had filled three ordinary slots. By day 30, 256 of 1,798 returnees had filled them (14.2%). Among agents with five or more returns it was 248 of 1,028 (24.1%). The most frequent combination was Press Liaison, Traffic Warden and Usher, held by 90 of those 256. This suggests testing how the first award differentiates agents before revisiting the cap.

| Through day 30 | Discreet | Loud | Combined |
| --- | ---: | ---: | ---: |
| Agents deployed | 1,443 | 1,041 | 2,484 |
| Returned at least once | 919 | 879 | 1,798 |
| No ordinary Knack on return | 407 | 209 | 616 |
| Exactly one ordinary Knack | 270 | 415 | 685 |
| Exactly two ordinary Knacks | 113 | 128 | 241 |
| Earned an ordinary Knack | 512 | 670 | 1,182 |
| Median day / return for first ordinary | 4 / 4 | 4 / 4 | 4 / 4 |
| All three ordinary slots filled | 129 | 127 | 256 |
| Median day / return for third ordinary | 8 / 7 | 11 / 9 | 9 / 8 |
| Earned an uncanny Knack | 266 | 367 | 633 |
| Pairs that returned together | 997 | 1,301 | 2,298 |

The slot counts use the most each agent ever held. Medians include only the agents reaching that milestone. A return counts whenever the agent came home, even after a loss. Agents lost later stay in the totals. The separate uncanny slot and partnerships never fill ordinary slots.

## Reproduce

From the repository root, run the [driver](../../../crates/sim/examples/first_act/main.rs) and [summary](../../../scripts/summarize_knacks.py).

```sh
mkdir -p playtests
cargo run --release --locked -p sim --example first_act -- 100 30 1 --knacks > playtests/knacks.csv
python3 scripts/summarize_knacks.py < playtests/knacks.csv > playtests/knacks.json
```

Seeds 1–100 each start twice at the opening search. Both use the connected campaign with city management, Allies filing and Retain custody. **Discreet** follows the usual [orders](../../../crates/sim/examples/campaign_balance/orders.rs). **Loud** gives an available standard shot earlier priority. The authored investigation uses the same walkthrough. The teams can diverge in subsequent missions and hires.

Each run includes day 0 and 30 city days. Across 200 runs that gives 6,200 days. The December 25 build had 6,081 mission reports and 119 waits. The latest run had 6,136 reports and 64 waits. The trace uses service numbers within each run, with a zero partner for individuals, sorted numbers for pairs returning together and zero agent for no service records. Each Knack column specifies its category and threshold. The current trace also supplies the uncanny capacity after filing and the first ordinary Knack already held in catalogue order before deployment. The summary uses the latter only on an agent's first deployment to identify prior work. Timings count first recorded ownership on return, including recruits. The catalogue splits ownership into `from_job` and `from_deeds`.

## All 55 Knacks on 2026-12-25

Each entry counts distinct agents or partnerships per run. **Progress** includes awards. **One away** requires an available slot and a filed count one short. **Then earned** counts those same people or pairs who later earned it. Several deeds in one mission can skip the one-away state. The last two columns split all awards by strategy.

The scripts earned 23 Knacks and made partial progress on 9 more. The other 23 had no recorded progress. The scripts omit many orders, including Guard and specialised shots. A zero calls for a targeted playtest before drawing a balance conclusion.

| Knack | Kind | Goal | Progress | One away | Then earned | Earned | Discreet | Loud |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Press Liaison | ordinary | 3 | 1747 | 1372 | 1168 | 1168 | 503 | 665 |
| Usher | ordinary | 6 | 1027 | 54 | 24 | 215 | 108 | 107 |
| Last One Out | ordinary | 3 | 1263 | 556 | 203 | 203 | 91 | 112 |
| Traffic Warden | ordinary | 3 | 856 | 327 | 122 | 145 | 75 | 70 |
| Quiet hands | ordinary | 3 | 697 | 235 | 77 | 115 | 78 | 37 |
| Spotter | ordinary | 6 | 652 | 48 | 23 | 32 | 0 | 32 |
| Wrestler | ordinary | 4 | 697 | 65 | 11 | 21 | 16 | 5 |
| Catfoot | ordinary | 3 | 357 | 71 | 14 | 14 | 4 | 10 |
| Familiar Face | ordinary | 8 | 856 | 1 | 0 | 5 | 3 | 2 |
| Bearer | ordinary | 3 | 365 | 68 | 5 | 5 | 2 | 3 |
| Sidestep | ordinary | 5 | 300 | 0 | 0 | 4 | 2 | 2 |
| Fireman’s Lift | ordinary | 3 | 365 | 68 | 3 | 3 | 1 | 2 |
| Discretion | ordinary | 3 | 282 | 23 | 3 | 3 | 0 | 3 |
| Medic | ordinary | 3 | 25 | 0 | 0 | 1 | 0 | 1 |
| Guardian | ordinary | 3 | 18 | 0 | 0 | 1 | 0 | 1 |
| Steady Voice | ordinary | 4 | 96 | 0 | 0 | 0 | 0 | 0 |
| Stay With Me | ordinary | 3 | 7 | 0 | 0 | 0 | 0 | 0 |
| Slipstream | ordinary | 6 | 6 | 0 | 0 | 0 | 0 | 0 |
| Second Pair of Hands | ordinary | 3 | 5 | 0 | 0 | 0 | 0 | 0 |
| Breakfall | ordinary | 3 | 4 | 1 | 0 | 0 | 0 | 0 |
| Counterweight | ordinary | 3 | 1 | 0 | 0 | 0 | 0 | 0 |
| Load Bearer | ordinary | 3 | 1 | 0 | 0 | 0 | 0 | 0 |
| After You | ordinary | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Anatomist | ordinary | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| Bouncer | ordinary | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| Breacher | ordinary | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Deadeye | ordinary | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| Doorman | ordinary | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| Follow-through | ordinary | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| Furniture Mover | ordinary | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Improviser | ordinary | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| Judo | ordinary | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Knifework | ordinary | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| Live Wire | ordinary | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Locksmith | ordinary | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| Opportunist | ordinary | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| Plumber | ordinary | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Quickdraw | ordinary | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| Relay | ordinary | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Scrambler | ordinary | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| Sentinel | ordinary | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| Steady | ordinary | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| Water Reader | uncanny | 3 | 1297 | 831 | 471 | 471 | 214 | 257 |
| Déjà Vu | uncanny | 3 | 968 | 304 | 121 | 121 | 43 | 78 |
| Borrowed Eyes | uncanny | 3 | 355 | 107 | 35 | 35 | 8 | 27 |
| Heat Sense | uncanny | 3 | 169 | 30 | 5 | 5 | 0 | 5 |
| Bad Feeling | uncanny | 3 | 691 | 78 | 1 | 1 | 1 | 0 |
| Cold Reader | uncanny | 3 | 39 | 4 | 0 | 0 | 0 | 0 |
| Matador | uncanny | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Undertow | uncanny | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| Old Routine | pair | 5 | 2172 | 1602 | 1490 | 1490 | 589 | 901 |
| Without a Word | pair | 3 | 1130 | 491 | 145 | 145 | 31 | 114 |
| Double Act | pair | 3 | 154 | 18 | 0 | 1 | 0 | 1 |
| I Owe You | pair | 2 | 24 | 24 | 0 | 0 | 0 | 0 |
| Leapfrog | pair | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
