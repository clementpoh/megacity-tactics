# 0062. Continuity Charter

- Status: proposed. Playable campaign experiment. Costs, thresholds and mission variants are provisional.
- Date: 2026-12-26

## Context

Campaign journals reproduce earlier decisions. Introducing deadlines, bills or new turn effects into the middle of that history can invalidate orders, change casualties and prevent loading a save. The design also has several alternatives for the same event. We need a way to play an entire sequence and compare the consequences.

## Decision

Accepting the charter once in the city activates the [long campaign](../design/continuity-charter.md) from that order forward. The first version uses existing addresses, contracts and tactical recording machinery. Continue to offer the ordinary campaign and the authored standalone trials. A late signature skips past calendar events. Do not impose retroactive costs.

1. Use the three case boards as gates. Allow simultaneous checks only on distinct clues and threads. A booking occupies one district for today. It leaves the underlying call on its original clock. Only dispatch commits the warrant and only debrief determines mission results.
2. Use the day boundary for deadlines, recovery, study and production. Run the clock in the game client and journal a regular wait for each day. Never feed elapsed wall time into the simulation. Pause on news and on player input.
3. Keep career and exposure records by badge. A certified employee occupies one job at a time. Use section keys for rubble, building identity for infection and district identity for service and missing-person counts. Resolve spending against current offers.
4. Record a terminal outcome on a winning final contract or an expired emergency. The ending never depends on defeating the sleeper. The worker's appearance depends on the opening record.
5. Treat campaign costs and study effects in the guide as trial rules. The full designs in the earlier records remain the reference for features beyond this experiment.

## Persistence and alternatives

Campaign journal 83 adds a charter decision with a stable order key and a numeric subject. Signing, booking and spending replay through the same checks as live input. Tactical layouts include rule flags and the initial breach positions. Zero flags preserve pre-charter tactical hashes. Check the recorded deployment against the campaign on load. Persisting the UI timer or writing an independent copy of the economy would allow clocks or balances to diverge on resume.

Journal 82 introduced nine projects that also appeared in the charter draft. HQ remains the only place to commission S5, C9, C10, U7, U10, U11, H5, H8 and H10. The charter reads their completion from the existing research record, including projects finished before signing. Its 26 other orders run in parallel.

Expanding the existing starter roster globally would change old formations, relationship slots and recordings. Preserve the original squad unit of six. The [guide](../design/continuity-charter.md) records how the experiment differs from the longer-term roster and encounter designs.

## Review

Check the [rules ledger](../design/implemented.md) and replay tests. Play through a campaign without a laboratory, a campaign signed after Founding Day and a failed defence on the last affordable day. Check whether the intervention window and costs are legible before deciding which rules to retain.
