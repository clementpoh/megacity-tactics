# 0038. Funding, secrecy, district spread and enemy investigation

- Date: 2026-12-20
- Status: Implemented for playtesting. All values below are provisional.

## Why

In the [first 500 campaigns](../design/playtests/campaign-results.md#historical-baseline-on-2026-12-20), waiting paid for the entire office in nine days, suppression routinely bankrupted winning squads and publication carried no lasting citywide cost. In the field, a patrol could immediately forget a person who stepped behind a wall. Reward completing cases, let neglected districts change and give enemies a reason to investigate a disturbance. Preserve a route back after a wipe.

## Funding and assistance

Start at 200. Pay 10 at the end of each day, including mission days, and a base fee of 20 for victory. When secrecy starts the mission at 40 or below, subtract 10 from that fee. A disclosure that crosses the threshold affects subsequent missions. A loss still gets the daily grant. Each ordinary witness contributes 5, each injury 10, and press count twice. Multiply each subtotal by the scrutiny band, rounding down, then add. Use [ADR 0035](0035-mission-consequences.md) for filing charges, compensation and the 60 exposé cut. Work orders still require available funds. The Workshop first reduces the final job to one day. The [four rooms](0033-city-sites-and-restoration.md#the-inherited-office) cost 70 + 50 + 60 + 110 = 290, so the last job can start after (290 − 200) / 10 = 9 grants and finishes on elapsed day 10. Waiting that long also lets cases expire.

A recruit normally costs 40. With an empty roster and less than 40, headquarters offers a choice between waiting for funds and **Accept Senate aid**. Accepting gives one green agent immediately, costs 3 Senate standing and assigns the next victory payment to the Senate. Defeat leaves the obligation outstanding. A second wipe can trigger another rescue with another standing loss. Only one payment can be outstanding. Withholding never exceeds the payment. Recovering agents still occupy roster places.

## Competing deadlines and victory fees (2026-12-20)

A single daily call let an active squad prevent almost every outbreak. Start with the same two cases. At the end of each even-numbered day, after normal expiry, crew assignments and the first opening, try to open a second case. Each new case gets two days. The first pair under the new schedule opens at the end of day 2, is available on day 3 and expires at the end of day 4. The map labels the last day **Due today**. Waiting and debrief both advance this schedule. Skip an opening if no eligible district remains, without a random draw or a backlog.

Previously, a player who always published could avoid suppression charges and the hearing deduction altogether. The Senate now reduces all victory fees during public alarm. At 40 secrecy or less the fee is 20 − 10 = 10. At 20 or less a successful suppression of witnesses pays 10 − 5 = 5. A debt to the Senate takes the entire fee first, even when the remaining payment would be small. A defeat pays zero and leaves that debt intact. The daily grant stays at 10 through public alarm. The dossier and headquarters show the base fee. Debrief previews the actual payment and flags a drop in the next fee.

The [matched trials](../design/playtests/campaign-results.md#campaign-pacing-trials-on-2026-12-20) test these changes separately. Revisit the frequency of competing cases and the remaining advantage of publication after human playtests.

## Secrecy in Daymark

Secrecy starts at 100. When the bill includes witness accounts, Suppress leaves secrecy unchanged, Selective subtracts 3 and Publish subtracts 9. Apply the loss once per filing, including on defeat, with a floor of zero. An injury alone can generate a bill and disclosure heat. It reveals no horror. Heat, scrutiny and exposés by themselves never move secrecy. The debrief previews actual outcomes for each choice by settling a copy.

| Secrecy | Cumulative effects |
| --- | --- |
| 71–100 | Call the press at 6 scrutiny. |
| 41–70 | Call at 4. Starting heat at or above the threshold puts press on site. The cost bands and travel times stay the same. |
| 21–40 | Victory fees drop by 10. Panic spreads up to 3 + 2 = 5 tiles in sight per civilian phase. Panorama and Pax get the same +7 priority for outside assignments as in a hot district. This bonus applies once. Their normal availability and assignments still govern attendance. |
| 1–20 | Senate hearings withhold 5 from a successful suppression of witness accounts. A routine victory still pays 10. A prior aid obligation takes precedence. |
| 0 | Public knowledge. The press starts on site even at zero heat, subject to space at an exit. Play continues. |

The Senate's demand is represented by the payment condition. Outside scrutiny uses the existing crew system. No separate investigation screen, story ending or secrecy recovery action is introduced here.

## Spread in each district

Spread starts at 0, stays within 0–100 and persists through daily heat decay. An expired call adds 5. A failed case adds 10. Successful containment removes 10 and successful investigation removes 5. Other victories stop the current case without reducing accumulated spread. There is no double charge for a case the Bureau attempted.

- At 10, one eligible staying bystander becomes a hidden Window during setup. Skip press, existing Windows, designated staff and visiting personnel. It still needs to see a horror before it can turn. It can remain dormant on a quiet map.
- At 20, add one Silt on free plain floor next to an enemy and water on that tile and eligible orthogonal neighbours. Skip exits, controlled fixtures, stairs, landings, markers, occupants and existing surfaces. If no placement works, skip the addition. The extra Silt acts last at initiative 0.
- At 30, one half of new case rolls force containment. The other half keep the regular six-way draw, including containment, giving about 1/2 + 1/2 × 1/6 = 7/12 containment overall. Already open tasks stay fixed. Forcing every roll excluded one visiting faction in the 200-day scenario.

## Enemy investigation

Current personal sight or a turned Window's shared sight still governs attacks. An enemy can remember one place for the observation round and the next two. It never retains a link to a hidden soldier. A fresh sighting takes priority over noise. Standard enemies relay current observations to other standard enemies within 6 hearing tiles. Personal sight comes first, then the nearest observer with ties by ID. Reports do not propagate again. Windows keep their shared sight and Silt can [crawl briefly on dry ground](0020-silt-water-only-movement.md).

Use the civilian hearing table for individual listeners. Crashes reach 6 tiles, shots 8 and explosions 12. Add 4 distance per level. Quiet acts give no lead. The last audible act supplies a location. If still relevant, face that direction for free at the next fresh turn, never again on a delayed resumption. Investigate until at or within reach of the location. Search with a paid quarter turn, then resume pursuit if sight returns. After expiry, an idle patrol routes one step per turn back toward its beat. No enemy attributes change.

## Saves, verification and tuning

Campaign journal v8 stores how many days follow the pre-overlap rules. When importing a compatible older journal, count all past waits and debriefs plus one day for an active mission. Hiring and construction orders cost no day. Keep that boundary fixed through later saves, including restarts. Apply the new schedule and reduced victory fee from the first new day. A fresh campaign uses them from day 1. This change adds no tactical recording fields.

Campaign journal v7 identifies modern dispatches, preserves historical waits and distinguishes a paid hire from Senate aid. Compatible earlier decisions retain the previous 15 grant, no victory payment, 10 per witness and previous encounters. Old attempts finish under those rules. Subsequent dispatches use current rules. Tactical recording v8 stores starting secrecy and spread. The state hash includes both, each listener's location of interest, its observation round and whether a free turn is pending. No extra random draw is needed.

The [connected trials](../design/playtests/campaign-results.md#connected-city-on-2026-12-25) raised the daily grant from 5 to 10 on 2026-12-25. Paying more for a win helped with projects but did little for teams recovering from losses. Modern journals reprice past days when replayed. Start a new campaign for comparisons.

Tune `DAILY_GRANT` (10), `SURGE_INTERVAL` (2 days), `VICTORY_PAYMENT` (20) and `ALARM_CUT` (10) in `city.rs`, prices in `scrutiny.rs`, thresholds and changes in `pressure.rs`, hearing in `civilians.rs` and memory in `battle/awareness.rs`. See the [scenario ledger](../design/implemented.md) and [repeatable comparison](../design/playtests/campaign-balance.md). Validate in play whether players can anticipate the press, identify an investigation and decide when a rescue is worth the obligation.

## Quarterly Senate review and probation (2026-12-25)

Implemented for playtesting. The [matched trials](../design/playtests/campaign-results.md#senate-votes-on-2026-12-25) showed that a vote based only on hostility and secrecy could let an idle Bureau continue indefinitely while closing one that kept winning. Use the service test with the complete-neglect check. All thresholds are provisional.

- Each quarter lasts 90 settled days. Send a forecast after 60 days, then vote after the last day's accounts, expiries and district changes. The HQ forecast reads current conditions. The filed vote keeps its own figures.
- Count public calls won, lost or expired during the quarter. A closure belongs to the quarter it settles in. Ignore open calls, the untimed opening investigation, office defence and Bureau raids. Waiting and raids still advance the calendar and can cause expiries. Count debt on each day ending below zero funds.
- Fail if fewer than one in three closed cases were won, Senate standing is hostile (−6 or worse), and at least one of these holds at review time — secrecy at 40 or less, debt on more than half of elapsed days, or spread of at least 30 in more than half of districts. Zero closures meet the target. Also fail for complete neglect when there are expired calls, zero wins and outbreaks in most districts, regardless of standing.
- An adverse vote starts probation or extends it for another quarter. A passing vote clears it. Begin the next quarter with fresh counts and the same city. The prototype leaves funding, staffing and dispatch rights intact. Permanent defeat and budget changes remain proposals.

The journal reconstructs counts, correspondence and the last vote through ordinary campaign commands. Reviews need no new journal field, tactical command or random draw.
