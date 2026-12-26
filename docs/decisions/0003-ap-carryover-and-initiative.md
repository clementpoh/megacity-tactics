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

## Prototype values (provisional, 2026-12-11)

Chosen to get the battle running, not tuned. Each is one named constant in `crates/sim`:

- Base recovery is 4 AP at the start of each turn (`ap::TURN_AP`), capped at 6 (`ap::AP_CAP`). [Veteran training](0037-campaign-soldiers.md#veteran-ap-training) raises the personal cap to 7 then 8 and finally recovery to 5. The same cap applies to tonics and transfers.
- Move costs 1 AP per tile and only to an adjacent tile (`battle::MOVE_AP`); attack costs 2 AP (`battle::ATTACK_AP`) and deals 4 damage (`battle::ATTACK_DAMAGE`), range 1.
- Hits always land. No hit chance is modelled, because the design doc does not define one; this is the first thing to decide with playtesting. (Since 2026-12-15 a frontal blow hits 80% of the time and a flank always, [ADR 0019](0019-facing-and-sight-arcs.md).)
- A unit may delay once per round, including after spending AP. When it resumes, it keeps exactly its remaining AP. Turn-start effects, including burning and surface exposure, run once at the original start. An intervening knockdown can still prevent the unit from acting. This preserves the turn budget while allowing coordinated moves.
- Initiative ties break by unit id, so turn order is the same on every run.
- Civilians and the environment do not act yet; the one phase per round is not implemented. (Built since, [ADR 0008](0008-prototype-civilians-witnesses-and-standing.md) and [ADR 0010](0010-surfaces.md).)

### Enemy AI (provisional, 2026-12-11)

The design doc does not describe enemy behaviour, so the prototype uses the simplest deterministic policy (`crates/sim/src/enemy_ai.rs`):

- Attack an adjacent enemy if there is AP for it, lowest id first.
- Otherwise step one tile toward the nearest enemy while AP lasts. Distance ties go to the lower id; step ties go to east, south, west, north in that order.
- Stop as soon as the battle is decided; otherwise end the turn.
- No randomness and no pathfinding around obstacles: a unit blocked on every closer tile ends its turn. Pathfinding comes with line of sight.
- Amended 2026-12-11 (richer prototype map): the walls of the new prototype map trapped the greedy step, so each step now follows a shortest route to the target (`path::find_path`, around walls, units and civilians, and up stairs). The greedy step above is the fallback when no route exists. Enemies still do not avoid hazards, so they walk into fire and electrified water. (They now go round a hazard when there is another way, `HAZARD_DETOUR` in `enemy_ai.rs`.)
- Amended 2026-12-23 (armed people use cover, at Clement's request): a person with a gun who sees a target compares every cell within reach. Each is worth its hit chance plus the cover it gives against the most exposed angle, less 8 points for each AP of walking. The enemy walks to the best one, faces the target and spends the remaining AP on Standard shots. It ignores shots below `MIN_SHOT` (20%) and never walks up beside a target. With an agent in reach it fights hand to hand. With nowhere to shoot from it approaches as before. It only knows what it can see (ADR 0013). Creatures carry no guns, so they keep charging.
- Amended 2026-12-26 (at Clement's request): a person on a patrol who is beside an agent keeps striking while there is AP for another blow. Before this they struck once and ended the turn with the AP to strike again. Each blow does `battle::PERSON_DAMAGE` (2) instead of 4, so a full turn of two blows does what one blow did, before armour. The number was chosen to keep the difficulty about level ([trial](../design/playtests/campaign-results.md#people-who-keep-striking)). Creatures, a turned Window included, still strike once a turn for 4. What a person does to walls and props has not changed. Older dispatches keep the single heavy blow.
- Amended 2026-12-26 (people without guns use cover): a person without a gun who sees the squad no longer walks straight at the nearest agent. If they can reach someone this turn with the AP left to strike, they do, by the way with the fewest steps on a Guard they can see. Otherwise they stop at the best place in reach that is no farther from that agent: out of sight if there is one, or behind cover. Steps onto a Guard they can see count against a place, so they may hold still for a turn. With AP saved to the cap they have to come closer, so nobody waits forever. They know only what they can see (ADR 0013) and go back to the last place they saw someone (ADR 0038). Hired guards keep to their post, whoever runs a gang's errand keeps to that until it is done, and creatures keep charging. The scripted trials found no change in difficulty ([trial](../design/playtests/campaign-results.md#people-who-come-from-cover-to-cover)). Missions without the memory of ADR 0038, and dispatches from before the lighter blows, keep the straight approach.
