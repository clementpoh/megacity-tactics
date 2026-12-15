# 0024: Equipment: slots, wearing armour and recovery (provisional)

- Status: proposed
- Date: 2026-12-15

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

ADR 0022 says people escalate by gear and the agency gets gear by license, trade or theft, but nothing says what gear is. Its consequences note that units need loadouts first: today every unit has the same melee attack. ADR 0023 (proposed, PR 20) gives units a placeholder weapon and settles shooting, with no ammunition in the prototype. ADR 0016 says acquired faction gear opens conventional research. The UX draft (PR 19) shows health as pips and leaves location damage undecided. story.md fixes the tech level: matter-poor, ballistics and charges are common, energy weapons run on metered Wellspring cells, and loadout is a political choice. "Fun to the end" warns against logistics busywork and damage-only upgrades.

Clement asked on 2026-12-15 how equipment should work. The full design is in `docs/design/equipment.md`.

## Decision (proposed)

1. **Four slots, no weight.** Weapon, armour and two belt slots, each belt slot one use. Bare-handed melee needs no slot. Bulk is paid only by heavy armour (each step costs more AP units) and heavy weapons (they also take a belt slot).
2. **Ablative armour, no location damage.** Armour points soak damage before HP and do not return in the mission. Worn armour is repaired after the mission for funding and time. Health stays as pips, with an armour row; no body diagram. Effects such as slowed or disarmed come from specific weapons as statuses (ADR 0009 style), not from hit locations.
3. **Belt items are used up.** Throws land exactly on a visible cell in range, with no roll; the area effect carries the risk. Placed charges go off at the start of the placer's next turn. Explosions count as gunfire for scrutiny and make no witnesses.
4. **Ammunition only for energy weapons.** Ballistics have none in the mission; their upkeep is paid in the city. Energy weapons carry one Wellspring cell with a fixed number of shots per mission, recharged at headquarters and throttled by Wellspring standing, with no recharge during the Dimming.
5. **Dropped gear can be picked up.** A dead unit drops what it carries. Taking an item costs 1 AP from the same or an adjacent cell. Using captured faction gear in sight of that faction's people costs standing at the end of the mission.
6. **An armoury with provenance, persistent loadouts that refill themselves.** The stockpile counts items tagged by how they were obtained (licensed or bought, traded, captured, made). Loadouts stay with soldiers and refill from stock before each mission; the prep screen shows only shortages.
7. **Recovery depends on holding the field.** If no enemy is left standing, everything on the map comes home. If the squad withdraws, only what it carries does. The first captured item of each faction kind opens a conventional research project (ADR 0016).
8. **Prototype set:** carbine, pistol, patrol vest (3 points), smoke canister (thrown cloud that blocks sight and witnessing like steam), breaching charge (placed, 20 damage to the part).

## Options considered

**Carrying**

1. **Fixed slots, no weight** (recommended). Readable, quick to edit, and leaves AP as the only budget in the fight.
2. **Weight against a strength stat,** with overload cutting AP, as in the 1990s X-COM games. Rich, but it is the inventory management "Fun to the end" warns about, and with 4 AP a turn every point of overload is a large penalty.
3. **A free grid inventory** (item tetris). Most flexible, most busywork.

**Armour**

1. **Ablative points that wear down and cost repair** (recommended). Each hit visibly changes something, armour matters against every weapon, and repair ties the fight to the matter-poor economy. With the placeholder numbers a vest turns a pistol's 4 hits to kill a soldier into 5: (10 HP + 3) / 3 damage = 4.33, so 5 hits, against 10 / 3 = 3.33, so 4.
2. **Flat reduction per hit.** Stays useful all mission, but weak weapons become useless against heavy armour, and the gap grows with every tier: stat escalation.
3. **Location damage** (head, torso, arms, legs, each with its own armour), as in Apocalypse. Rich and memorable, but each hit needs a second roll, previews must show four numbers, and the UI needs the body diagram. Specific effects can come from weapons instead.

**Throwing**

1. **Lands exactly, no roll** (recommended). The preview shows the exact area, and the risk is in what the area contains, which fits "the sim decides, the UI asks" and the political preview.
2. **A percent roll with scatter,** like a shot's miss in ADR 0023. Consistent with shooting, but an explosion that scatters next to a gas line makes the preview a guess.

**Ammunition**

1. **Energy cells only** (recommended). Rationing appears where the story wants it (the Wellspring dependency and the Dimming) and nowhere else.
2. **Magazines for every gun.** Familiar, adds a reload decision, but is bookkeeping on every turn.
3. **None at all.** Simplest, but loses the Dimming's rationing and the Wellspring's lever.

## Consequences

- **`Unit` gains a `Loadout`** (weapon, armour with remaining points, two belt slots) and the state hash covers it. Item kinds are a small enum for the prototype and move to a data file later (AGENTS.md: data over hard-coding).
- **Battles start from loadouts.** The prototype map's units, and the replay's starting parameters, name each unit's loadout, so golden values move when this is built.
- **New commands:** `Throw { unit, item, at }`, `Place { unit, item, at }`, `PickUp { unit, at }`. Each refuses with a reason the HUD can show. A placed charge is battle state that goes off at the start of its placer's turn.
- **Smoke is a new cloud** alongside steam in the surfaces table (ADR 0010). That extends ADR 0010's prototype set of three surfaces plus steam, which the milestone limits to 2 or 3 surface types; smoke reuses steam's rules, so it adds a source, not an interaction.
- **Dropped items are battle state:** items on cells, drawn by the game and covered by the hash.
- **The mission report gains recovered gear** and, later, the standing cost of using captured gear in view of its owner.
- **The city layer gains an armoury** (`BTreeMap` of item kind and provenance to count) and repair and recharge costs. Not needed for the prototype battle.
- **UX:** an armour row on the health pips, throw and charge previews that list everything in the area, a pick-up action, and a "short" list on the prep screen. Location damage notes in the UX draft can be removed.
- **Tests:** armour soaks before HP and never goes below zero (property), a charge goes off on the right turn and breaks a wall, smoke blocks sight and witnessing, a dead unit's items drop on its cell, and recovery differs between holding the field and withdrawing.
