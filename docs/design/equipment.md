# Equipment

Provisional (ADR 0024, accepted by Clement 2026-12-17). How weapons, armour and items work in a fight and how they move between the city and the battle. Builds on ranged combat (ADR 0023, proposed), enemy gear and procurement (ADR 0022, proposed, see [Enemy gear](enemies.md#enemy-gear)) and the research web (ADR 0016). Every number here is a tunable placeholder.

## Principles

- **Loadout is a political choice.** Each gear family belongs to a faction (see [Research structure](story.md#research-structure)), so what a soldier carries says whom the agency depends on.
- **Every item adds a verb.** Gear that only adds damage is stat escalation, which [Fun to the end](story.md#fun-to-the-end) rules out. A better number may come with a new verb, never alone.
- **No inventory busywork.** No weight tables and no item tetris. Ammunition is counted in magazines, not rounds. Loadouts persist and refill themselves from the armoury.
- **The city pays for what the fight uses.** Matter is scarce, so worn armour, spent charges and lost guns cost the agency money and dependence after the mission.

## In the fight

**Six slots per soldier**

Clement chose on 2026-12-15 one secondary slot that holds either a sidearm or a melee weapon, so the two compete. On 2026-12-17 he added a backpack slot for equipment.

| Slot | Holds | Notes |
| --- | --- | --- |
| Main weapon | One gun | Sets shot AP, damage, accuracy and ranges (ADR 0023) |
| Secondary | A sidearm (pistol class) or a melee weapon (knife, baton, tool) | A sidearm is the backup when the main weapon is empty (main game). A melee weapon sets the melee attack's AP, damage and any verb. |
| Armour | One armour | Ablative points and a move cost (below) |
| Belt 1, Belt 2 | One use each, or 2 spare magazines | Grenades, charges, kits, spare magazines (main game). A heavy weapon also takes Belt 2. |
| Backpack | One piece of equipment | Something a soldier wears rather than throws: a jetpack, a field medical pack, a cell pack, a jammer, a cordon kit. Not a bag of extra items. |

There is no weight. Bulk is paid in three ways only: heavy armour makes each step cost more AP, a heavy weapon takes a belt slot, and a heavy backpack makes each step cost more AP, the same way heavy armour does.

**The backpack is equipment, not storage.** It holds one piece of gear that gives the soldier a verb or a standing effect, never more items to carry. Examples, all later than the prototype and each needing its own rule when built:

- **Jetpack:** jump up or down a level, or across a gap, for AP. Flying is not covered by movement today (ADR 0007), and Murmurations need flying too (enemies.md), so the two could share one rule for leaving the ground (Murmurations also pass walls; a jetpack would not). Burns Wellspring charge, so it is rationed in the Dimming.
- **Field medical pack** (Amarant): heal an adjacent unit, a few uses per mission.
- **Cell pack** (Pax energy kit): recharge one energy magazine in the field.
- **Jammer** (Panorama): hide the squad from drones and the press crew's cameras within a radius.
- **Cordon kit** (the agency's own research): place barriers that block civilians' sight lines.
- **Ammo pack:** holds 4 spare magazines, for a soldier who has to keep shooting. This is the one storage item, and it costs the backpack slot.

Backpacks can be picked up from the dead like any item. The prototype has no backpack items, so the slot stays empty there.

**No swapping.** Every attack names the weapon it uses, and costs that weapon's AP. There is no draw or holster action. Going on watch names the gun that will fire. Swapping would be a tax on a choice the player has already made by filling the slot.

**Melee** keeps ADR 0019's rules (base hit 100, flank bonus). A melee weapon in the secondary slot sets its damage and AP, so the current melee attack becomes a knife. A soldier carrying a sidearm instead still has an unarmed strike. Melee weapons never use ammunition. Later melee weapons add verbs: a stun baton knocks down (ADR 0009) for taking captives, a Caisson breaching tool damages walls and props in melee.

**Melee is quiet.** Only shots and explosions raise gunfire scrutiny (ADR 0023), so a fight settled in melee adds none. That is the trade for the secondary slot: a sidearm keeps a soldier shooting when the main weapon is empty, a melee weapon keeps a fight out of the news. Melee is not a horror event, so it makes no witnesses either way; what is seen being killed still might.

**Creatures have no slots.** Creatures escalate by kind, not gear (ADR 0018, 0022), so a Silt's or a turned Window's own attack belongs to its kind and is unchanged. The one exception is a Window that carried gear as a person: civilians can carry a loadout, and a Window keeps it when it turns, uses it badly (an aim penalty, no cover, no watch, no reloading, reckless with explosives) and never picks anything up (ADR 0021, amended 2026-12-17). What a civilian carries is visible; whether it is a Window is not.

**Armour wears down**

- Armour has points that soak damage before HP does. A hit spends armour points first, then HP. Armour does not come back during the mission.
- The UX draft's health pips gain a grey armour row above the red HP row, so the player sees the vest wear down.
- Heavier armour costs movement, not AP: a plate step costs 5 units instead of 4 (diagonal 7 instead of 6), out of 4 units per AP.
- After the mission, worn armour is repaired in the workshop for funding and time. In a matter-poor city that is a real cost.
- **No location damage.** No head, arm or leg hits, so health stays as pips and the body diagram stays out of the UI. Effects that would come from a location hit (slowed, disarmed) come from specific weapons as statuses instead.

**Belt items are used up**

- **Throwing** lands exactly on a visible cell in range; no roll and no scatter. The area does the uncertain part: it reaches whatever is in it, including walls, mains, civilians and the squad.
- **Placed charges** go on an adjacent wall or prop and go off at the start of the placer's next turn, so the squad can step clear.
- **Explosions count as gunfire** for scrutiny (once per round, ADR 0023). What they break counts as collateral and can burst systems as usual.
- Explosions are not horror events, so they make no witnesses; civilians in the blast flee.

**Ammunition**

Clement, 2026-12-15: keep it simple for the prototype, not necessarily for the main game. Proposed for the main game:

- **Every gun has a magazine** of a fixed number of shots and starts the mission loaded. Each shot, watch shots included, uses one. A gun with an empty magazine cannot shoot or go on watch; melee is still available.
- **Reloading costs 1 AP** and uses a spare magazine.
- **Spare magazines take a belt slot.** One belt slot holds 2 spares of one gun's type. So the trade is real: a second spare slot means one fewer grenade or charge. An ammo pack in the backpack slot holds more, at the cost of every other backpack.
- **Energy weapons use the same rule with a scarcer magazine:** a Wellspring cell. Cells are licensed, metered and recharged at headquarters between missions, the Wellspring can throttle recharges when standing drops, and none recharge during the Dimming, so an expedition rations them. Ballistic magazines are cheap and bought from the arms manufacturer or Caisson supply.
- **Magazines can be picked up** from the dead like any item, if they fit a gun the unit carries.
- Placeholder sizes: carbine 6 shots (3 turns of firing at 2 AP a shot), pistol 8, energy weapons 4 per cell.

**Prototype: no ammunition at all** (ADR 0023). Guns never run dry and nothing is tracked. The prototype has no energy weapons, so nothing is lost by deferring the whole rule.

**Picking things up**

- A unit that dies drops what it carries on its cell, enemy or squad.
- A squad unit standing on or next to a dropped item can take it for 1 AP into a free slot, or swap it with something it carries.
- Captured enemy gear can be used at once. Using faction gear where that faction's people can see it is evidence that the agency steals (ADR 0022): it costs standing with that faction at the end of the mission.

## Between missions

**The armoury.** Headquarters keeps a stockpile: a count of each item, tagged by how it was obtained (licensed or bought, traded for, captured, or made by the agency). The tag matters because captured gear has no resupply and is evidence, and licensed gear can be cut off by its owner.

**Loadouts persist.** Each soldier keeps their loadout between missions. Before a mission, used belt items refill automatically from the armoury if it has stock; the prep screen shows only what is short. The player edits loadouts when they want to, never because they must.

**Recovery after the mission**

- **If the agency holds the field** (the mission ends with no enemy left standing), everything dropped on the map comes home: enemy gear, the squad's dead soldiers' gear, and any evidence.
- **If the squad withdraws,** only what squad units carry comes home. Gear left behind is lost, and a faction may find it (what it learns is for later).
- Recovered faction gear goes into the armoury tagged as captured, and the first of each kind opens a conventional research project to reverse-engineer it (ADR 0016). Recovered horror kit is evidence for the unknown track, not usable gear, until research makes it so.

**Getting more.** The three routes from ADR 0022 (license or buy, trade findings, steal or capture), plus manufacturing once the agency has research and a workshop. Whatever the agency manufactures and sells is recorded, so the black market can put it in enemy hands later.

## Prototype set

Enough to test the rules in the prototype mission; names are placeholders.

| Item | Slot | Owner family | What it does |
| --- | --- | --- | --- |
| Carbine | Main weapon | Arms manufacturer | 2 AP, 4 damage, 75 accuracy, optimal 5, max 8 (ADR 0023) |
| Pistol | Main weapon or secondary | Arms manufacturer | 2 AP, 3 damage, 70 accuracy, optimal 3, max 6 (pump-station enemies) |
| Knife | Secondary | Arms manufacturer | 2 AP, 4 damage: today's melee attack, unchanged |
| (Unarmed) | None, always available | None | 2 AP, 2 damage |
| Patrol vest | Armour | Arms manufacturer | 3 armour points, normal move |
| Steam canister | Belt | Agency (cordon kit) | Thrown, 2 AP, range 6: releases steam in a radius of 1, which lasts as steam does (2 rounds) and blocks sight and witnessing (ADR 0010). No new cloud type: the prototype stays within its surface limit (Clement, 2026-12-17). |
| Breaching charge | Belt | Caisson Syndicate | Placed, 1 AP, on an adjacent wall or prop: 20 damage to it at the start of the placer's next turn (enough to break a prototype wall, which has 20 HP), 4 to units next to it |

The squad carries a carbine, a knife, a vest, one steam canister and one breaching charge. With no ammunition in the prototype, a pistol in the secondary slot would only be a worse carbine, so the knife is the useful choice there. The pump-station enemies carry a pistol and a knife, and no armour. Because the knife keeps today's melee numbers, melee-only tests and golden replays do not move.

## Open

- Which gear each faction fields in each act (also open in enemies.md).
- Stun and restraint (batons, nets) for taking captives, which the investigation design will need.
- How heavy weapons work beyond taking a belt slot.
- Whether a sidearm's shot should cost less AP than a main weapon's (1 instead of 2). Deferred until magazines exist (Clement, 2026-12-17).
- Whether magazines stay as proposed for the main game once the prototype has been played (Clement left this open).
- What a faction learns from gear the squad left behind.
