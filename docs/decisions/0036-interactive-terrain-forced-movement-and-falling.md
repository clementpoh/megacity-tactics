# 0036: Interactive terrain, forced movement and falling (provisional)

- Status: accepted, playable with the limits below (Clement decided every open question on 2026-12-20; see "Review" at the end)
- Date: 2026-12-19

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Clement asked on 2026-12-19 for terrain features a unit can interact with, for pushing and other mechanics that move units, and for falling and fall damage. His guiding principle (2026-12-17) applies: rules should be intuitive and natural.

What the proposal has to fit:

- **Levels change only at stairs** (ADR 0007, accepted). Stairs are one column, ladder-like. A cell with no floor, rubble or stairs is air and nobody can stand in it, so today nobody can walk off a deck. The lobby lift (ADR 0034) is the only other link.
- **Destruction and collapse** (ADR 0004). Parts have HP, material and owners, and leave rubble. Collapse follows support rules, not physics, and is not built; it waits for the floor and content split (ADR 0007 review). Floors are not targetable yet (ADR 0026, "Built").
- **Surfaces** (ADR 0010): fire burns, electrified water knocks down, steam blocks sight. Water does not fall to lower levels.
- **Tanks and blasts** (ADR 0026): one blast rule with a profile per source, flood-style spread, walls shield, full chains in a fixed order.
- **Down units** (ADR 0027): every hit is lethal or non-lethal; any lethal damage to a down unit kills it.
- **Directional cover** (ADR 0023): cover comes from the map beside the target on the shooter's side and is never stored. Watch fires at the first enemy that steps into the watcher's arc.
- **Facing** (ADR 0019), **eight neighbours for every adjacent action** (ADR 0028, section 11), **armour soaks attacks and blasts only** (ADR 0028, section 12).
- **Existing controls** (ADR 0034, built): shutter, reception console, lobby lift, steam vent. Each costs 1 AP from the same floor, one orthogonal step away or underfoot, and a destroyed fixture loses its function.
- **Open in ADR 0026:** whether barrels can be pushed, carried or thrown. **Listed in tactical.md:** doors and cordons as ways to block sight lines.

Hit points for reference: squad 10, human enemy 8, Window 8, Silt 4, civilian 3 (ADR 0027, proposed).

## Decision

The proposal has one rule for each of the three asks, so that every source (a shove, a blast, a creature, a collapse) uses the same rules:

1. **Interacting** uses one verb, and every feature is a grid part.
2. **Forced movement** moves a unit one cell at a time, and every cell it reaches is handled the same way.
3. **Falling** starts whenever something ends up in air, whatever put it there.

### 1. Interactive terrain

**One verb.** `Interact` is the command ADR 0034 already uses, generalised: an active, standing unit spends `INTERACT_AP` (1) on a fixture on its own level, on its cell or one of its eight neighbours (ADR 0028, section 11, replacing 0034's orthogonal-only reach). A refused interaction costs nothing. A fixture is a map part, so it has HP, a material and an owner. A destroyed fixture loses its function, and using one is never collateral.

ADR 0034's shutter, console, lift and vent become fixture kinds under this rule with no change to what they do. The proposal adds these kinds, each chosen because it changes something the game already models (sight, movement, a surface or a level):

| Feature | Interact does | Why it matters |
| --- | --- | --- |
| **Door** | Opens or closes. A closed door is a wall of its material for movement, sight and cover. An open door is a floor. | It blocks a sight line in one action: a way to keep civilians from witnessing, as tactical.md already promises. |
| **Locked door** | Opened only from its console, or by breaking it. | A route that costs a choice: noise and collateral, or a detour. |
| **Shut-off** (water valve, gas valve, power breaker) | Turns off one connected line. While it is off, breaking that line releases nothing. A breaker also ends the charge in any water that its conduit electrified. Turning it on again restores the line. | Defuses a hazard before a fight, or sets a trap to switch on later. |
| **Hydrant** (Watershed) | Floods `HYDRANT_FLOOD_RADIUS` (1) on its level, with the existing flood. | A deliberate way to put out a fire, or to set up a live-water trap. |
| **Hatch** (service floors) | Opens or closes. An open hatch is a hole: a drop goes through it (section 3). Opening is refused while someone stands on it. | A one-way route down, and the edge for a shove. |
| **Suspended load** (chandelier, cargo hook, hanging sign) | Its control releases it. Attacking its mount (`MOUNT_HP` 4) releases it too. It falls as an object (section 3). | Lets the player drop a heavy object on enemies below, at a collateral cost to the owner. A Senate chandelier is expensive. |
| **Movable prop** (cart, crate, bin, barrel) | Not an `Interact`: it is shoved (section 2). | Moving cover, and barrels that can be pushed into position or off an edge. |

**Who uses fixtures.** Anyone can walk through doors. When a fleeing civilian or an enemy steps into a closed, unlocked door, the door opens as part of the step. The squad does the same for `DOOR_STEP_UNITS` (2 AP units, half an AP) on top of the step. Closing a door is an `Interact`. Visiting faction teams already use the console (ADR 0034). In the prototype, enemies use doors and nothing else.

**Politics.** Turning off a shut-off is an outage, which ADR 0012 already lists as visible. It adds `OUTAGE_SCRUTINY` (1) once for each line, and no collateral, because nothing is broken. Opening a hydrant uses the utility's water: it adds no scrutiny and no collateral (open question 9).

### 2. Forced movement

**One displacement rule.** A unit is moved a number of cells in one of the eight directions, one cell at a time. Its facing does not change. Each step reaches one of these cells:

| Next cell | Result |
| --- | --- |
| Open, standable and empty | The unit moves in. A surface there applies as if the unit had stepped in: fire sets it burning, live water knocks it down. |
| Air (no floor, an open hatch, a broken rail edge, a hole) | The unit moves in and falls (section 3). The rest of the push is lost. |
| A wall, prop, closed door or rail | A **slam**. The unit and the part each take `SLAM_DAMAGE` (2) and the unit stops. If that destroys the part, the unit carries on into the cell (a broken pane or stall becomes rubble, and a broken rail opens the edge). |
| Another unit | Both take `SLAM_DAMAGE` and neither moves. |
| A diagonal between two walls | Blocked as a slam against the nearer wall, as ADR 0028 section 11 refuses any action through that corner. |

Slam and fall damage are **lethal** (ADR 0027): being thrown against a wall or off a gallery is not a takedown. Armour does not soak them (ADR 0028, section 12: attacks and blasts only).

**Not displaced:** down units, because moving a body is carrying, which comes later. Also large (multi-tile) units, and any kind whose data says so (Silt, see open question 11).

**Sources:**

- **Shove** (`SHOVE_AP` 2, the cost of a melee attack). A unit shoves the target on a neighbouring cell `SHOVE_DISTANCE` (1) cell straight away from itself. It rolls the melee hit chance: 80, or 100 from outside the target's front arc (ADR 0019). A miss spends the AP. The shove deals no damage of its own, so whatever it causes comes from the cell it sends the target to. That makes it the verb for using the terrain: push an enemy out of cover, into fire, into live water or off an edge. The preview shows the landing cell and everything that will happen there, as a blast preview does.
- **Shoving a movable prop** uses the same command, with no roll, because a crate does not brace. If the cell beyond is blocked, the command is refused. If it is air, the prop falls. A shoved prop moves its cover with it, so the cover a unit has is still read from the map (ADR 0023).
- **Blast knockback, big blasts only** (Clement, 2026-12-20). A blast whose radius is at least `KNOCKBACK_MIN_RADIUS` (2) knocks units back `BLAST_KNOCKBACK` (1) cell. Smaller blasts only damage. So a gas tank (radius 2) throws people, and a breaching charge, gas barrel or oil fireball (radius 1) does not. Grenades and launcher rounds follow from their radius when they are built. After the blast's damage, each single-tile unit in the area is pushed straight away from the source. Units farthest from the source move first, with ties broken by position, so the result is the same in every replay. A unit on the source cell is knocked down instead. Blasts do not move props, which keeps chains simple. Size comes from the radius the profile already has, so the profile needs no new number.
- **Creatures** can have displacement attacks in their kind data: a pull toward the creature, a drag into water or a fling. The [Vatborn](0047-vatborn.md) uses this step table for a one-cell punch or a telegraphed two-cell Haymaker. Pulls and drags remain proposals.

**Civilians.** A civilian can be shoved, for example out of a doorway or a sight line. The shove alone is not harm. Any damage it causes (a slam, a fall or a hazard) is deliberate harm (ADR 0028, section 3), because the preview showed it and the player chose it. Blast knockback on civilians is accidental unless the blast was confirmed with civilians listed, as for all blast damage. Seeing a shove is violence and frightens onlookers (ADR 0025).

**Watch** (Clement, 2026-12-20). A unit that is shoved, knocked back or lands from a fall in an enemy watcher's arc and range draws the watch shot, as if it had stepped there. Pushing an enemy into a teammate's watch is a legitimate tactic. A watch still fires only once, so a blast that throws several units into one arc draws one shot, at the first unit to arrive in the knockback order.

### 3. Falling

**When.** Anything that ends up in air falls straight down its column. That covers:

- a unit pushed off an edge,
- a unit that drops on purpose,
- a hatch opening beneath someone, which is refused while occupied, so it does not happen from an `Interact` in this proposal,
- a released suspended load,
- a shoved prop,
- and, once collapse exists, everyone on a floor that fails.

**Where it lands.** It lands at the first cell down the column that is standable (floor, rubble or stairs) or blocked (a wall or prop). It never stops in mid-air.

- Landing on a wall or prop: the part takes the fall damage. If that destroys it, the faller lands on the rubble. Otherwise it lands on the nearest free standable cell around that part, on the same level, in a fixed order.
- Landing on a unit: both take the fall damage, and the faller lands on the nearest free cell, in the same fixed order.

**Damage by levels fallen** (one level is one grid step, whatever the storey's drawn height):

| Effective levels fallen | `FALL_DAMAGE` | Also |
| --- | --- | --- |
| 0 | 0 | Safe from fall damage and posture effects |
| 1 | 2 | Prone (ADR 0009) |
| 2 | 6 | Knocked down |
| 3 or more | 12 | Knocked down if still conscious |

How these numbers play out:

- One level: a soldier goes from 10 to 8 and spends 1 AP to stand. A civilian goes from 3 to 1 and survives.
- Two levels: a soldier goes from 10 to 4. A human enemy goes from 8 to 2. A civilian goes from 3 to 0 and bleeds out.
- Three levels: 12 is at least 10, so everyone human goes down. Fall damage is lethal, so a soldier or civilian is bleeding out and a human enemy is dead.

**A fall on purpose, or into water, counts one level less.**

- **Drop** is a new command. A unit steps off an unrailed edge into a neighbouring air cell, or down an open hatch or hole on its own cell, for the cost of a step. Counted one level less, a one-level drop does no damage and does not knock the unit down, and a two-level drop counts as one (2 damage and prone).
- **Water.** A fall that lands in a permanent pool (the built-in pools and service channels in [fittings.md](../design/fittings.md)) also counts one level less. Both reductions stack, down to zero. A flood surface is too shallow to count.

This changes ADR 0007's rule that only stairs change levels. Dropping becomes a second way down. Going up still needs stairs or a lift (or a [flight harness](../design/research.md#flight-harness) in the backpack slot, added 2026-12-26).

**Down units fall like anyone, and fall damage is lethal, so a down unit that falls dies** (ADR 0027).

**Objects fall by the same table.**

- The object takes the fall damage as part damage.
- Whatever it lands on takes the same damage: a unit below, or the part below.
- Example with ADR 0026's numbers: a barrel (4 HP) survives a fall of one level and breaks after two. A tank (8 HP) breaks after three. A gas barrel that breaks on landing explodes where it lands, so pushing one off a gallery onto enemies below is a grenade the city supplied.
- A suspended load lands as rubble on its cell.

**Noise and politics.**

- A fall of two or more levels is a `Crash` (6 tiles, ADR 0025).
- Parts broken by slams and falls are collateral to their owners, as always.
- A horror falling into view makes witnesses as any horror in view does. Nothing new is needed.

### 4. Rails

Galleries, balconies and walkways are drawn with rails (ADR 0032), but the grid has no rails. Forced movement needs an answer, or every gallery edge becomes a cliff to shove enemies off.

- **A rail is a low barrier on a deck edge.** It stops forced movement and drops: a push into it is a slam. It does not block sight or shots, and it gives no cover (open question 3). Walking past it was already impossible, because the far side is air.
- `RAIL_HP` (4): one knife or carbine hit breaks it, and a single slam (2) does not. So a guarded edge takes two actions to use: break the rail, then shove. A broken rail is gone, not rubble, and that edge is open.
- **The generator rails every deck edge by default** (as drawn today). Unrailed edges are deliberate: shafts, roof edges, loading bays, holes left by destruction, and later collapse.
- How the grid stores a rail is left to the build: an edge flag on the deck cell, or a part in the air cell beside it that only forced movement reads. The floor and content split (ADR 0007) may settle it.

### Original implementation order

If Clement accepts this, the smallest playable slice is:

1. falling and the fall table,
2. shove and the displacement table,
3. rails and drop,
4. doors.

Each step can be playtested on its own maps. Shut-offs, hydrants, hatches, suspended loads, movable props and blast knockback follow, each with its own scenario tests. Collapse remains a separate decision.

## Options considered

**No roll to use terrain features; shots still roll** (Clement, 2026-12-20). An `Interact`, a shove of a movable prop and a melee attack on a part (a rail, a chandelier mount, a valve, a wall) always succeed, as melee against parts already does (ADR 0023). A shot at a part rolls, when direct ranged attacks on parts are built: hitting a chandelier mount across a hall is a shot like any other.

**Should a shove against a unit roll?**

1. **Roll the melee hit chance** (chosen 2026-12-20). The same 80, or 100 on a flank, as any melee. It is consistent with the knife and the baton, and it makes a gallery shove a gamble rather than a certainty.
2. **Always succeed.** Easier to read, but two AP becomes a guaranteed kill wherever there is an unrailed drop of three levels.
3. **Opposed by bulk.** A heavier target resists. This is more natural, but it adds a second stat to every shove (open question 12).

**What forced movement does to damage**

1. **Lethal slam and fall damage** (chosen). One rule, and it matches what falling does to a body.
2. **Non-lethal slams, lethal falls.** A shove into a wall becomes a takedown tool. That is more nuanced, but then a blast victim slammed into a wall comes out unconscious instead of bleeding out, which reads oddly.

**Fall damage shape**

1. **A short table: 2, 6, then 12** (chosen, to playtest). Easy to read on the preview, and three levels is serious for every human.
2. **Linear, 3 per level.** Simpler arithmetic, but a two-level fall (6) would be the same as the table's and a three-level fall (9) would leave a soldier standing.
3. **Squared, 2 × levels².** Gives 2, 8 and 18. It is natural (falls get much worse with height), but 8 kills a human enemy at two levels, which makes a two-level shove a kill.

**Blast knockback**

1. **A number in the blast profile, 1 cell for every source.** Explosions throw people, so blasts near galleries matter, and the shared blast rule stays shared.
4. **Big blasts only, by radius** (Clement's pick, 2026-12-20). A breaching charge that throws its user across the room would feel wrong; a gas tank that doesn't would too.
2. **None.** Fewer cases to test, but blasts next to an edge feel inert.
3. **Only units next to the source.** Smaller, but it is a second radius inside every blast.

**Rails**

1. **Rails on every deck edge by default, stop forced movement, low HP** (chosen; no cover from rails for now). This matches what the player sees.
2. **No rails: every edge is open.** Shoving off galleries becomes the dominant move on every multi-level map.
3. **Rails as half cover too.** A solid balustrade would give cover, but this changes cover on every gallery and moves golden replays. Better decided separately.

**Voluntary drops**

1. **Allowed, one level less** (chosen). Natural: a person can hang and drop a storey. It also gives flanking routes down without new stairs.
2. **Not allowed:** stairs stay the only way down, and falls only happen by force.

## Reasons

- One table each for interacting, being moved and falling means every source (a shove, a blast, a creature, a collapse, a dropped barrel) behaves the same, so the preview can draw them all the same way and tests cover each table once.
- A shove does no damage of its own, so its value comes from the map: edges, fire, live water, glass and cover. That makes terrain matter, which is the point of the request.
- Every new feature changes something already modelled (sight, movement, surfaces or levels), so none needs a new subsystem.
- Rails and the roll keep shoves from becoming the best attack on every gallery, and the preview keeps every outcome visible before the player commits.

## Consequences

- `Command` gains `Shove { unit, at }` and `Drop { unit, to }`. `Interact` covers the new fixture kinds. All are refused with a reason the HUD can show.
- `sim` gains a displacement routine (the step table) and a fall routine (the landing search and the fall table), both integer and ordered by position. They run from `Battle`, which changes the map only through `TileGrid`'s checked methods (ADR 0006): slams and falls on parts go through `damage` or `damage_chain`.
- Knockback reads the radius `BlastProfile` already has, against `KNOCKBACK_MIN_RADIUS`.
- `MapPart` or the fixture data gains door state, line shut-off state, hatch state, the movable flag and suspended loads. Unit kinds gain an "immovable" flag.
- Golden replays move only when a scenario uses the new commands or a blast with knockback hits a unit. Review any snapshot change.
- The preview shows the landing cell, slams, the fall and its damage for every shove, drop and blast ([Tactical UX](../design/interface/tactical-ux.md)).
- **Tests:**
  - A scenario for each row of the step table.
  - A shove off an unrailed two-level edge.
  - A rail that holds against one slam and breaks on a second.
  - A one-level drop that costs nothing.
  - A dropped gas barrel exploding on landing.
  - A door that blocks witnessing.
  - A breaker that kills live water.
  - A property test that displacement never puts two units in one cell or a unit in a wall.
  - A property test that knockback order is the same for every permutation of the unit list.

## Amends

- **ADR 0007:** levels also change by dropping. Going up is unchanged.
- **ADR 0026:** blasts of radius 2 or more knock units back. The open question on pushing barrels is answered: barrels can be shoved. Carrying and throwing them is still open.
- **ADR 0023:** forced movement into a watcher's arc draws the watch shot, as a step does.
- **ADR 0034:** controls are fixtures under the `Interact` rule, with eight-neighbour reach.
- **ADR 0004:** collapse drops units and debris by section 3 ([ADR 0055](0055-collapse-and-easy-breaking.md)).

## Decided questions (2026-12-20)

Clement answered every open question on 2026-12-20: "agree generally", with the changes marked.

1. **A shove against a unit rolls** the melee hit chance. Using terrain features never rolls. Shots at parts roll (his change).
2. **Slams and falls are lethal.**
3. **Every deck edge is railed by default** and rails stop forced movement. Rails give no cover for now.
4. **The amended fall table is 2 plus prone, 6 plus knockdown, then 12 plus knockdown for survivors,** to playtest.
5. **Deliberate drops are allowed,** counted one level less.
6. **Forced movement into a watcher's arc draws the watch shot** (his change: natural, and a legitimate tactic).
7. **Only big blasts knock back:** radius 2 or more, one cell (his change).
8. **Down units can't be shoved** until carrying exists. (Carrying is built, and they still can't: move them by carrying.) A hatch can't be opened under someone.
9. **A shut-off is an outage (+1 scrutiny).** Opening a hydrant is free.
10. **Doors open on the step** for half an AP. Closing one is an `Interact`.
11. **Silt and large units can't be displaced,** set by kind data.
12. **Heavy armour and naturally heavy bodies resist displacement.** See the amendment below.
13. **Human enemies get the shove later,** once their AI can see edges and hazards.
14. **Permanent pools soften a fall** by one level.

## Review (2026-12-20)

Clement said the proposal "sounds good" on 2026-12-20 and decided two points:

- **No roll to hit terrain features.** Interacting, shoving props and attacking parts always succeed (section 2 and "Options considered").
- **Big blasts knock people back.** Radius 2 or more, one cell (section 2).

Later the same day he accepted the rest, with three changes: shots at parts still roll, forced movement into a watcher's arc draws the watch shot, and heavy armour should resist shoves eventually. See "Decided questions". Implementation notes follow.

## Playable scope and amendment, 2026-12-20

This record governs terrain. [Targeting](0040-tactical-targeting.md) governs sight, exposure and shot modes. New direct shots roll once with Standard accuracy, range, height and agent modifiers. A miss spends AP and creates noise without dealing part damage. Replaying an older `shoot_part` preserves its guaranteed hit and draw order. Layout 1 rebuilds the old section without the new controls or blast displacement. Layout 2 records the device positions and links. Layout 3 ranks sockets by permanent routes through the section and searches for both halves of a movable fitting together. See the [placement audit](../design/playtests/terrain-audit.md#where-actions-change-a-route). Campaign saves and standalone recordings select the original generator by layout version before checking the recorded bindings and hashes.

Clement chose these five additions. All use the same 1 AP interaction, reach and destruction rules. Values are provisional.

| Fixture | Effect | Constraint |
| --- | --- | --- |
| Privacy curtain | Toggle an opaque screen across the cell. The tile remains walkable. | A sight trace through the cell fails while drawn. |
| Sliding shelves | Move the shelf and its cover to the adjacent bay. Operate it there to return it. | The destination must be dry and empty. |
| Retractable bridge | Remove or restore a single walkway span at the control. | Like the hatch, it refuses an occupied span and stores the original slab. |
| Drain | Clear connected surface water, including charged spills, touching the grate. | Built-in basins remain. |
| Public address terminal | Direct bystanders within six orthogonal steps on this floor to evacuate. | Press stay on duty. Normal civilian movement handles the route. |

The current maps use generic cargo hoists, trolleys and small gas barrels. A gas barrel has 4 HP and uses the radius 1, 6 part damage, 4 unit damage profile from ADR 0026. The mount and impact cell are separate. The control highlights the landing when visible. The falling load leaves rubble on an open floor. An intact obstruction takes the fall damage. The prototype stores one part per cell, so movable cover needs a free dry floor or rubble cell. A fall that would have no valid landing cannot be ordered. An opening never has a standing occupant, so the drop order targets adjacent air.

Civilian impacts use the HP and bleeding rules in [ADR 0028](0028-rules-consistency-fixes.md#implementation-status). Injuring the civilian being shoved costs 2 scrutiny and 20 before the band multiplier, twice the accidental injury rate. Press harm doubles again. A fatal impact replaces the injury charge. Enemies choosing to shove remains future work. [Collapse](0055-collapse-and-easy-breaking.md) is built. Carrying, large creatures and heavy armour have been built since.

## Resistance to knockback

Natural weight (currently the Vatborn) and heavy armour each confer the same one-tile reduction. They never stack. Apply it once to the total distance before checking the first tile. This prevents a shove from being attempted against a heavy unit, saving AP and the hit roll. Blast damage still applies, including existing effects at the centre, but a one-tile push cannot move a heavy survivor. A two-tile Haymaker moves them one tile, with normal collision and landing rules. No reduction applies to vertical fall height. Multi-tile creatures remain immovable. Heavy plate from the campaign's [loadouts](0024-equipment-and-loadouts.md) counts as heavy armour.

**Muscle grafts** ([ADR 0016](0016-research-structure.md#implementation-note-2026-12-24-stoker-and-vatborn-technology)) give a shove two tiles of force. The same reduction applies, so a grafted agent moves a heavy target one tile. A wall, a drop or another body ends the push early, as it does for a Haymaker.
