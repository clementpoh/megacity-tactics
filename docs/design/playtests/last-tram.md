# The Last Tram

[Design guide](../README.md) · [Compare trials](../campaign.md#standalone-playtests) · [Evacuation rules](../tactical.md#section-objectives) · [Rules and tests](../implemented.md#standalone-missions)

The Market owner wants three people out of the South arcade. A maintenance worker is still upstairs, and a crew from Panorama is on its way once the disruption attracts enough attention.

> **Caisson dispatch** · Mira Vey missed the last check-in. Someone saw her by the upper walkway. Let us know when she's clear.
>
> **Senate duty desk** · Get three people off the concourse before the cameras get there.

From the city, open [Playtests](../../../README.md#playtests) with **Enter**. Use **5** to start or **6** for the final agent at the exit while Mira is still inside.

Run `cargo run -- --section last-tram`. This standalone case leaves campaign saves alone.

## How to play

Try **6** for the decision at the exit. Press **Enter** three times to inspect the last departure. The warning should show a won evacuation with Mira still inside. **Esc** keeps the agent in play. Try carrying a downed colleague out, or clear the section and recover the field from the active agent’s menu.

- Use **O** to cycle between Mira (C20, gold) and the four exits (mint). Give an evacuation order from a tile directly beside a civilian. Keep the way clear. Someone still walking to an exit is still inside.
- If Mira collapses, move beside her and use **Stabilise** for 2 AP before she bleeds out. You can also pull her clear or pick her up. Hand her over on an exit or leave with her. If she dies, Caisson’s request closes. You can still evacuate three other people and earn the Senate receipt.
- Watch the count and press clock. The Senate pays +2 standing for three people out before the crew enters. Caisson pays +2 for Mira, whenever she gets out. Mira can count towards the three. Both receipts can be earned in one run.
- After three departures, decide whether to stay. Stand on an exit and right-click the active agent to leave for 0 AP. Review the passenger, the people still inside and any unfinished requests before confirming. Each departure is permanent. Esc cancels without spending time. Keep at least one agent inside until everyone you mean to save is out.
- The last agent leaving or being lost closes the case. You win if at least three bystanders and one agent got out. A receipt survives a failed evacuation.
- At debrief, compare the funding, heat and secrecy previews. Press **1** to suppress, **2** for selective disclosure or **3** to publish. When there is nothing to suppress, **1** files the routine report. Read the headline and private reply.

Press **Esc**, select **Restart mission** and confirm. Resume with `cargo run -- --resume-tram playtests/<recording>.jsonl`. Use `--replay` instead for headless playback.

## What to look for

Try leaving as soon as the third shopper reaches safety, then replay the same dispatch with one agent upstairs. Can you tell whether Mira is still moving, who has already paid and what the final departure will cost? Would you split the squad before seeing the first threat?

The [decision record](../../decisions/0044-last-tram.md) covers the timing and tunable values. The scripted test `cargo test -p megacity-tactics --test last_tram` uses full map knowledge and normal enemy turns. It exercises five routes, including withdrawal and a rescue after the press arrives. Human playtesting is still needed.
