# 0037. Campaign soldiers

- Status: accepted for the prototype
- Date: 2026-12-20

## Why keep a roster?

A mission can finish with the Bureau ahead politically and short of people for tomorrow. An agent's identity must survive a change of deployment slot, a restart and a save. This implements the squad rescue rules in [0027](0027-unconscious-bleeding-out-and-captives.md) and the first two growth paths in [0029](0029-soldier-progression.md).

## Decision

The campaign owns the roster in joining order. Mara, Ivo, Nell and Sol start ready. Headquarters offers the next green recruit. A hire costs funding immediately and spends no day. The candidate advances after hiring, and the daily rotation skips unclaimed earlier candidates. Names are placeholders. A permanent service ID distinguishes names when the pool repeats.

Launch takes the first ready agents up to field strength. One ready agent is enough. A refusal leaves the incident, clock and seed intact. Replacements can deploy immediately. A ready starter returning from recovery regains their place in joining order. There is no room prerequisite for hiring, so a wiped team can rebuild from daily grants. [ADR 0038](0038-campaign-pressure.md) also lets a wiped team with less than 40 accept a Senate recruit in return for standing and the next victory payment.

A lethal hit drops a deployed agent to zero HP, clears AP and Watch, and ends their current activation if active. The body holds its cell. A down agent cannot see, hold the seal, visit an objective or keep a battle running. Enemies seek standing agents. Further lethal damage, including continued burning, kills a down agent. Adjacent rescue uses the same open-corner rule as melee. Stabilising switches the timer to unconsciousness. The agent stands at the end of the last skipped activation and acts on their next turn.

A win brings down agents home. A defeat loses them. A standing survivor returns even if a contract fails. Everyone brought home after going down needs recovery, including an agent who woke during the mission. Death permanently removes a soldier. Other survivors are ready next day. HP resets at deployment.

Only a completed debrief awards growth, exactly once. Surviving deployed agents gain toughness. Ranged hits that damage standing enemies count toward aim, including reactions and stray hits on enemies. Melee, misses and damage to friends, civilians or property give no credit. One unpaired hit carries forward until the mission or career cap is reached. Extra hits at the cap are discarded. Aim enters the preview and roll before the final probability clamp. AP and initiative are unchanged.

## Phase 4A. Mode proficiency

Credit the agent who directly damages a standing enemy with Quick, Aimed or a Guard reaction. Each such hit adds one percentage point to that mode only, subject to independent mission and career limits. Crediting the intended hit rewards the chosen action. A stray keeps the existing Aim rule. Standard has no separate proficiency. The same debrief that awards Aim settles proficiency for returning agents and discards excess credit.

The preview and roll use the current deployment's bonuses. They add the matching proficiency before the final clamp. Cost, damage, miss resolution, reaction penalty and initiative are unchanged. The roster shows the three individual totals and the report shows each increase and the resulting total.

## Prototype values

All values live in [soldiers.rs](../../crates/sim/src/soldiers.rs) except starting HP in [prototype_map.rs](../../crates/sim/src/prototype_map.rs).

| Constant | Value | Meaning |
| --- | ---: | --- |
| FIELD_SIZE | 4 | Starting agents and deployment limit |
| ROSTER_LIMIT | 6 | Total places including recovering agents |
| RECRUIT_COST | 40 | Funding per hire |
| BLEED_OUT_TURNS | 3 | Own skipped turns before death |
| STABILISE_AP | 2 | Cost paid by the rescuer |
| WAKE_TURNS | 3 | Own skipped turns after rescue |
| WAKE_HP | 1 | HP on waking |
| RECOVERY_DAYS | 2 | Full city days missed after returning wounded |
| AIM_HITS_PER_POINT | 2 | Hits for one percentage point |
| AIM_PER_MISSION | 4 | Maximum gain per sortie |
| AIM_CAP | 30 | Maximum aim bonus |
| PROFICIENCY_PER_MISSION | 2 | Maximum percentage points gained per mode in one mission |
| PROFICIENCY_CAP | 10 | Maximum percentage points per mode over an agent's career |
| TOUGHNESS_CAP | 10 | Extra HP at one per survival, for 10 + 10 = 20 HP |

## Replay and scope

Campaign journal v6 records whether each staffed attempt tracks proficiency. Replaying the decisions rebuilds the roster. Tactical recording v7 stores the starting Quick, Aimed and Guard values with each agent. The state hash covers the starting bonuses, pending mode credit, identity, growth, general hit credit, wounds and countdowns. Staffed v5 campaign attempts and v6 tactical recordings keep their original hashes and growth rules. New dispatches after an upgrade earn proficiency. A restart repeats the original deployment.

Compatible older attempts keep anonymous units and do not grant retroactive growth or losses. A successful load upgrades the journal on save. Standalone section previews still use anonymous squads. [ADR 0028](0028-rules-consistency-fixes.md#implementation-status) records civilian HP and first aid. Captives, non-lethal actions, reflex progression, backgrounds, knacks and training remain separate proposals.
