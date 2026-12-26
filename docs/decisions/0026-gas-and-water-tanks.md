# 0026: Gas and water tanks, and how every explosion works (provisional)

- Status: proposed (Clement agreed all five picks and the shared blast on 2026-12-16; see "Review" at the end). Amended 2026-12-17 with oil tanks, barrels for every fluid, and gas leaks (gas barrels, oil barrels and leaks are built; see "Built" at the end).
- Date: 2026-12-16

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Clement asked on 2026-12-16 for gas tanks and water tanks on tactical maps. Today the only sources of surfaces are city systems embedded in walls (ADR 0004, ADR 0010):

- A burst water main floods floor and rubble within `FLOOD_RADIUS` (2) on its level.
- A cut power conduit electrifies the water it touches, or sparks.
- A broken gas line sets fire on its cell and the four cells next to it.

Lines are pipes: they release what flows through them, in a small area. A tank is a store: one object holding a lot of something, standing in the open, where a fight can reach it. Other rules that a tank touches:

- **Ranged combat** (ADR 0023, proposed): a prop next to a target is half cover, and a miss against a covered target hits the cover. Strays hit the first wall or prop on their line. So any tank used as cover will be shot sooner or later.
- **Scrutiny** (ADR 0035). A burst system adds 2. An explosion sets the round’s noise charge to 2.
- **Civilians** (ADR 0025, proposed): an explosion is heard within 12 tiles, a crash within 6.
- **Water and levels** (ADR 0010, review): water does not fall to lower levels in the prototype.
- **Sim boundaries** (ADR 0006, amended): `Battle` changes the map only through `TileGrid`'s checked methods. The grid never touches units.

## Decision (proposed)

**What a tank is.** A tank is a prop (it fills its cell and blocks movement, as props do) holding a stored city system: two new `EmbeddedSystem` variants, `GasTank` and `WaterTank`. Like lines, it has two owners: the part's owner (whoever owns the building or stall) and the contents' owner (the utility that fills it: the Wellspring Authority for gas, the Watershed Conservancy for water). The map builder refuses a tank system on anything but a prop, so a "gas tank inside a wall" can't be made.

Tanks are fragile on purpose: `TANK_HP` 8, the same as a system wall, so two hits from a knife or a carbine (4 damage each) break one. A tank that is damaged but not destroyed does nothing yet (no leaks in the prototype).

**One blast rule for every explosion.** Clement, 2026-12-16: the rules below apply to every explosion, not only gas tanks. An explosion is a source cell plus a profile of five numbers: radius, damage to the part at the source, damage to parts in the area, damage to units, and whether it lights fire. Everything else is shared: how the blast spreads, what it hits, chains, civilians, scrutiny and noise. A thrown grenade starts its blast at the open cell where it lands. A placed charge starts its blast at the wall or prop it is stuck to, and that part takes the source damage.

| Source | Radius | Source part | Area parts | Units | Fire |
| --- | --- | --- | --- | --- | --- |
| Gas tank | 2 | (the tank itself) | 10 | 6 | yes |
| Breaching charge (ADR 0024) | 1 | 20 | 0 | 4 | no |
| Frag grenade (later gear) | numbers set when built | | | | no |

The breaching charge's numbers are the ones ADR 0024 already proposes, so that item needs no new rule: it is this blast with a small profile.

**A gas tank explodes when destroyed,** with the gas tank profile above.

- **Blast area:** every cell within the radius (2 for a gas tank) steps on its level, spreading through open cells the way a flood does. Walls and props stop the spread, and the blocking parts at its edge take the blast. So a wall shields what is behind it, and cracks doing so.
- **Parts** in or at the edge of the blast take the area part damage (10 for a gas tank). That breaks system walls (8 HP) and wooden parts (10 HP) but not a plain wall (20 HP).
- **Units** in the blast area take the unit damage (6 for a gas tank) out of 10 HP, whichever side they are on. Armour, when ADR 0024 lands, soaks it as it soaks any hit.
- **Civilians** in the blast area take the profile’s unit damage. The results screen separates surviving injuries from deaths.
- **Fire,** for profiles that light it, on every cell of the blast area, flammable or not, except that water there turns to steam, as a broken gas line does today. A gas tank is a much bigger gas line.

**A water tank bursts when destroyed.** It floods within `TANK_FLOOD_RADIUS` (3) on its level, one step further than a main, using the existing flood. Everything the water table already does follows: it puts out fire and leaves steam, and a cut conduit next to it electrifies the whole pool. No blast and no damage to units.

**Chains.** A part that any blast destroys releases its own system, in a fixed order (nearest first, then by position), within the same command. A gas tank in the blast of another explodes too, and so does one caught by a grenade or a charge, and a water main in the blast floods. Each part releases once, because a destroyed part is rubble. The whole chain reports every `DamageOutcome` so collateral and scrutiny count each part once.

**Cook-off.** Fire damages a gas tank as if it were flammable: a gas tank in or next to a fire takes `FIRE_PART_DAMAGE` (5) per round in the environment phase, so it explodes on the second tick. The fire is a visible two-round fuse that the player can run from, put out with water, or use. Water tanks do not burn.

**Cover.** A tank is a prop, so it is half cover (−20) under ADR 0023, with no special case. Because a miss against cover hits the cover, hiding behind a gas tank is a gamble the preview shows ("a miss could hit: gas tank"), as it shows any other cover.

**Levels.** A tank affects only its own level, like every other surface and system. A water tank on a roof floods the roof; it does not pour onto the street below. A gas tank's blast does not reach through floors. Both can be revisited together with collapse, which is when levels start to interact.

**Politics.**

- Collateral: the tank part is tallied to its owner and the contents to the utility, like lines. Everything the blast breaks is tallied to its owners.
- Each burst tank adds 2 scrutiny as a system. A blast sets the noise charge for its round to 2. Injuries are scored separately under ADR 0035.
- Noise (when ADR 0025 is built): a gas tank is an `Explosion` (12 tiles), a water tank a `Crash` (6 tiles).
- Witnesses: none. A tank going up is ordinary chaos, not a horror event (ADR 0010).

**Who targets tanks.** The squad can melee or shoot a tank like any part. Enemies don't target tanks on purpose in the prototype, but their strays can hit one.

## Options considered

**Blast**

1. **Flood-style spread, walls shield and take the hit** (recommended). Reuses the flood's walk, so it is cheap to build and test, and it makes walls matter in a city full of them.
2. **Everything within a radius, walls or not.** Simpler to explain, but a tank would hurt people on the far side of a concrete wall, and the preview would look wrong.
3. **Line of sight from the tank.** Most realistic, but a second geometry for one effect, and it disagrees with how water and fire spread.

**Chains**

1. **Full chains within the command, in a fixed order** (recommended). The X-COM moment: one stray in the market sets off the tank, the tank takes the kitchen's gas line with it. Deterministic, and a property test can check each part releases once.
2. **No chains:** a blast damages parts but never releases their systems. Safer to balance, but it breaks the rule that any broken system releases.
3. **Chains delayed to the environment phase.** Gives the player a round to react, but splits one explosion across two moments in the log.

**Cook-off**

1. **Fire damages gas tanks, two-round fuse** (recommended). Fire near a tank becomes a clock, and water tanks gain a use as firefighting.
2. **Fire sets them off at once.** Faster chains, but fire spreading one cell a round makes it near certain, with no window to react.
3. **Fire ignores tanks.** Tanks only go up when hit.

**Water tank on an upper level**

1. **Floods its own level only** (recommended). Keeps Clement's ADR 0010 ruling that water does not fall, and needs no new rule.
2. **Pours onto the level below** around its cell. More dramatic, but it reverses that ruling for one object, and an open-edge test is needed that collapse will want to design properly anyway.

**Cover**

1. **Half cover, like any prop** (recommended). No special case, and the risk comes from ADR 0023's miss rule on its own.
2. **No cover.** Avoids the trap, but a big metal cylinder that doesn't stop bullets is odd.
3. **Full cover.** Makes the trap deadlier, and would need a second kind of prop.

## Reasons

- One blast rule means grenades, charges and tanks can't disagree, and the preview draws every explosion the same way.
- Tanks reuse the system machinery (owners, release, collateral, scrutiny), so the only new rules are the blast and the cook-off.
- A gas tank's blast is the first explosion in the game, and it comes from the city, not from the squad's belt. Grenades and charges (ADR 0024) use the same blast.
- A water tank is the first tool that helps: it can put out a fire or flood a street before a conduit is cut, at a cost to the Watershed.
- Tanks next to cover turn ADR 0023's stray rule into the political choice the design wants: shoot past the gas tank, or move.

## Consequences

- `EmbeddedSystem` gains `GasTank` and `WaterTank`; `TileGridBuilder` refuses them outside a `Prop`.
- `TileGrid` gains a checked `explode(source, profile)` (blast parts, fire, chains). It is reached by `damage` releasing a gas tank, and by `Battle` for a thrown or placed item. ADR 0006's boundary property adds `explode` to the checked methods it rebuilds each change from, next to `damage` and `tick_surfaces`.
- `BlastProfile` (radius, source damage, area damage, unit damage, fire) holds named constants per source, and moves to item data with ADR 0024's data file. The flood takes a radius argument.
- `DamageOutcome::Destroyed` already names the released system. `Battle` reads it and, for any blast, applies the profile's unit damage to its units and wounds civilians in the blast area the grid reports. The grid still never touches units.
- `tick_surfaces` treats gas tanks as burnable.
- The prototype map gains one of each (see `docs/design/tactical.md`). Golden replay values move when it does; review any snapshot change.
- The game crate draws tanks as cylinders, with a blast or flood outline on hover (UX draft, PR 19).
- Tests: a scenario for each tank, walls shielding a blast, a chain into a gas line, a two-round cook-off, a rooftop water tank staying on its level, and a property test that every part releases at most once in a chain.

## Review (2026-12-16)

Clement agreed all five recommended picks: blast spreads like a flood and walls shield, full chains within the command, a two-round cook-off, rooftop water stays on its level, tanks are half cover. He also asked that the same rules apply to every explosion, so the blast is now one shared rule with a profile per source. The record stays proposed until Clement merges it.

## Amendment (2026-12-17): oil tanks, barrels and leaks

Clement asked on 2026-12-17 for tanks and barrels of oil, and the same for water and gas. This adds to the rules above and changes none of them: gas and water tanks keep their profile, chains, cook-off, cover and levels exactly as decided. The surfaces it uses (oil, burning oil, gas) are in ADR 0010's 2026-12-17 amendment. The [interactive terrain amendment](0036-interactive-terrain-forced-movement-and-falling.md) implements the gas barrel and its radius 1 blast. Only blasts of radius 2 or greater cause knockback. Oil barrels and gas leaks were built on 2026-12-25. Oil tanks and water barrels remain proposals.

**Contents and sizes.** A stored fluid is gas, water or oil, and each comes in two sizes: a tank (the rules above) and a barrel. Both are props holding an `EmbeddedSystem`, with the part's owner and the contents' owner, as above. Oil's contents belong to the Caisson Syndicate (machine oil) or House Amarant (cooking oil), set on the map.

| Container | HP | When destroyed |
| --- | --- | --- |
| Gas tank | `TANK_HP` 8 | Blast, radius 2 (above) |
| Gas barrel | `BARREL_HP` 4 | Blast, radius 1: area parts 6, units 4, fire |
| Water tank | 8 | Flood, radius 3 (above) |
| Water barrel | 4 | Flood, radius 2 |
| Oil tank | 8 | Spill, radius 2. By fire: fireball, radius 1: area parts 6, units 5, fire; the spill lands burning |
| Oil barrel | 4 | Spill, radius 1. By fire: fireball, radius 1: area parts 4, units 3, fire; the spill lands burning |

A barrel is one step smaller than its tank and breaks in one hit from a knife or carbine. It is a prop, so it fills its cell, blocks movement and is half cover, with no special case.

**Shot oil spills; burning oil bursts** (Clement, 2026-12-17). Shot oil drums rarely explode, but players expect barrels to, so oil does both depending on what breaks it.

- Destroyed by an ordinary hit (melee, an ordinary round, a stray, a blast without fire): it spills. An oil slick spreads through floor and rubble like a flood, and nothing burns until fire reaches it.
- Destroyed by fire (cook-off, a blast that lights fire such as a gas tank's, or a fiery attack, see below): it bursts in a fireball, an explosion under the shared blast rule with the oil profile in the table above, and the spill lands burning: the whole slick becomes burning oil (ADR 0010).
- **Fiery attacks** (Clement, 2026-12-17): an attack can carry a `fiery` tag, set per weapon or ammunition in the item data (ADR 0024, proposed). Incendiary and explosive rounds are fiery; ordinary ballistic rounds and melee are not. A fiery hit that destroys an oil container counts as destroyed by fire. Which items are fiery (energy weapons, for example) is decided with the gear, not here. What else the tag does to the cell it hits is open.
- So a shot oil barrel is a trap the player can set and then light, and an oil barrel next to a gas tank turns the gas blast into a second fireball and a long fire.

**Cook-off** works for oil as for gas: fire in or next to an oil container damages it by `FIRE_PART_DAMAGE` (5) per round. A tank goes on the second tick, a barrel on the first, since a barrel has 4 HP. Water containers still don't burn. Gas barrels cook off on the first tick too.

**Leaks.** Gas tanks and gas barrels that are damaged but not destroyed now leak gas, under ADR 0010's amendment: a cloud around them for `GAS_LEAK_ROUNDS` (3), after which the container is empty and becomes a plain prop. A leaking container is the fuse; a spark finishes the job. Oil and water containers don't leak; damaged ones do nothing until destroyed.

**Chains** are unchanged: a barrel in a blast releases like any part, once, in the fixed order.

**Politics.**

- Collateral: the container part to its owner, the contents to theirs, as above.
- Scrutiny: every container is a system, so +2 when it goes. A gas barrel, or an oil container bursting in a fireball, is an explosion (+1 gunfire that round). A spill or a flood is not.
- Noise (ADR 0025): a gas barrel or an oil fireball is an `Explosion`; a spill or a flood is a `Crash`.

**Movable barrels.** A shove can move a gas barrel across the floor or over an open edge. Carrying and throwing remain open.

**Consequences.** `EmbeddedSystem` gains `GasBarrel`, `WaterBarrel`, `OilTank` and `OilBarrel` (or a container kind plus a size; the code decides), all refused outside a `Prop`. `BlastProfile` gains the gas barrel and the two oil fireball rows. Whether an oil container was destroyed by fire is read from the `DamageOutcome` cause, so the grid needs to know the cause of the final damage: fire, a fiery blast, or a fiery attack. The spill reuses the flood's walk with oil. Tests: a scenario per container, a shot oil barrel spilling without fire, an incendiary round bursting one, an oil barrel cooking off into a fireball and a burning slick, and a leaking gas tank flashing when fire reaches the cloud.

## Proposed amendment (2026-12-17)

[ADR 0028](0028-rules-consistency-fixes.md#implementation-status) records the adopted civilian damage and harm costs.

## Built (2026-12-17)

Built in `sim::grid` (`GasTank`, `WaterTank`, `TANK_HP`, `TANK_FLOOD_RADIUS`, `BlastProfile`, `GAS_TANK_BLAST`, `TileGrid::explode` and `damage_chain` in `grid/blast.rs`) and `sim::battle` (units and civilians caught in a blast), with tests in `crates/sim/tests/tanks.rs`. The prototype map has both tanks at the cells `tactical.md` names. Where the text left a choice, the code takes the reading below:

- **Parts "in" the blast.** A blast walks through open cells, so the only parts it reaches are the walls and props at its edge. Floors and rubble under it take no damage: floors are not targetable while collapse is out of scope. Since [ADR 0055](0055-collapse-and-easy-breaking.md) a blast also damages the raised floors it covers.
- **Chains are reported through `TileGrid::damage_chain`,** which lists every part damaged (the part hit first) and every blast. `TileGrid::damage` still applies the whole chain to the map but returns only the first part's outcome, for tests and map setup; every path that counts collateral uses `damage_chain`.
- **Cook-off counts once a round per tank,** however many burning cells touch it, so it always takes two rounds. Flammable parts still take damage once per fire beside them, as before.
- **Units in the blast take the unit damage after the command,** with the same follow-up as a Silt shorting out: a unit at 0 HP dies, and if it was the active unit the next turn starts. A unit that breaks a tank next to it is in its own blast.
- **Civilians in the blast**, including press and unturned Windows, collapse at zero HP. Another impact while down is fatal. The results screen counts each person once at the highest severity.
- **Scrutiny.** A tank is a burst system (+2), and a blast sets that round’s noise total to 2, including any earlier gunfire.
- **Drawing.** Until tanks have their own model, the view draws them with their utility's shade (gas or water).

## Built: oil barrels and gas leaks (2026-12-25)

Clement approved building the 2026-12-17 amendment on 2026-12-25. Gas leaks and oil barrels follow it as written. An oil barrel can be shoved like a gas barrel and spills where it breaks. [ADR 0010](0010-surfaces.md#built-oil-foam-and-gas-leaks-2026-12-25) lists the choices about the surfaces.

**Left out for now:** oil tanks and water barrels, because the maps have no use for them yet, and the `fiery` tag on weapons, because no weapon carries incendiary rounds. Until then a barrel bursts only when fire or a blast that lights fire breaks it.
