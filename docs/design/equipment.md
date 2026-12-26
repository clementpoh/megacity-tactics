# Equipment

[Design guide](README.md) · [Current combat](tactical.md#ranged-combat) · [Loadout design](#in-the-fight) · [Candidate items](#prototype-set)

Provisional (ADR 0024, accepted by Clement 2026-12-17). How weapons, armour and items work in a fight and how they move between the city and the battle. Builds on ranged combat (ADR 0023, mostly built), enemy gear and procurement (ADR 0022, with faction issue and buying built, see [Enemy gear](enemies.md#enemy-gear)) and the research web (ADR 0016). Every number here is a tunable placeholder.

**Playable scope.** All seven slots are built: main weapon, secondary, armour, two belt slots, a backpack and a [helmet](helmets.md). See [What you can play](#what-you-can-play). Dropped gear can be taken, brought home or lost. Other backpacks, repair, provenance, magazines and the launcher below are design targets. Check the [ledger](implemented.md#squad-and-headquarters) for coverage.

## What you can play

Open an agent's file at headquarters, or squad review before a mission, and press **E**. The agent stands between a frame for each slot. Open a slot to see a card for every item that fits it, with what would change against the one they carry. [The equipment screen](#the-equipment-screen) has the controls. A choice stays with the agent until you change it. Nobody can change gear during a mission.

| Slot | Item | What it does | Stores |
| --- | --- | --- | --- |
| Main weapon | Carbine | 2 AP, 4 damage, 75% | Unlimited |
| | Marksman rifle | 3 AP, 6 damage, 85%, best at 8 cells. Quick is 2.5 AP and Aimed 4 AP | 2 |
| | Cell carbine | The carbine's numbers, 4 shots a mission. A hit makes the water under its target live | None. 30 funding each |
| | Shotgun | 2 AP, 80%, range 5. 6 damage and a push of one tile within 2 tiles, 3 damage beyond | None. 15 funding each |
| | Heavy gun | 3 AP, 12 damage, 65%, range 8. Cannot fire at anyone adjacent, slows each step and fills Belt 2 | None. 30 funding each, friends only |
| | Garrison rifle | 3 AP, 8 damage, 80%, range 8. Two shots a mission, through one wall, at an enemy a teammate sees. As loud as a blast | None. 60 funding, [allies of the Reserve only](alliances.md#the-nine-secrets-in-play) |
| Secondary | Knife | 4 damage in melee | Unlimited |
| | Stun baton | Subdue: 2 AP, 3 damage. An ordinary attack is still an unarmed strike: 2 AP, 2 damage. Neither kills, and Subdue is the quickest way to take someone alive | Unlimited |
| | Pistol | A **Sidearm** shot: 2 AP, 3 damage, 70% | Unlimited |
| | Suppressed pistol | The same shot at shorter range, heard within 3 cells, with no gunfire scrutiny | 2 |
| | Breaching hammer | 10 damage to walls, doors and props, 4 to people. No gunfire | None. 15 funding each |
| | Loudhailer | 2 AP: civilians within 6 tiles walk to an exit. Enemies hear it too | None. 15 funding each |
| | Riot shield | Full cover from the front while standing. −20 to hit with your own guns | None. 30 funding each, friends only |
| | Sedative pistol | A **Sidearm** shot: 2 AP, 70%. Puts a person or Vatborn without armour to sleep. No gunfire scrutiny | None. 30 funding each, friends only |
| Armour | None | | |
| | Vest | Stops the first 3 damage | Unlimited |
| | Composite vest | Stops the first 4 damage | 3, after [Lean composites](research.md#what-you-can-research) |
| | Sealed suit | Stops the first 4 damage. Live water does not knock the wearer down | 2, after Sealed suit |
| | Bulwark plate | Stops the first 6 damage. Resists shoves like plate, with no slower steps | 2, after Bulwark plate |
| | Plate | Stops the first 6 damage. Each step costs 5 units instead of 4 (diagonal 7) and shoves move the wearer one cell less | 1 |
| | Watcher's coat | Stops the first 2 damage. Horrors notice the wearer 2 tiles later | None. 15 funding each |
| Belt 1, Belt 2 | Steam canister | Thrown up to 6 cells for 2 AP. Lands exactly where aimed and fills a radius of 1 with steam, which blocks sight for 2 rounds | One for each agent |
| | Breaching charge | Placed on an adjacent wall, prop or raised floor for 1 AP. Goes off at the start of the placer's next turn: 20 damage to it, 4 to anyone beside it | 2, then 30 funding for each one more |
| | Home-made charge | Placed like a breaching charge. 20 damage to the part, 6 to walls and 4 to people within 2 tiles | Unlimited, after [Home-made charges](research.md#home-made-charges) |
| | Last stand | Works by itself at 0 HP: two more turns, then down | 2, after [Last stand](research.md#last-stand) |
| | Field stim | Used on a downed agent beside you for 1 AP. They get up at once with 4 HP | None. 30 funding each |
| | Foam canister | Thrown like steam. Puts out fire within 1 step, and people who are burning | None. 15 funding each |
| | Flash canister | Thrown like steam. Whoever sees it loses their Guard and 2 AP from their next turn, your squad too | None. 15 funding each |
| | Decoy speaker | Thrown like steam. Draws enemies who hear it within 8 tiles | None. 15 funding each |
| | Spare cell | 1 AP: fills a cell carbine back to 4 shots | None. 15 funding each |
| | Tonic | 2 AP more this turn, for 2 HP when it ends | None. 15 funding each |
| | Gag order | 1 AP: a witness beside you no longer counts. Spent for good | None. 30 funding each, friends only |
| | Gas canister | Thrown like steam. Gas within 1 step for 2 rounds, which any flame sets off | None. 30 funding each, friends only |
| | Water canister | Thrown like steam. Water within 1 step, which puts out fire and carries current | None. 30 funding each, friends only |
| | Shaped charge | Placed like a breaching charge. 20 damage to the part and none to anyone beside it | None. 30 funding each, friends only |
| | Warding chalk | 1 AP: no horror walks through a doorway for 2 rounds. +1 spread | None. 30 funding each, friends only |
| | Crowd stunner | 2 AP: everyone within 2 tiles but the carrier is knocked down, unhurt. Horrors are not | None. 60 funding, [allies of Pax only](alliances.md#the-nine-secrets-in-play) |
| | Mains key | 1 AP beside a water main: floods or drains the room | None. 60 funding, allies of the Conservancy only |
| | Keystone charge | 1 AP on an adjacent wall: next turn drops the floor above or below it, 2 tiles around | None. 60 funding, allies of Caisson only |
| | Master seal | 1 AP: locks or unlocks any door or shutter in sight | None. 60 funding, allies of the Senate only |
| | Daylight lamp | Thrown up to 6 tiles for 2 AP. For 3 rounds the squad sees everyone within 3 tiles, through walls. +3 spread | None. 60 funding, allies of Wellspring only |
| | Stand-in projector | 2 AP: a copy of the agent up to 6 tiles away, which people attack for one round | None. 60 funding, allies of Panorama only |
| | Litany | 1 AP: horrors within 6 tiles ignore the squad for one round unless attacked. +5 spread | None. 60 funding, allies of Skyward only |
| Backpack | Medical pack | Heals someone hurt beside you by 4 HP for 2 AP, twice a mission | 2, then 30 funding for each one more |
| | Jammer | Press cameras within 4 tiles film nothing. Always on | 2, then 30 funding for each one more |
| | Spotter drone | 2 AP: fly it up to 8 steps and see from there until your next turn | Any hit breaks it for the mission. 30 funding each, friends only |
| | Cutting rig | 2 AP: opens a wall, door or prop beside you, or a raised floor, without a blast | 2, after [Cutting rig](research.md#cutting-rig) |
| | Flight harness | 2 AP: leap up to 4 steps and one level, three times a mission | 2, after [Flight harness](research.md#flight-harness) |

- **Every item has a maker.** See [Makers and sellers](#makers-and-sellers).
- **Research adds to the stores.** Gear that nobody has invented is not listed, and its card is marked new until you look at it. Finishing the Carbine pattern, Quiet rounds or Plate pattern means that item never runs out.
- **Everyone starts with a carbine, knife, vest and one steam canister.** Without a knife or hammer, melee is an unarmed strike: 2 damage to people or parts, and it knocks out instead of killing ([ADR 0027](../decisions/0027-unconscious-bleeding-out-and-captives.md)).
- **The newest 18 items** have their finer rules in [More gear to buy](gear-range.md#the-first-nine-in-play), and nine of them are [for friends only](gear-range.md#the-nine-for-friends-in-play).
- **Right-click a tile to use a belt item.** The menu offers a throw on open tiles in range and a charge on a wall, prop or raised floor beside the agent. Choosing it shows the area, who is in it and what would break before you confirm. Neither is ever the default order.
- **A throw needs the thrower's own view of the tile,** facing included. A tile only a teammate can see is refused.
- **A charge goes off even if its placer is down or dead.** Its cell stays marked in red until then. Delaying a turn does not set it off early. The blast is as loud as any explosion and adds 2 scrutiny.
- **A cell carbine electrifies water.** Whatever the shot strikes, hit or stray, the connected water there goes live for the usual rounds. That knocks people down and kills Silt and Bulwarks. A dry target only takes the bullet. The forecast counts the tiles, civilians and agents in the pool before you fire.
- **A cell holds 4 shots,** and only a spare cell from the belt fills it again before headquarters. Guard and shots at walls use them too. An empty one cannot fire or go on Guard. A gun taken from the floor has the shots its owner left. [Heat cell](research.md#what-you-can-research) ends the limit.
- **A field stim works on the bleeding and the unconscious,** squad members only. Stabilising costs 2 AP and leaves them out for three turns. The patient still needs days to recover after the mission, and treating someone who is bleeding counts as a save for a medic.
- **A medical pack is for people who are still standing,** agents and civilians. It never heals past what they started with, nobody can use one on themselves, and it does not wake anyone: that is what first aid and stims are for. Right-click the patient to use it. It is never the default order.
- **A treated civilian still counts as injured at the debrief.** Dressing a wound keeps them alive through the next one, and does not undo the news.
- **A jammer stops cameras, not eyes.** A news crew within 4 tiles of the wearer, on the same floor, does not become a [witness](tactical.md#scrutiny-and-the-press) while it stays there. It films as soon as the wearer walks away or goes down, if a creature is still in its sight. Bystanders, enemies and other crews see as usual. Point at a crew member to see whether their camera is jammed.
- **Backpacks weigh nothing yet.** A dropped medical pack keeps the uses it had, and every pack is full again for the next mission.
- **Belt items work once each mission, then come back free,** except a gag order, which is spent for good. This is a known stopgap: the design wants [spent charges to cost money](#principles). It ends when repair and restocking get their prices.
- **A bought charge is spent only if it is lost.** With a charge card open, **P** buys one more from its [maker](#makers-and-sellers). Because used charges come back, 30 funding buys one more charge for every later mission.
- **Guard and shots at walls use the main weapon.** The sidearm only shoots people.
- **Armour stops attacks and blasts,** the baton included. Fire, falls and slams go straight to HP. It does not stop the throw from a Vatborn's blow, and a shot it stops still counts as a hit for the shooter's aim.
- **Whoever dies drops what they carry,** agents and enemies alike. It lies on their tile as small cards with each item's picture. Bodies and gear stay there until the mission ends, and stay drawn as last seen when nobody is looking. A downed agent keeps theirs. An enemy suit with no points left is scrap.
- **Right-click dropped gear to take it for 1 AP,** from the same tile or the next one. It goes in its own slot and what was there stays on the tile. Belt items fill an empty slot first. Taking is never the default order. A suit keeps the points it has left, and a worn-out one can't be put on.
- **Hold the field and everything comes home:** what lies on the floor, the wounded with their gear, and what captives carried. **Leave, and only what the agents who got out carry does.** An agent who dies or goes missing costs the Bureau their gear. The forecast before you leave lists what would be lost.
- **Lost gear comes off the stores and captured gear joins them.** A captured suit can be worn before the Bureau has learned to make one. The carbine, knife, baton, pistol and vest never run out, so losing them costs nothing yet.
- **Agents ask for the same loadout again.** If the stores no longer cover it, somebody goes back to ordinary issue, first whoever came home without the item. The morning's news says who.
- **Armour is whole again for the next mission,** captured suits included. Repair has no price yet.
- **The Morning Shift, the studies and the standalone trials keep the old issue:** a carbine, a knife and a baton, with no armour and nothing on the belt or back. So do missions already under way in an older save, and none of them leave gear on the floor.

## Makers and sellers

Clement asked on 2026-12-24 for weapons to say who made them and who you buy them from, and agreed to the makers below the same day. An item is called by its maker and its plain name, such as "Greaves carbine". Separate product names were drafted and he then asked whether they were too much, so they are left out for now. The buying rules are Claude's proposal and their numbers are placeholders ([ADR 0022](../decisions/0022-enemy-gear-and-procurement.md#amendment-2026-12-24-makers-and-buying)).

**Buying is playable.** Open the card of an item that is for sale and press **P**. The line names the maker and the price. If the maker refuses or funds are short, it says so before you press anything.

**Makers are shown.** Each slot and card puts the maker in front of the item's name, and each card carries the maker's crest. The belt has too many cards for that, so there the crest alone says who made it, and the line below gives the full name. Greaves shows its patron's crest, the Founders' Reserve. The Bureau's own work has none. Inspecting an enemy names who made their gun and armour. A sealed suit taken from a patrol is a "Conservancy sealed suit" until the Bureau has researched its own. From then on every one in the stores reads "Bureau sealed suit", because the stores keep one count per item (Clement's choice, 2026-12-24).

| Maker and seller | Free issue | Sold at 15 funds each |
| --- | --- | --- |
| Greaves Ordnance | Greaves carbine, Greaves pistol, Greaves vest, Greaves standard helmet | Greaves marksman rifle, Greaves shotgun, Greaves range visor |
| Pax Mutual | Pax stun baton | Pax suppressed pistol, Pax flash canister, Pax flash visor. A Pax cell carbine costs 30 |
| Caisson Syndicate | Caisson knife | Caisson plate, Caisson breaching hammer, Caisson tunnel helmet. A Caisson breaching charge costs 30 |
| House Amarant | | Amarant tonic. An Amarant field stim or medical pack costs 30 |
| Panorama | | Panorama decoy speaker, Panorama listening headset. A Panorama jammer costs 30 |
| Watershed Conservancy | | Conservancy foam canister. Its sealed suit is for friends only |
| Senate | | Senate loudhailer |
| Wellspring Authority | | Wellspring spare cell |
| Skyward | | Skyward watcher's coat |
| The Bureau's own workshop | Bureau steam canister | Not for sale: composite vest, sealed suit, Bulwark plate, home-made charge, Last stand, cutting rig and flight harness, once researched |

- **The maker is the seller.** Each item has one make, so there are no rival versions to compare.
- **Greaves sells to everyone,** so a patrol can shoot at you with the same pistol your own agents carry.
- **Buying adds one to the stores at once,** between missions. It can be lost in the field like the rest, and buying is how you replace what a mission cost you.
- **A friendly maker charges a fifth less.** At +6 standing the price is 12, not 15, and some makers sell a licence. See [Friends and allies](alliances.md).
- **An angry maker refuses.** At −6 [standing](factions.md#how-relationships-work) or below it sells you nothing. What you already own still works, and the [Ferrymen](armed-groups.md#between-missions) sell the scarce guns and plate at 25 funds to anyone, and from day 15 one restricted item a week at 50. Greaves is a minor organization and follows your standing with its patron, the Founders' Reserve.
- **Basic issue is always free,** so no quarrel leaves the squad unarmed.
- **Research ends the dependency.** Once the Bureau has the pattern for an item, it makes its own and stops buying.

**Friends can buy more.** Each faction sells [one better item](gear-range.md#the-nine-for-friends-in-play) at 30 funds, and Wellspring a [thermal visor](helmets.md) as well, 24 at the friendly price, only while its standing is +6 or above.

## The equipment screen

**Playable.** Clement agreed on 2026-12-24 to the figure with slots around it, cards with pictures, research adding cards, and building this before belt items. The finer rules and the open points below are proposals he has not confirmed. Clement expects equipment to have its own art, because gear comes out of research, and asked for it to be painted with Antigravity on 2026-12-24.

It is the [equipment requisition slip](art-direction.md#interface-as-paperwork) in the agent's file: cream paper, a picture for each item and the agent's name at the top.

| Part | What it shows |
| --- | --- |
| **Agent** | A full figure in the middle, wearing the chosen helmet and armour and holding the chosen main weapon. Left and right change agent |
| **Slots** | One frame for each built slot around the figure, with the picture and name of what is in it. An empty slot shows an outline |
| **Cards** | Pick a slot to see only the items that fit it. Each card has a picture, the name, what it does in one line and how many are left |
| **Difference** | The card under the cursor shows what would change against the item in the slot, such as damage, AP and noise. A slot with more than two rows of cards leaves the description to this line when the window is lower than 900 pixels |

**Rules for the screen** (proposed)

- **Items come from the stores, not from a fixed list.** The cards show what the Bureau owns. An item with none left stays visible and says who is carrying it.
- **Research and deals add cards.** Finishing a project, buying a licence or recovering gear adds the item, and its card is marked new until someone opens it. An item nobody has found is not listed or hinted at. All three are playable.
- **One picture for each item, used everywhere.** The research page and the equipment screen already share one, and a research project shows its item before the project is finished. Gear lying on the floor in a battle uses it too, and so does the item's page in the [Daybook](interface/catalogue.md#equipment).
- **The faction shows on the card.** Its crest marks who [makes and sells](#makers-and-sellers) the item, so the choice stays [political](#principles).
- **The pictures are painted** in the style of the [squad sheet](../../art/concepts/squad-sheet-v1-agy.jpg), so an item looks the same on its card as on the agent. The [equipment paintings](../../art/equipment/README.md) hold the sources and how to add one. A test fails if an item has none. The secondary is not drawn on the figure.
- **Keyboard and mouse both work.** Up and down choose a slot, Enter opens it, arrows move between its cards, Enter equips and Esc goes back. Left and right change agent while no slot is open. Moving the mouse onto a card compares it, and a click equips it. Number keys no longer stand for items, because the list will grow.
- **Text stays readable without the picture,** and the screen fits a 640 x 480 window by showing the slots first and the cards after one is picked.

**Saved kits.** Playable since 2026-12-25. A kit is a name for what is in all seven slots. The details are Claude's choices, open to review.

- **K opens the kits** from the equipment screen. Up and down choose one, Enter gives it to the agent on the sheet, and left and right change agent, so a squad can be dressed without leaving the list.
- **The last row saves what this agent carries.** Type a name and press Enter. A name already in use replaces that kit, which is also how to update one.
- **A kit gives what the stores can supply.** Each row says how many items are missing, and the line below says which ones and who has them. Those slots keep what they had. Nothing is taken from another agent or bought.
- **X deletes a kit,** and asks for a second press.
- **Six kits fit,** with names of up to 18 letters. They belong to one campaign, because what the Bureau can issue does too.

**Still open:** whether Clement keeps this art style, and whether the figure should show the agent's own face. Today every agent has the visor down, with their portrait beside their name.

## Principles

- **Loadout is a political choice.** Each gear family belongs to a faction (see [Research structure](narrative/story.md#research-structure)), so what a soldier carries says whom the agency depends on.
- **Every item adds a verb.** Gear that only adds damage is stat escalation, which [Fun to the end](narrative/campaign-structure.md#fun-to-the-end) rules out. A better number may come with a new verb, never alone. Vests and the composite vest already bend this: they only add armour points.
- **No inventory busywork.** No weight tables and no item tetris. Ammunition is counted in magazines, not rounds. Loadouts persist and refill themselves from the armoury.
- **The city pays for what the fight uses.** Matter is scarce, so worn armour, spent charges and lost guns cost the agency money and dependence after the mission.

## In the fight

**Seven slots per soldier**

Clement chose on 2026-12-15 one secondary slot that holds either a sidearm or a melee weapon, so the two compete. On 2026-12-17 he added a backpack slot for equipment. On 2026-12-25 he agreed to a [helmet slot](helmets.md).

| Slot | Holds | Notes |
| --- | --- | --- |
| Main weapon | One gun | Sets shot AP, damage, accuracy, ranges (ADR 0023), bulk and loudness (below) |
| Secondary | A sidearm (a light gun) or a melee weapon (knife, baton, tool) | A sidearm is the backup when the main weapon is empty (main game). A melee weapon sets the melee attack's AP, damage and any verb. |
| Armour | One armour | Ablative points and a move cost (below) |
| Belt 1, Belt 2 | One use each, or 2 spare magazines | Grenades, charges, kits, spare magazines (main game). A heavy weapon also takes Belt 2. |
| Backpack | One piece of equipment | Something a soldier wears rather than throws: a jetpack, a field medical pack, a cell pack, a jammer, a cordon kit. Not a bag of extra items. |
| Helmet | One helmet | Changes how far, how wide or what its wearer senses, and never adds armour ([Helmets](helmets.md)). |

There is no weight table. Bulk is a property of a few items, and it is paid in steps: see [Bulk](#bulk) below.

### Bulk

Proposed 2026-12-17 (ADR 0024, amendment) and built since for plate and the heavy gun. Clement asked why anyone would not just carry the biggest gun. The political costs (noise, strays, standing) only bite if the player cares who sees, so a big gun also costs something in the body.

**Three things are bulky:** plate armour, a heavy weapon and a heavy backpack. Each one adds `BULK_STEP` (1 unit) to every step, straight or diagonal, before rubble doubles the step. The costs add up, as a person carrying more would expect:

| Carrying | Straight step | Diagonal | Cells per 4 AP turn (16 units) |
| --- | --- | --- | --- |
| Nothing bulky | 4 | 6 | 4 |
| One bulky item (plate, or a heavy weapon) | 5 | 7 | 3 |
| Two (plate and a heavy weapon) | 6 | 8 | 2 |
| All three | 7 | 9 | 2 |

**A heavy weapon also:**

- **takes Belt 2,** as before: its ammunition feed or bipod needs the room;
- **costs more AP to fire** (3 in the sample table, not 2), which is just the weapon's own shot AP, so watch costs 3 too;
- **cannot shoot an adjacent target.** It is too long to bring to bear on someone at arm's length. The soldier uses the secondary slot instead, so a heavy gunner carries a knife or a pistol for a reason;
- **is loud:** its shots carry as far as an explosion (below).

Together these make "step and fire" impossible for a heavy gunner on a normal turn: one step (5 units) plus a shot (12 units) is 17, more than 16. A heavy gunner either moves or fires, unless it saved AP last turn. Nothing tracks "moved this turn"; the AP does it.

### Loudness

Every weapon has a loudness from the noise table (ADR 0025). Scaling scrutiny by loudness was agreed by Clement on 2026-12-18. Loudness sets both how far a shot is heard (by civilians and enemies) and how much gunfire scrutiny it adds:

| Loudness | Hearing radius | Gunfire scrutiny per round | Weapons and acts |
| --- | --- | --- | --- |
| Quiet | 0 (seen only) | 0 | Melee, unarmed strikes |
| Muffled | `MUFFLED_RADIUS` 3 | 0 | Suppressed weapons |
| Gunfire | 8 | 1 | Pistols, carbines, rifles |
| Explosion | 12 | 2 | Heavy weapons, grenades, charges, launchers |

Scrutiny is still counted once per round (ADR 0023): the round adds the value of the loudest shot or blast in it, not one per shot. Blasts here mean the ones weapons cause (grenades, charges, launchers, heavy shots); a city system that bursts or explodes already adds its own scrutiny (ADR 0012, 0026), so it is not counted again. A muffled shot is still violence that anyone who sees it fears (ADR 0025), and a muffled miss still goes somewhere (ADR 0023); it is only quiet.

### Choosing a gun

No weapon is best at everything. Each trades killing power against bulk, noise, and what its misses break. Sample weapons for the main game; every number is a placeholder, and the owner family follows [research.md](research.md):

| Weapon | Owner | Bulk | Shot AP | Damage | Accuracy | Optimal / max range | Loudness |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Suppressed pistol | Pax Mutual | Light (fits secondary) | 2 | 3 | 70 | 2 / 5 | Muffled |
| Pistol | Greaves Ordnance | Light (fits secondary) | 2 | 3 | 70 | 3 / 6 | Gunfire |
| Carbine | Greaves Ordnance | Standard | 2 | 4 | 75 | 5 / 8 | Gunfire |
| Marksman rifle | Greaves Ordnance | Standard | 3 | 6 | 85 | 8 / 8 | Gunfire |
| Heavy gun | Greaves Ordnance | Heavy | 3 | 12 | 65 | 5 / 8 | Explosion |
| Launcher (needs magazines) | Caisson Syndicate | Heavy | 3 | A blast (ADR 0026) | Exact, like a throw | 8 | Explosion |

Each one has its own verb, so none is only a bigger number ([Fun to the end](narrative/campaign-structure.md#fun-to-the-end)):

- **Suppressed pistol:** shooting that does not clear the street or add gunfire scrutiny.
- **Pistol:** the backup that fits the secondary slot.
- **Carbine:** the all-rounder: moves and shoots in one turn.
- **Marksman rifle:** reach. It hits covered targets at long range, so it fires fewer misses into the city.
- **Heavy gun:** breaks cover. Its misses hit cover for 12, which breaks a system wall (8 HP) or a wooden prop (10 HP) at once and a plain wall (20 HP) in two.
- **Launcher:** area from range, under the shared blast rule. With no ammunition it would be unlimited grenades, so it waits for magazines.

**Worked numbers.** Expected AP to put down one human enemy (8 HP), using ADR 0023's formula (`RANGE_PENALTY` 5 per cell beyond optimal; half cover −20, full −40). Expected shots = hits needed ÷ hit chance; AP = shots × shot AP; misses = shots − hits.

| Situation | Suppressed pistol | Pistol | Carbine | Marksman rifle | Heavy gun |
| --- | --- | --- | --- | --- | --- |
| A. 4 cells, no cover | 60%, 3 hits: 10.0 AP, 2.0 misses | 65%, 3 hits: 9.2 AP, 1.6 misses | 75%, 2 hits: 5.3 AP, 0.7 misses | 85%, 2 hits: 7.1 AP, 0.4 misses | 65%, 1 hit: 4.6 AP, 0.5 misses |
| B. 7 cells, half cover | out of range | out of range | 45%, 2 hits: 8.9 AP, 2.4 misses | 65%, 2 hits: 9.2 AP, 1.1 misses | 35%, 1 hit: 8.6 AP, 1.9 misses |
| C. 8 cells, full cover | out of range | out of range | 20%, 2 hits: 20 AP, 8 misses | 45%, 2 hits: 13.3 AP, 2.4 misses | 10%, 1 hit: 30 AP, 9 misses |
| D. 4 cells, no cover, vest (3 armour, so 11 to put down) | 60%, 4 hits: 13.3 AP | 65%, 4 hits: 12.3 AP | 75%, 3 hits: 8 AP | 85%, 2 hits: 7.1 AP | 65%, 1 hit: 4.6 AP |

Showing one cell: the carbine in B is 75 − (7 − 5) × 5 − 20 = 45%; it needs 2 hits, so 2 ÷ 0.45 = 4.4 shots, × 2 AP = 8.9 AP, and 4.4 − 2 = 2.4 misses into the cover.

What the table says:

- **In the open, the heavy gun kills fastest** (A and D: 4.6 AP, one hit), and armour does not slow it. That is why anyone would carry it.
- **Behind cover it is no better than a carbine** (B: 8.6 against 8.9 AP), but its 1.9 misses deal about 22 damage to the cover, enough to break a plain wall, a main in its wall or a market stall. Against a covered target the heavy gun wins by tearing the cover away, at the owner's expense.
- **At long range against full cover, only the rifle is sensible** (C: 13.3 AP and 2.4 misses, against the carbine's 8 misses and the heavy gun's 9). Fewer misses means fewer strays into civilians and mains, which is why the rifle suits a cover-up.
- **The suppressed pistol is the slowest killer** (10 AP in A, more than double the heavy gun's), but it adds no gunfire scrutiny, is heard only within 3 cells, and does not empty the street.
- **The heavy gunner moves 3 cells a turn, not 4,** and cannot step and fire in one turn without saved AP. In a tight interior, where enemies close to adjacent cells, it has to fall back on its secondary.

So a cover-up mission favours the suppressed pistol, the rifle and the knife, and a mission where no one is watching favours the heavy gun.

**The backpack is equipment, not storage.** It holds one piece of gear that gives the soldier a verb or a standing effect, never more items to carry. The medical pack and the jammer are [playable](#what-you-can-play), chosen by Clement on 2026-12-25. The spotter drone, flight harness and cutting rig followed. The rest are later, each needing its own rule when built:

- **Jetpack** (own workshop, playable as the [flight harness](research.md#flight-harness)): leap up or down a level, or across a gap, for AP. It does not pass walls. Not built: burning Wellspring charge, so that the Dimming rations it.
- **Cutting rig** (own workshop, playable): [open a wall without a blast](research.md#cutting-rig).
- **Hover pack:** drone-style propellers that hold the wearer in the air, where the jetpack is for jumping. Clement's idea (2026-12-25), wanted eventually. Its maker, cost and rules are open. It needs the same rule for leaving the ground.
- **Field medical pack** (Amarant, playable): heal an adjacent unit, a few uses per mission.
- **Cell pack** (Pax energy kit): recharge one energy magazine in the field.
- **Jammer** (Panorama, playable against cameras): hide the squad from drones and the press crew's cameras within a radius. Only the squad flies drones so far, so there are none for it to hide from.
- **Cordon kit** (the agency's own research): place barriers that block civilians' sight lines.
- **Ammo pack:** holds 4 spare magazines, for a soldier who has to keep shooting. This is the one storage item, and it costs the backpack slot.

Backpacks can be picked up from the dead like any item.

**No swapping.** Every attack names the weapon it uses, and costs that weapon's AP. There is no draw or holster action. Going on watch names the gun that will fire. Swapping would be a tax on a choice the player has already made by filling the slot.

**Melee** keeps ADR 0019's flank bonus over the base hit of 80, so a flank always hits. A melee weapon in the secondary slot sets its damage and AP, so the current melee attack becomes a knife. A soldier carrying a sidearm instead still has an unarmed strike. Melee weapons never use ammunition. Later melee weapons add verbs: the stun baton (built) knocks out instead of killing, for taking captives, and the Caisson breaching hammer (built) damages walls and props in melee.

**Melee is quiet.** Only shots and explosions raise gunfire scrutiny (ADR 0023), so a fight settled in melee adds none (a suppressed weapon is the one quiet way to shoot, see [Loudness](#loudness)). That is the trade for the secondary slot: a sidearm keeps a soldier shooting when the main weapon is empty, a melee weapon keeps a fight out of the news. Melee is not a horror event, so it makes no witnesses either way; what is seen being killed still might.

**Creatures have no slots.** Creatures escalate by kind, not gear (ADR 0018, 0022), so a Silt's or a turned Window's own attack belongs to its kind and is unchanged. The one exception is a Window that carried gear as a person: civilians can carry a loadout, and a Window keeps it when it turns, uses it badly (an aim penalty, no cover, no watch, no reloading, reckless with explosives) and never picks anything up (ADR 0021, amended 2026-12-17). What a civilian carries is visible; whether it is a Window is not.

**Armour wears down**

- Armour has points that soak damage before HP does. A hit spends armour points first, then HP. Armour does not come back during the mission.
- The UX draft's health pips gain a grey armour row above the red HP row, so the player sees the vest wear down.
- Heavier armour costs movement, not AP: a plate step costs 5 units instead of 4 (diagonal 7 instead of 6), out of 4 units per AP.
- After the mission, worn armour is repaired in the workshop for funding and time. In a matter-poor city that is a real cost.
- **No location damage.** No head, arm or leg hits, so health stays as pips and the body diagram stays out of the UI. Effects that would come from a location hit (slowed, disarmed) come from specific weapons as statuses instead.

**Belt items are used up**

- **Throwing** lands exactly on a visible cell in range; no roll and no scatter. The area does the uncertain part: it reaches whatever is in it, including walls, mains, civilians and the squad.
- **Placed charges** go on an adjacent wall, prop or raised floor and go off at the start of the placer's next turn, so the squad can step clear.
- **Explosions are loud:** they add gunfire scrutiny as the Explosion row of [Loudness](#loudness) says (2 for the round, not 1). What they break counts as collateral and can burst systems as usual.
- Explosions are not horror events, so they make no witnesses; civilians in the blast flee.

**Ammunition**

Clement, 2026-12-15: keep it simple for the prototype, not necessarily for the main game. Proposed for the main game:

- **Every gun has a magazine** of a fixed number of shots and starts the mission loaded. Each shot, watch shots included, uses one. A gun with an empty magazine cannot shoot or go on watch; melee is still available.
- **Reloading costs 1 AP** and uses a spare magazine.
- **Spare magazines take a belt slot.** One belt slot holds 2 spares of one gun's type. So the trade is real: a second spare slot means one fewer grenade or charge. An ammo pack in the backpack slot holds more, at the cost of every other backpack.
- **Energy weapons use the same rule with a scarcer magazine:** a Wellspring cell. Cells are licensed, metered and recharged at headquarters between missions, the Wellspring can throttle recharges when standing drops, and none recharge during the Dimming, so an expedition rations them. Ballistic magazines are cheap and bought from the arms manufacturer or Caisson supply.
- **Magazines can be picked up** from the dead like any item, if they fit a gun the unit carries.
- Placeholder sizes: carbine 6 shots (3 turns of firing at 2 AP a shot), pistol 8, energy weapons 4 per cell.

**Prototype: only the cell carbine (four) and the Garrison rifle (two) count their shots.** Every other gun never runs dry (ADR 0023). A spare cell refills the carbine for 1 AP, and nothing refills the rifle. Both are whole again for the next mission at no cost. Spare magazines are not built.

**Picking things up**

Playable, except for the standing cost. See [What you can play](#what-you-can-play).

- A unit that dies drops what it carries on its cell, enemy or squad.
- A squad unit standing on or next to a dropped item can take it for 1 AP into a free slot, or swap it with something it carries.
- Captured enemy gear can be used at once. Using faction gear where that faction's people can see it is evidence that the agency steals (ADR 0022): it costs standing with that faction at the end of the mission.

## Between missions

**The armoury.** Headquarters keeps a stockpile: a count of each item, tagged by how it was obtained (licensed or bought, traded for, captured, or made by the agency). The tag matters because captured gear has no resupply and is evidence, and licensed gear can be cut off by its owner.

**Loadouts persist.** Each soldier keeps their loadout between missions. Before a mission, used belt items refill automatically from the armoury if it has stock; the prep screen shows only what is short. The player edits loadouts when they want to, never because they must.

**Recovery after the mission**

Playable for the squad's own gear and what enemies carried. Not built: tags for how an item was obtained, and factions finding what was left behind. Getting hold of a cell carbine, field stim or spotter drone [opens its pattern](research.md#what-you-can-research). Capturing anything else opens nothing.

- **If the agency holds the field** (the mission ends with no enemy left standing), everything dropped on the map comes home: enemy gear, the squad's dead soldiers' gear, and any evidence.
- **If the squad withdraws,** only what squad units carry comes home. Gear left behind is lost, and a faction may find it (what it learns is for later).
- Recovered faction gear goes into the armoury tagged as captured, and the first of each kind opens a conventional research project to reverse-engineer it (ADR 0016). Recovered horror kit is evidence for the unknown track, not usable gear, until research makes it so.

**Getting more.** The three routes from ADR 0022 (license or buy, trade findings, steal or capture), plus manufacturing once the agency has research and a workshop. Whatever the agency manufactures and sells is recorded, so the black market can put it in enemy hands later.

## Prototype set

The first test loadout for the inventory system, built since. Today's issue is under [What you can play](#what-you-can-play).

| Item | Slot | Owner family | What it does |
| --- | --- | --- | --- |
| Carbine | Main weapon | Greaves Ordnance | 2 AP, 4 damage, 75 accuracy, optimal 5, max 8 (ADR 0023) |
| Pistol | Main weapon or secondary | Greaves Ordnance | 2 AP, 3 damage, 70 accuracy, optimal 3, max 6 (pump-station enemies) |
| Knife | Secondary | Caisson Syndicate | 2 AP, 4 damage: today's melee attack, unchanged |
| (Unarmed) | None, always available | None | 2 AP, 2 damage |
| Patrol vest | Armour | Greaves Ordnance | 3 armour points, normal move |
| Steam canister | Belt | Agency (cordon kit) | Thrown, 2 AP, range 6: releases steam in a radius of 1, which lasts as steam does (2 rounds) and blocks sight and witnessing (ADR 0010). No new cloud type: the prototype stays within its surface limit (Clement, 2026-12-17). |
| Breaching charge | Belt | Caisson Syndicate | Placed, 1 AP, on an adjacent wall or prop: 20 damage to it at the start of the placer's next turn (enough to break a prototype wall, which has 20 HP), 4 to units next to it |

In this first test, the squad would carry a carbine, a knife, a vest, one steam canister and one breaching charge. With no ammunition in the prototype, a pistol in the secondary slot would only be a worse carbine, so the knife is the useful choice there. The pump-station enemies carry a pistol and a knife, and no armour. Because the knife keeps today's melee numbers, melee-only tests and golden replays do not move.

## Open

- Which gear each faction fields in each act (also open in enemies.md).
- Nets for taking captives. Batons, restraints and the sedative pistol are built.
- Bulk, loudness and the heavy-weapon rules (ADR 0024 amendment) are playable. A playtest has yet to try the trade with one soldier.
- Whether a sidearm's shot should cost less AP than a main weapon's (1 instead of 2). Deferred until magazines exist (Clement, 2026-12-17).
- Whether magazines stay as proposed for the main game once the prototype has been played (Clement left this open).
- What a faction learns from gear the squad left behind.
