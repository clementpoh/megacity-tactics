# 0044 — The Last Tram

- Status: Implemented for standalone playtesting.
- Date: 2026-12-21

## Question

In [East Ward](0043-east-ward-trial.md) only one faction can receive the register. What happens when two factions can both be satisfied but one of them wants a particular person and the other wants speed?

## The dispatch

Run `cargo run -- --section last-tram`. The Market owner requests an evacuation in the South arcade, the front section of `lot-1-4-Shop`. City seed 1 and mission seed 17 keep the two floors and population fixed. Four agents enter with normal enemy turns. The starting district heat is 2 (`TRAM_HEAT`). The existing press clock, terrain, civilian behaviour and evacuation orders apply. This case never enters the campaign incident pool.

## Departures and receipts

Three bystanders (`TRAM_GOAL`) must leave. The player can stay after that. An active agent can leave permanently at any exit for 0 AP. The last standing agent inside leaving or being lost closes the case. Victory requires the three departures and at least one agent out or the field recovered. Fresh starts and the Mira checkpoint use [agent transport](0037-campaign-soldiers.md), field recovery and confirmed abandonment. A closing order lists the people left behind and open requests. Cancelling spends no time. The existing evacuation count includes people who leave on their own. Issuing an order or watching someone walk toward an exit earns nothing by itself.

| Request | Offered at deployment if | Receipt earned when |
| --- | --- | --- |
| Caisson | Maintenance worker Mira Vey (C20, `WORKER`) is present | Mira reaches safety, even after the third departure |
| Senate | No press crew is on site | The third bystander leaves before a crew enters |

Mira counts towards the three. A crew that is due but has no free entrance has not arrived. Resolve civilian departures before admitting press at the start of the next round. A crew already inside closes the deadline. A later arrival cannot cancel an earned receipt.

Both receipts can pay. Each adds +2 standing (`FAVOUR`, shared with East Ward) with its own issuer once, including after a failed evacuation. The Market owner's score remains separate. For example, saving only Mira and withdrawing without damage gives Caisson +2, the Senate 0 and the host −10. Meeting both requests on a clean win gives +2, +2 and +10 respectively. The numbers are tunable.

## Filing and scope

Use the same isolated day, disclosure, compensation, and morning settlement as East Ward. Show the status of both offers before filing and the final balances, headline and reply afterwards. No second reward or heat charge comes from the headline. The register and its actions stay in the hospital.

Tactical version 19 and campaign journal version 17 record the impact rules, extraction rules and optional survivor ID together. Earlier attempts retain the flags present in their layout. Version 10 introduced the trial name, shared orders and filing. [Version 11](0045-dry-ledger.md) adds The Dry Ledger. Version 16 records civilian health and rescue commands (ADR 0028). Attempts without a health flag keep their original injury rules. Version 9 hospital recordings retain their original command names on input and their state hashes. Campaign journal version 14 records the civilian health rules for campaign dispatches. Resuming checks the requested case and starts a fresh recording. The missing-worker and press-at-deployment variants are simulation fixtures. The separate proposal for a downed veteran and outside medical help remains a later playtest.

## Playtests menu

The [city picker](../../README.md#playtests) launches each of the three standalone cases from deployment or from a recorded decision. Each checkpoint is a command log ending immediately before the choice. Check its mission, layout, starting hash and final hash before opening a fresh attempt. Restore fog and the combat log through the same path as a resumed recording. Keep the campaign idle and return to the list when the player ends the attempt. The menu changes no mission rules or file formats.
