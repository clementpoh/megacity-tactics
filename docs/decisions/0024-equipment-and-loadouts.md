# 0024: Equipment: slots, wearing armour and recovery (provisional)

- Status: accepted (Clement, 2026-12-17; see "Review" at the end)
- Date: 2026-12-15

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

See [ADR 0048](0048-bureau-personnel.md#what-this-changes) for the later Strength and carrying design. Equipment slots remain fixed.

## Context

ADR 0022 says people escalate by gear and the agency gets gear by license, trade or theft, but nothing says what gear is. Its consequences note that units need loadouts first: today every unit has the same melee attack. ADR 0023 (proposed, PR 20) gives units a placeholder weapon and settles shooting, with no ammunition in the prototype. ADR 0016 says acquired faction gear opens conventional research. The UX draft (PR 19) shows health as pips and leaves location damage undecided. [Story](../design/narrative/story.md#technology-level) fixes the tech level: matter-poor, ballistics and charges are common, energy weapons run on metered Wellspring cells, and loadout is a political choice. [Fun to the end](../design/narrative/campaign-structure.md#fun-to-the-end) warns against logistics busywork and damage-only upgrades.

Clement asked on 2026-12-15 how equipment should work. The full design is in `docs/design/equipment.md`.

## Decision (proposed)

1. **Six slots, no weight, no swapping.** Main weapon, secondary, armour, two belt slots (each one use) and a backpack. The backpack holds one piece of equipment that gives a verb or a standing effect, such as a jetpack, medical pack, cell pack or jammer, not more items (Clement, 2026-12-17); each backpack item gets its own rule when built, and the prototype has none. The secondary slot holds a sidearm or a melee weapon, not both (Clement, 2026-12-15), so a backup gun competes with a quiet melee weapon: melee raises no gunfire scrutiny (ADR 0023). Each attack names the weapon it uses and costs that weapon's AP; there is no draw or holster action. A melee weapon sets the melee attack's damage and AP under ADR 0019's rules; without one, a soldier has an unarmed strike. Creatures have no slots: their attacks belong to their kind (ADR 0018). Bulk is paid only by heavy armour and heavy backpacks (each step costs more AP units) and heavy weapons (they also take a belt slot). (The proposed amendment of 2026-12-17 below adds heavy weapons to the step cost and gives them more rules.)
2. **Ablative armour, no location damage.** Armour points soak damage before HP and do not return in the mission. Worn armour is repaired after the mission for funding and time. Health stays as pips, with an armour row; no body diagram. Effects such as slowed or disarmed come from specific weapons as statuses (ADR 0009 style), not from hit locations.
3. **Belt items are used up.** Throws land exactly on a visible cell in range, with no roll; the area effect carries the risk. Placed charges go off at the start of the placer's next turn. Explosions count as gunfire for scrutiny and make no witnesses.
4. **Magazines for every gun in the main game; no ammunition in the prototype.** Clement (2026-12-15): keep it simple for the prototype, not necessarily for the main game. Proposed for the main game: each gun has a magazine of fixed shots; reloading costs 1 AP and uses a spare; a belt slot holds 2 spares of one type, so spares compete with grenades and charges. Energy weapons follow the same rule with a scarcer magazine, the Wellspring cell: metered, recharged at headquarters, throttled by Wellspring standing, never recharged during the Dimming. The prototype keeps ADR 0023's no ammunition and tracks nothing.
5. **Dropped gear can be picked up.** A dead unit drops what it carries. Taking an item costs 1 AP from the same or an adjacent cell. Using captured faction gear in sight of that faction's people costs standing at the end of the mission.
6. **An armoury with provenance, persistent loadouts that refill themselves.** The stockpile counts items tagged by how they were obtained (licensed or bought, traded, captured, made). Loadouts stay with soldiers and refill from stock before each mission; the prep screen shows only shortages.
7. **Recovery depends on holding the field.** If no enemy is left standing, everything on the map comes home. If the squad withdraws, only what it carries does. The first captured item of each faction kind opens a conventional research project (ADR 0016).
8. **Prototype set:** carbine, pistol, knife (today's melee numbers, so melee tests do not move), unarmed strike (2 damage), patrol vest (3 points), steam canister (thrown; releases steam, which blocks sight and witnessing, so no new cloud type), breaching charge (placed, 20 damage to the part).

## Options considered

**Carrying**

1. **Fixed slots, no weight** (recommended). Readable, quick to edit, and leaves AP as the only budget in the fight.
2. **Weight against a strength stat,** with overload cutting AP, as in the 1990s X-COM games. Rich, but it is the inventory management [Fun to the end](../design/narrative/campaign-structure.md#fun-to-the-end) warns about, and with 4 AP a turn every point of overload is a large penalty.
3. **A free grid inventory** (item tetris). Most flexible, most busywork.
4. **Separate sidearm and melee slots.** Considered on 2026-12-15 and dropped: nothing in them competes, so every soldier would carry both, and the slot choice would mean nothing.

**Changing weapons**

1. **No swapping; each attack names its weapon** (recommended). The choice was made when the slot was filled, and the preview can show every weapon's hit chance side by side.
2. **Drawing costs 1 AP.** Adds a decision, but with 4 AP a turn it makes the sidearm a poor backup, and it is bookkeeping more than tactics.

**Armour**

1. **Ablative points that wear down and cost repair** (recommended). Each hit visibly changes something, armour matters against every weapon, and repair ties the fight to the matter-poor economy. With the placeholder numbers a vest turns a pistol's 4 hits to kill a soldier into 5: (10 HP + 3) / 3 damage = 4.33, so 5 hits, against 10 / 3 = 3.33, so 4.
2. **Flat reduction per hit.** Stays useful all mission, but weak weapons become useless against heavy armour, and the gap grows with every tier: stat escalation.
3. **Location damage** (head, torso, arms, legs, each with its own armour), as in Apocalypse. Rich and memorable, but each hit needs a second roll, previews must show four numbers, and the UI needs the body diagram. Specific effects can come from weapons instead.

**Throwing**

1. **Lands exactly, no roll** (recommended). The preview shows the exact area, and the risk is in what the area contains, which fits "the sim decides, the UI asks" and the political preview.
2. **A percent roll with scatter,** like a shot's miss in ADR 0023. Consistent with shooting, but an explosion that scatters next to a gas line makes the preview a guess.

**Ammunition**

1. **Magazines for every gun, energy cells as the scarce kind, deferred past the prototype** (recommended, following Clement's steer). A reload decision on every gun, spares that compete for belt slots, and one rule that also carries the Wellspring dependency and the Dimming's rationing. The bookkeeping is per magazine, not per round, and the prototype skips it until the core is tested.
2. **Energy cells only.** Rationing appears only where the story wants it, but ballistic guns never run dry, so there is no reload decision and ammunition is a special case.
3. **None at all.** Simplest, but loses the Dimming's rationing and the Wellspring's lever.

## Consequences

- **`Unit` gains a `Loadout`** (main weapon, secondary, armour with remaining points, two belt slots, backpack); `Shoot`, `Watch` and the melee attack name the slot they use, and `ATTACK_DAMAGE` becomes the knife's damage and the state hash covers it. Magazines, when built after the prototype, add shots left to the weapon, a `Reload` command and a refusal for shooting or watching on empty. Item kinds are a small enum for the prototype and move to a data file later (AGENTS.md: data over hard-coding).
- **Battles start from loadouts.** The prototype map's units, and the replay's starting parameters, name each unit's loadout, so golden values move when this is built.
- **New commands:** `Throw { unit, item, at }`, `Place { unit, item, at }`, `PickUp { unit, at }`. Each refuses with a reason the HUD can show. A placed charge is battle state that goes off at the start of its placer's turn.
- **The steam canister is a new source of steam,** not a new cloud (ADR 0010). A smoke cloud was considered and dropped on 2026-12-17: it would have been a fourth cloud or surface type, past the milestone's limit, for no rule steam lacks.
- **Dropped items are battle state:** items on cells, drawn by the game and covered by the hash.
- **The mission report gains recovered gear** and, later, the standing cost of using captured gear in view of its owner.
- **The city layer gains an armoury** (`BTreeMap` of item kind and provenance to count) and repair and recharge costs. Not needed for the prototype battle.
- **UX:** an armour row on the health pips, throw and charge previews that list everything in the area, a pick-up action, and a "short" list on the prep screen. Location damage notes in the UX draft can be removed.
- **Tests:** armour soaks before HP and never goes below zero (property), a charge goes off on the right turn and breaks a wall, a thrown steam canister blocks sight and witnessing, a dead unit's items drop on its cell, and recovery differs between holding the field and withdrawing.

## Review (2026-12-17)

Clement accepted every recommendation on 2026-12-17 ("yes to all"):

- Armour wears down and is repaired after the mission.
- No location damage.
- Throws land exactly where aimed.
- No swapping: each attack names its weapon.
- Picking up costs 1 AP; using captured faction gear in sight of its owner costs standing.
- Loadouts refill themselves from an armoury that records provenance.
- Everything on the map comes home if the agency holds the field; only what the squad carries if it withdraws.
- The prototype's canister releases steam instead of adding smoke as a new cloud.
- A cheaper sidearm shot is deferred until magazines exist.

Earlier rulings: no ammunition in the prototype and magazines proposed for the main game (2026-12-15, "not necessarily" for the main game, so revisit after playtesting); one secondary slot for a sidearm or a melee weapon (2026-12-15); a backpack slot for worn equipment (2026-12-17). Numbers stay placeholders.

## Proposed amendment (2026-12-17)

ADR 0028 (proposed) amends this record: section 4 (a melee flank ignores armour) and section 12 (throws need the thrower's sight, a charge's one-round fuse, armour soaks attacks and blasts only). Section 12 is built. Until section 4 is accepted, the text above stands for flanks.

## Proposed amendment (2026-12-17): bulk, loudness and heavy weapons

- Status: proposed, built and playable since 2026-12-25 ([ledger](../design/implemented.md#squad-and-headquarters))
- Amends: this record (section 1, bulk; section 3, explosions and scrutiny), ADR 0023 (section 1, shooting an adjacent target; section 6, gunfire scrutiny) and ADR 0025 (section 2, the noise table).

### Context

Clement asked on 2026-12-17: "Apart from ammo, why would anyone not just use the biggest baddest gun?" The rules so far push back only politically: gunfire scrutiny (ADR 0023), noise that frightens civilians and alerts enemies (ADR 0025, 0028), strays and collateral (ADR 0023, 0026), and the standing cost of faction gear (ADR 0022). A player who does not care who sees pays none of that, and a heavy weapon cost only a belt slot. Clement agreed with the coordinator's suggestion that big guns should also cost something physical: heavier weapons slow movement, as heavy armour and backpacks already do, and the biggest cost more AP to fire. He prefers this as an update to this record rather than a new ADR. The guiding principle is that rules should be intuitive and natural (2026-12-17).

### Decision (proposed)

1. **Bulk is paid in steps, and it adds up.** Plate armour, a heavy weapon and a heavy backpack each add `BULK_STEP` (1 unit) to every step, straight or diagonal, before the rubble factor doubles it. Plate alone is unchanged (5 straight, 7 diagonal). A heavy weapon now costs a step as well as Belt 2. Plate and a heavy weapon make a step 6 units, so 2 cells a turn instead of 4.
2. **Heavy weapons cannot shoot an adjacent target** (shots, watch shots, and targeting a part on an adjacent cell). The soldier uses the secondary weapon at arm's length. A launcher would hit its own user under the shared blast rule anyway (ADR 0026); this makes the same true of a heavy gun, for a simpler reason: it is too long to bring to bear.
3. **Every weapon has a loudness,** one row of ADR 0025's noise table, and loudness sets both the hearing radius and the gunfire scrutiny:
    - A new row, **Muffled**, `MUFFLED_RADIUS` 3, for suppressed weapons. It adds no gunfire scrutiny, like melee.
    - Pistols, carbines and rifles stay **Gunfire** (radius 8, scrutiny 1).
    - Heavy weapons' shots are **Explosion** loud (radius 12), as grenades, charges and blasts already are.
    - **Scrutiny per round is that of the loudest shot or blast in the round:** Muffled 0, Gunfire 1, Explosion 2. Still once per round, never per shot. Only blasts that weapons cause count here (grenades, charges, launchers); a city system bursting or exploding keeps its own scrutiny (ADR 0012, 0026) and is not counted twice. This replaces ADR 0023's flat `GUNFIRE_ROUND` (1) and this record's "explosions count as gunfire".
4. **Heavier weapons cost more AP to fire.** No new rule: each weapon already sets its shot AP (section 1). The sample heavy gun and marksman rifle cost 3.
5. **No other new rule.** What a heavy weapon breaks comes from ADR 0023 as it stands: a miss against cover hits the cover for the weapon's damage, so a 12-damage gun tears cover away. Each weapon's verb is in `docs/design/equipment.md` (Choosing a gun), with a sample table and worked numbers.

Everything else in ADR 0023, 0025, 0026 and 0028 applies to every weapon unchanged. Seeing violence still frightens civilians whatever the loudness; strays still go somewhere; a launcher's blast uses the shared blast rule and, like a throw, needs the user's sight of the cell (ADR 0028 section 12) and counts as deliberate harm when the preview listed civilians in the area (ADR 0028 section 3); enemies hear each shot by its own radius (ADR 0028 section 6); a loud weapon frightens more civilians, and those who flee the map add scrutiny (ADR 0028 section 7). Enemies and Windows carrying heavy weapons pay the same bulk.

### Options considered

**Making the big gun cost something**

1. **Bulk per step, more shot AP, no adjacent shots, loudness by weapon** (recommended). Each cost is something a player would expect without reading it: big guns are heavy, slow to fire, awkward up close and loud. Only two new things to learn: the adjacency limit and the Muffled row.
2. **Weight against a strength stat.** Already rejected in this record (busywork, and overload is harsh with 4 AP).
3. **An accuracy penalty after moving, or a "set up" action before firing.** Natural in the real world, but it needs a "moved this turn" flag or a new action. Bulk plus a 3 AP shot already prevents step-and-fire on a normal turn, using AP alone (one step 5 + shot 12 = 17 units, more than 16).
4. **A minimum range band for long guns** (a penalty per cell inside optimal range). One rule could cover rifles and heavy guns, but it is less obvious than "can't fire at arm's length", and the rifle already loses close up because it costs 3 AP for little more damage.
5. **Damage tiers only** (pistol, rifle, heavy). Rejected in ADR 0022 as stat escalation.

**Scrutiny for loud weapons**

1. **The loudest act in a round sets the round's scrutiny** (recommended). Louder is bigger news, and it stays once per round, so a long firefight is not punished more than a short loud one (ADR 0028 section 7).
2. **Keep +1 for any shot or blast.** Simpler, but a heavy gun then costs the same scrutiny as a pistol, and a suppressed weapon has nothing to offer.
3. **Scrutiny per shot.** Rejected in ADR 0028.

### Consequences

- **Data:** each weapon kind gains a bulk (`Light`, `Standard`, `Heavy`) and a loudness (`Quiet`, `Muffled`, `Gunfire`, `Explosion`). Armour and backpack kinds gain a bulky flag. These are item data, so they move to the data file with the rest (AGENTS.md).
- **Movement:** step cost takes the mover's bulk count. `path::step_cost` gains a bulk argument (or `Battle` adds it per step), so the preview and the command price a route the same way. The enemy AI's pathing reads the same cost.
- **Shots:** `Shoot`, `ShootPart` and watch triggers refuse or skip an adjacent target for a heavy weapon, with a HUD reason ("Too close for the heavy gun").
- **Scrutiny and noise:** the gunfire-round flag becomes the loudest loudness seen this round. ADR 0025's `Noise` enum gains `Muffled`.
- **Prototype:** nothing changes until loadouts are built. The prototype set has no heavy or suppressed weapon; whether to add a heavy gun for a playtest is open in equipment.md.
- **Golden values:** none move from this record alone. They move when loadouts are built.
- **Tests:** a heavy gunner in plate steps for 6 units and 12 on rubble; a heavy gun refuses an adjacent target and its watch does not trigger on an adjacent step; a round with a pistol shot and a heavy gun shot adds 2 scrutiny, not 3; a round with only muffled shots adds none; a muffled shot is heard 3 cells away and not 4, and is still seen as violence.

### Review (2026-12-18)

- **Scrutiny scales with loudness:** Clement agreed on 2026-12-18 that the loudest shot or blast in a round sets its gunfire scrutiny (Muffled 0, Gunfire 1, Explosion 2). The rest of this amendment awaits his review.

## Implementation note (2026-12-23)

The first part is built: main weapon, secondary and armour, chosen per agent between missions. [What you can play](../design/equipment.md#what-you-can-play) lists the items. These choices fill gaps in this record and are open to review:

- **Armour does not soak burns, falls or slams.** This follows the proposed amendment from ADR 0028 (section 12). The melee flank that ignores armour (section 4) is not built.
- **The suppressed pistol uses the proposed Muffled radius** of 3 cells. Its zero scrutiny is the part agreed on 2026-12-18.
- **The baton takes the secondary slot,** so an agent who should take captives gives up the knife. Until now every agent had both.
- **Scarce items have a fixed count,** without provenance. A dead or missing agent's gear returns to the stores, and armour comes back whole. Repair, loss and recovery are later parts of this record.
- **The pistol fits only the secondary slot.** Without ammunition, a pistol as the main weapon is a worse carbine.

## Implementation note (2026-12-24): belt items

Both belt slots are built, with the steam canister and the breaching charge.

**Clement decided on 2026-12-24:**

- **Used belt items come back free between missions, as a known stopgap.** The design wants the city to pay for what the fight uses, so spent charges should cost money. Armour already comes back free for the same reason: nothing prices repair or restocking yet. Replace both together.
- **Everyone starts with one steam canister, and the stores hold 2 breaching charges.** The Bureau can buy more.
- **A charge still goes off if its placer is down or dead.**

**These choices fill gaps and are open to review:**

- **Another charge costs 30 funding and stays in the stores for good,** because used ones come back. The price needs another look when the free refill ends.
- **Canisters are one for each agent** on the roster and cannot be bought.
- **A throw needs the thrower's own sight of the cell,** facing included. Section 3 says only "a visible cell". This reading follows the proposed amendment from ADR 0028 (section 12).
- **A charge waits for its placer's next full turn.** Coming back from a delayed turn does not set it off.
- **A charge uses the shared blast rule** (ADR 0026) with no fire: walls shield people behind them, and a broken main bursts as usual.

## Implementation note (2026-12-24): dropped gear

Sections 5 and 7 are built, except the parts listed at the end. These choices fill gaps in this record and are open to review:

- **Only agents and the enemies they fight drop gear.** Visiting crews and residents do not.
- **A downed agent keeps their gear,** and it goes where they go. Nobody can take it off them.
- **A suit keeps the points it has left.** Section 5 says "taking an item", armour included, so an agent can change suits in a fight. A suit with none left can't be put on. An enemy's worn-out suit is scrap, while the Bureau's own can still come home for repair.
- **Holding the field also brings in what captives carried.**
- **Abandoning the operation loses the gear of everyone still inside,** because they go missing with it. A rescued agent returns with ordinary issue.
- **Used belt items are not losses,** because the free refill is still a stopgap. Unused ones left behind are.
- **Ordinary issue costs nothing to lose.** The carbine, knife, baton, pistol and vest have no count, so only scarce items leave the stores.
- **A captured item can be issued at once, even if the Bureau can't make it yet.** Armour comes back whole, captured suits included.
- **Agents keep their chosen loadout.** If the stores no longer cover it, whoever came home without the item goes back to ordinary issue first.

**Not built:** provenance tags, the standing cost of using captured gear in its owner's sight, projects opened by a first capture, enemies picking things up, and factions learning from what was left behind.

## Implementation note (2026-12-24): cell carbine and field stim

Two items from this record's lists are built, because the [Stoker's and Vatborn's technology](0016-research-structure.md#implementation-note-2026-12-24-stoker-and-vatborn-technology) starts from them. The details are Claude's choices and open to review:

- **The cell carbine has the carbine's numbers.** Its verb is the water, not a better shot.
- **It is the only gun with a shot count:** 4 a mission, as the placeholder sizes above give for energy weapons. The cell is whole again for the next mission.
- **Current goes where the bullet goes.** A stray electrifies the water it lands in. A bullet lost beyond the map does nothing. A shot at a wall or prop reaches the water beside it.
- **It never lights a fire,** unlike a cut conduit, so a dry shot is only a shot.
- **The field stim is a belt item with the usual rules:** one use, and it comes back free. [ADR 0027](0027-unconscious-bleeding-out-and-captives.md#field-stims-2026-12-24) says what it does to a downed agent.

Not built: recharging and the Wellspring throttling cells. Spare cells came with [ADR 0058](0058-more-gear-from-every-faction.md).

## Implementation note (2026-12-25): backpacks

Clement chose the field medical pack and the jammer as the first two backpacks on 2026-12-25, from a proposal that gave their makers, numbers and stock. Section 1's "each backpack item gets its own rule when built" is answered here for these two.

**The medical pack** (House Amarant) heals someone on an adjacent tile by `HEAL_HP` (4) for `HEAL_AP` (2), `PACK_USES` (2) times a mission.

- **It works on agents and civilians who are standing.** It does not wake or stabilise anyone, so first aid, the field stim and a medic's knack ([ADR 0027](0027-unconscious-bleeding-out-and-captives.md)) keep their jobs.
- **It heals up to what the patient started the mission with,** Toughness included, and never the wearer.

**The jammer** (Panorama) stops press cameras within `JAM_RADIUS` (4) tiles on its own level, for as long as its wearer is standing.

- **It stops the crew becoming witnesses** ([ADR 0012](0012-scrutiny.md)). A crew films creatures, and that is the only thing its footage does today, so this is the whole effect. One that films nothing now can still film later.
- **It hides nothing from anyone else,** and it does not keep the press away.

Claude's choices, open to review:

- **A treated civilian still counts as injured,** in scrutiny and in the bill for covering it up. Otherwise a pack would erase harm the squad did. The code already kept the injuries of people who later turned.
- **Both cost `PACK_PRICE` (30),** like the other gear whose uses come back.
- **Neither slows the wearer.** Section 1's heavy backpacks have no example yet.
- **Panorama can now pay for a finding in gear** ([ADR 0016](0016-research-structure.md)), because it makes something the Bureau can run out of.

The jetpack is built as the Flight harness (H10), under [ADR 0016](0016-research-structure.md#implementation-note-2026-12-26-the-borer-the-husk-and-the-murmuration).

**Not built:** the cell pack, ammo pack and cordon kit, drones for the jammer to hide from, and the research that would let the Bureau make its own of either.

## Amendment (2026-12-25): a helmet slot

- Status: accepted and built. Clement agreed to the slot and the six helmets on 2026-12-25 and asked for them to be built. He has not confirmed the [finer choices](../design/helmets.md#choices-claude-made).
- Amends: section 1 (six slots).

### Context

Clement asked on 2026-12-25 whether the game should have helmets. Section 2 rules out location damage, so a helmet cannot protect the head as such.

### Decision

1. **A seventh slot holds one helmet.** The standard one is free and does nothing.
2. **A helmet changes what its wearer senses and never adds armour.** Every helmet but the standard one also costs the wearer something.
3. **Sight distance and arc can differ between units.** Until now everyone sees `SIGHT_RADIUS`, apart from horrors looking at a Watcher's coat.
4. **The squad can hear.** Only through a listening headset, and only as marked tiles that name nobody.
5. **No helmet reveals a hidden Window** ([ADR 0021](0021-windows-turning-and-shared-sight.md)).

[Helmets](../design/helmets.md) has the six helmets, their makers and prices.

### Options considered

- **Helmets that add armour points.** Easy to build, but it is a second armour slot with one best answer.
- **Helmets that prevent head hits.** It needs the location damage that section 2 rejected.
- **Visors as backpack or belt items.** No new slot, but they would compete with canisters and packs, and an agent's head is where a player would look for them.
- **Looks only.** No cost to the player, and no choice either.

### Consequences

- `Loadout` has a seventh slot. Campaign journals from version 68 and recordings from version 54 hold it, and older ones keep their state hashes.
- Whoever asks what an agent sees asks the `Unit`, in `battle/helmet.rs`, because distance and arc now differ between agents. Guard asks `ranged::guards`, because it keeps the front arc under every helmet.
- `squad_view` leaves out a Silt that only thermal wearers look at. `fog::overlooked` lists those tiles, so the map can draw them as ordinary floor.
- Civilians and enemies keep the sight they had.
