# 0045 — The Dry Ledger

- Status: Implemented for standalone playtesting.
- Date: 2026-12-21

## Question

Can the player understand a request that stays open until filing and an incompatible decision that becomes permanent on the map? [East Ward](0043-east-ward-trial.md) decides custody in the field. [The Last Tram](0044-last-tram.md) can pay both issuers. Here, the choice of bulletin can decide whether anyone earns a favour.

## Dispatch

Use the front of Caisson's maintenance tunnels (`Tunnels`, Foundation Cut), city seed 1 and mission seed 17. Starting district heat is 0 (`LEDGER_HEAT`). The existing investigation places one evidence site on B26 and a second on B23. The latter is also the shift desk. Capture its position at deployment so a visit can clear the evidence marker without removing the option to send.

Each site counts once, in either order. Use the same individual departures as the other trials. Keep the mission open after both visits. Once the last standing agent leaves or is lost, require both sites and at least one agent out for a win.

## Exclusivity and filing

An active squad member standing on the desk can send the list once for 1 AP (`LIST_AP`). It is a separate action. Preview the price and the permanent exclusion of the Senate before committing. The list goes privately to Caisson. Its receipt survives defeat and any filing. Withholding the list leaves the Senate offer open until the case closes.

The Senate pays only on a win with no transmission and a quiet filing. The existing Suppress choice covers both paid suppression and routine File at zero cost. Selective and Publish acknowledge the investigation and disqualify the Senate. A zero bill still permits only File. Simulate each available filing with the same isolated day used at settlement. The preview includes the host score and the private reward. Filing is final.

Each receipt adds +2 (`FAVOUR`, shared with the other trials). The three tunable constants live in `battle/trial.rs`. Caisson is also the host. With no collateral, a successful investigation and a transmission give Caisson +10 + 2 = +12. Withdrawing after just the desk and a transmission gives −10 + 2 = −8. A clean win without sending, filed quietly, gives Caisson +10 and the Senate +2. The bulletin and reply carry no extra charges.

## Scope and verification

Tactical recording version 11 adds the trial and its send order. The state hash includes the desk position, transmission flag, evidence progress, departures and filing. Earlier recordings retain their hashes. The campaign journal stays at version 8. Ordinary investigations and generated campaign requests are unchanged.

The [playtest guide](../design/playtests/dry-ledger.md) gives the controls. Run `cargo test -p megacity-tactics --test dry_ledger` for four routes, including a zero-bill win and a failed investigation with a receipt. Run `cargo test -p sim --lib battle::trial` for refusal, AP and filing checks.
