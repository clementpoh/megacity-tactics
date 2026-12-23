# Knack catalogue

[Design guide](README.md) · [Progression](soldiers.md) · [Playable knacks](#playable) · [Proposals](#proposed)

Open **B → Knacks** at headquarters to see each agent’s progress. Returning agents keep the first three knacks they earn. Each takes effect automatically on the next deployment. See [soldier progression](soldiers.md#knacks-phase-4b) for credit, restarts and the last slot.

## Playable

| Knack | Career milestone | Effect |
| --- | --- | --- |
| Quickdraw | 6 direct Quick hits | The first Quick each activation costs 0.5 AP less. A miss uses the discount. Delaying preserves whether it was used. |
| Sentinel | 4 direct Guard hits | One Guard order allows two reactions on separate qualifying steps. A miss uses one reaction. |
| Medic | 3 successful stabilisations | The usual 2 AP rescue immediately revives the patient at 1 HP. Recovery still takes two days. |
| Usher | 6 civilians reach exits on this agent’s orders | An adjacent evacuation order for 1 AP also reaches civilians the agent can see within two cells on the same floor. Press and people already evacuating are excluded. |
| Spotter | 6 spotting assists | Mark new contacts automatically. Allies gain 10 percentage points on eligible shots. A lost contact leaves its last observed cell marked. |
| Deadeye | 6 direct Aimed hits | Halve the Aimed cover penalty from 20 to 10 or 40 to 20 percentage points. |
| Anatomist | 2 direct Aimed hits on exposed, working Stoker heat organs | Standard hits can also disable an exposed organ. |

Each symbol appears beside the name at headquarters and in relevant tactical previews. Quickdraw uses a bolt, Sentinel a shield, Medic a cross, Usher an exit arrow, Spotter an eye, Deadeye an Aimed target over cover and Anatomist a heart with a pulse.

An exposed organ counts once, including when the hit defeats the Stoker. The same hit also counts toward Deadeye if a slot remains. If both milestones would fill the last slot, Anatomist takes it. [Research](research.md#heat-organ-study) gives everyone early discovery. Each agent still earns Anatomist individually.

A spotting assist goes to the first agent who sees an enemy if a teammate damages it by the end of the next round. Each enemy counts once. The mark expires when the scout next activates in a later round. Try it in the [Stoker study](enemies.md#stoker-field-study).

[ADR 0037](../decisions/0037-campaign-soldiers.md) records the rules. The simulation defines the [milestones and slot limit](../../crates/sim/src/soldiers/knacks.rs).

## Proposed

These examples come from [ADR 0029](../decisions/0029-soldier-progression.md). The milestones are provisional.

| Knack | Suggested milestone | Proposed effect | Open question |
| --- | --- | --- | --- |
| Breacher | 3 uses of a breaching charge | Limit damage to the selected map part. | How should this interact with embedded city systems? |
| Quiet hands | 3 captives restrained | Gain a non-lethal takedown against an unaware enemy. | Which enemies can be taken captive? |

## Early ideas

The shared knack idea explores whether two agents could earn an ability together. How it would count toward each agent’s three slots is open.
