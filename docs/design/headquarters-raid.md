# When they come to the office

**[Continuity Charter · Districts, gear and support](continuity-charter.md#districts-gear-and-support)** — Support lets you rotate the defender pairs before a raid.

The Bureau spends the campaign walking into other people's buildings. Once in a while somebody walks into yours, for something you chose to keep there. You know every room, because you paid for it.

Raids happen in a campaign, and the fight is also playable on its own. [ADR 0017](../decisions/0017-headquarters-and-outposts.md#amendment-2026-12-24-raids-on-the-headquarters-built-partly-proposed) records which rules Clement chose and which are still proposals. Every number is a placeholder.

## What brings them

| You are holding | Who comes | What they want |
| --- | --- | --- |
| A gunman in Containment for two days or more | The [gang or company](armed-groups.md) they belong to | Their colleague back |
| A finding that copies a faction's design, once standing with that faction is −6 or worse | A group hired by that faction | The papers in the Evidence office |

- **You get a warning.** A letter arrives the day before and says what they are after, but not who paid. If the captive is gone by morning, nobody comes.
- **It stays rare.** The first letter comes on day 8 at the earliest, and there are 14 days between one raid and the next letter. A Bureau that holds nothing is never raided. A save from before raids starts them after the days already played.

## The day they come

The Hub shows **Raid today**. Finish orders on the warning day. Once the raiders arrive, defend the office or stand aside before hiring, building, studying, trading, dealing with Evenhand, handling captives or taking another case.

- **Defend the office** with up to six agents who are fit for duty. They start at fixed posts, with the gear they are issued.
- **Stand aside** and they take what they want. Nobody is hurt, nothing is broken and no time passes.

A raid pays no fee. It changes no standing, heat or secrecy, and no press comes.

## The fight

Choose **Raid on the office** under the title menu's playtests, or run `cargo run -- --section office`, to play it on its own. Four new agents defend a fully restored office against four raiders who want the captive in Containment.

- **Your building is the map.** It has the nine rooms of the cutaway on three floors, with the street at the top. A restored wing has its furniture. A boarded one has loose timber. The squad knows the layout from the start, but still sees only the people in view.
- **They want one thing.** The mission panel says what it is and where it is now. **Next objective** moves the view there.
- **Every group plays it the same way.** Even [Quiet Hours](armed-groups.md#quiet-hours), who normally hold their ground, go for the prize.
- **Taking it costs a turn.** A raider has to end a turn beside it. Then it is carried to the street door, and whoever has it runs instead of fighting.
- **You can get it back.** Put the carrier down and it drops there. An agent who gets beside it has it back, and the raiders leave.
- **How it ends.** You win when no raiders are left in the building. You lose when the prize reaches the street, or when nobody is left standing to defend.
- **It is your own house.** Damage costs no standing with anybody.

## What a raid can cost

| What happens in the fight | What it costs afterwards |
| --- | --- |
| They get what they came for | The captive is gone, or the papers are and the finding can no longer be traded. What you already learned stays known |
| They break into the cells | Containment is wrecked, even if you win the captive back |
| A room is wrecked | It closes until you pay half its price to repair it, which takes a day. Projects, laboratory studies and live observations pause even on their last day. They resume after the repair day. Captives already in the cells stay there |
| A staff member is wounded | They are off work for three days on full pay |
| A staff member dies | They are gone for good |

On the headquarters tour, a striped cordon and a red lamp mark a wrecked room. Look for the collapsed bunk in Quarters, the broken bench in the Workshop or Laboratory and the shattered tanks in Containment. The damage stays visible while the crew works. The fittings return when the room reopens.

A room counts as wrecked when a third of its fittings are destroyed. Raiders smash the glass of the cells to get a captive out. In 1,800 scripted raids nothing else wrecked a room, so in practice this means Containment, unless you use explosives indoors.

## How hard it is

`cargo run --release -p sim --example raid_trial -- 300` plays the standalone raid with simple scripts that shoot at whoever they see. They never aim, kneel or guard, so a player should do better. Every raid has four new agents with vests and three staff at their desks. "House kit" is what a Caisson patrol carries on day 8, and "full kit" is what it carries from day 14.

| Raiders | Defenders (300 raids, 2026-12-25) | Office held | Cells broken into | Agents down in a raid | Staff killed in a raid |
| --- | --- | ---: | ---: | ---: | ---: |
| House kit | Stay at their posts | 237 / 300 = 79% | 21% | 1.2 | 0.03 |
| House kit | Run to whatever the raiders want | 243 / 300 = 81% | 2% | 1.1 | 0.01 |
| House kit | Do nothing | 0% | 100% | 2.3 | 0.02 |
| Full kit | Stay at their posts | 224 / 300 = 75% | 26% | 1.1 | 0.73 |
| Full kit | Run to whatever the raiders want | 224 / 300 = 75% | 3% | 1.3 | 0.00 |
| Full kit | Do nothing | 0% | 100% | 2.2 | 0.41 |

An earlier figure of 80 to 89% was measured against raiders who carried only one pistol between them. With a real patrol's kit five of them were too many for four new agents, so there are now four.

[Scripted campaigns](playtests/campaign-results.md#raids-on-the-office-on-2026-12-24) seldom hold a captive, so they say little about how often raids come or what they cost over a campaign.

## Charter defence

- **Specimen recovery.** After two days a held horror can draw Quiet Hours on Amarant business with two Windows. The usual warning and cooldown apply. The prisoner can be lost as in an ordinary raid.
- **Posts.** Choose the floor of the first pair in Support before the alarm. The next pairs rotate through the other floors. The six individual posts remain fixed.
- **Infirmary.** Up to six recovering field agents appear in the ward as civilians. Courses, isolation and reclamation are excluded. A new injury adds three days. Death is permanent. The list is fixed at deployment, before the defending squad can take casualties.

## Risks

- **It could discourage taking captives.** If players stop holding anyone to stay safe, raids are too common or too costly.
- **Losing staff may feel arbitrary.** Against full kit, holding the posts loses about one staff member in four. Meeting the raiders at the cells loses almost none, but nothing on screen says so.

Back to the [design guide](README.md).
