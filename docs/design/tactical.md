# Tactical

## Tactical layer

Squad missions are the core of the game, and they take place in civilian spaces where every choice carries both a political cost and a secrecy cost.

- **Witnesses.** Civilians who see something raise panic and weaken the cover-up.
- **Collateral damage.** The host reacts through standing. Other owners can claim compensation.
- **Human opposition.** Faction forces can be the enemy too: riots, rogue security units, sabotage.
- **Rules that break.** Rooms that don't stay mapped, line of sight that can't be trusted, enemies only some soldiers can see, things that don't die the normal way. The non-human enemies that carry these rules are in [enemies.md](enemies.md).
- **Mental exposure.** Soldiers carry psychological damage between missions, which keeps the roster fragile and gives each soldier a story.

**Actions**

- **Action points with carryover**, in the style of Divinity: Original Sin 1. Each soldier has an AP pool (around 4 per turn as a starting point); unspent AP carries over up to a maximum, so a soldier can save up for a big turn.
- Movement costs AP by distance; shooting, throwing and interacting with objects have varied costs.
- In the armed prototype, click a visible enemy at range to shoot. Click an adjacent enemy to use melee, or Shift-click to shoot from close range. The shot preview uses the active agent's line of sight and shows the AP cost and the same hit chance used by the seeded roll.
- **Turn order by initiative**, as in Divinity: each unit acts individually, interleaved with enemies and faction units.
- **Delay turn:** any unit can move itself later in the round, so the squad can still set up coordinated plays. A delayed unit resumes with its remaining AP. Turn-start effects do not repeat.
- **Round end.** Witnessing Windows turn, civilians move and spread panic, visiting crews act and surfaces tick. Resolve hazards before scoring the seal. Check squad loss and the objective before starting another round. A round-six finish draws no duration scrutiny.
- **Reach.** Melee allows diagonal neighbours past an open corner. Evacuation still requires an orthogonal neighbour. Diagonal evacuation is proposed in ADR 0028.

**Environment**

- Surfaces and elements interact, as in Divinity: water conducts electricity, fire spreads, smoke and steam block sight.
- The city's essential systems are battlefield hazards: burst a water main, cut a power line, and the street is electrified, while two factions' property is damaged.
- Environmental chaos is political chaos: spreading fire raises collateral damage and scrutiny (see below). It does not create witnesses; only horror events do.
- The prototype starts with water, electricity and fire, plus steam as a byproduct, because every added element multiplies the combinations to test (ADR 0010). Each cell has one ground surface and one cloud. Burst water mains flood, cut power conduits electrify connected water, and gas lines ignite. Floodwater that joins a live pool inherits its remaining charge. Fire burns units, electrified water knocks them down, and steam acts like smoke: it blocks sight lines through it, so it can keep civilians from becoming witnesses.

**Ranged combat**

Provisional (ADR 0023, proposed; the roll, strays and height confirmed by Clement on 2026-12-15). Guns are where a fight touches the city: a shot that misses lands on someone's property.

- **One roll, shown exactly.** A shot rolls once against its hit chance: the weapon's accuracy plus the shooter's aim (ADR 0029, proposed; see [Soldiers](soldiers.md)), less a penalty for range beyond the weapon's optimal range, less the target's cover, less a penalty for a watch shot, plus a bonus for shooting down from a higher level, kept between 5% and 95% so no shot is certain. The preview shows that number and its parts, and the roll uses the same number. No hidden bonuses on any difficulty.
- **The shooter must see the target itself:** its own sight line, front arc and radius. Steam blocks shots as it blocks sight. Damage is fixed per weapon.
- **Cover is directional and comes from the map.** A wall beside the target, on the shooter's side, is full cover; a prop, rubble or glass is half cover. Nothing is stored: break the wall and the cover is gone, and a wall turned to rubble becomes half cover. Getting around a target's cover is ranged flanking; facing only matters for melee.
- **Covered misses** hit the cover part shown by the preview. Uncovered misses currently do no damage. Stray shots remain proposed.
- **Attacking map parts** requires melee reach and always hits. Direct ranged attacks on map parts are proposed.
- **Watch (proposed).** A unit can pay for a shot now and end its turn on watch: the first enemy that steps into its front arc and range draws one shot at a penalty. The arc is the unit's full front arc. An unused watch is lost, so the player chooses between guarding and saving AP for a big turn.
- **Noise.** The loudest act each round sets the scrutiny charge. A shot costs 1 and a blast 2. Noise can frighten bystanders but creates no witness.
- **Shooting a Window before it turns** is proposed, but to onlookers the agency shot a civilian, so it counts as deliberate harm.
- **No ammunition or reloading** in the prototype.
- **Melee.** The base is 80%. Outside the target’s front arc a flank adds 20 points, capped at 100%. Both cost 2 AP and deal 4 damage on a hit. Enemy pursuit and adjacent attacks require sight or a turned Window sharing sight.

**Unconscious, bleeding out and captives**

Provisional (ADR 0027; every pick confirmed by Clement on 2026-12-17, numbers are placeholders). A unit at 0 HP is down, not gone, so a fight can end with someone to save or someone to take home.

- **Lethal or non-lethal.** Every hit is one or the other, from the same HP pool. A non-lethal last hit (stun baton, unarmed strike) knocks a human out; a lethal one leaves a soldier or civilian bleeding out and kills a human enemy outright. Creatures and horrors can't be knocked out unless their kind allows it.
- **Unconscious** units wake after 3 of their turns with 1 HP: their HP was used up, and waking doesn't heal. **Bleeding-out** units die after 3 of their turns unless a squad unit next to them stabilises them (2 AP), which leaves them unconscious.
- **Down means blind.** A down unit sees nothing: no fog, no watch, no witnessing, and a down Window shares no sight. Any lethal hit on a down unit kills it.
- **Captives.** A squad unit next to an unconscious enemy can restrain it (1 AP) so it stays down. If the agency holds the field, everyone down comes home: soldiers saved, enemies as captives, which are evidence worth more than a body and political leverage over their faction.
- **Knocking out a civilian** stops them witnessing, but it is a takedown of a member of the public, so it counts as deliberate harm: a horror sighting traded for an assault complaint.
- **Taking someone alive costs more.** With placeholder numbers a baton needs 3 hits and a restraint (7 AP) where a knife kills in 2 hits (4 AP).

## Maps and destruction

Maps use tile-based destruction on a 3D grid, as in the original X-COM and Apocalypse: floors, wall segments and props are modular parts with hit points that turn to rubble. Full voxel or physics destruction is out of scope.

**What each map part carries**

- **Material:** wood burns, metal conducts, glass shatters, concrete holds; this drives the environmental interactions.
- **Owner:** the faction it belongs to, so collateral damage is counted automatically.
- **Embedded city systems:** water mains, power conduits and gas lines inside walls and floors; breaking them floods, electrifies or ignites the area.
- **Tanks** (ADR 0026, built): gas and water tanks are props holding a stored system, with two owners like lines (the building's and the utility's). A gas tank explodes when destroyed: a blast of 2 steps on its level that walls stop and absorb, damaging parts and units, wounding civilians and setting fire to the whole area. Parts it breaks release their own systems, so tanks chain. Fire next to a gas tank cooks it off in two rounds. A water tank floods 3 steps, which can put out a fire. Tanks are half cover like any prop, so a miss aimed at a unit behind a gas tank can set it off. Tanks affect only their own level. Every explosion follows the same blast rule, with its own radius and damage: grenades and breaching charges too.
- **After the prototype** (ADR 0010 and ADR 0026 amendments, proposed 2026-12-17): oil, foam and gas leaks. Oil slows movement and is fuel: fire anywhere on a slick lights all of it, burning longer than fire, and only foam puts it out. Foam from Watershed sprinklers puts out fires and doesn't conduct, so it crosses live water. A damaged gas line, tank or barrel leaks a gas cloud that flashes as one blast when fire or a spark reaches it. Oil comes from Caisson machinery lines and from oil tanks and barrels (Caisson machine oil, Amarant cooking oil). Gas, water and oil all come in tanks and smaller barrels; a shot oil container spills a slick, but one destroyed by fire or by incendiary or explosive rounds bursts in a fireball and the slick lands burning. Ice, acid and ichor are listed as later candidates in ADR 0010.
- **Support:** a floor with nothing holding it up collapses, taking anyone on it down a level. Collapse follows rules, not physics.
- **Targetable:** any map part can be targeted directly, not only units, so the squad can shoot a water main or blow a hole in a wall.
- **Rubble stays:** destroyed parts leave rubble that acts as rough terrain or low cover, so destruction reshapes the battlefield (unlike Phoenix Point, where debris vanishes).

**Verticality**

- The grid is 3D from day one, so pathfinding, line of sight and collapse work on any number of levels.
- Most maps have 2 to 4 levels, flavored by city layer: spires have terraces, walkways and long drops; mid-levels are dense with 2 to 3 floors; the undercity has shafts and deep levels for act 2's descent.
- [Storey heights](art-direction.md#vertical-scale) vary by area. Every overhead deck that blocks a squad member cuts away automatically. Page Up and Page Down select a floor and show it and those below. Home resumes automatic cuts. Camera cuts leave sight, path costs and the grid unchanged.
- The camera and level-switching controls get early attention in the prototype; Phoenix Point's designer flagged verticality's interface as a hard problem.

**Build approach (Bevy)**

- The grid is the authoritative data; pathfinding, line of sight and destruction read and write it, and the 3D visuals follow. This keeps the simulation deterministic and easy to test.
- Visuals are modular 3D pieces snapped to the grid, swapped for damaged and destroyed versions rather than physically fractured.
- A tactical map covers a small section of a property or street. Its address includes the district, neighbourhood, building or outdoor site, floors and section. [ADR 0032](../decisions/0032-map-generation.md) describes how compatible sections are assembled from rooms, spans and fixtures. The incident selects compatible objectives and personnel. Corridors and facades can continue beyond the playable grid.

**Playable sites.** Each incident selects one 24 × 24 section spanning [one to five local levels](../decisions/0032-map-generation.md#playable-floors). Every area has a front section and a service section. A building continues beyond the map, with a lift or platform by the squad and four routes out. The decoration beyond the brass boundary has no grid cells. A building can have several incident areas. The Senate chamber, its public concourse and its archives each have their own floor plan. Hub plaza has shared ownership. Ordinary properties use four building types with address-specific approaches. Apartments, shop arcades, the Market hall delivery lane, hospitals, factories, administrative offices, control halls and substations draw rooms from the campaign seed. Market hall retains Pump Street. Every plan uses the same rules for cover, sight, destruction, evacuation and embedded systems. The district determines utilities and civilian routines ([ADR 0033](../decisions/0033-city-sites-and-restoration.md)). The architecture determines where the squad enters, which aisles have patrols and the shape of the upper route. Where there is a first balcony, two lobby stairs and a far stair usually serve a private box, hanging path, gantry, shared landing or bridge. Higher galleries wrap around open wells, with two staggered stairs between successive decks. Pump Street’s original front section retains its office stair and inaccessible roof. Collapse comes later.

**Pump Street.** Placed with ADR 0026: one gas tank in the market beside the kitchen wall's gas line (at (3,15), so its blast reaches the line), owned by the district with Wellspring gas, and one Watershed water tank in the street between the market and the pump station (at (9,16)), close enough to the market to douse its east end.

**Interactive sections.** A shutter offers a short passage and changes sight when opened. Use it locally or operate the linked reception console. A lobby lift connects the first two floors where installed. Press X on stairs or a lift to change floors. Single-storey sections have neither. Vent machinery briefly fills the approach with steam. Each action costs 1 AP and is recorded for replay. Stairs remain usable without the lift. The worker in the Caisson tunnels has a sheltered duty booth and a fourth stair. Pump Street front keeps its original grid.

**Interactive terrain, pushing and falling.** These rules were decided on 2026-12-20 in [ADR 0036](../decisions/0036-interactive-terrain-forced-movement-and-falling.md) and are not built. The numbers are placeholders.

- **Interact.** Every feature is a grid part that one `Interact` (1 AP, on the unit's cell or any of the eight neighbours) changes:
    - Doors open and close. A closed door blocks sight like a wall.
    - Locked doors open from their console.
    - Valves and breakers shut off a line, and a breaker also kills live water.
    - Hydrants flood one cell around them.
    - Hatches open into a hole.
    - Chandeliers and cargo hooks drop their load.
- **Forced movement.** One step table handles shoves, blast knockback and later creature pulls:
    - Open cell: the unit moves in and any surface there applies.
    - Air: the unit falls.
    - A wall, prop, rail or unit: a slam, 2 lethal damage to both.
- **Shove.** A shove (2 AP) rolls the melee hit chance and pushes a neighbour one cell straight away. It does no damage itself, so its value comes from the edge, fire, water or glass behind the target. Carts, crates and barrels can be shoved too.
- **Blasts.** Big blasts (radius 2 or more, such as a gas tank) knock units back one cell. Smaller ones don't.
- **No roll to use terrain.** Interacting, shoving a prop and a melee attack on a part always succeed. Shots at parts roll like any shot.
- **Watch.** A unit pushed or knocked into a watcher's arc draws the watch shot.
- **Falling.** Anything that ends up in air falls to the first floor below. A fall of 1 level deals 2 damage and knocks the unit down. A fall of 2 levels deals 6 and knocks it down. A fall of 3 or more deals 12. Fall damage is lethal and armour does not soak it.
    - A deliberate drop, or a landing in a pool, counts one level less, so a one-storey drop is free. Dropping is a second way down besides stairs. Going up still needs stairs or a lift.
    - A falling object takes the same damage and deals it to whatever it lands on.
- **Rails.** Deck edges are railed by default. A rail stops a shove but breaks to one hit (4 HP), so a gallery shove takes two actions.

## Section objectives

Squad elimination loses every contract, including simultaneous elimination in combat. The assigned objective controls the result. Combat requires clearing the section. Rescue follows one designated staff member all the way to safety. Evacuation counts three bystanders who have left. Investigation requires visiting both evidence sites, at the lowest and highest levels or at distinct points on a single floor. Containment requires holding a seal across two consecutive round ends. Infiltration requires the same agent to reach the terminal and return to the west exit. The press avoids that tile throughout infiltration. Look on the top floor in service sections and on the entry floor in public sections. An agent lost on the return trip fails the operation. All use the same command log and host standing rules. See [ADR 0034](../decisions/0034-section-operations.md).

## Witnesses, collateral and civilians

Witnesses and collateral damage are what turn a mission into politics: every sighting threatens the cover-up, and every broken wall belongs to someone.

**Witnesses**

- **Witnesses.** A visible Silt or turned Window creates a witness on deployment, press arrival or after an accepted action. Human enemies never trigger this. Generated sections include a hidden Window only when another horror is present. A refused command advances only the replay tick.
- Ordinary civilians reduce citywide secrecy. Faction personnel report to their faction, which learns part of the truth.
- Witnesses also spread the horror: knowledge is the infection, so a district full of witnesses is where the "within" face grows. Balance needs playtesting, since this makes each sighting doubly costly.
- During a mission: evacuate civilians (costs AP; they move in the civilian phase), block sightlines with smoke, doors or cordons, or finish fast.
- Civilians flee fire, floods and any horror they witness on their own, heading for the map's exit points; evacuated civilians use the same exits (ADR 0008, amended). Built (ADR 0025): they also flee violence they see and noise they hear (crashes, gunfire, explosions; melee is quiet), run for an exit away from the danger, and panic spreads one ring per round. Fear never makes a witness. Unturned Windows ignore violence and noise, which is their tell. Chaos can clear a street before the horror appears, at a cost in collateral and scrutiny, but a panicking crowd may run into view, and a blocked exit traps people where they can see.
- After a mission the full suppression price is 10 per witness, double for press, multiplied by the scrutiny band. Selective disclosure halves the bill and adds 1 heat. Publishing costs no suppression money and adds 3 heat. These choices apply only if there is a bill. See [ADR 0035](../decisions/0035-mission-consequences.md).

**Scrutiny**

Provisional (ADR 0012). Scrutiny is how many eyes are on a district, not how much they know. It never reveals the truth by itself; it makes the next leak there costlier.

- Raised by visibility, not by value: burst systems, burning fire, outages, gunfire in public and long missions. Who owns the damage stays collateral's job, so nothing is counted twice.
- During a mission it is a press clock: at a threshold, a Panorama drone or news crew is dispatched, arrives a few rounds later and heads for the chaos, and their sightings count double. Steam blocks them like any civilian.
- After a mission it adds to the district's scrutiny, which fades as the city clock runs. High scrutiny multiplies witness cover-up costs there, means missions there start with press and crowds, and can trigger a Panorama exposé or a Pax Mutual inquiry into the agency.
- It falls with time, by staying out of the district, or with a media favor. It is never spent, so it is not a fifth core resource.
- Built so far: scrutiny bands on the results screen as a multiplier on witness cover-up cost, the news crew (on foot; no drones yet), and district heat, carried between missions by a minimal city layer (proposed ADR 0015: placeholder districts, incidents, days on command, an exposé cuts funding and an inquiry closes the district). A district's heat counts toward the next mission's scrutiny there, so a hot district starts with costlier cover-ups and, past the press threshold, with the press already on site. See ADR 0012, "Implemented", for the numbers and what is stubbed.

**Collateral**

- The results screen tallies damage by owner. The host loses one point of Bureau standing per full 50 damage when invited or 20 uninvited. Each outside owner with at least 100 damage receives 10% compensation rounded down.
- A faction that requested the mission tolerates more damage than one whose property the agency entered uninvited.
- Proposed for later campaigns, damage to embedded systems persists after the mission (a burst water main leaves a district dry for days, raising unrest). The prototype only counts it.

**Civilian harm**

In the prototype a blast injures each civilian once for accounting purposes. Add 1 scrutiny and 10 to the base suppression bill, double both for press. The cost survives evacuation or a Window turning. Amarant medics can intercept an injured fleeing resident and give an evacuation order.

The following longer-term consequences remain proposals.

1. **It backfires on the cover-up.** A death is a bigger story than a sighting: the body is evidence and the media gets a story. Harm never makes a witness; it adds scrutiny and its own cover-up cost (ADR 0028, proposed).
2. **It feeds the horror.** Fear and violent death speed up the "within" face.
3. **It is politically ruinous.** Large standing losses with the senate and the public, a police investigation into the agency, and charter suspension for repeat incidents.
4. **It costs the squad.** Orders to harm civilians bring heavy mental exposure; soldiers may refuse or break.
5. **Better tools exist.** Evacuation, cordons, smoke, and possibly memory-dampening tech from research (horror-derived, with side effects).

Accidental harm costs less than deliberate harm. Directly targeting a civilian counts as deliberate. Area damage counts as accidental, unless the preview listed civilians in the area and the player confirmed, which makes it deliberate (ADR 0028, proposed). Civilians in an area of effect are shown in the targeting preview, and actions that will hit them ask for confirmation.

Proposed under ADR 0028, deliberate harm adds 2 scrutiny and 20 base cost. Death adds 3 and 40 plus a standing penalty. Civilian HP, deaths, deliberate targeting and a charge for flight remain unimplemented.
