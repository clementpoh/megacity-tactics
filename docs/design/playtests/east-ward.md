# East Ward — The missing night shift

[Design guide](../README.md) · [Compare trials](../campaign.md#standalone-playtests) · [Evidence proposal](../evidence.md) · [Rules and tests](../implemented.md#standalone-missions)

Three people failed to clock out. You have one confirmed survivor, the charge nurse. Amarant wants the patient register back sealed. Panorama wants the entries for the night shift. Two missing contractors give you a reason to check the sign-in sheet at reception.

From the city, open [Playtests](../../../README.md#playtests) with **Enter**. Use **1** to start, **2** for the return chute, **3** for the terminal or **4** to file after the leak.

Run `cargo run -- --section east-ward`. This standalone hospital uses the same map each time and leaves campaign saves alone.

1. Press **O** to cycle the markers. Find the **gold nurse** on the middle floor. Give the usual evacuation order from any adjacent tile, diagonals included. Keep the route clear until the nurse is safe. If she collapses, use **Stabilise** within melee reach for 2 AP. You can also pull her clear or pick her up. Hand her over on an exit or leave with her. If she dies, the rescue fails. You can still extract the squad and file the report.
2. You can leave now, send someone upstairs or split up earlier. The **white register** starts in the top-floor archive. The **blue stations** are the return chute on the middle floor and the terminal at reception on the entry floor. Visiting reception reveals the sign-in sheet.
3. Stand on a marker and right-click the active agent to open the action menu. With the keyboard, use **Enter** to open the cursor and **Enter** on the agent for actions. Confirm the order. Collecting, returning or transmitting costs **1 AP each**.
4. Leave individually from **mint exits** on the entry floor. Departure costs **0 AP** and is permanent. Once nobody is left standing inside, you need the nurse and at least one agent out to win.
5. Compare the proposed bulletins and morning balances. Use **1** to suppress, **2** for selective disclosure or **3** to publish. If there's no bill, use **1** to file. Read the morning edition and the private reply.

## What to try

| Route | What to check |
| --- | --- |
| Rescue only | Can you tell when the nurse is safe and leave without taking a side? |
| Sealed return | Amarant gets the original and +2 standing in addition to the host result. Was it worth the detour? |
| Send a copy, then suppress | Panorama gets +2. Compare what the Bureau says with what Panorama can print. The carrier can still leave with the opened original. |
| Keep it sealed | Leave with the register. The Bureau keeps it, neither faction gets a receipt and no further investigation runs in this trial. |
| Withdraw early | A receipt still counts if the nurse is inside when the last agent leaves. Does the warning make that outcome clear? |

Use **Esc** to restart. To continue an attempt, run `cargo run -- --resume-ward playtests/<recording>.jsonl`. To check it headlessly, use `cargo run -- --replay playtests/<recording>.jsonl`.

The [decision record](../../decisions/0043-east-ward-trial.md) covers the tunable values, loss of the carrier and settlement. Run `cargo test -p megacity-tactics --test east_ward` to check the four rescue routes and early withdrawal. The driver knows the floor plan and plays against normal enemy turns. A human playtest still needs to establish whether players understand both offers and feel a reason to stay.
