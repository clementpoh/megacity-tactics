# The Glasshouse files

[Design guide](../README.md) · [Disclosure decision](../../decisions/0035-mission-consequences.md#standalone-recipient-trial) · [Ordinary campaign comparison](campaign-results.md#filing-policies-on-2026-12-22)

**Playable standalone trial.** Choose **Developer Playtests → Next page → Selective disclosure**. A clerk, a porter and a nurse have evidence that House Amarant falsified records. Read each report and decide who gets the evidence. Click a route or use the arrow keys to preview tomorrow. Choose **File report** or press Enter to commit. After three reports, review the record and choose **Try again**. Esc returns to the same menu page and discards the trial.

The trial starts after three scripted investigation successes, presented one day at a time. It opens no campaign, changes no saves and has no tactical commands. The [campaign version](../campaign.md#who-gets-the-testimony) uses the actual host, gives Panorama a witness credit, reduces mission heat directly for Pax and moves Senate protection to the next mission.

## Who learns what?

The [ordinary rates](../../decisions/0035-mission-consequences.md#what-the-player-knows-before-committing) apply to each witness bill. Suppression pays it all and preserves secrecy. Each selective route pays half rounded up, adds 1 heat and loses 3 secrecy. Publication costs nothing up front, adds 3 heat and loses 9 secrecy. The filing changes below accumulate from zero, excluding the shared mission result.

| Route | Evidence and consequence | Standing change |
| --- | --- | --- |
| Suppress | A routine account. Evidence stays in the Bureau. | Amarant +1 |
| Selective · Pax Mutual | A named referral gives investigators the evidence and identifies the source. Their lead reduces the next mission’s scrutiny by 2, once, down to zero. The last referral has no follow-up. | Pax +2, Amarant −1 |
| Selective · Panorama | A redacted story exposes Amarant. The source stays anonymous and the horror testimony stays private. | Panorama +2, Amarant −2 |
| Selective · Senate | A sealed intelligence brief earns 10 funds. The Senate absorbs up to 30 of this filing’s exposé cut. Unused protection expires immediately. | Senate +2, Panorama −2 |
| Publish | The Bureau puts the evidence and horror testimony on record. | Amarant −3, Senate −1 |

No route transfers private patient files. Later suppression cannot retract an earlier story. Source protection and classification determine the account in the final record. The trial has no retaliation system, future invitations or persistent evidence inventory.

## Trial settings

The [trial module](../../../crates/sim/src/disclosure.rs) starts with 65 funds, 7 district heat and 48 secrecy. The three reports have 3, 5 and 2 ordinary horror witnesses, adding 2, 3 and 2 mission heat before assistance. No injuries, property claims or other expenses apply. All three witness bills reach the high band, so the initial 3 witnesses cost 3 × 5 × 2 = 30.

Use the [campaign pressure rules](../../decisions/0038-campaign-pressure.md). A win earns 20, or 10 at starting secrecy of 40 or less. Each day adds a grant of 10. Heat crosses 12 for a 60 cut and 18 for an inquiry, then cools by 1. Only the final report can open an inquiry, so there is no subsequent dispatch during closure.

**Try this comparison.** Send the register to Pax. Tomorrow you have 65 + 20 + 10 − 15 = 80 funds and 7 + 2 + 1 − 1 = 9 heat. Panorama can now run the porter’s account at 9 + (3 − 2) + 1 = 11 heat before cooling. Start over with Panorama, then file the same second report. At 9 + 3 + 1 = 13 heat the cut applies. Would you identify the clerk to avoid that cut? Would you take the Senate’s money if the porter’s account stayed sealed?

The three-report sequence tests whether a named recipient changes the choice. The [campaign runs](campaign-results.md#campaign-recipients-on-2026-12-23) compare these prices with and without recipient effects over 25 days. Neither establishes how often a human player would protect a source.

## All routes on 2026-12-25

The fixed reports allow 5 × 5 × 5 = 125 sequences. The table repeats one choice on all three reports. All balances include the last grant and overnight cooling.

| Repeat this choice | Funds | Heat | Secrecy |
| --- | ---: | ---: | ---: |
| Suppress | −5 | 11 | 48 |
| Pax | 105 | 10 | 39 |
| Panorama | 45 | 14 | 39 |
| Senate | 105 | 14 | 39 |
| Publish | 15 | 20 | 21 |

Only **Pax → Pax → Senate** ends with 115 funds. Two named referrals cut the next two missions’ heat by 2 each. No exposé fires. Starting funds of 65 plus three wins and grants of 30 each, less 15 + 25 + 10 in charges, plus a Senate stipend of 10 gives 65 + 3 × 30 − 50 + 10 = 115. Both sources are identified to Pax and the final report stays sealed. Choosing Panorama last instead costs the 10 stipend and gets the nurse’s story out anonymously.

The trial deliberately starts close to the exposé threshold. Repeated publication crosses it twice because the first night cools the district from 12 to 11. This helps explain why the cash ranking differs from the longer campaign comparison.
