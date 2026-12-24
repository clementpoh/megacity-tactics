# When they come to the office

The Bureau spends the campaign walking into other people's buildings. Once in a while somebody walks into yours, for something you chose to keep there. You know every room, because you paid for it.

Part of this page is playable and part of it is a proposal, and each section says which. [ADR 0017](../decisions/0017-headquarters-and-outposts.md) records the decisions. Every number is a placeholder.

## What you can play now

Choose **Raid on the office** under the title menu's playtests, or run `cargo run -- --section office`. Four new agents defend a fully restored office against five raiders who want the captive in Containment. It stands on its own, outside the campaign.

- **Your building is the map.** It has the nine rooms of the cutaway on three floors, with the street at the top. A restored wing has its furniture. A boarded one has loose timber. The squad knows the layout from the start, but still sees only the people in view.
- **They want one thing.** The mission panel says what it is and where it is now. **Next objective** moves the view there.
- **Taking it costs a turn.** A raider has to end a turn beside it. Then it is carried to the street door, and whoever has it runs instead of fighting.
- **You can get it back.** Put the carrier down and it drops there. An agent who gets beside it has it back, and the raiders leave.
- **How it ends.** You win when no raiders are left in the building. You lose when the prize reaches the street, or when nobody is left standing to defend.
- **It is your own house.** Damage costs no standing with anybody.

### How hard it is

`cargo run --release -p sim --example raid_trial -- 300` plays it with simple scripts that shoot at whoever they see. They never aim, kneel or guard, so a player should do better.

| Defenders (300 raids, 2026-12-24) | Office held | Captive taken at some point | Agents down in a raid |
| --- | ---: | ---: | ---: |
| Stay at their posts | 89% | 14% | 1.1 |
| Run to whatever the raiders want | 80% | 17% | 1.6 |
| Do nothing | 0% | 100% | 2.7 |

## What a raid can cost (agreed, not built)

Clement decided on 2026-12-24 that staff can die and rooms can be repaired.

| What happens in the fight | What it costs afterwards |
| --- | --- |
| They get what they came for | The captive or the papers are gone. What you already learned stays known |
| A room is wrecked | It closes until you pay half its price to repair it. Work in it waits and is not lost |
| A staff member dies | They are gone for good |

Proposed with it: a room counts as wrecked when a third of its fittings are, a repair takes one day, and a wounded staff member is off work for three days on full pay.

## What brings them (proposed, not built)

| You are holding | Who comes | What they want |
| --- | --- | --- |
| A gunman in Containment | The [gang or company](armed-groups.md) they belong to | Their colleague back |
| A living horror in Containment | Its own kind | To reach it, and anyone in the way |
| A finding that copies a faction's design, once standing with that faction is −6 or worse | A group hired by that faction | The papers in the Evidence office |

- **You get a warning.** A letter arrives the day before and says what they are after, but not who paid. Return, sell or put down the captive that day and nobody comes.
- **It stays rare.** Never before day 8, and at least 14 days apart. A Bureau that holds nothing is never raided.
- **You place your people.** Every ready agent can defend, up to six. Agents who are still recovering are in the Infirmary and have to be protected.

## Risks

- **Difficulty.** The squad starts in place, so defending may be easier than attacking.
- **It could discourage taking captives.** If players stop holding anyone to stay safe, raids are too common or too costly.

Back to the [design guide](README.md).
