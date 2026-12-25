# 0052: Kneeling

- Status: accepted, built
- Date: 2026-12-23

Numbers in this record are tunable placeholders. Changing one needs no new ADR.

## Context

Clement, 2026-12-23: "xcom apocalypse had kneeling and crawling, what do you think?" He agreed to a draft of a kneeling rule. On 2026-12-24 he accepted it as recommended and asked for it to be built: melee always hits a kneeling agent, and only agents kneel for now.

Cover is automatic (ADR 0040): it depends on what stands between shooter and target, and an idle agent beside cover crouches as a visual cue with no effect. Until human patrols carry guns, nothing shoots at the squad, so a smaller target has no value. The pistol on section patrols is the condition for building this.

## Options

1. **No postures.** Cover stays the only protection. Simple, but an agent caught in the open has nothing to do about it.
2. **Kneeling only** (recommended). One button, one trade: steadier and smaller, but slow to leave and easy to hit up close.
3. **Kneeling and crawling, as in Apocalypse.** Crawling mostly protects someone crossing open ground under fire. It needs its own movement costs, sight height and animation. Sections are 24 cells wide with cover in most rooms, so it would rarely be the best choice. Revisit it if sneaking becomes a goal.
4. **Free automatic kneeling when standing still.** No decision to make, so it only changes the numbers for everyone.

## Decision

**Kneel** is a command for a standing agent. An agent with the Steady knack kneels and stands for free ([0037](0037-campaign-soldiers.md#a-second-set-of-knacks-2026-12-25)). It costs `KNEEL_AP` (1). The agent stays down between turns until they stand.

| While kneeling | Effect |
| --- | --- |
| The agent's own shots, Guard included | +10 to hit |
| Shots at the agent from two or more cells away | −15 to hit, added to cover |
| Melee against the agent | Always lands, as if from a flank |
| Walking and climbing | The agent stands up first, as part of the order |
| Shoving, pulling, carrying or setting down | Refused until the agent stands |

- **Standing costs half an AP.** An order to walk includes it, and the route preview shows the total.
- **Turning still costs half an AP.** Sight, facing and range do not change, and neither does which part counts as cover.
- **Being shoved, thrown or knocked down ends it.** The agent is then prone and rises under ADR 0009.
- **A kneeling agent keeps Guard.** Kneel first, then Guard.
- **Only agents kneel in the first version.** Armed enemies can learn it once we know it is fun. Creatures never do.

### What the numbers do

| Case | Standing | Kneeling |
| --- | ---: | ---: |
| Carbine, Standard, open target within 5 cells | 75 | 75 + 10 = 85 |
| The same shot from Guard | 75 − 15 = 60 | 60 + 10 = 70 |
| Pistol at the agent, in the open, within 3 cells | 70 | 70 − 15 = 55 |
| Pistol at the agent behind half cover | 70 − 20 = 50 | 50 − 15 = 35 |
| Pistol at the agent behind full cover | 70 − 40 = 30 | 30 − 15 = 15 |

Kneeling is a way to hold a position, not a way to deal more damage. Over four turns (16 AP) a standing agent fires 8 shots for 8 × 0.75 × 4 = 24 expected damage. One who kneels first has 15 AP, so 7 shots for 7 × 0.85 × 4 = 23.8 and 1 AP left over. Before that point standing deals more.

## Showing it

- Kneeling needs a pose nobody can confuse with the automatic crouch: one knee on the floor, weapon shouldered. The crouch beside cover stays a shallow hunch.
- Add a **Kneeling** state tag beside the health pips, and "Kneeling" as its own line in the agent's shot breakdown. The game has no forecast of enemy shots, so the button's hint states the −15. Add a matching line for the target when enemies can kneel.
- Put Kneel and Stand on one key, because an agent can only do one of them.

## Consequences

- The melee penalty is what makes this a decision. Creatures charge, so kneeling in front of a Silt or a Vatborn is a mistake, and kneeling against a gunman is sensible.
- Two postures that look alike would teach the wrong rule. If a playtest shows players reading the automatic crouch as kneeling, drop the crouch.
- Kneeling becomes a command in the mission journal and part of the state hash. Earlier recordings never contain it.
- The strongest use is kneel, then Guard, behind cover. Watch whether that becomes the answer to every fight. If it does, raise the cost to stand before lowering the bonus.
