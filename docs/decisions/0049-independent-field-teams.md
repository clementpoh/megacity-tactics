# 0049. Independent field teams

- Date: 2026-12-22
- Status: Accepted direction. Deployment, morale and standing values are provisional for the first trial.

## Why

In the [Glasshouse evacuation](../design/policing.md#the-glasshouse-evacuation), Pax owes a duty to its client and House Amarant has a duty to its employees. The player should be able to see those obligations change the rescue without having to negotiate at dispatch.

## Decision

- Preserve [one outside assignment](0034-section-operations.md). Pax supplies two autonomous officers when it wins that assignment. Amarant posts two security staff near its employees at its own Glasshouse and Laboratory when two clear posts are available. They can appear together. Visiting medics, engineers, reporters and other civilian workers retain their civilian rules.
- Each responder has a faction, a place in initiative and a post. The simulation plays these turns automatically. The squad and responders are friendly to one another. Neither grants the other vision. Adversaries pursue the Bureau and can endanger responders through events on the map. Only Bureau personnel and enemies decide who holds the field. Responders never count as civilians.
- Each pair shares one assignment, cooperation level and progress record. Start at 8 HP and initiative 2. Pay normal movement costs and one AP to direct a standing bystander from an adjacent cell. Keep to the same floor and avoid hazardous surfaces, exits and objective points. Return to post after one order. A civilian still has to walk to an exit.
- Apply [Pax coverage](0042-tiered-policing.md) to the outside pair. On a paid evacuation with a listed occupant the team starts immediately. Otherwise it watches the entrance until a Bureau evacuation order. An open team prefers the listed occupant, then public bystanders, then other eligible people. Leave employees assigned to site security to their own team.
- Amarant shelters employees until the Bureau gives its first evacuation order, then directs one employee to safety. Its posts must preserve access through the gallery. An open team can help an unlisted public bystander on the same floor if no eligible employee remains. Both teams leave the Bureau rescue subject C20 and any visiting workers alone.
- A missing partner, a member at half health or less, or a visible enemy within two tiles ends unfinished work for the pair. Survivors return to their posts if a route is open. A surviving responder who saw a horror counts once as a faction witness. Neither witnessing nor standing down counts as a civilian casualty.
- Report progress and losses per employer. Each lost member costs one standing with that employer, independently of the contract result and the host settlement. At the existing hostile threshold (−6), the next team limits help to its own assignment. A reserved Pax pair still honours a paid evacuation. A reserved Amarant pair helps only its employees.
- Version 20 journals retain the campaign seed introduced in version 19 and freeze the number of ordinary days under earlier team rules, including an active attempt and excluding the opening. Keep the earlier coverage boundary separately. Version 21 recordings capture cooperation for visitor and host. Preserve earlier starts, commands and hashes.

## Trial limits

This tests independent movement, protection, withdrawal to post, reporting and cooperation. A pair does not take orders from the player. Additional combat behaviour, inter-faction conflict and individual negotiations remain outside this trial.
