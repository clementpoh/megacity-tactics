# Can the Bureau lose its charter?

[Design guide](../README.md) · [Calendar proposal](../narrative/campaign-structure.md#calendar-anchors) · [Campaign simulator](campaign-balance.md) · [Dated results](campaign-results.md#senate-votes-on-2026-12-25)

**Study of possible defeat.** The [playable review](../campaign.md#senate-review) now uses the one-third test with the neglect check. Further failures extend probation. Revocation appears only in this study. Would the Senate close a Bureau that is keeping the city safe? Could a struggling Bureau earn another chance? The simulator records two quarters and compares different answers on the same campaigns. The trial scores possible revocations separately from the live campaign.

## What the Senate sees

The [driver](../../../crates/sim/examples/campaign_balance/senate.rs) takes a forecast after day 60 and a vote after day 90. It repeats those checks on days 150 and 180. A forecast shows what would happen if the vote were held that evening. The first failed vote puts the Bureau on probation. A pass clears probation. Two consecutive failed votes revoke the charter. The earliest possible defeat in this test is day 180.

The [comparison](../../../scripts/summarize_senate.py) tests provisional rules.

- **Politics alone.** Fail if the Senate is hostile (standing −6 or worse) and the public is alarmed (secrecy 40 or less).
- **Service and politics.** Fail if the Senate is hostile, the Bureau won fewer than one in three closed cases this quarter and there is a second concern. Those concerns are public alarm, ending more than half of the quarter's days in debt, or more than half of districts in outbreak (spread at least 30). The forecast uses days elapsed this quarter.
- **Sensitivity.** Repeat the second test at one in four and two in five. A further check treats a quarter with zero wins, expired cases and outbreaks in most districts as a failed vote even with good Senate standing. The same two-vote safeguard applies.

Closed cases are wins + defeats + expired calls. Cases still open do not count. With 30 wins, 30 defeats and 30 expiries, 30 × 3 = 90 meets the one-third minimum. With 29 wins and 61 other closures the Bureau falls short. With no closures there is no shortfall. The second quarter starts fresh on case counts and debt days. Standing, secrecy, district spread, staff and finances carry forward.

## Matched campaigns

Use the [ordinary four-agent start and campaign policies](campaign-balance.md#what-the-agents-do) with current pacing, office restoration and replacement hiring. The trial omits the story opening, office raids, research and professional hires. A [stalled attempt](campaign-balance.md#diagnosing-stalls) costs a day and can let a case expire. The simulator checks mission replays, campaign funds and elapsed days.

Seven policies stay fixed. One waits. Four use the objective-first squad and suppress, publish, brief the Senate or maximise next-morning cash using the [recipient choices](campaign-balance.md#run-the-comparison). A sixth keeps the cash policy but skips every fourth day. The seventh uses the aggressive squad and publishes. All file for free on a zero bill.

Three more runs repeat the first quarter exactly and change course on day 91, regardless of the vote. One starts answering calls and briefing the Senate after waiting. Two start with publication, then either brief the Senate or keep publishing and change to the aggressive squad. Compare recoveries **only among pairs that entered probation**. The summary checks matching first-quarter records. A switch can change later missions, staffing and costs.

## Reproduce the study

Run from the repository root with a fresh output name. The arguments after `senate` are the number of seeds and the first seed.

```sh
mkdir -p playtests
cargo run --locked --release -p sim --example campaign_balance -- senate 16 1 > playtests/senate.csv 2> playtests/senate.log || exit 1
python3 scripts/summarize_senate.py < playtests/senate.csv
python3 scripts/test_summarize_senate.py
```

The CSV has four rows per strategy and seed. Counts are cumulative through the named day. The summary subtracts the day 90 totals for both later checkpoints and rejects duplicate, incomplete or mismatched runs. A new probation on day 180 needs a later vote to resolve. These trials cannot estimate how often a person would lose or whether the campaign normally reaches day 180.
