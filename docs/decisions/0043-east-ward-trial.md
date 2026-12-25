# 0043: East Ward and the missing night shift

- Status: Implemented for playtesting.
- Date: 2026-12-21

## Question

Once the nurse is safe, will the player risk another trip upstairs for someone else's version of the story? Keep the same people, terrain and starting conditions across attempts. The ordinary six [contracts](0034-section-operations.md) still end on their usual objectives.

## Dispatch

The [Playtests menu](../../README.md#playtests), `--section east-ward` and its recordings opt in. Use the front of `lot-0-3-Hospital`, city seed 1 and mission seed 17. House Amarant has asked for help. Four agents enter with a live civilian crowd, the normal press clock and a Silt in water at (6, 12, 0). Witnesses and their costs come from the simulation. The paper exercise's round and witness count are not fixed events.

The charge nurse C20 is the sole rescue target. Amarant denies that contractors entered. Visiting reception reveals two Caisson signatures. They establish that the contractors arrived. Their fate remains unknown. Reading the sheet is free and does not decide custody or eligibility for a reward.

## Leaving

An active agent on an exit can leave for free by explicit order. An agent who leaves cannot return. The nurse must actually reach safety. The squad can keep working afterwards, even with no enemies left. Close the case when no standing agent remains inside. Success requires the nurse and at least one agent out. A last departure before the nurse leaves fails the rescue. A person still inside is last seen there.

## Custody and receipts

Use local zero-based grid coordinates. The acting agent must stand on the cell and confirm the order. Walking over a marker never transfers a document.

| Place | Order | Result |
| --- | --- | --- |
| Archive (10, 11, 2) or dropped original | Collect | The agent carries the original in its current condition. |
| Chute (11, 10, 1) | Return sealed | Amarant takes the original and issues a receipt. |
| Reception (12, 2, 0) | Transmit | Panorama receives a copy. The carrier keeps the opened original. |
| Any exit | Leave carrying the register | The Bureau secures the original. No further handover is possible. |

Only the carrier can return or transmit. A lost carrier drops the original. A second agent can recover it. Neither dropping it nor recovering it restores the seal. There is at most one receipt. It survives withdrawal, loss of the carrier and failure of the rescue. Leaving the original behind or keeping it sealed earns no favour. No automatic field recovery, later investigation or roster progression is part of this trial.

The tunable values in `battle/ward.rs` are `REGISTER_AP` (1 AP per collection, return or transmission) and `START_HEAT` (5 district heat). All three trials use the tunable `FAVOUR` in `battle/trial.rs` (+2 standing once with the issuer). The receipt is separate from the host's rescue and damage score. For example, a requested rescue worth +10 with no damage and a sealed return gives Amarant +10 + 2 = +12. A failed rescue with no damage and a transmission gives Amarant −10 and Panorama +2.

## Filing and the morning edition

Preview each available filing by settling a fresh, isolated day with the existing [mission accounting](0035-mission-consequences.md) and [campaign pressure](0038-campaign-pressure.md). The trial starts with 200 funds, 100 secrecy and no competing calls. Apply the receipt before advancing the day. Include the 10 grant, 20 on victory, compensation, filing cost, secrecy and any fallout before showing morning figures.

| Filing | Cost against the full bill | Extra heat | Official account |
| --- | --- | --- | --- |
| Suppress | Full | 0 | A lift fault |
| Selective | Half rounded up | 1 | A ward incident and any confirmed rescue |
| Publish | 0 | 3 | Confirmed testimony or injuries and any confirmed rescue |

With a zero bill, offer only File and give a routine notice. Filing commits once. A copy lets Panorama report on the entries even after suppression. Otherwise the morning edition reports the sealed return or the missing workers. The headline and private reply add no second charge. Nothing is written into a campaign slot.

Version 10 shares departure and filing commands with [The Last Tram](0044-last-tram.md) and accepts the earlier hospital recordings. Tactical recording version 9 identifies the trial and records custody orders, departures and filing. Replaying the commands rebuilds the clue, seal, receipt, extracted agents and outcome. Resuming starts a new recording. See the [playtest guide](../design/playtests/east-ward.md).
