# Equipment

Provisional (ADR 0024, proposed). How weapons, armour and items work in a fight and how they move between the city and the battle. Builds on ranged combat (ADR 0023, proposed), enemy gear and procurement (ADR 0022, proposed, see [Enemy gear](enemies.md#enemy-gear)) and the research web (ADR 0016). Every number here is a tunable placeholder.

## Principles

- **Loadout is a political choice.** Each gear family belongs to a faction (see [Research structure](story.md#research-structure)), so what a soldier carries says whom the agency depends on.
- **Every item adds a verb.** Gear that only adds damage is stat escalation, which [Fun to the end](story.md#fun-to-the-end) rules out. A better number may come with a new verb, never alone.
- **No inventory busywork.** No weight tables, no ammunition counting for ballistics, no item tetris. Loadouts persist and refill themselves from the armoury.
- **The city pays for what the fight uses.** Matter is scarce, so worn armour, spent charges and lost guns cost the agency money and dependence after the mission.

## In the fight

**Four slots per soldier**

| Slot | Holds | Notes |
| --- | --- | --- |
| Weapon | One gun | Sets shot AP, damage, accuracy and ranges (ADR 0023). Bare-handed melee is always available and needs no slot. |
| Armour | One armour | Ablative points and a move cost (below) |
| Belt 1, Belt 2 | One use each | Grenades, charges, kits. A heavy weapon also takes Belt 2. |

There is no weight. Bulk is paid in two ways only: heavy armour makes each step cost more AP, and a heavy weapon takes a belt slot.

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

- **Ballistics:** no ammunition in the mission (as ADR 0023 decided for the prototype). The cost is paid in the city: each mission that fires a ballistic weapon uses a little stock, bought from the arms manufacturer or Caisson supply.
- **Energy weapons** (later) carry one Wellspring cell with a fixed number of shots per mission. Cells recharge at headquarters between missions, metered by the Wellspring, which can throttle recharges when standing drops. During the Dimming no cell recharges, so an expedition rations shots. This is the only ammunition counting in the game.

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
| Carbine | Weapon | Arms manufacturer | 2 AP, 4 damage, 75 accuracy, optimal 5, max 8 (ADR 0023) |
| Pistol | Weapon | Arms manufacturer | 2 AP, 3 damage, 70 accuracy, optimal 3, max 6 (pump-station enemies) |
| Patrol vest | Armour | Arms manufacturer | 3 armour points, normal move |
| Smoke canister | Belt | Agency (cordon kit) | Thrown, 2 AP, range 6: a smoke cloud in a radius of 1 for 3 rounds. Blocks sight and witnessing like steam. |
| Breaching charge | Belt | Caisson Syndicate | Placed, 1 AP, on an adjacent wall or prop: 20 damage to it at the start of the placer's next turn (enough to break a prototype wall, which has 20 HP), 4 to units next to it |

The squad carries carbine, vest, one smoke canister and one breaching charge. The pump-station enemies carry a pistol and no armour.

## Open

- Which gear each faction fields in each act (also open in enemies.md).
- Stun and restraint (batons, nets) for taking captives, which the investigation design will need.
- Whether a soldier can carry a second weapon, and how heavy weapons work beyond taking a belt slot.
- What a faction learns from gear the squad left behind.
