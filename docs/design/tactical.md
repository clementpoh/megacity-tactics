# Tactical

## Tactical layer

Squad missions are the core of the game, and they take place in civilian spaces where every choice carries both a political cost and a secrecy cost.

- **Witnesses.** Civilians who see something raise panic and weaken the cover-up.
- **Collateral damage.** Damaged property hurts relations with the faction that owns it.
- **Human opposition.** Faction forces can be the enemy too: riots, rogue security units, sabotage.
- **Rules that break.** Rooms that don't stay mapped, line of sight that can't be trusted, enemies only some soldiers can see, things that don't die the normal way. The non-human enemies that carry these rules are in [enemies.md](enemies.md).
- **Mental exposure.** Soldiers carry psychological damage between missions, which keeps the roster fragile and gives each soldier a story.

**Actions**

- **Action points with carryover**, in the style of Divinity: Original Sin 1. Each soldier has an AP pool (around 4 per turn as a starting point); unspent AP carries over up to a maximum, so a soldier can save up for a big turn.
- Movement costs AP by distance; shooting, throwing and interacting with objects have varied costs.
- In the armed prototype, click a visible enemy at range to shoot. Click an adjacent enemy to use melee, or Shift-click to shoot from close range. The shot preview uses the active agent's line of sight and shows the AP cost and the same hit chance used by the seeded roll.
- **Turn order by initiative**, as in Divinity: each unit acts individually, interleaved with enemies and faction units.
- **Delay turn:** any unit can move itself later in the round, so the squad can still set up coordinated plays.
- **Civilians and the environment** act together in one quick phase each round, so long queues don't drag. Proposed order (ADR 0028): Windows that witnessed turn, panic spreads, civilians move, then surfaces tick (fire, cook-offs, blasts and chains). Fear from that tick moves civilians in the next round.
- **"Next to" means the eight neighbours** for every action on a neighbouring cell, evacuation included, refused when both cells beside a diagonal are walls (ADR 0028, proposed).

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
- **A miss goes somewhere.** Against a covered target the miss hits the cover, so cover wears down and its owner counts collateral. Against an uncovered target the shot strays toward a neighbouring cell and hits the first wall, prop, unit or civilian on the way, the squad's own units included. The preview lists what a miss could hit, so a shot past a water main or a crowd is a political choice made in advance.
- **Shooting the map always hits.** Walls and props don't dodge, so the squad can burst a main from range.
- **Watch.** A unit can pay for a shot now and end its turn on watch: the first enemy that steps into its front arc and range draws one shot at a penalty. The arc is the unit's full front arc. An unused watch is lost, so the player chooses between guarding and saving AP for a big turn.
- **Gunfire raises scrutiny,** once per round with any shot, but makes no witnesses. Civilians who hear it flee (ADR 0025).

- **Gunfire raises scrutiny,** once per round with any shot, but makes no witnesses. Proposed (ADR 0024 amendment, 2026-12-17): the loudest shot or blast in the round sets the amount (suppressed 0, guns 1, heavy weapons and explosions 2). Civilians who hear it flee (ADR 0025, not built yet).
- **Shooting a Window before it turns** is allowed, but to onlookers the agency shot a civilian, so it counts as deliberate harm.
- **No ammunition or reloading** in the prototype.
- **Melee stays sure.** Melee keeps its certain hit and the flank bonus; shooting is safer and uncertain.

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

## Section objectives

The assigned objective controls the result. Combat requires clearing the section. Rescue follows one designated staff member all the way to safety. Evacuation counts three bystanders who have left. Investigation requires visiting both evidence sites, at the lowest and highest levels or at distinct points on a single floor. Containment requires holding a seal across two consecutive round ends. Infiltration requires the same agent to reach the terminal and return to the west exit. Look on the top floor in service sections and on the entry floor in public sections. An agent lost on the return trip fails the operation. All use the same command log and host standing rules. See [ADR 0034](../decisions/0034-section-operations.md).

## Witnesses, collateral and civilians

Witnesses and collateral damage are what turn a mission into politics: every sighting threatens the cover-up, and every broken wall belongs to someone.

**Witnesses**

- A civilian becomes a witness on line of sight to a horror event, within the same sight range as units: a horror enemy, a rule-breaking effect, or the squad using horror-derived tech. Ordinary gunfire doesn't count, and neither does a human enemy (proposed in ADR 0028: being a horror belongs to the unit's kind).
- Ordinary civilians reduce citywide secrecy. Faction personnel report to their faction, which learns part of the truth.
- Witnesses also spread the horror: knowledge is the infection, so a district full of witnesses is where the "within" face grows. Balance needs playtesting, since this makes each sighting doubly costly.
- During a mission: evacuate civilians (costs AP; they move in the civilian phase), block sightlines with smoke, doors or cordons, or finish fast.
- Civilians flee fire, floods and any horror they witness on their own, heading for the map's exit points; evacuated civilians use the same exits (ADR 0008, amended). Built (ADR 0025): they also flee violence they see and noise they hear (crashes, gunfire, explosions; melee is quiet), run for an exit away from the danger, and panic spreads one ring per round. Fear never makes a witness. Unturned Windows ignore violence and noise, which is their tell. Chaos can clear a street before the horror appears, at a cost in collateral and scrutiny, but a panicking crowd may run into view, and a blocked exit traps people where they can see.
- After a mission: each witness is a cover-up cost, paid in media or police favors, or let through. Scrutiny multiplies that cost.

**Scrutiny**

Provisional (ADR 0012). Scrutiny is how many eyes are on a district, not how much they know. It never reveals the truth by itself; it makes the next leak there costlier.

- Raised by visibility, not by value: burst systems, burning fire, outages, gunfire in public and long missions. Who owns the damage stays collateral's job, so nothing is counted twice.
- During a mission it is a press clock: at a threshold, a Panorama drone or news crew is dispatched, arrives a few rounds later and heads for the chaos, and their sightings count double. Steam blocks them like any civilian.
- After a mission it adds to the district's scrutiny, which fades as the city clock runs. High scrutiny multiplies witness cover-up costs there, means missions there start with press and crowds, and can trigger a Panorama exposé or a Pax Mutual inquiry into the agency.
- It falls with time, by staying out of the district, or with a media favor. It is never spent, so it is not a fifth core resource.
- Built so far: scrutiny bands on the results screen as a multiplier on witness cover-up cost, the news crew (on foot; no drones yet), and district heat, carried between missions by a minimal city layer (proposed ADR 0015: placeholder districts, incidents, days on command, an exposé cuts funding and an inquiry closes the district). A district's heat counts toward the next mission's scrutiny there, so a hot district starts with costlier cover-ups and, past the press threshold, with the press already on site. See ADR 0012, "Implemented", for the numbers and what is stubbed.

**Collateral**

- Every map part has an owner and a value. The results screen tallies damage per faction and the resulting change in standing.
- A faction that requested the mission tolerates more damage than one whose property the agency entered uninvited.
- Damage to embedded systems persists after the mission (a burst water main leaves a district dry for days, raising unrest). The prototype only counts it.

**Civilian harm**

Civilians can be harmed, because the environmental chaos needs it, but killing them is always a losing move:

1. **It backfires on the cover-up.** A death is a bigger story than a sighting: the body is evidence and the media gets a story. Harm never makes a witness; it adds scrutiny and its own cover-up cost (ADR 0028, proposed).
2. **It feeds the horror.** Fear and violent death speed up the "within" face.
3. **It is politically ruinous.** Large standing losses with the senate and the public, a police investigation into the agency, and charter suspension for repeat incidents.
4. **It costs the squad.** Orders to harm civilians bring heavy mental exposure; soldiers may refuse or break.
5. **Better tools exist.** Evacuation, cordons, smoke, and possibly memory-dampening tech from research (horror-derived, with side effects).

Accidental harm costs less than deliberate harm. Directly targeting a civilian counts as deliberate. Area damage counts as accidental, unless the preview listed civilians in the area and the player confirmed, which makes it deliberate (ADR 0028, proposed). Civilians in an area of effect are shown in the targeting preview, and actions that will hit them ask for confirmation.

Proposed costs (ADR 0028, placeholders): an accidental injury adds +1 scrutiny and a cover-up cost of 10, deliberate harm +2 and 20, a death +3 and 40, multiplied by the scrutiny band like witness costs. A death also costs standing with the district's owner. A civilian who is hit goes down at 0 HP like anyone (ADR 0027), and civilians who flee off the map add scrutiny, 1 for every 2.
