# 0003: Action points with carryover, initiative order and delay turn

- Status: accepted
- Date: 2026-12-10

## Context

Options were XCOM-style two actions per turn, Phoenix Point's pool of about 4 action points, or Divinity: Original Sin 1's AP pool with carryover. The game relies on environmental interactions (throwing, interacting with objects, short moves), which need varied action costs.

## Decision

- Each unit has an AP pool (around 4 per turn as a starting point). Unspent AP carries over up to a cap.
- Units act individually in initiative order, interleaved with enemies and faction units.
- Every unit can delay its turn to act later in the round.
- Civilians and the environment act together in one phase per round.

## Reasons

- Varied AP costs suit environmental play; carryover lets players save up for a big turn.
- Initiative order is more dynamic and suits three-way fights with faction units.
- Delay turn restores coordinated squad plays.
- Batching civilians avoids long, tedious turn queues.

## Open

Pool size, recovery per turn and the carryover cap need tuning in the prototype.
