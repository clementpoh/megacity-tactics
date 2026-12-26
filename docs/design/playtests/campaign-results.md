# Campaign trial results

[Design guide](../README.md) · [Connected city](#connected-city-on-2026-12-25) · [Run the comparison](campaign-balance.md#run-the-comparison) · [Reading the figures](campaign-balance.md#reading-the-figures) · [Pacing decision](campaign-balance.md#why-adopt-both-changes)

The navigation and economy reports run from the latest retest back to the original baseline. The separate [squad size study](#four-five-or-six-agents) follows those reports. Each report describes the build tested at the time. See the [campaign guide](../campaign.md) for playable rules.

- **2026-12-26** · [Signature gear on late patrols](#signature-gear-on-late-patrols) · [People who come from cover to cover](#people-who-come-from-cover-to-cover) · [People who keep striking](#people-who-keep-striking) · [A Murmuration in one case out of four](#a-murmuration-in-one-case-out-of-four) · [Veteran AP training](replacements.md#veteran-ap-training) · [Recurring debt](#recurring-debt-on-2026-12-26) · [Laboratory access](#laboratory-access-on-2026-12-26)
- **2026-12-25** · [Knack progression](knacks.md) · [A Husk in one case out of four](#a-husk-in-one-case-out-of-four) · [A Borer in one case out of four](#a-borer-in-one-case-out-of-four) · [Early Ward](#early-ward-on-2026-12-25) · [Friendly prices](#friendly-prices-on-2026-12-25) · [Senate votes](#senate-votes-on-2026-12-25) · [Replacement squads](#replacement-squads-on-2026-12-25) · [Oil, gas leaks and sprinklers](#oil-gas-leaks-and-sprinklers-on-2026-12-25) · [Medical packs](#medical-packs-on-2026-12-25) · [Raids](#raids-on-2026-12-25)
- **2026-12-24** · [Raids on the office](#raids-on-the-office-on-2026-12-24) · [Collapse and easy breaking](#collapse-and-easy-breaking-on-2026-12-24) · [Staff and outposts](#staff-and-outposts-on-2026-12-24) · [Licensing inventions](#licensing-inventions-on-2026-12-24) · [Selling every finding](#selling-every-finding-on-2026-12-24) · [Losing and capturing gear](#losing-and-capturing-gear-on-2026-12-24) · [Case boards](#case-boards-on-2026-12-24) · [Better equipped patrols](#better-equipped-patrols-on-2026-12-24) · [Research and its armour](#research-and-its-armour-on-2026-12-24) · [Starting vests](#starting-vests-on-2026-12-24)
- **2026-12-23** · [A fleeing crowd](#a-fleeing-crowd-on-2026-12-23) · [One pistol on the patrol](#one-pistol-on-the-patrol-on-2026-12-23) · [Connected campaign](#connected-campaign-on-2026-12-23) · [Campaign recipients](#campaign-recipients-on-2026-12-23)
- **2026-12-22** · [Filing policies](#filing-policies-on-2026-12-22) · [Field team retest](#field-team-retest-on-2026-12-22) · [Withdrawal and recovery](#withdrawal-and-recovery-on-2026-12-22) · [Matched comparisons](#what-if-the-squad-walks-away) · [Next tests](#recommended-next-tests)
- **2026-12-21** · [Squad size study](#four-five-or-six-agents) · [Rescue and evacuation](#rescue-and-evacuation-retest-on-2026-12-21) · [Infiltration](#infiltration-return-trips-on-2026-12-21) · [Exits and search](#exit-and-search-retest-on-2026-12-21)
- **2026-12-20** · [Pacing](#campaign-pacing-trials-on-2026-12-20) · [Pressure](#historical-campaign-pressure-run-on-2026-12-20) · [Baseline](#historical-baseline-on-2026-12-20)

## Signature gear on late patrols

**The shotgun, hammer and tonic do not make late missions harder.** From day 14 a patrol can bring [one of them](../patrol-gear.md). The scripted squad played seeds 1 to 64 for 25 days under the four active policies, on `18247986` with the code clean-up on top, before the Continuity Charter.

| | Campaigns | Lost, of all finished | Lost from day 14 | Agents killed |
| --- | ---: | ---: | ---: | ---: |
| Without items (`pre-signature`) | 256 | 513 / 6,282 = 8.2% | 388 / 2,991 = 13.0% | 467 |
| With items (`team`) | 256 | 488 / 6,282 = 7.8% | 363 / 2,991 = 12.1% | 460 |

The difference is within chance (about one standard error).

| Item | Late missions it came to | Lost | Used |
| --- | ---: | ---: | ---: |
| Shotgun | 805 | 106 (13.2%) | Not counted |
| Hammer | 150 | 7 (4.7%) | 4 (3%) |
| Tonic | 167 | 11 (6.6%) | 6 (4%) |

- **The hammer and tonic are mostly loot.** In a smaller sample of 236 turns taken by carriers, 186 began with no sight or sound of the squad. The scripted squad usually shoots them before they arrive.
- **Those two come to easier missions.** A patrol has a carrier only when no creature or errand takes the place, so their defeats can't be compared with the shotgun's.
- **The shotgun is a trade.** It replaces the Reserve's marksman rifle, which reaches further.

## People who come from cover to cover

**People without guns are harder to catch in the open, and the missions are no harder.** They used to walk straight at the nearest agent they saw. Both rules played seeds 1 to 32 for 25 days under the four active policies on `467acc40`. The scripted squad never uses Guard, so a second set makes it go on Guard near enemies in odd rounds.

| | Campaigns | Won | Lost | Lost, of those finished | Agents killed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Straight approach | 128 | 2,865 | 263 | 8.4% | 229 |
| Cover to cover (chosen) | 128 | 2,881 | 265 | 8.4% | 236 |
| Straight approach, squad on Guard | 128 | 2,900 | 231 | 7.4% | 254 |
| Cover to cover, squad on Guard | 128 | 2,886 | 240 | 7.7% | 277 |

The next table counts turns that began with an agent in sight and nobody beside them, for people without a gun, a post or an errand.

| | Straight approach | Cover to cover |
| --- | ---: | ---: |
| Ended in the open | 172 of 366 (47%) | 70 of 404 (17%) |
| Ended in the open, squad on Guard | 150 of 372 (40%) | 68 of 373 (18%) |
| Guard shots drawn from an agent they could see on Guard | 45 in 372 turns (12%) | 30 in 373 turns (8%) |

The Guard counts are small. Most people without guns are guarding a post or running their gang's errand, and those have not changed.

## People who keep striking

**Two light blows a turn are nearly as easy to live with as one heavy one.** People on a patrol used to strike once and stop, with the AP for another blow left. The scripted squad played campaigns of 25 days under the four active policies on `86ef6e1d`.

| Rule | Campaigns | Won | Lost | Lost, of those finished | Agents killed |
| --- | ---: | ---: | ---: | ---: | ---: |
| One blow of 4, as before | 128 | 2,940 | 193 | 6.2% | 196 |
| Blows of 3 while the AP lasts | 64 | 1,406 | 166 | 10.6% | 113 |
| Blows of 2 while the AP lasts (chosen) | 128 | 2,890 | 237 | 7.6% | 196 |

The chosen rule is slightly harder (about 2 standard errors) and kills as many agents. The same change at the full 4 damage lost 14.7% on an earlier build. The scripted squad never steps away from someone beside it, so a player should lose fewer.

## A Murmuration in one case out of four

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../../decisions/0061-murmuration.md)

**26 December 2026.** Seeds 1 to 24, 25 days, four active policies, 96 campaigns each way, with Borers and Husks in both. Murmurations appear from day 5.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls | Mean funds at the end |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Without Murmurations (`pre-murmuration`) | 2,159 | 182 | 182 / 2,341 = 7.8% | 164 | 42 | -220 |
| With Murmurations (`team`) | 2,129 | 215 | 215 / 2,344 = 9.2% | 175 | 44 | -281 |

**Perhaps a little harder.** The gap is 1.4 points, with a standard error of about 0.8 if every mission is independent. Chance can still explain it.

**The missions with one are not the hard ones.** There were 295, about 3 in each campaign. The squad lost 20 of them (6.8%) and 40 agents. That is below the rate for all missions, partly because many fall early, when patrols are poorly armed.

**What the script cannot show.** It never sets a fire on purpose, and it does not keep the squad together when a wall stops being cover.

## Recurring debt on 2026-12-26

**Filing charges and exposés consumed more than the Bureau took in.** The [connected trial](first-act.md#recurring-debt) ran on `36288158` after the 60-fund Laboratory reached main. On seeds 1–16, each of the three policies ran 16 campaigns for 60 days. All 48 went into debt, typically early (median first day 3). Of those, 42 recovered to at least zero and later fell back into debt. On day 60, 35 were in debt. The earlier lab study used a different build.

| Usual filing policy | Net receipts | Filing charges | Exposé cuts | Days in debt out of 960 | In debt on day 60 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Pax | 17,590 | 24,060 | 5,340 | 834 | 16 |
| Senate | 25,942 | 23,722 | 3,180 | 575 | 15 |
| Allies | 18,825 | 5,934 | 4,920 | 333 | 4 |

Net receipts include mission payments, grants, licences, crate sales and net morning case proceeds. After opening, the books across all campaigns reconcile to 10,144 + 62,357 − 53,716 − 13,440 − 23,624 = −18,279. Wages and rent accounted for 1,257 of the 23,624 in other expenses. The three policies play different later missions, so the differences between rows include those consequences.

**One decision on day 5.** In seed 1, the team favouring Pax had 42 funds and won. The fee and grant brought in 20 + 10. The exposé cost 60 with either filing. Briefing Pax cost another 30 and left −18. Publishing left 12. The team gave up Pax's next-mission help and lost more secrecy.

### What helped

Each row covers 48 campaigns from the same seeds. Recurring counts campaigns with two or more spells of debt. Days in debt count negative balances across 48 × 60 = 2,880 days. The last three columns are day 60 counts.

| Trial | Recurring | Days in debt | In debt | Stable patient | Empty roster |
| --- | ---: | ---: | ---: | ---: | ---: |
| Usual filing | 42 | 1,742 | 35 | 33 | 17 |
| Keep 40 after every room order | 41 | 1,541 | 35 | 22 | 19 |
| Reduce the exposé cut from 60 to 40 | 40 | 1,526 | 35 | 39 | 15 |
| Charge one third for selective filing instead of half | 44 | 1,305 | 25 | 43 | 22 |
| Publish when it improves a projected deficit | 26 | 203 | 0 | 48 | 20 |

The three middle rows are experiments only. Each changes one thing in the usual trial. Add `RECRUIT_COST` to the room affordability check in the [script](../../../crates/sim/examples/first_act/management.rs), set `EXPOSE_FUNDING_CUT` to 40 or set `SELECTIVE_DIVISOR` to 3. Rebuild separately for each. The last row uses existing choices. The trial never borrows from Evenhand.

The flexible teams changed 740 filings. All 48 stabilised a patient, including 11 that initially lacked therapy funds. Under usual filing, 13 teams lacked funds for therapy at least once and six of them never paid by day 60. More teams had an empty roster at the end of the flexible trial. Median time to zero secrecy fell from day 39 to day 22.5.

### Check on fresh campaigns

On seeds 17–32, the usual policies spent 1,817 days in debt and 34 teams ended in debt. With flexible filing those figures fell to 268 days and zero teams. Stable patients rose from 27 to 48. Median time to zero secrecy fell from day 39.5 to 23.

Across both groups (32 seeds × 3 policies = 96 campaigns per strategy), recurring debt fell from 84 to 54 teams. Days in debt fell from 3,559 to 471 out of 5,760. Day 60 debt fell from 69 teams to zero and patient stabilisations rose from 60 to 96. The median team hit zero secrecy on day 23 instead of 39. Roster results depend on when we look. Flexible teams had more empty rosters on day 60 (40 versus 31), yet spent fewer days without agents overall (1,536 versus 1,748).

**Keep the current prices for the next playtest.** The concern is whether a player under financial pressure feels free to protect testimony. At the first debrief where publishing averts debt, ask which consequence matters more and why. Follow up when secrecy reaches zero. The scripts can see every projected balance and do not assign a value to keeping a secret. They cannot tell us whether losing secrecy feels costly enough to make this choice interesting.

## Laboratory access on 2026-12-26

In the [Early Ward trial](#early-ward-on-2026-12-25), 12 of 24 teams never opened the Laboratory. Ten of those twelve came within 10 funds of its 90-fund price when the crew was ready. The other two peaked at 77 and 42. Saving for the lab helped, but the script then rarely hired a scientist.

Each row uses the [connected city trial](first-act.md#connected-city-trial) on `1ec5ae69` with 16 seeds × 3 filing policies = 48 campaigns. Only the room price or the script's reserve changed. Counts are campaigns reaching each milestone by day 60. Debt and completed boards are measured on day 60. Staffed means an open lab and a scientist on the same day.

| Lab price and strategy | Open by day 10 | Open by day 60 | Staffed | Screened | Patient stable | All three boards | In debt |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 90 | 13 | 28 | 22 | 25 | 24 | 21 | 38 |
| 90, save for lab | 38 | 43 | 10 | 37 | 31 | 19 | 33 |
| 80 | 32 | 45 | 25 | 33 | 31 | 21 | 30 |
| 70 | 41 | 47 | 27 | 36 | 35 | 15 | 34 |
| **60** | **46** | **47** | **33** | **39** | **33** | **21** | **34** |
| 50 | 46 | 47 | 30 | 38 | 36 | 18 | 33 |

**Use 60 funds.** In seeds 1–8 the lab opened in 23 campaigns instead of 12. In seeds 9–16 it opened in 24 instead of 16. Of the prices that reached 47 teams, 60 had the most staffed labs and kept all three boards within reach of as many teams as before. At 50 three more teams stabilised a patient, with no gain in access. The [restoration route](../../decisions/0038-campaign-pressure.md#funding-and-assistance) on grants alone now takes 10 days.

**Where teams still struggle.** At 60, Pax opened 15 labs but staffed only two and stabilised five patients. Senate stabilised 13 and Allies 15. Across all policies 47 labs led to 42 assessments, 39 screenings and 33 stabilisations. All six teams that screened patients but missed therapy ended every day from screening through day 60 in debt. Even the best of those daily balances was −3. Check spending before the ward next. These balances omit transactions during morning orders, so they cannot tell us whether the team could have paid for therapy by changing its priorities.

The trial cannot tell us how human players would budget or how often they would reach the ward. Different spending decisions can change later missions.
## A Husk in one case out of four

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../../decisions/0060-husk.md)

**25 December 2026.** Seeds 1 to 24, 25 days, four active policies, 96 campaigns each way, with the daily grant at 10 and Borers in both. Husks appear from day 12.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls | Mean funds at the end |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Without Husks (`pre-husk`) | 2,172 | 176 | 176 / 2,348 = 7.5% | 166 | 38 | -184 |
| With Husks (`team`) | 2,150 | 193 | 193 / 2,343 = 8.2% | 170 | 40 | -218 |

**A little harder, and within chance.** The gap is 0.7 point, with a standard error of about 0.8 if every mission is independent.

**The missions with one are dangerous.** There were 211, about 2 in each campaign. The squad lost 30 of them (14.2%) and 56 agents. They all fall on day 12 or later, when patrols are better armed too.

**Shooting at shells is what loses.** In a first run the script kept firing at shells. It lost 65 of 205 Husk missions (31.7%), and 284 / 2,326 = 12.2% of all missions. The numbers above come from a script that ignores shells. A player who misses that rule will have the first experience, so the forecast on a shell matters.

**What the script cannot show.** It never leads a shell into a hazard, never sets one alight on purpose and never knocks a Husk out first.

## A Borer in one case out of four

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../../decisions/0059-borer.md)

**25 December 2026.** Seeds 1 to 24, 25 days, four active policies, 96 campaigns each way, with the daily grant at 10. Borers appear from day 8.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls | Mean funds at the end |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Without Borers (`pre-borer`) | 2,197 | 152 | 152 / 2,349 = 6.5% | 142 | 41 | -140 |
| With Borers (`team`) | 2,172 | 176 | 176 / 2,348 = 7.5% | 166 | 38 | -184 |

**A little harder, and within chance.** The gap is 1.0 point, with a standard error of about 0.7 if every mission is independent.

**The missions with one are dangerous.** There were 385, about 4 in each campaign. The squad lost 51 of them (13.2%) and 95 agents. They all fall on day 8 or later, when patrols are better armed too, so the Borer is not the whole reason.

**Broken walls cost little.** Those 385 missions ended with 3,799 in damage, 9.9 each, against 43,874 / 2,348 = 18.7 for all missions.

**What the script cannot show.** It never lures a Borer into a conduit, never knocks one down on purpose and never gets out of the way of the digging. A player who listens should do better.

## Friendly prices on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../alliances.md#what-you-can-play)

The `research` and `bureau` scripts ran before and after friendly discounts, University help and the ±20 standing limit. Seeds 1–16 ran for 25 days with the current pacing, for the four policies that take cases: 16 × 4 = 64 campaigns each. The ± is one standard error of the paired difference.

| Change per campaign | `research` | `bureau` |
| --- | ---: | ---: |
| Rent and wages | 0 | -5.3 ± 0.3 |
| Funds at the end | +0.7 ± 1.3 | +6.1 ± 1.4 |
| Wins | +0.03 ± 0.03 | +0.02 ± 0.03 |
| Total standing with everyone | -57 ± 5 | -61 ± 5 |

**The discounts are worth little to a script.** It is usually in debt, buys no gear and leases only two rooms. The limit takes away standing that nobody was using.

**What the script cannot show.** It never buys a licence, a gun or a sealed suit, so the offers themselves are untested.

## Senate votes on 2026-12-25

[Method, proposals and scripts](senate.md) · [Calendar proposal](../narrative/campaign-structure.md#calendar-anchors)

The [campaign simulator](campaign-balance.md) ran 16 seeds × 10 policies × 180 days = 28,800 campaign days on the simulation from `92f54e6`. The 160 runs include three deliberate changes of course per seed. The same records support every vote comparison. No playable rule changed.

**A vote on standing and secrecy alone closed ten of the sixteen strongest teams and let every idle office continue.** The aggressive teams published and won 164–180 cases each across 180 days. All sixteen finished at zero secrecy. Including service in the vote protected all sixteen.

Each row covers 16 campaigns. The middle columns use the one-third proposal. Each probation on day 90 ends in recovery or revocation on day 180. A first failure on day 180 starts a new probation. The final column reruns both votes on politics alone.

| Fixed policy | Probation at 90 | Recovered | Revoked | New probation at 180 | Revoked on politics alone |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ignore every call | 15 | 0 | 15 | 1 | 0 |
| Suppress | 10 | 1 | 9 | 6 | 0 |
| Publish | 7 | 1 | 6 | 4 | 15 |
| Brief the Senate | 1 | 0 | 1 | 0 | 1 |
| Maximise cash | 4 | 0 | 4 | 6 | 13 |
| Maximise cash, skip every fourth day | 14 | 0 | 14 | 2 | 16 |
| Aggressive squad, publish | 0 | 0 | 0 | 0 | 10 |

**A second quarter can change the result.** Of the seven publishing teams on probation, one recovered by staying the course. Keeping publication and switching to aggressive play saved all seven, six more than the matched controls. Changing only the recipient to the Senate saved none. All seven still faced hostile standing at the second vote. After waiting through the first quarter, 12 of 15 offices on probation recovered by answering calls and briefing the Senate.

**Two ways the trial can mislead.** In seed 4 the idle office let 134 cases expire by day 90 and had outbreaks in all four districts. Standing was −3, short of the −6 hostility threshold. Counting complete neglect as a failed vote closed all 16 idle offices after two quarters, up from 15. It changed no other revocation count. In the opposite direction, six offices briefing the Senate from the start won fewer than a third of closed cases in both quarters and still kept their charters. Senate support could be too powerful.

**The threshold matters.** With a minimum of one quarter, one third or two fifths of closed cases won, the skip-every-fourth-day script lost 4, 14 or 15 charters respectively. The same thresholds cost ordinary publishing teams 2, 6 or 7 charters. The scripts stalled 408 times across all 160 runs, including repeated first quarters. A stalled attempt costs a day and can push a close result across a threshold.

**Keep the forecast visible.** Of 51 first failures on day 90 across the seven fixed policies, 13 had no warning on day 60. One of 68 adverse votes on day 180 had no warning on day 150. The whole quarter of probation gives the player time to act even if the forecast changes late. Test whether players understand what can save the charter and how much political support should offset poor results before adopting a rule.

## Replacement squads on 2026-12-25

[Method, scripts and caveats](replacements.md) · [Personnel](../relationships.md#playtest-the-replacement-squad)

**A new team can finish late cases. The harder problem is paying for four agents at once after a loss.** These trials used seeds 1–48 with the simulation from `93b2324`. They measure two scripted approaches in a high-pressure city. They do not estimate a human player’s chances of losing a squad.

### Experience on the same case

48 seeds × 2 cases × 2 scripts × 4 lineups = 768 deployments. Each row covers 48 attempts, on days 15–42. Each team starts with four agents. Objective counts completion even if nobody gets home. Dead and missing count people. The median final round includes defeats. The one deadline withdrawal, a quiet veteran investigation, counted as a win under the normal rules.

| Script | Case | Team | Objective | Wins | Median round | Dead | Missing |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Quiet | Rescue | Veteran | 46 | 46 | 11 | 8 | 11 |
| Quiet | Rescue | Mixed | 46 | 46 | 11 | 15 | 11 |
| Quiet | Rescue | New | 47 | 45 | 11 | 16 | 15 |
| Quiet | Investigation | Veteran | 48 | 47 | 19 | 34 | 21 |
| Quiet | Investigation | Mixed | 48 | 44 | 19 | 48 | 22 |
| Quiet | Investigation | New | 45 | 36 | 16 | 53 | 46 |
| Loud | Rescue | Veteran | 47 | 47 | 11.5 | 1 | 4 |
| Loud | Rescue | Mixed | 47 | 47 | 11.5 | 3 | 3 |
| Loud | Rescue | New | 47 | 47 | 12 | 5 | 2 |
| Loud | Investigation | Veteran | 48 | 48 | 14 | 1 | 2 |
| Loud | Investigation | Mixed | 48 | 48 | 14 | 4 | 2 |
| Loud | Investigation | New | 48 | 48 | 15 | 8 | 4 |

On quiet investigations, veterans won 11 cases the new team lost. The reverse never happened. In 45 − 36 = 9 cases, the new team met the objective but lost all four agents to death or disappearance. The loud script closed the win gap. New hires still lost 8 + 4 = 12 people on those investigations compared with 1 + 2 = 3 for veterans. The results give no reason to require a veteran on a case.

**Training doctrine helped survivors grow.** The fourth lineup repeated New without S6. Outcomes, round counts and losses matched in all 48 × 2 × 2 = 192 pairs. Quiet returnees gained 322 + 186 = 508 Toughness points across the runs with S6, against 161 + 93 = 254 without it. Neither quiet group gained Aim. Loud returnees gained 184 + 505 = 689 Aim against 91 + 261 = 352 and 370 + 360 = 730 Toughness against 185 + 180 = 365. These are first-debrief totals. The comparison ends before anyone deploys with those gains.

### Fourteen days after the loss

48 seeds × 6 office budgets or loss conditions × 2 scripts = 576 campaigns. Across 576 × 14 = 8,064 days there were 7,937 deployments, including 56 deadline closures. Every campaign deployed on the first morning and won at least once. Median time to first win was zero elapsed days in every group. In Keep, 38 of 48 quiet teams and 46 of 48 loud teams won on that first morning.

Each row covers 48 campaigns. Four ready counts campaigns that fielded at least four ready agents on a decision morning. Days is the median delay among those that did. End counts four ready after the last settlement, before another hire. Someone can finish recovery overnight. Repeat aid counts campaigns using Senate aid more than once. Debt and median funds are measured at the end.

| Script | Office | Start | Four ready | Days | End | Repeat aid | Debt | Median funds | Missed cases | Deadline closures |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Quiet | Keep | 30 | 1 | 12 | 1 | 46 | 42 | −70 | 304 | 7 |
| Quiet | Dismiss | 30 | 1 | 12 | 1 | 46 | 41 | −65 | 304 | 7 |
| Quiet | No hire | 75 | 7 | 8 | 1 | 36 | 38 | −65 | 302 | 5 |
| Quiet | Defer Workshop | 100 | 18 | 2 | 3 | 27 | 35 | −37.5 | 289 | 4 |
| Quiet | Reserve | 195 | 48 | 0 | 15 | 14 | 13 | 20 | 290 | 0 |
| Quiet | Missing | 30 | 2 | 7.5 | 2 | 44 | 39 | −62.5 | 323 | 5 |
| Loud | Keep | 30 | 3 | 12 | 2 | 39 | 23 | 0 | 291 | 7 |
| Loud | Dismiss | 30 | 4 | 12 | 3 | 39 | 22 | 5 | 291 | 7 |
| Loud | No hire | 75 | 6 | 10.5 | 4 | 22 | 21 | 10 | 293 | 4 |
| Loud | Defer Workshop | 100 | 20 | 2 | 17 | 15 | 19 | 12.5 | 296 | 4 |
| Loud | Reserve | 195 | 48 | 0 | 42 | 0 | 4 | 85 | 282 | 2 |
| Loud | Missing | 30 | 13 | 12 | 15 | 29 | 21 | 2.5 | 288 | 4 |

**The first morning matters.** Keep starts with 200 + 3 × 5 − 50 for Quarters − 70 for the Workshop − 20 for S6 − 45 for the engineer = 30. Senate aid supplies one agent. Dismissing the engineer then saves just 240 ÷ 48 = 5 in wages per campaign over the fortnight. Skipping the initial signing fee leaves 75, enough for one paid hire. Deferring the Workshop leaves 100, enough for two paid hires. Under each script, 18 seeds reached four only with the deferral and one reached four only with Keep. Reserve can pay 4 × 40 = 160 immediately, but only 15 quiet teams and 42 loud teams still had four ready at the end.

**Exposés were expensive under this filing policy.** Across the 48 quiet Keep runs, net case settlements brought in 5,010 and grants another 48 × 14 × 5 = 3,360. Exposés cost 12,780. The closing total reconciles to 48 × 30 + 5,010 + 3,360 − 12,780 − 18 × 40 for paid hires − 240 in wages = −3,930. The 304 missed cases separately cost 304 × 3 = 912 standing across hosts. The 256 aid hires cost 256 × 3 = 768 Senate standing. An outstanding aid obligation also takes the next victory fee. The script publishes whenever it faces a bill, so these costs depend on its filing choices.

**Next comparison.** Replay Keep with the same seeds and alternative filing choices before changing recruit prices or aid. Measure how often a second paid recruit becomes affordable, repeat aid, four ready by day 14, secrecy and standing. Deferring the Workshop has an opportunity cost that this study cannot value because it commissions no further work. A human trial should check whether players can predict the staffing cost of the construction decision.

## Oil, gas leaks and sprinklers on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rule](../../decisions/0010-surfaces.md#built-oil-foam-and-gas-leaks-2026-12-25)

Seeds 1–20 ran for 25 days each with the current pacing, 20 × 4 = 80 campaigns that took cases in each group. The question was whether the new hazards kill more bystanders.

| | Wins | Defeats | Defeat rate | Agents dead | Civilians dead | Civilians hurt | Civilians out safely | Property damage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dry maps (`pre-spills`) | 1,702 | 250 | 250 / 1,952 = 12.8% | 153 | 60 | 36 | 6,743 | 32,780 |
| Oil, leaks and sprinklers (`team`) | 1,702 | 250 | 250 / 1,952 = 12.8% | 153 | 60 | 37 | 6,743 | 34,025 |

**No change.** Civilian deaths are 60 / 1,952 = 0.031 a mission either way, with one standard error of about 0.004, and so are the defeats. An earlier run, before raids, new knacks and oil smoke that blocks sight, gave 62 deaths against 60 and defeats of 15.6% against 16.2%.

The script never shoots a barrel, breaks a gas line or pulls a sprinkler on purpose, so this only measures stray shots. It cannot say how dangerous the hazards are to a player who uses them.

## Medical packs on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../equipment.md#what-you-can-play)

Two agents wore the medical packs the Bureau starts with. Seeds 1–100 ran for 25 days with the current pacing, for the four policies that take cases: 100 × 4 = 400 campaigns each. The changes are per campaign against `team` on the same seeds, and the ± is one standard error of the paired differences.

| 400 campaigns | `team` | `packs` | Change |
| --- | ---: | ---: | ---: |
| Wins | 21.09 | 21.06 | -0.04 ± 0.09 |
| Defeats | 3.22 | 3.27 | +0.05 ± 0.08 |
| Deaths | 2.20 | 2.17 | -0.03 ± 0.03 |
| Wounded returns | 0.41 | 0.38 | -0.04 ± 0.02 |
| Funds at the end | -296.82 | -296.69 | +0.12 ± 3.69 |

**Two packs do not make the campaign easier for this script.** None of the changes is larger than twice its error.

**What the script cannot show.** It treats whoever is already next to a medic, and never walks to a patient or pulls back to be treated. A person will get more from a pack than this, so watch for it in play. Jammers were not tried: the script does not manage the press.

## Raids on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../campaign.md#raids)

Each campaign ran for 25 days with the current pacing, for the four policies that take cases. `raid-weekly` raids for gear on days 7, 14 and 21. `raid-gear` and `raid-papers` raid whenever they can and answer a case only when they cannot. Seeds 1–24 give 24 × 4 = 96 campaigns, and seeds 1–12 give 48. The changes are against `team` on the same seeds, and the ± is one standard error of the paired difference.

| | Campaigns | Raids won | Change in funds | Change in total standing | Change in defeats | Cases ignored | Hostile factions at the end |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| No raids (`team`) | 96 | none | none | none | none | 10.8 | 2.1 |
| One a week (`raid-weekly`) | 96 | 2.1 of 2.9 | -100 ± 23 | -58 ± 9 | +0.6 ± 0.4 | 13.7 | 2.6 |
| Gear every day (`raid-gear`) | 48 | 16.9 of 23.3 | -455 ± 48 | -411 ± 15 | +2.0 ± 0.7 | 35.4 | 9.2 |
| Papers every day (`raid-papers`) | 48 | 14.6 of 23.7 | -427 ± 54 | -426 ± 15 | +4.7 ± 0.8 | 35.2 | 8.7 |

**Raids are not a free shop.** Two successful weekly raids bring home about 2 × 30 = 60 funds' worth of gear, and cost 100 funds and 58 standing over the campaign. Raiding every day turns nearly every faction hostile.

**What the script cannot show.** It never wears or uses what it takes, so the gear's value in a fight is missing. It never spends the statements it finds either, although each could be sold or shown. A person who raids once for something they need may well come out ahead.

## Early Ward on 2026-12-25

Each [connected city trial](first-act.md#connected-city-trial) used seeds 1–8 with Pax, Senate and Allies on `cb42a105`. Each group has 8 × 3 = 24 campaigns and 24 × 61 = 1,464 daily records including the opening. All three runs counted the separate Ferrymen crate payment when checking the books. Without it the comparison stopped at seed 1, Allies, day 5. The payment in the game was already correct.

| Script | Door checked | Ward wins | Forced closures in ward | Patients rescued | Screened by day 30 / 60 | Stable by day 30 / 60 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original route | 0 | 0 | 24 | 0 | 0 / 0 | unavailable |
| Door and evacuation | 24 | 24 | 0 | 72 | 9 / 12 | unavailable |
| Same route with therapy | 24 | 24 | 0 | 72 | 9 / 12 | 9 / 12 |

The old team visited the transfer desk in all 24 cases and waited for a door log it could never read there. With the corrected route all 24 teams kept Bureau custody and rescued all three patients. Separate scenarios exercise Amarant custody and partial rescues. This scripted team knows the map, so these results cannot establish player difficulty.

In the therapy run all 12 campaigns with a baseline completed screening and stabilised one patient each by day 60. The other 12 never had more than one room open on any recorded day. The script restores Quarters first and needs the Laboratory for assessment. Check access to the Laboratory before adjusting therapy costs. By day 60, 19 of 24 campaigns were in debt in both corrected runs.

## Connected city on 2026-12-25

**Merge retest with faction benefits.** The [same 24 campaigns](first-act.md#connected-city-trial) on top of `b0572c67` use the new friendly prices for eligible projects, studies and leases. Vary only the daily grant.

| Grant | Day 30 in debt | Median funds | Day 60 in debt | Median funds | Empty roster on day 60 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 5 | 21 | −200.5 | 22 | −710 | 13 |
| 10 | 19 | −150.5 | 19 | −430 | 12 |

At day 60, 20 of 24 matched campaigns held more cash with the higher grant. The median improved by 710 − 430 = 280. Both groups reached zero secrecy in all 24 campaigns. The higher grant still helps with cash, but empty rosters remain common. Across 1,440 end-of-day observations, the roster was empty 541 times with 10 and 532 times with 5.

**Original comparison before faction benefits.** These runs used `92f54e66` plus the campaign changes.

[Method and reproduction](first-act.md#connected-city-trial). Each line uses the same eight seeds and three filing policies, giving 8 × 3 = 24 campaigns. Read two checkpoints in each run. Change one number at a time. Debt means a negative balance at that checkpoint.

| Change from baseline | Day 30 in debt | Median funds | Day 60 in debt | Median funds | Ever hired staff by day 60 | All boards by day 60 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Baseline, grant 5 | 22 | −203 | 19 | −685.5 | 9 | 0 |
| Scientist signs for 30 instead of 60 | 21 | −172 | 22 | −653.5 | 20 | 1 |
| Start with 300 instead of 200 | 22 | −213 | 22 | −761.5 | 24 | 2 |
| Base victory fee 30 instead of 20 | 20 | −176.5 | 19 | −700 | 11 | 1 |
| Daily grant 8 | 19 | −169 | 16 | −486 | 10 | 0 |
| **Daily grant 10, adopted** | **16** | **−164.5** | **16** | **−415** | **10** | **1** |

The higher grant reduced early debt by 22 − 16 = 6 campaigns. Reducing the hire fee brought staff within reach but left more runs in debt by day 60. The higher victory fee raised the median number of completed projects from 1.5 to 3 by day 60 without reducing the number in debt. With a grant of 10, waiting alone pays for all four rooms in (320 − 200) / 10 + 1 = 13 days with Workshop first. The old route took 25 days. Cases still expire during the wait.

| Filing with grant 10 | Day 30 in debt | Median funds | Day 60 in debt | Median funds | Median hostile factions at day 60 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Pax | 7/8 | −337 | 8/8 | −916.5 | 5.5 |
| Senate | 5/8 | −164.5 | 8/8 | −415 | 5.5 |
| Allies | 4/8 | 1.5 | 0/8 | 32.5 | 7.5 |

Allies picks among five routes and uses money to break ties. It often stayed solvent despite ending up with more enemies. By day 60 all 24 campaigns had zero secrecy under both grants.

**Cash and survival diverged.** The grant of 10 improved balances for 21 of 24 matched campaigns at each checkpoint. Six moved out of debt at day 30 and three at day 60. None moved into debt relative to the baseline at either checkpoint. At day 60, however, 11 campaigns had an empty field roster, up from 8. Across 24 × 60 = 1,440 end-of-day observations the roster was empty 550 times, up from 542. The next morning can bring a recruit or Senate assistance. These counts measure losses before hiring. They cannot establish a permanent stall. Keep the increase for affordability and test recovery and secrecy separately.

The 24 runs earned 72 / 2 = 36 board awards. They included 86 Bureau raids, 6 evictions and 2 statements used. Thirteen campaigns brought back captives. None ordered questioning, defended HQ, completed screening or received a volunteer offer. Those paths need targeted scenarios. This small trial cannot establish the best filing policy for a human player.

**Human pacing check.** In a three-choice chat walkthrough using the original grant and seed 1, the player hired a fourth agent, named the witness to bring Pax to friendly, then sent three agents to follow the lift signal. They wanted hiring left at HQ. Keep direct dispatch available and put hiring in the Personnel section of the directory. This checks the sequence of decisions. Timing, screen readability and finding the missing worker still need hands-on play.

## Raids on the office on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../headquarters-raid.md)

Seeds 1–40 ran for 40 days each with the current pacing. Both groups restore the whole office first and are given a gunman to hold whenever Containment has room. `raids` lets the raiders come. Only Transparent ever earned enough to open Containment, so only its campaigns are compared. This ran before raiders broke the cells, so no Containment repairs are in it.

| Transparent, 40 campaigns | `captives` | `raids` | Change a campaign |
| --- | ---: | ---: | ---: |
| Wins | 1,230 | 1,183 | -1.2 ± 0.4 |
| Defeats | 308 | 332 | +0.6 ± 0.3 |
| Agents killed | 239 | 252 | +0.3 ± 0.2 |
| Cases ignored | 768 | 799 | +0.8 ± 0.2 |
| Total final funds | 1,169 | 836 | -8 ± 4 |

The ± is one standard error of the paired difference.

**Raids set a campaign back, but do not sink it.** Raiders came 22 times in 15 of the 40 campaigns, and the squad held 11 of the 22. Those 15 campaigns won 3.1 ± 0.8 fewer missions each and ended 22 ± 10 funds lower. The other 25 were identical.

**The script could not test the worst of it.** It can seldom pay for staff, so nobody was killed at a desk. Staff losses come from the [standalone trial](../headquarters-raid.md#how-hard-it-is) and scenario tests. The captives were handed to it, so this says nothing about how often a player will be raided.

## Collapse and easy breaking on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rule](../../decisions/0055-collapse-and-easy-breaking.md)

Seeds 1–20 ran for 25 days each with the current pacing, 20 × 4 = 80 campaigns that took cases in each group.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls | Property damage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Sturdy furniture and floors (`pre-collapse`) | 1,654 | 284 | 284 / 1,938 = 14.7% | 183 | 37 | 7,910 |
| Easy breaking and collapse (`team`) | 1,680 | 261 | 261 / 1,941 = 13.4% | 180 | 37 | 27,285 |

**No clear change in difficulty.** The gap is 1.2 points, and one standard error is about 1.1. The script never sets charges, shoots at parts on purpose or drops a floor under anyone, so it mostly measures glass and furniture that give way to stray shots. It cannot say how strong a planned collapse is.

**Missions cost about three times as much in broken property**: 27,285 / 1,941 = 14.1 a mission, against 7,910 / 1,938 = 4.1. Final standing did not clearly move.

## Starting in pairs on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rule](../soldiers.md#deployment-size)

Seeds 1–20 ran for 25 days each with the current pacing, 20 × 4 = 80 campaigns that took cases in each group.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Packed block (`pre-spread`) | 1,666 | 256 | 256 / 1,922 = 13.3% | 167 | 57 |
| Spaced pairs, fastest in front (`team`) | 1,654 | 284 | 284 / 1,938 = 14.7% | 183 | 37 |

**No clear change in difficulty.** The gap is 1.3 points, and one standard error is about 1.1, so it could be chance or a small real cost of starting further forward. The script does not use cover or formation, so it cannot say how the new start feels.

## Staff and outposts on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../campaign.md#staff-and-outposts)

Each campaign ran for 25 days with the current pacing. `bureau` is compared with `research` on the same seeds. The ± is one standard error of the paired difference.

| Policy | Seeds | Upkeep a campaign | Change in funds | Change in defeats a campaign | Evictions a campaign |
| --- | --- | ---: | ---: | ---: | ---: |
| Aggressive | 1–40 | 113 | -7 ± 43 | -0.1 ± 0.1 | 0.1 |
| Discreet | 1–40 | 110 | -98 ± 65 | +0.2 ± 0.8 | 0.6 |
| Transparent | 1–40 | 113 | -2 ± 9 | -0.7 ± 0.7 | 0.5 |
| Political | 1–40 | 110 | -119 ± 40 | +1.0 ± 0.9 | 0.6 |

**Outposts cost money and nothing measurable besides.** No policy won or lost clearly more missions. The Workshop runs a second project beside the office, but the script finished 0.3 to 0.9 fewer projects a campaign than without it, because the deposits and rent came out of the same small budget. On seeds 1–20 alone Political lost 3.7 more missions a campaign, which looked like a real cost. On seeds 21–40 it lost 1.75 fewer, so it was chance.

**The script could not test staff.** With hiring and leasing separated, all the upkeep above was deposits and rent. A script told only to hire managed it in 7 of 120 campaigns: 3 of 40 Political, none of 40 Discreet, 3 of 20 Transparent and 1 of 20 Aggressive. It spends its first money on rooms and is then in debt on most days, so it never has a fee and a recruit's price together. Staff rules are covered by scenario tests, not by a trial.

**What to watch when a person plays.** If players are as short of money as the script, nobody will reach the Staff page. Then the fees, or the income, are wrong.

## Licensing inventions on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../research.md#sharing-a-finding)

Seeds 1–24 ran with the current pacing, 96 campaigns that took cases in each group. `licensing` signs a weekly licence for whatever the Bureau invented and sells the rest. The 60-day runs give the fees time to add up.

| | Days | Defeat rate | Projects | Earned | A campaign | Sold on |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `sharing` | 25 | 326 / 2,316 = 14.1% | 178 | 2,000 | 21 | 41 |
| `licensing` | 25 | 331 / 2,326 = 14.2% | 171 | 1,206 | 13 | 40 |
| `sharing` | 60 | 1,649 / 5,449 = 30.3% | 227 | 3,070 | 32 | 51 |
| `licensing` | 60 | 1,595 / 5,453 = 29.2% | 247 | 3,901 | 41 | 54 |

**A licence is worth less early and more late, and neither changes how a campaign goes.** Two or three projects a campaign are too few to test a Bureau that licenses everything. On paper the six inventions that existed then pay 3 × 3 + 3 × 10 = 39 funds a week, about two wins, if no holder ever sells one on. Watch that in play.

## Selling every finding on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../research.md#sharing-a-finding)

Seeds 1–24 ran for 25 days each with the current pacing, 24 × 4 = 96 campaigns that took cases in each group. `sharing` researches exactly as `research` does, and sells each finding for funds on the day it is filed. It never asks for standing or gear.

| | Wins | Defeats | Defeat rate | Projects | Earned | Sold on | In debt at the end |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `research` | 1,989 | 337 | 337 / 2,326 = 14.5% | 164 | 0 | 0 | 73 |
| `sharing` | 1,990 | 326 | 326 / 2,316 = 14.1% | 178 | 2,000 | 41 | 69 |

**Selling findings helps a little and does not pay for research.** It earned 2,000 / 96 = 21 funds for each campaign, about the fee for one win. The defeats are within chance of each other, so the kit that patrols gained does not show up here. The script finishes fewer than 2 projects a campaign and almost never a creature study or new technology, so this says little about the risks of selling those.

## Four founders on 2026-12-24

[The decision](../../decisions/0054-changed-worker.md#proposed-start-with-four) · [The first mission](../opening-chapter.md)

A temporary copy of the simulation played the first mission 200 times for each row and filed it. The map is fixed, so the runs differ in the dice and in how often an agent did something random, either a step in any direction or ending the turn early. The rest followed the walkthrough route. Hiring then continued on day one until the money or the places ran out.

| Random orders | Squad | Somebody lost | Fewest ready before hiring | Ready after hiring |
| ---: | --- | ---: | ---: | --- |
| 0% | Four | 0 / 200 = 0% | 4 | 6 in every run |
| 5% | Four | 44 / 200 = 22% | 3 | 6 in every run |
| 10% | Four | 83 / 200 = 42% | 2 (2 runs) | 6 in 199, 5 in 1 |
| 20% | Four | 138 / 200 = 69% | 2 (20 runs) | 6 in 198, 5 in 2 |
| 0% | Six, losing Tomas | 0 / 200 = 0% | 5 | 6 in every run |
| 5% | Six, losing Tomas | 63 / 200 = 32% | 3 (2 runs) | 6 in every run |
| 10% | Six, losing Tomas | 99 / 200 = 50% | 3 (10 runs) | 6 in every run |
| 20% | Six, losing Tomas | 139 / 200 = 70% | 2 (3 runs) | 6 in 197, 5 in 3 |

**Four agents do not leave the player stuck on day one.** All 1,600 missions were won. A squad of four loses somebody no more often than a squad of six, and the first hires fill the gap. With 20% random orders, 20 of 200 runs (10%) had two agents ready before hiring.

**The script left people behind, so nobody came home wounded.** At 20% the squads of four lost 65 dead and 93 missing. The script never carries anyone out. A player who does gets the agent back on day three, and that agent keeps their place on the roster. With two wounded, 4 − 2 = 2 founders are ready and two hires make 4.

**This cannot say how a person plays.** Random steps near the pool are a stand-in for mistakes. A new player who has not seen a Silt before may lose more people, or fewer.

## Losing and capturing gear on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../equipment.md#what-you-can-play)

Seeds 1–20 ran for 25 days each with the current pacing, 20 × 4 = 80 campaigns that took cases in each group. The builds differ only in dropped gear. The script never picks anything up, so this measures only what the end of each mission takes or brings.

| | Wins | Defeats | Defeat rate | Agents dead |
| --- | ---: | ---: | ---: | ---: |
| `research`, gear always returns | 1,685 | 250 | 250 / 1,935 = 12.9% | 169 |
| `research`, gear can be lost or captured | 1,679 | 257 | 257 / 1,936 = 13.3% | 174 |

**`team` is identical in both builds,** because ordinary issue never runs out. For `research` the gap is 7 defeats in about 1,900 missions, well within chance. The trial cannot say whether losing a rifle hurts, or whether going back for one is worth the risk. That needs a person.

## Old Garrison on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../armed-groups.md#old-garrison)

Seeds 1 to 24, 25 days, four active policies, 96 campaigns each way, with the daily grant at 10. `ordinary` is the yardstick that earlier tables call `old-garrison`.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Every patrol ordinary (`ordinary`) | 2,025 | 312 | 312 / 2,337 = 13.4% | 238 | 44 |
| Every patrol from the Old Garrison (`old-garrison`) | 1,959 | 356 | 356 / 2,315 = 15.4% | 226 | 56 |
| The mix, without the charge (`pre-breach`) | 2,197 | 153 | 153 / 2,350 = 6.5% | 138 | 39 |
| The mix a real campaign meets (`team`) | 2,197 | 152 | 152 / 2,349 = 6.5% | 139 | 41 |

**A little harder than an ordinary patrol.** The gap is 2.0 points, with a standard error of about 1.0 if every mission is independent. The mix does not change, because the group only appears from day 14 and shares the work with four others.

**How often it comes up.** In 398 missions with a charge (seeds 1, 4, 7 and 10), it was set in 177 (44%) and went off in 114 before the mission ended. An agent was beside it in 66 of those. The script never moves out of the way, so those 66 are a worst case.

An earlier version, where the one with the charge knew only what was called out within 6 tiles and walked at most 12 AP, and could stray back into the blast, lost 313 of 2,320 (13.5%).

## Ferrymen on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../armed-groups.md#ferrymen)

Seeds 1 to 24, 25 days, four active policies, 96 campaigns each way, on a later build than the tables below, with the daily grant at 10. `old-garrison` now stands for the ordinary patrol, because it is the only group without its own behaviour. `pre-goods` is the same mix as `team` with the Ferrymen fighting like anyone else.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Every patrol ordinary (`old-garrison`) | 2,025 | 312 | 312 / 2,337 = 13.4% | 238 | 44 |
| Every patrol from the Ferrymen (`ferrymen`) | 2,356 | 21 | 21 / 2,377 = 0.9% | 55 | 22 |
| The mix, without crates (`pre-goods`) | 2,082 | 262 | 262 / 2,344 = 11.2% | 198 | 42 |
| The mix a real campaign meets (`team`) | 2,197 | 153 | 153 / 2,350 = 6.5% | 138 | 39 |

**By far the easiest group,** and the whole campaign is easier for it: the mix falls by 4.7 points. The scripted squad mostly keeps its distance, so the Ferrymen mostly leave it alone.

**The crate stayed with the Bureau in 588 of 2,377 decided missions (24.7%).** The script never goes for it. It gets it by winning the field first. Nobody has measured a squad that races for the crate, which should be harder.

## Evenhand loans on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../armed-groups.md#a-respectable-front-evenhand-household-credit)

Seeds 1 to 24, 25 days, four active policies, 96 campaigns each way. `loans` takes every loan offered. Everything else is the same as `team`.

| | Defeat rate | Loans | Missed days | Days in debt per campaign | Mean final funds |
| --- | ---: | ---: | ---: | ---: | ---: |
| `team` | 283 / 2,344 = 12.1% | 0 | 0 | 17.1 | −258 |
| `loans` | 231 / 2,344 = 9.9% | 106 | 271 | 15.6 | −232 |

**A loan helps, probably by paying for another agent.** The gap is about 2.4 standard errors if every mission is independent, which they are not, so treat it as likely and not proven.

**The script is a poor borrower.** It never holds money back for the day, so each loan is missed 2.6 times on average. The figures say little about someone who plans to repay.

**The link proves itself early when nobody stops the collectors.** In `team`, 54 of 96 campaigns had two pieces of evidence, by day 10 at the median. The script never questions a Tallyman and never rescues the person they take, so a player will find different evidence at a different pace. None of the three choices has been measured.

## Sumpers on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../armed-groups.md#sumpers)

The same seeds, days and policies as the Tallymen below, on the same build plus the Sumpers' own behaviour.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Every patrol ordinary (`ferrymen`) | 1,934 | 397 | 397 / 2,331 = 17.0% | 227 | 43 |
| Every patrol from the Sumpers (`sumpers`) | 1,947 | 354 | 354 / 2,301 = 15.4% | 212 | 67 |
| The mix a real campaign meets (`team`) | 2,061 | 283 | 283 / 2,344 = 12.1% | 202 | 39 |

**About as hard as an ordinary patrol.** The gap of 1.6 points is about one and a half standard errors, so it could be chance. The mix has not moved from the 12.1% measured with the Tallymen.

**They burst a main in 1,374 of 2,301 decided missions (59.7%).** The script never tries to stop them. This count came from a temporary line in the script.

**More missions ran past the 30 round limit,** 67 against 43, mostly infiltrations (31 against 13). Left to run on, 45 of the 67 were won, so the script gets slower and is not shut in. Nobody has worked out why.

## Tallymen on 2026-12-25

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../armed-groups.md#tallymen)

Seeds 1–24 for 25 days each, 24 × 4 = 96 campaigns that took cases in each group, on the same build as the Quiet Hours table below plus the Tallymen's own behaviour.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Every patrol ordinary (`ferrymen`) | 1,934 | 397 | 397 / 2,331 = 17.0% | 227 | 43 |
| Every patrol from the Tallymen (`tallymen`) | 2,097 | 237 | 237 / 2,334 = 10.2% | 183 | 49 |
| The mix a real campaign meets (`team`) | 2,059 | 283 | 283 / 2,342 = 12.1% | 191 | 38 |

**The squad wins more often,** by 6.8 points, because the collector is busy with somebody else. The mix falls from 15.5% to 12.1%. With two of the five groups now easier than an ordinary patrol, the campaign as a whole is easier than it was, and the groups still to come should be measured against that.

**What they cost is people.** These counts came from a temporary line in the script, so the ordinary commands do not print them.

| Decided missions against the Tallymen | Missions | Share |
| --- | ---: | ---: |
| Somebody was taken hold of | 1,211 | 1,211 / 2,334 = 51.9% |
| Somebody left the map with them, or was still held at the end | 1,025 | 1,025 / 2,334 = 43.9% |

The script ignores the collector, so this is close to the most a player would lose. In a first version the collector had to see a person before going for them, and somebody was taken hold of in only 115 of 2,340 missions (4.9%).

## Quiet Hours on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../armed-groups.md#quiet-hours)

Seeds 1–24 ran for 25 days each with the current pacing, 24 × 4 = 96 campaigns that took cases in each group. They include spaced starting pairs, falling floors, exit queues and office raids, and ran on 2026-12-25.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Every patrol ordinary (`ferrymen`) | 1,934 | 397 | 397 / 2,331 = 17.0% | 227 | 43 |
| Every patrol from Quiet Hours (`quiet-hours`) | 2,173 | 184 | 184 / 2,357 = 7.8% | 167 | 32 |
| The mix a real campaign meets (`team`) | 1,966 | 362 | 362 / 2,328 = 15.5% | 210 | 40 |

**Quiet Hours are clearly easier than an ordinary patrol,** by 9.2 points. The gap was 0.8 points when they were first built, and 4.1 once the squad started in spaced pairs. Nobody has worked out which later change widened it again. The mix is 1.5 points below a campaign of ordinary patrols, which could still be chance (one standard error is about 1).

**Where they stand decides everything.** On 2026-12-24, before those changes, the same seeds compared how many of the three guard the objective. The versions that were dropped came from temporary switches in the code and cannot be run again.

| Guards at the objective | Defeats | Defeat rate |
| --- | ---: | ---: |
| None | 33 | 33 / 2,337 = 1.4% |
| One (kept) | 294 | 294 / 2,304 = 12.8% |
| Two | 560 | 560 / 2,260 = 24.8% |
| All three | 670 | 670 / 2,245 = 29.8% |
| Ordinary patrol, for comparison | 315 | 315 / 2,309 = 13.6% |

The script rarely fights when it can slip past, so guards who stay at the door hardly matter to it. A person who fights them at a distance should also find them easier than people who come looking.

## Better equipped patrols on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The rules](../enemies.md#what-you-meet-now)

Seeds 1–24 ran for 25 days each with the current pacing, 24 × 4 = 96 campaigns that took cases in each group. `pre-issue` keeps one street pistol on every patrol. It reproduces the `team` row of the research run below exactly.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| One street pistol (`pre-issue`) | 2,172 | 142 | 142 / 2,314 = 6.1% | 138 | 74 |
| Better patrols (`team`) | 1,994 | 315 | 315 / 2,309 = 13.6% | 203 | 68 |
| Better patrols, with research (`research`) | 1,995 | 330 | 330 / 2,325 = 14.2% | 203 | 60 |

**Overall it is about as hard as it was before the starting vests** (13.9%). A second trial on seeds 1–8 splits the defeats by day:

| Days | One street pistol | Better patrols | Tried and dropped: two gunmen from day 14 |
| --- | ---: | ---: | ---: |
| 1 to 5 | 1 / 160 = 1% | 1 / 160 = 1% | 1 / 160 = 1% |
| 6 to 13 | 17 / 252 = 7% | 19 / 251 = 8% | 22 / 251 = 9% |
| From 14 | 23 / 370 = 6% | 76 / 372 = 20% | 123 / 365 = 34% |

The two-gunmen trial and the runs with one part removed used an earlier rule, where a drilled gunman with a single shot fired it instead of going on Guard.

**Almost all of it comes late.** The first step on day 6 is within chance. In runs with one part removed, the number of guns and the marksman rifle mattered most, then the turned patrol members. Taking the armour away changed nothing measurable.

**Research did not help the script.** The difference of 0.6 points is well inside chance (one standard error is about 1). The script finishes about two projects a campaign and fights the same way whatever the enemy carries.

**A person should lose fewer.** The script never uses cover, never goes round a Guard field and does not break a rifleman's line of sight. The Aggressive policy, which fights its way through instead of slipping past, lost 4 of 592. If late missions feel unfair, raise `FULL_DAY` or give Skyward and the Reserve pistols.

## Case boards on 2026-12-24

[The rules](../research.md#case-boards)

Seeds 1–4 ran for 60 days each with the `research` variant and a temporary script that checked one link every day it could. The passive policy never leaves the office and is left out, which leaves 4 × 4 = 16 campaigns in each group. One group always picked a right link. The other picked blindly among every pair still open.

| | Act 1 board finished | Act 2 | Act 3 | False leads a campaign |
| --- | ---: | ---: | ---: | ---: |
| Right every time | 16 of 16, typically day 21.5 (10–30) | 15 of 16, day 39 (21–60) | 13 of 16, day 54 (31–60) | 0 |
| Blind guesses | 16 of 16, typically day 20 (12–30) | 15 of 16, day 40 (24–52) | 9 of 16, day 52 (39–60) | about 20 |

The typical days are medians of the boards that were finished. These runs came before patrols carried their employer's kit. Better equipped patrols win more often, and a lost case brings no evidence, so boards should now take a little longer. That has not been measured.

**Evidence sets the pace, not reasoning.** The first two boards take as long either way, because staff can check a wrong link on a day when they would otherwise have nothing to check. Guessing costs about 20 × 5 = 100 spread across the city over 60 days. Whether that is enough to make a person stop and think needs a human playtest. `FALSE_LEAD_SPREAD` is the number to raise if it is not.

## Research and its armour on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The projects](../research.md#what-you-can-research)

Seeds 1–24 ran for 25 days each with the current pacing, 24 × 4 = 96 campaigns that took cases in each group. `team` never researches. `research` starts what it can afford each morning, armour first, and issues the best armour that slows nobody.

| | Wins | Defeats | Defeat rate | Agents dead | Rooms restored | Projects finished | Mean final funds |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| No research (`team`) | 2,172 | 142 | 142 / 2,314 = 6.1% | 138 | 252 | 0 | -154 |
| Research (`research`) | 2,183 | 132 | 132 / 2,315 = 5.7% | 130 | 200 | 192 | -152 |

**The new armour does not make missions noticeably easier.** The difference of 0.4 points is well inside chance (one standard error is about 0.7). On seeds 1–8 both groups lose 5.2%.

**Money is what holds research back.** Each campaign finished 192 / 96 = 2 projects, and restored 52 fewer rooms in total. The scripted Bureau ends in debt either way, so it seldom reaches the technology that needs a creature and the Laboratory. A player with better finances will get further, and this run says little about how strong that armour is in quantity.

## Starting vests on 2026-12-24

[Matched commands](campaign-balance.md#matched-comparisons) · [The items](../equipment.md#what-you-can-play)

Seeds 1–8 ran for 25 days each with the current pacing, 8 × 4 = 32 campaigns that took cases in each group. `pre-loadouts` keeps the old issue and `team` gives every agent the starting carbine, knife and vest. The script never changes a loadout.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Old issue (`pre-loadouts`) | 665 | 107 | 107 / 772 = 13.9% | 67 | 19 |
| With a vest (`team`) | 741 | 41 | 41 / 782 = 5.2% | 47 | 15 |

**Free vests more than undo what the patrol's pistol added.** That pistol raised defeats from 6.0% to 11.4%. The old issue reproduces the fleeing crowd run below exactly, so the change comes from the new gear alone. If missions feel too easy, arm more of the patrol or lower `VEST_POINTS`.

## A fleeing crowd on 2026-12-23

[Matched commands](campaign-balance.md#matched-comparisons) · [The rule](../../decisions/0028-rules-consistency-fixes.md#7-a-crowd-running-away-is-news)

Seeds 1–8 ran for 25 days each with the current pacing, 8 × 4 = 32 campaigns that took cases in each group. `pre-unrest` never counts who fled and keeps people standing in a hazard. It reproduces the pistol run below exactly.

| | Wins | Defeats | Defeat rate | Agents dead | Final heat, all districts | Exposés | Inquiries |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Not counted (`pre-unrest`) | 685 | 88 | 88 / 773 = 11.4% | 62 | 6,064 | 173 | 180 |
| Counted (`team`) | 665 | 107 | 107 / 772 = 13.9% | 67 | 6,759 | 170 | 169 |

**Districts end about 11% hotter** (6,759 / 6,064 = 1.115), without more exposés or inquiries. The rule does not touch combat. The extra defeats come through hotter districts and different later cases, and 2.5 points is about 1.5 standard errors on samples this size, so it may be chance. The script never evacuates anyone to avoid the charge, which a person can. `FLED_PER_SCRUTINY` is the number to raise if missions feel too loud.

## One pistol on the patrol on 2026-12-23

[Matched commands](campaign-balance.md#matched-comparisons) · [The rule](../../decisions/0023-ranged-combat-cover-and-watch.md)

Seeds 1–8 ran for 25 days each with the current pacing. `pre-guns` keeps the unarmed patrols and `team` adds one pistol. Each group has 8 × 4 = 32 campaigns that took cases. The passive policy takes none and is left out.

| | Wins | Defeats | Defeat rate | Agents dead | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Unarmed (`pre-guns`) | 727 | 46 | 46 / 773 = 6.0% | 41 | 22 |
| One pistol (`team`) | 685 | 88 | 88 / 773 = 11.4% | 62 | 21 |

**One pistol roughly doubles the scripted squad's defeats.** The Aggressive policy barely noticed (1 defeat against 0). The three that avoid shooting took the rest. The script never uses cover and does not react to being shot at, so a person should do better. That is why only one patrol member is armed. Playtest it before raising `ARMED_PATROL`.

## Connected campaign on 2026-12-23

[Method and commands](first-act.md) · [Research](../research.md) · [Opening](../opening-chapter.md)

Based on `7a0a771` with the first-act driver. Seeds 1–20 × seven policies gave 140 campaigns. Each ran the opening plus 15 days, producing 140 × 16 = 2,240 rows. The repeat matched all 29 original columns. It added seven diagnostic columns. There were 2,187 wins, 51 losses and two waits. No run required a forced withdrawal.

Funds, secrecy and counts of friendly and hostile factions are medians. Debt and completion counts are out of 20. A packing bay warning requires a completed Vatborn study before dispatch. Every campaign reached the breach once.

| Filing | Body | Funds | Debt | Secrecy | Friendly | Hostile | HQ complete | U3 | Warned | Assessment | U8 | Withdrawals |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Suppress | Retain | -307 | 20 | 100 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Pax | Retain | -128.5 | 20 | 70 | 6.5 | 0 | 0 | 7 | 6 | 5 | 0 | 0 |
| Panorama | Retain | -83.5 | 16 | 70 | 6 | 0 | 0 | 10 | 7 | 6 | 0 | 0 |
| Senate | Retain | 15 | 5 | 68.5 | 6 | 1 | 1 | 20 | 18 | 19 | 3 | 0 |
| Publish | Retain | -25 | 12 | 1 | 5 | 1 | 5 | 17 | 16 | 15 | 3 | 0 |
| Allies | Retain | -10 | 12 | 25 | 6 | 0 | 5 | 19 | 17 | 16 | 4 | 0 |
| Allies | Return | 3.5 | 8 | 26.5 | 6 | 0 | 7 | 0 | 0 | 17 | 2 | 0 |

**The Senate financed early research most consistently.** It ended with more cash than Pax on all 20 paired seeds and Panorama on 19 with one tie. It also ended with a median of one hostile faction. Only one Senate run finished all rooms compared with five publishing runs. No route led on every measure. Suppression preserved secrecy but left all 20 in debt without a completed study. These results depend on buying Quarters and the Laboratory early.

**Keeping evidence carried an opportunity cost.** Returning the body left Allies with more cash in 15 of 20 pairs. Keeping it delivered 17 early warnings. U3 conveys information that this script cannot value as a player would. No change to prices follows from this run.

**Personal cases need a separate test.** All 140 campaigns rescued Okoro and Das and reached The Returnees. The 164 personal dispatches included 140 inspector cases, leaving 24 other opportunities. The histories contained 69 instances of earned trust but no eligible volunteer offered help on these dispatches. An offer needs the earlier helper to have a personal case and the beneficiary to be present and ready. A repeat with more personal cases could test whether players notice the offer. The results do not establish how often human players will see it.

**Thirty-day follow-up.** Seeds 1–5 ran all seven strategies again for 30 days. All 35 × 16 = 560 rows through day 15 matched the original runs. Days 16–30 added 42 personal dispatches and no offers. Cumulative trust entries in these 35 campaigns rose from 17 to 21. One team withdrew on day 20 (seed 5, Allies retaining the body, hospital service section). The loss was filed and the campaign continued. Before changing the frequency of personal cases, check how often a call involves the original helper while the beneficiary is still available.

**One continuous example.** On seed 1 the Senate team filed the opening with 204 funds and 97 secrecy. It rescued Okoro on day 1, filed Two Taps on day 4, retained the body on day 5 and completed U3 on day 6. B42 followed on day 7 and The Returnees arrived after day 9. The team entered the packing bay with the advance warning on day 10 and completed the assessment that day. By day 13 funds had fallen to −30. The scripted route demonstrates continuity. Pacing and clarity still need human feedback.

## Campaign recipients on 2026-12-23

[Matched commands](campaign-balance.md#run-the-comparison) · [Campaign terms](../campaign.md#who-gets-the-testimony) · [Standalone study](disclosure.md)

On the campaign recipient build based on `d5a8ec7`, seeds 1–20 ran for 25 days each. The earlier prices supplied 20 × 5 = 100 controls and the new rules supplied 20 × 7 = 140 campaigns. Both runs used the same four-agent start, team withdrawal and dispatch priorities. Each CSV reproduced byte for byte on repeat. Stalled attempts counted as waits, 81 across the controls and 102 across the recipient runs. Outcomes can change the next available case.

| Policy | Median final funds | In debt / 20 | HQ complete / 20 | Mean secrecy | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Control · Suppress | −295.5 | 20 | 0 | 100.00 | 17 |
| Control · Selective | −38.5 | 12 | 3 | 61.45 | 16 |
| Control · Publish | 72.5 | 2 | 8 | 4.35 | 17 |
| Control · Cash | 62.5 | 2 | 10 | 4.70 | 15 |
| Control · Confidential | −42.5 | 12 | 8 | 43.00 | 16 |
| Suppress | −295.5 | 20 | 0 | 100.00 | 17 |
| Pax | −33.5 | 12 | 7 | 64.00 | 12 |
| Panorama | −10.5 | 11 | 5 | 61.45 | 15 |
| Senate | 39 | 3 | 11 | 61.75 | 13 |
| Publish | 72.5 | 2 | 8 | 4.35 | 17 |
| RoutedCash | 84 | 1 | 12 | 11.45 | 14 |
| RoutedConfidential | −2.5 | 10 | 9 | 43.00 | 14 |

**The Senate was the strongest financial recipient.** It beat undirected Selective on final funds in 20 of 20 paired seeds. Its 255 briefs paid 255 × 10 = 2,550 and cover saved another 1,350. Publishing beat the Senate on 13 of 20 seeds, but left 14 campaigns at zero secrecy. The Senate finished HQ in 11 campaigns against publication’s 8. Construction spends funds, so final cash alone misses part of the difference.

**Pax and Panorama saved different resources.** Pax prevented 457 heat and beat undirected Selective on funds in 12 seeds. Panorama paid 1,087 in witness charges and beat it in 16. RoutedCash beat publication in 11 seeds, tied in 2 and lost in 7. The scripts cannot value source anonymity or judge how clear a promise feels to a player. A useful human test is whether someone chooses a named referral near 12 heat when an anonymous account is also affordable.

## Filing policies on 2026-12-22

[Matched method and commands](campaign-balance.md#run-the-comparison) · [Standalone recipient trial](disclosure.md)

On the Vatborn custody build (`61fb2e1`) with the filing comparison added, seeds 1–20 × five policies gave 100 scripted campaigns of 25 days each. Only the filing policy varies directly. The existing Political policy also favours a particular host, so these runs replace it with a selective policy that follows the common dispatch order. The same stall rule scores an unfinished attempt as a wait.

| Filing | Median final funds | Ended in debt / 20 | HQ complete / 20 | Mean secrecy | Secrecy zero / 20 | Stalls |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Suppress | −246 | 20 | 0 | 100 | 0 | 11 |
| Selective | 12.5 | 9 | 3 | 62.95 | 0 | 9 |
| Publish | 75 | 0 | 8 | 3.45 | 14 | 14 |
| Cash | 65 | 0 | 10 | 4.15 | 15 | 14 |
| Confidential | −45 | 16 | 7 | 43.15 | 0 | 14 |

Publishing ended with more funds than either fixed alternative in all 20 matched seeds. Cash beat publication on five seeds, tied on 13 and lost on two. Selective preserved more secrecy on average than Confidential. Spending secrecy freely until the alarm threshold can leave expensive late reports to suppress. The 11 + 9 + 14 + 14 + 14 = 62 stalls limit conclusions about human play. The trial gives a reason to test a nonfinancial benefit for selective filing. It does not measure the three new recipients or justify changing ordinary prices.

## Field team retest on 2026-12-22

The audit was integrated with `f77fa71`, including independent field teams, amphibious Silt and the updated rescue policy. Run the [matched comparisons](campaign-balance.md#matched-comparisons) with the three response variants below. Each ran seeds 1–20 for 25 days across five policies. The totals exclude Passive, leaving 20 × 4 × 25 = 2,000 active days per row.

| Response rules | Wins | Defeats | Stalls | Grounded | Pax sent | Shared missions | Listed occupants safe on shared missions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Before coverage (`pre-cover`) | 1851 | 101 | 44 | 4 | 580 | 406 | No lists |
| Coverage with civilian escorts (`pre-teams`) | 1873 | 95 | 27 | 5 | 830 | 627 | 204 / 588 |
| Independent teams (`team`) | 1859 | 104 | 33 | 4 | 832 | 616 | 217 / 571 |

Tiered coverage increased Pax assignments by 830 − 580 = 250. With independent teams the share of listed occupants evacuated on shared missions went from 204 / 588 = 34.7% to 217 / 571 = 38.0%. The occupant may leave without assistance and the missions can diverge. This comparison does not identify who helped.

With current responses, Transparent finished with more cash than Discreet on all 20 seeds. Median funds were 55 versus −290, with zero secrecy in 13 Transparent campaigns. The extension resolved 28 of the 33 stalled attempts as wins and two as defeats, leaving three unresolved. The waits still count in the table.

## Withdrawal and recovery on 2026-12-22

This earlier study used the simulation at `dbc490e` before independent teams and amphibious Silt. The current driver on newer simulation code produces different results.

**The strongest incentive is financial.** Publishing left more cash than suppressing in all 100 matched seeds with the same tactical policy. Abandoning people made the death count look better while emptying the roster. Waiting every day paid for the entire office while every district deteriorated. These are scripted results. No gameplay rule changed.

### What the old simulator missed

We ran `100 25 1 current` at `dbc490e` and repeated with the team variant on the same simulation. Each run covers 100 seeds × 5 policies = 500 ordinary campaigns. The four active policies each had 2,500 days. The old driver started a bare mission plan, so a successful rescue could end before a single agent got home. The revised driver starts the playable operation, tries to recover colleagues and uses the available filing choices. Both groups already had tiered policing.

| Driver | Wins | Defeats | Stalled waits | Grounded | Deaths | Missing at end | Paid hires | Aid hires | HQ complete |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Automatic ending | 9871 | 114 | 15 | 0 | 286 | Untracked | 174 | 2 | 170 |
| Team withdrawal | 9597 | 252 | 139 | 12 | 481 | 147 | 254 | 100 | 81 |

Across the 400 active campaigns, 9,597 + 252 + 139 + 12 = 10,000 days. Agents extracted 24,105 times and came home from held fields 10,477 times. There were 297 new missing cases, 242 encounters with a recovery patient and 150 returns, leaving 297 − 150 = 147 missing. The same patient can appear repeatedly. In seed 2, Discreet left soldier 2 on day 8 and carried them out of Beds on day 10. A regression test checks the identity and recovery date.

The script reached the primary goal in 107 of the 139 stalled attempts, including 50 rescues and 43 investigations. The diagnostic extension produced 108 wins, six defeats and 25 unresolved attempts. All 139 still scored as waits. Stalls erase the attempt's casualties and expenses, so these figures depend on the planner and the scoring deadline. All scored attempts passed replay verification and all 100 CSV rows for seeds 1–20 matched on repeat.

### Who could afford to keep responding?

Each row covers 100 campaigns. Funds are the median final balance. Debt, HQ completion, public knowledge and outbreak count campaigns. Secrecy and standing are final means. Outbreak means any district reached 30 spread at least once.

| Policy | Funds | In debt | HQ complete | Secrecy | Public | Standing | Outbreak | Wins | Dead | Missing | Paid hires | Aid hires |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Passive | 5 | 0 | 100 | 100 | 0 | −108 | 100 | 0 | 0 | 0 | 0 | 0 |
| Aggressive | −135 | 87 | 6 | 100 | 0 | 216.44 | 52 | 2482 | 12 | 0 | 6 | 0 |
| Discreet | −233.5 | 95 | 2 | 100 | 0 | 189.99 | 70 | 2338 | 151 | 73 | 41 | 51 |
| Transparent | 65 | 9 | 66 | 8.05 | 51 | 202.68 | 61 | 2402 | 168 | 27 | 158 | 16 |
| Political | −51.5 | 68 | 7 | 58.99 | 0 | 195.12 | 48 | 2375 | 150 | 47 | 49 | 33 |

**Filing.** Discreet paid 51,147 in suppression costs against 46,140 in victory payments. Transparent received 39,470, including 842 wins under alarm. It still had enough cash to pay for 158 replacements and finish HQ in 66 campaigns. In aggregate, the publication advantage was 51,147 saved on suppression − 6,670 lower payments + 2,160 fewer funding cuts − 4,680 extra hiring − 20 extra claims − 11,010 extra construction = 30,927 more cash. That includes changes to later missions. The cost was real too, with 51 campaigns reaching zero secrecy. Political also changes which district gets help, so its results cannot isolate selective filing.

**Survival.** Aggressive and Discreet both suppress. Aggressive lost 12 agents and ended with none missing, compared with 151 dead and 73 missing for Discreet. Discreet refuses ranged attacks outside combat contracts, even during a retreat. Test a less rigid withdrawal before treating that gap as player difficulty.

**Inaction.** Each Passive campaign received 200 + 25 × 5 = 325, spent 320 on HQ and finished with 5. Each let 36 incidents expire, ended at −108 standing and accumulated 180 spread across four districts. Office completion alone rewards waiting. It is a poor measure of campaign success.

### What if the squad walks away?

The [matched comparisons](campaign-balance.md#matched-comparisons) use seeds 1–20 for every variant. Each row below covers 20 seeds × 4 active policies = 80 campaigns and 2,000 days. Passive is excluded because it never deploys. Totals count events, except debt, finished HQ and outbreak, which count campaigns. Each experiment changes one behaviour. Later encounters can diverge.

| Variant | Wins | Defeats | Stalls | Expired | Dead | Missing at end | Paid hires | Aid hires | In debt | Finished HQ | Outbreak |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Team | 1908 | 64 | 26 | 817 | 111 | 33 | 55 | 34 | 58 | 13 | 41 |
| First out | 1612 | 295 | 81 | 906 | 44 | 765 | 331 | 254 | 68 | 0 | 69 |
| Skip every fourth day | 1471 | 30 | 18 | 1324 | 79 | 35 | 46 | 17 | 54 | 12 | 66 |
| Earlier policing | 1874 | 82 | 39 | 832 | 97 | 55 | 52 | 47 | 54 | 13 | 47 |

**Leaving after one extraction hid losses in the missing list.** The team left 78 agents and brought back 45, leaving 33 missing. First out left 933, brought back 167 and lost one patient, leaving 765. The latter spent 331 × 40 = 13,240 on recruits against 55 × 40 = 2,200. Aid kept it deployable on all but 12 days, yet it won 296 fewer missions and never finished HQ. Nine of 80 pairs ended with more funds after adding back construction spending. The extra 81 − 26 = 55 stalls also matter because a stalled launch discards its casualties. There is little evidence here for an extra abandonment penalty.

**Skipping calls bought breathing room for some squads.** There were 479 deliberate waits. Negative balance days fell from 1,348 to 1,212. Final funds rose in 33 of 80 pairs, including 14 of 20 Political runs. The cost was 1,324 − 817 = 507 more expiries. Final spread rose in 74 of 80 pairs. Skipping an occasional call looks defensible, especially with an expensive filing ahead. The fixed schedule cannot tell us which calls a player should skip.

**Coverage moved Pax.** With the older assignments and escorts, Pax received 591 assignments and shared 407 settled missions with the Bureau. With tiered coverage these rose to 840 and 625. The listed occupant escaped in 193 of 583 shared contracts (33.1%) and in (562 − 193) / (1,730 − 583) = 369 / 1,147 others (32.2%). Site selection, assignment priority and time on site all differ. These rates cannot tell us whether an officer helped. The earlier rules have no listed occupants to compare.

### Recommended next tests

1. **Try selective filing with the same dispatch order as Discreet.** Then test publishing only when suppression would leave less than one recruit's fee. Compare debt days, paid hires, secrecy and outbreak. If publishing still wins financially at nearly every seed, trial a lower witness charge before increasing the alarm penalty. Keep injury costs separate.
2. **Review the 25 persistent stalls before tuning casualties.** Start with seed 26, Transparent, day 21. The staff member is safe in Laboratory service but all four exit routes are occupied at the scoring limit. Try the route by hand and check whether another agent could have helped.
3. **Keep recovery and aid intact for now.** In a human playtest, ask whether the player understands the missing list, recognises the next recovery opportunity and can explain the cost of leaving early. Judge the office alongside district conditions and standing.

These are proposals for further testing. The trials used the existing campaign rules throughout.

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

On `a8573f3`, the current cohort reproduced all 11 missions that were still unresolved at the extended deadline. In eight rescues, the civilian changed the preferred exit on successive steps. For example, C20 walked from (17, 4, 1) to (16, 4, 1) and straight back. A safe path was available. [ADR 0025](../../decisions/0025-civilians-flee-violence-and-noise.md) now keeps the destination until blocked. This affects civilians in new playable missions too.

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

**Remaining stalls.** With both changes, 9,833 wins + 118 defeats + 49 stalls = 10,000 active days. All 49 replays matched. In the extension, 37 infiltrations and one rescue finished. Eight rescues, two hospital infiltrations and one evacuation remained unresolved. Six of the eight rescues were at the Plaza or its service wing. No static route check flagged disconnected terrain. The [exit and search retest](#exit-and-search-retest-on-2026-12-21) revisited these cases under fog.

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

## Historical campaign pressure run on 2026-12-20

The [new rules](../../decisions/0038-campaign-pressure.md) and a squad acting under fog were tested together. Seeds 1–100 with five policies and 25 days each give 500 campaigns and 12,500 campaign days. Each row covers 100 campaigns. Payments, suppression costs, cuts and hires are totals across the row.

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

## Four, five or six agents

**21 December 2026, isolated personnel trial. This experiment used selectable squads outside the current campaign.** A sixth agent helped on some missions and added turns on almost every kind of assignment. Keep [six as the ordinary limit](../soldiers.md#deployment-size) and let the player take fewer.

| Agents | Wins | Defeats | Unresolved | Mean rounds | Mean player turns |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 589 | 9 | 2 | 10.42 | 40.46 |
| 5 | 591 | 8 | 1 | 10.26 | 49.66 |
| 6 | 596 | 3 | 1 | 10.10 | 58.57 |

Starting at seed 1, take the first 50 opening incidents per contract in seed and district order. Six contracts × 50 incidents × two policies (Discreet and Aggressive) × three squad sizes gave 1,800 runs. Each comparison used the same mission, map, objectives, civilians, opposition and first four agents. Hire the same two applicants on day one and send the first four, five or six. The additional agents started near the entrance with base initiative 5 and 4. All 600 four-agent runs matched the original simulation, including the initial and final state hashes. Repeating all 1,800 runs with the playable deployment rules reproduced every result and both hashes.

Count unresolved attempts at 30 rounds or 1,000 commands. The means use only the 598 comparisons that resolved at all three sizes. Moving from four to six increased player turns by (35,026 − 24,198) ÷ 24,198 = 44.75%. A turn includes passing immediately. The trial did not measure real playing time.

All seven additional wins came from infiltration. The other five contracts already had 100 wins each with four. The script assigns a single lead to infiltration, rescue and containment. In 97 + 97 + 98 = 292 of the 298 matched cases in those categories, both extra agents only passed. A player could divide the work differently.

For the next human test, replay an investigation and an evacuation with four and six agents each. The script cut investigations from 12.49 to 11.30 rounds, while evacuations barely changed (8.39 to 8.37). Ask what each additional agent did and whether managing their turns was worthwhile. Larger operations and late campaigns remain untested.
