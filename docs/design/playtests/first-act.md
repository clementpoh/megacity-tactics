# The first fifteen days

[Design guide](../README.md) · [Campaign](../campaign.md) · [Ordinary campaign comparison](campaign-balance.md) · [Results](campaign-results.md#connected-campaign-on-2026-12-23)

Run the connected campaign from the search after the lift. The introduction itself is covered by the [game walkthrough](../../../crates/game/tests/morning_shift.rs). Day 0 in the CSV means the opening report. Day 1 means the first city day, ending on the morning of day 2.

```sh
mkdir -p playtests
cargo run --locked -p sim --example first_act -- 20 15 1 > playtests/first-act.csv
python3 scripts/summarize_first_act.py < playtests/first-act.csv
```

The [driver](../../../crates/sim/examples/first_act/main.rs) takes a seed count, days and first seed. Use `5 30 1` for the extended volunteer check. Each seed runs seven strategies. Suppress, Pax, Panorama, Senate and Publish always use that route for testimony. **Allies** previews all five settlements and minimises the number of hostile factions, then maximises friendly factions, then funds. Ties use the listed route order. An injury-only bill uses the corresponding price, with Allies using Selective. A bill of zero uses File. Everyone keeps the Vatborn body when possible except a second Allies run that returns it. This is a comparison of scripted priorities. A player might care much more about one specific faction.

## How the team plays

- Start with four founders. Hire towards four members when affordable, including emergency aid. Deploy up to six ready agents. Give the agent linked to a personal rescue first place and any volunteer the next place. Pick an investigation in the missing crew's sequence first, then a graft incident, then personal cases, then other calls. Within each group choose the shortest deadline, then district ID.
- Restore Quarters, Laboratory, Workshop and Containment in order. Start affordable studies before new construction, prioritising Vatborn tissue, the assessment and the heat organ. A filed report advances the clock through the campaign rules. Wait only when there is no case or no ready team.
- Use the full-map walkthrough for Orchard Row, Two Taps and B42. Follow the changed worker, copy the ledger, hold the lift and visit the clock before rescuing Das. Ordinary cases use the [existing navigation policy](campaign-balance.md#reading-the-figures). This intentionally favours a team that knows the authored route.
- Replay the command log and compare both state hash and mission report. Check the campaign day and reconcile the change in funds from the point after hiring, building and commissioning. Continue slow missions to 60 rounds or 2,000 orders. At the next squad activation, use Secure if the squad holds the field and Abandon otherwise. Settle the result, including any missing agents. An invalid order fails the run. The original four-agent benchmark retains its earlier scoring for historical comparisons.

## Reading the trace

The summary uses medians for funds, secrecy and numbers of friendly and hostile factions. Debt, all four rooms restored, completed studies and assessments count campaigns. Warned counts dispatches to the packing bay with U3 already complete. U3 is Vatborn tissue and U8 is the heat organ. Withdrawals count deadline-triggered abandonments. Higher cash can reflect deferred work.

The daily trace preserves five named standings and counts all factions for the relationship thresholds. Spread sums the four districts. Trust counts cumulative qualifying help entries. Contact, inspector, offers, volunteer, breach and warned describe that dispatch. The inspector flag singles out Okoro. An offer means an eligible colleague volunteered. Volunteer means the colleague actually deployed. The case flags record that Two Taps or B42 was filed or The Returnees arrived. Okoro and Das separately record confirmed rescues.

## Human playtest

Try a fresh New Campaign without the route script. After each debrief, name the relationship you most want to protect and predict the next consequence. Check whether an existing invitation stayed fixed. At the Isolation Wing decide whether to keep the body. On the next case involving grafts, check whether you can find the relevant information before deploying. At day 15 compare the case file, roster, lab, debts and unresolved calls. Record where the interface forced you to guess. This is a proposed human test.
