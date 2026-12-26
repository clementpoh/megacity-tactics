# The first fifteen days

[Design guide](../README.md) · [Knack trials](knacks.md) · [Campaign](../campaign.md) · [Ordinary campaign comparison](campaign-balance.md) · [Results](campaign-results.md#connected-campaign-on-2026-12-23)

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
- Use the full-map walkthrough for Orchard Row, Two Taps, B42 and The Early Ward. Follow the changed worker, copy the ledger, hold the lift and visit the clock before rescuing Das. In the ward, send the lead agent to the sealed door while others start the evacuation. Preserve Bureau custody. If the door is unreachable, help evacuate. Ordinary cases use the [existing navigation policy](campaign-balance.md#reading-the-figures). This intentionally favours a team that knows the authored route.
- Replay the command log and compare both state hash and mission report. Check the campaign day and reconcile the change in funds from the point after hiring, building and commissioning. Continue slow missions to 60 rounds or 2,000 orders. At the next squad activation, use Secure if the squad holds the field and Abandon otherwise. Settle the result, including any missing agents. An invalid order fails the run. The original four-agent benchmark retains its earlier scoring for historical comparisons.

## Reading the trace

The summary uses medians for funds, secrecy and numbers of friendly and hostile factions. Debt, all four rooms restored, completed studies and assessments count campaigns. Warned counts dispatches to the packing bay with U3 already complete. U3 is Vatborn tissue and U8 is the heat organ. Withdrawals count deadline-triggered closures. Higher cash can reflect deferred work.

The daily trace preserves five named standings and counts all factions for the relationship thresholds. Spread sums the four districts. Trust counts cumulative qualifying help entries. Contact, inspector, offers, volunteer, breach and warned describe that dispatch. The inspector flag singles out Okoro. An offer means an eligible colleague volunteered. Volunteer means the colleague actually deployed. The case flags record that Two Taps or B42 was filed or The Returnees arrived. Okoro and Das separately record confirmed rescues.

## Human playtest

Try a fresh New Campaign without the route script. After each debrief, name the relationship you most want to protect and predict the next consequence. Check whether an existing invitation stayed fixed. At the Isolation Wing decide whether to keep the body. On the next case involving grafts, check whether you can find the relevant information before deploying. At day 15 compare the case file, roster, lab, debts and unresolved calls. Record where the interface forced you to guess. This is a proposed human test.

## Connected city trial

Use a fresh campaign for each seed. The fourth argument selects the longer trial. Read the day 30 and day 60 rows of the same campaigns so each comparison starts from the same opening.

```sh
mkdir -p playtests
cargo run --locked -p sim --example first_act -- 8 60 1 --city > playtests/connected.csv
python3 scripts/summarize_connected.py playtests/connected.csv
```

The summary also accepts multiple CSV files with distinct seeds. It requires one opening and all 60 days per policy and rejects missing or repeated days. [Results and the short human test](campaign-results.md#connected-city-on-2026-12-25) describe the first comparison.

- Run Pax, Senate and Allies on each seed. Each retains the specimen. The policies differ in how they file testimony. They share the same tactical and spending priorities.
- [Morning orders](../../../crates/sim/examples/first_act/management.rs) first handle any raid at the door. Defend with ready agents, or stand aside if nobody can go. Question eligible captives when possible. Settle excess captives and those held five days, preferring ransom. Share statements unless in debt, when the Bureau asks for payment if possible.
- Try one correct link when evidence allows. Offer each untraded finding to the willing faction with highest standing. Prefer a licence when possible with at least 40 funds, otherwise take cash. This measures how quickly evidence becomes available with perfect deductions.
- Replace losses up to four agents, try to sign one scientist while keeping 40 for a replacement, then restore or repair Quarters, Laboratory, Workshop and Containment in that order. Order eligible studies and screening. Fund [suppression therapy](../research.md#suppression-therapy) when the linked patient is in care and the Bureau can pay. Start affordable projects with 40 left, preferring Signals and Lean composites. If staffed, try to lease a clinic or workshop with the same reserve. Issue available equipment from stores.
- Try a gear raid every 14th day, switching to evidence on days divisible by 28. Otherwise follow the usual case priorities. Attempt legal captures against visible enemies on ordinary deployments. Keep the authored walkthrough separate from the ordinary exploration policy. At the order limit, close a held site with Secure and otherwise withdraw. The historical CSV label `withdraw_loss` includes both kinds of deadline closure.
- Boards, projects, staff, leases and screening describe the state at the end of the day. Trades, captures, questions ordered, statements used, equipment upgrades, raids launched, defences, raids conceded, evictions, wages and rent paid, and extra board standing describe activity that day. Cash reconciliation begins after morning orders and includes proceeds from the Ferrymen’s crate. A zero count can mean a script never reached a system.

The ward columns persist from the filing day. Count each case once, on the first row with `ward=1`. Read the result there. `door` means the log was checked, `transferred` means the team visited Amarant’s desk and `patients` counts evacuees excluding the nurse. `screened` and `stabilised` count completed work. See the [matched ward runs](campaign-results.md#early-ward-on-2026-12-25).

For the [Laboratory comparison](campaign-results.md#laboratory-access-on-2026-12-26), use `16 60 1 --city`. Repeat with `--lab-first` in place of `--city` to test a saving strategy. It still replaces missing agents and restores Quarters first. Until the lab order goes in, hiring a scientist, starting projects and leasing rooms must leave enough for the lab or one replacement, whichever costs more. This is a trial strategy only. To compare prices, change only `Room::Laboratory` in [Room::price](../../../crates/sim/src/headquarters.rs) between builds and summarise each group separately.

The trace reports the room price (`lab_price`), saving strategy (`lab_first`) and whether the lab is open at the end of the day (`lab_open`). Read `lab_budget` before paying for the first lab, after recruiting and trying to hire a scientist. A blank means the crew did not consider the order that day. Zero is a real balance. Count a staffed lab when both the room and the scientist are present on the same day.

For a quick human check, stop after the first loss, the next report with witnesses and the Two Taps lead. Ask what the player wants to do, which relationship matters and which interruptions they would remove. Record the version of the economy. The original three-choice test used the grant of 5.

## Recurring debt

Run both strategies on the same seeds. Use 17 as the first seed in both commands for a second group. Summarise the groups separately. See the [cash comparison](campaign-results.md#recurring-debt-on-2026-12-26).

```sh
mkdir -p playtests
cargo run --locked --release -p sim --example first_act -- 16 60 1 --city > playtests/usual.csv
cargo run --locked --release -p sim --example first_act -- 16 60 1 --publish-if-short > playtests/public.csv
python3 scripts/summarize_connected.py playtests/usual.csv
python3 scripts/summarize_connected.py playtests/public.csv
```

Both scripts start with the usual Pax, Senate or Allies choice. In `--publish-if-short`, when a testimony filing would end the day below zero, the script also previews Publish. It switches only if Publish leaves more money, even if the new balance is still negative. It uses the same full settlement as the [debrief preview](../../../crates/game/src/city/hud.rs), including any funding cut. A tie keeps the original choice. The `policy` column identifies the original preference, `filing` the actual choice and `switched` the occasions when this comparison changed it. This option only affects the trial.

Count a day in debt when the closing balance is negative. A spell starts on the first negative day and ends when funds reach zero or above. Recurring means at least two separate spells. Majority means more than 30 of the 60 city days. Day 0 supplies the opening balance and is excluded from the totals. The summary checks that each day's flows reconcile to the next balance.

| Columns | What they measure |
| --- | --- |
| `case_net` | Net change from the raid response, captive decisions, questioning, statements, case boards and selling findings before recruitment. |
| `replacements`, `signings`, `construction` | Cash spent on field hires, professional fees and room work including repairs. |
| `studies`, `projects_paid`, `deposits` | Studies including screening and therapy, research projects and lease deposits. |
| `payments`, `grants`, `other_income` | Mission payments including stipends, daily grants, and licence or crate receipts. |
| `disclosure`, `claims`, `cuts`, `upkeep` | Actual filing charges, compensation, exposé deductions, and wages plus rent. |
| `therapy_unfunded` | The campaign refused therapy for insufficient funds at the morning decision. The summary counts each affected team once, even if it later paid. |
