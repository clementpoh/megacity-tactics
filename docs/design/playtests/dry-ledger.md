# The Dry Ledger

[Design guide](../README.md) · [Compare trials](../campaign.md#standalone-playtests) · [Filing choices](#what-to-file) · [Rules and tests](../implemented.md#standalone-missions)

> **Caisson shift office** · The families are waiting for names. Send us the list from the upper desk.
>
> **Senate clerk** · Check both sites, keep the list in the tunnel and leave the inquiry out of the public bulletin.

From the city, open [Playtests](../../../README.md#playtests) with **Enter**. Use **7** to start, **8** for the desk or **9** to file after withholding the list.

Run `cargo run -- --section dry-ledger`. This standalone investigation leaves the campaign save alone.

## In the tunnels

Use **O** to cycle through the marked sites and exits. The gold site is on B26 and the blue shift desk is on B23. Either site can come first. Walk onto both to finish gathering evidence. The desk stays blue until you send the list, even if both sites have been checked.

At the desk, right-click the active agent and choose **Send list to Caisson** for 1 AP. Simply visiting costs no extra AP and keeps the list private. Sending earns Caisson +2 immediately and closes the Senate offer for good. You can still finish the investigation.

Stand on a mint exit and right-click the active agent to leave for free. Each departure is permanent. The case closes when nobody is left standing inside. Visit both sites and get at least one agent out to win.

## What to file

The standing preview includes Caisson's score as the host. Read the private reward separately from the cost of damage or a failed investigation.

| What happened | What you file | Private reward |
| --- | --- | --- |
| List sent, even on early withdrawal | Any available option | Caisson +2 |
| List withheld, investigation won | **1** Suppress or **1** File with a zero bill | Senate +2 |
| List withheld, investigation won | **2** Selective or **3** Publish | Neither |
| List withheld, investigation lost | Any available option | Neither |

After filing, read the public headline and the private reply. Try leaving after sending the list from the first site, then try finishing without sending it. Can you predict the two standings before you file?

Use **Esc** for the restart menu. Resume with `cargo run -- --resume-ledger playtests/<recording>.jsonl`. For a headless check use `--replay` with the same file.

See [ADR 0045](../../decisions/0045-dry-ledger.md) for the tunable values and [the implementation table](../implemented.md) for the tests. The scripted routes know the floor plan and use normal enemy turns. They verify the choices and their consequences. A human playtest is still needed to judge the trip back to the exits.
