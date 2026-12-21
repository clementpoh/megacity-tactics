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
- Click a visible enemy or press Tab to compare Quick, Standard and Aimed. At close range the same panel also offers melee and shove. Choose an action and confirm it with Enter or the pointer. The [keyboard cursor](ux.md) opens tile actions without the mouse. The shot preview uses the active agent's line of sight and shows the AP cost and the same hit chance used by the seeded roll.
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

[Targeting and automatic cover](../decisions/0040-tactical-targeting.md). Hold Alt over the agent or a destination to inspect sight and possible shots against currently visible enemies. Aiming on hover leaves the agent's facing unchanged in the simulation. Cover is automatic from the moment an agent arrives. Between turns an agent beside a wall visibly braces without moving or spending AP. An enemy on the open side can still have a clear shot.

The prototype uses the ranged rules in [ADR 0023](../decisions/0023-ranged-combat-cover-and-watch.md) and the exposure test in ADR 0040.

- **One hit roll per unit shot.** The preview uses the same accuracy, range, height and cover calculation as the seeded roll. Chances stay between 5% and 95%. Personal Aim and the matching [mode proficiency](soldiers.md) add to the chance before the final clamp. Press 1 for Quick (1.5 AP, 55% base with a carbine), 2 for Standard (2 AP, 75%) or 3 for Aimed (3 AP, 90%). All three use the same damage and miss rules.
- **The shooter must see the target itself:** its own sight line, front arc and radius. Steam blocks shots as it blocks sight. Damage is fixed per weapon.
- **Directional cover.** Check the centre and four points around it. A part protecting one point gives half cover. A solid wall protecting at least two gives full cover. Glass, rubble and props give at most half. A wall beside a clear lane can leave a unit exposed.
- **Misses.** Cover absorbs a miss. In the open a seeded draw selects one of eight paths toward neighbouring cells. The first wall, prop, other unit or civilian on that path can take the hit. A civilian injury adds scrutiny and can send them fleeing. The preview marks visible risks, including friendly fire.
- **Map shots.** Hold Shift over a visible wall or prop to check the cost, ownership and effects of a hit. Shift-click to fire. Roll Standard accuracy once. On a hit, apply the same destruction rules as a covered miss. Ordinary adjacent attacks still work.
- **Guard (G).** The Watch command spends the standard shot cost and ends the turn. The first enemy step in the agent's sight and range triggers a single reaction at −15 percentage points. The whole front arc counts. An unused watch expires at the start of the agent's next turn without a refund.
- **Noise.** The loudest act each round sets the scrutiny charge. A shot costs 1 and a blast 2. Noise can frighten bystanders but creates no witness.
- **Shooting a Window before it turns** is proposed, but to onlookers the agency shot a civilian, so it counts as deliberate harm.
- **No ammunition or reloading** in the prototype.
- **Melee.** The base is 80%. Outside the target’s front arc a flank adds 20 points, capped at 100%. Both cost 2 AP and deal 4 damage on a hit. Enemy attacks require personal sight or a turned Window sharing sight.

**Investigation.** A patrol remembers the place it last saw someone for three rounds, counting the observation round. Nearby standard enemies exchange fresh sightings within six hearing tiles. A crash, shot or blast can draw an enemy out of position. On its next fresh activation it faces a remembered sound for free. It can walk toward the location and spend half an AP to look around. A report alone cannot authorize an attack. Silt still need water to move. Without fresh evidence the patrol heads back to its route. [ADR 0038](../decisions/0038-campaign-pressure.md) gives the hearing and search rules.

**Unconscious, bleeding out and captives**

Campaign agents now use bleeding and unconsciousness under [ADR 0037](../decisions/0037-campaign-soldiers.md). Click a bleeding ally within melee reach to stabilise. Their tile stays occupied. If nobody is standing the squad loses. A win rescues anyone still down. Every rescued agent misses two city days, even if they woke in the field. Further lethal damage can kill them before the timer runs out.

Civilians use the same rescue timers, counted in civilian phases. See [Civilian harm](#civilian-harm). Non-lethal attacks, restraint and captives in the wider ADR 0027 proposal below remain pending.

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
- **Targetable parts.** Walls and props can be targeted directly, including those containing city systems.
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

**Interactive sections.** A shutter offers a short passage and changes sight when opened. Use it locally or operate the linked reception console. A lobby lift connects the first two floors where installed. Press X on stairs or a lift to change floors. Single-storey sections have neither. Vent machinery briefly fills the approach with steam. Each action costs 1 AP and is recorded for replay. Stairs remain usable without the lift. The worker in the Caisson tunnels has a sheltered duty booth and a fourth stair. Pump Street front keeps its original floor plan.

### Interactive terrain, pushing and falling

[Interactive terrain](../decisions/0036-interactive-terrain-forced-movement-and-falling.md) extends the section controls. Press F on a control underfoot or one of the eight adjacent tiles on the same floor. A sealed diagonal blocks reach. A refused action costs nothing.

- Walk through a door for an extra half AP or close it for 1 AP. A locked door needs its keypad or destruction. A drawn curtain interrupts sight while permitting passage.
- Move shelves between bays, fold or extend a bridge span, or open a service hatch. An occupied span stays put. Use a public address terminal to send nearby bystanders toward exits.
- Isolate a line before breaking it to prevent release. The first outage on each line adds one scrutiny. A breaker can discharge the water touched by its broken conduit. A hydrant floods one step. A drain removes connected spills and leaves permanent basins intact.
- Hold R and click a neighbour to shove for 2 AP. A unit resists with the normal melee roll. Movable cover always moves if the destination is legal. A missed shove spends AP. A harmless push costs no scrutiny. Injuring the civilian being shoved counts as deliberate harm, worth 2 scrutiny and 20 base cover-up cost, doubled for press. Blasts with radius at least two push survivors farthest first. Forced movement leaves facing unchanged and can trigger Guard.
- A collision deals 2 damage to each side. A rail has 4 HP and gives no cover. Right-click a nearby rail to strike it, or Shift-click the edge to shoot it. A cargo mount can release from its control or from damage.
- Right-click adjacent air and choose Drop to descend for the cost of a step. Count one fewer storey for a deliberate drop and one fewer for landing in a built-in pool. Spills offer no cushioning. The first two effective storeys cost 2 or 6 HP respectively and cause knockdown. Three or more cost 12 HP. Landings seek a free cell if the impact tile remains occupied.

See the [placement and mission audit](fittings.md#where-actions-change-a-route) for how the site chooses controls, and the [inspection guide](ux.md#8-tooltips) for preview colours.

### Further prop and terrain proposals

These ideas remain proposals. Each needs a clear preview and a test for changes to civilian routes or sight before adoption.

| Idea | Question to playtest |
| --- | --- |
| Service ladders and escalators | Can a slow climb or a powered one-way route justify a second path beside the stairs? |
| Maintenance passages and freight lifts | Can a service detour carry a team past a public aisle without bypassing an objective? |
| Sluices and sprinklers | Can the player predict which cells will flood or cool, including charged water? |
| Emergency lighting and window blinds | Can players read changes to sight in a blackout without losing the grid? |
| Pneumatic tubes | Could a document travel between rooms while the squad protects both endpoints? |
| Folding partitions | Would changing a room boundary create interesting choices beyond a curtain or a shelf? |

## Section objectives

The standalone [East Ward trial](east-ward.md) keeps play open after the nurse leaves and tracks each agent’s departure. Its sealed register allows only one recipient. [The Last Tram](last-tram.md) uses the same individual departures after an evacuation and lets two factions reward the squad independently. [The Dry Ledger](dry-ledger.md) keeps a shift desk available after collecting the evidence. Withholding the list lets the Senate reward a successful investigation at filing. All three cases allow early withdrawal.

Squad elimination loses every ordinary contract, including simultaneous elimination in combat. The assigned objective controls the result. Combat requires clearing the section. Rescue requires the designated staff member to leave alive and fails if they die. Evacuation requires three bystanders to leave alive. It fails when fewer than three can still count, including those already safe. Investigation requires visiting both evidence sites, at the lowest and highest levels or at distinct points on a single floor. Containment requires holding a seal across two consecutive round ends. Infiltration requires the same agent to reach the terminal and return to the west exit. The press avoids that tile throughout infiltration. Look on the top floor in service sections and on the entry floor in public sections. An agent lost on the return trip fails the operation. All use the same command log and host standing rules. See [ADR 0034](../decisions/0034-section-operations.md).

## Witnesses, collateral and civilians

Witnesses and collateral damage are what turn a mission into politics: every sighting threatens the cover-up, and every broken wall belongs to someone.

**Witnesses**

- **Witnesses.** A visible Silt or turned Window creates a witness on deployment, press arrival or after an accepted action. Human enemies never trigger this. Base sections include a hidden Window only alongside another horror. At 10 spread an additional Window may be dormant until a horror appears. A refused command advances only the replay tick.
- In the prototype the filing decision determines secrecy loss. A report with witnesses costs 0 secrecy to suppress, 3 to release selectively or 9 to publish. Injury-only reports never disclose a horror.
- For later playtests, faction witnesses could inform their employers and sightings could accelerate spread directly. Currently spread changes with incident expiry and mission outcomes.
- During a mission: evacuate civilians (costs AP; they move in the civilian phase), block sightlines with smoke, doors or cordons, or finish fast.
- On new deployments, fleeing and evacuating civilians remember the chosen exit. They check the path against current hazards and occupants before each step. They select another exit only if the first becomes unreachable ([ADR 0025](../decisions/0025-civilians-flee-violence-and-noise.md)).
- Civilians flee fire, floods and any horror they witness on their own, heading for the map's exit points; evacuated civilians use the same exits (ADR 0008, amended). Built (ADR 0025): they also flee violence they see and noise they hear (crashes, gunfire, explosions; melee is quiet), run for an exit away from the danger, and panic spreads one ring per round. Fear never makes a witness. Unturned Windows ignore violence and noise, which is their tell. Chaos can clear a street before the horror appears, at a cost in collateral and scrutiny, but a panicking crowd may run into view, and a blocked exit traps people where they can see.
- After a mission the full suppression price is 5 per witness, double for press, multiplied by the scrutiny band. Selective disclosure halves the bill and adds 1 heat. Publishing costs no suppression money and adds 3 heat. These choices apply only if there is a bill. See [ADR 0035](../decisions/0035-mission-consequences.md).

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

### Civilian harm

Civilians, including visiting staff, press and unturned Windows, start with **3 HP**. Strays, blasts and impacts deal their actual damage. Injured bystanders who can walk flee or continue evacuating. At zero HP they hold their tile and bleed out over three civilian phases. They cannot move, witness, turn or take evacuation orders while down. Another damaging impact kills them. Fire deals 2 damage per phase and accelerates bleeding. Live water stops movement for the phase.

Click a visible bleeding civilian within melee reach or choose **Stabilise** in the keyboard tile menu for **2 AP**. This puts out burning. After three civilian phases they wake with 1 HP. A fire still on their tile can reignite them. A Window that saw a horror before collapsing can turn on waking.

**Moving casualties.** Open the tile menu on a downed civilian. **Pull back** moves the agent one step away and the patient into the space the agent left. Budget the step plus 1 AP. **Pick up** costs 1 AP and doubles movement costs, including lifts. Bleeding continues. Use the carrier’s menu to stabilise the passenger or hand them over on an exit for free. **Set down** on a clear adjacent tile costs 1 AP. A stable passenger waits to wake until they are back on the ground. [ADR 0027](../decisions/0027-unconscious-bleeding-out-and-captives.md#civilian-transport-2026-12-21) covers transfer, loss of the carrier and extraction.

**Timing check.** Run `cargo run -p sim --example rescue_audit` for the deployment snapshot. Each person is a separate hypothetical collapse. The audit freezes occupants and prices a route into first-aid reach, including stairs, a lift where useful and 2 AP for treatment. With three full turns at 4 AP, one agent has at most 12 AP. A late collapse or fire reduces that budget. In Orchard Row 8 of 9 starting positions fit within 12 AP, in East Ward 4 of 9 and in The Last Tram 1 of 9. The nurse costs 24 AP and Mira costs 14 AP from the entrance. These figures measure the need to position rescuers in advance. They do not measure how often someone actually collapses, how well players notice them or how often a rescue succeeds.

[ADR 0028](../decisions/0028-rules-consistency-fixes.md#implementation-status) records the phase order and compatibility rules.

| Worst harm per person | Scrutiny | Base suppression | Host standing |
| --- | --- | --- | --- |
| Injury | 1 | 10 | 0 |
| Deliberate injury from a shove | 2 | 20 | 0 |
| Death | 3 | 40 | −1 |

Death replaces any earlier injury charge. Press double scrutiny and suppression. The final band multiplies the bill. Previous sightings still count, and harm survives evacuation or a Window turning. Amarant medics can intercept an injured fleeing resident and give an evacuation order.

The following longer-term consequences remain proposals.

1. **It feeds the horror.** Fear and violent death speed up the "within" face.
2. **It is politically ruinous.** Large standing losses with the senate and the public, a police investigation into the agency, and charter suspension for repeat incidents.
3. **It costs the squad.** Orders to harm civilians bring heavy mental exposure; soldiers may refuse or break.
4. **Better tools exist.** Evacuation, cordons, smoke, and possibly memory-dampening tech from research (horror-derived, with side effects).

Accidental harm costs less than deliberate harm. Directly targeting a civilian counts as deliberate. Area damage counts as accidental, unless the preview listed civilians in the area and the player confirmed, which makes it deliberate (ADR 0028, proposed). Civilians in an area of effect are shown in the targeting preview, and actions that will hit them ask for confirmation.

Direct targeting, confirmation of deliberate area harm and a charge for flight remain proposals.
