# Tactical

[Design guide](README.md) · [Objectives](#section-objectives) · [Terrain](#maps-and-destruction) · [Civilian consequences](#witnesses-collateral-and-civilians) · [Key map](interface/controls.md#key-map)

## Tactical layer

The squad fights in civilian spaces. A shortcut through a wall can expose a bystander to a horror or break another faction’s utility. [Filing the report](campaign.md#filing-and-payment) makes both consequences matter tomorrow.

### Actions

- **Action points.** A fresh turn normally adds 4 AP up to a cap of 6. [Veteran training](soldiers.md#veteran-ap-training) raises the cap to 7 then 8 and eventually grants 5 AP per fresh turn. Unspent AP carries over. For example, 1 left plus 4 fresh gives 5 AP. [Turn rules](../decisions/0003-ap-carryover-and-initiative.md)
- Movement costs AP by distance. Interactions, attacks and Guard have their own costs. Agents carry a [main weapon, a secondary and armour](equipment.md#what-you-can-play). Belt items are [thrown or placed](equipment.md#what-you-can-play) from the tile menu.
- Click a visible enemy or press Tab to compare Quick, Standard and Aimed. At close range the same panel also offers melee and shove. Choose an action and confirm it with Enter or the pointer. The [keyboard cursor](interface/controls.md#keyboard-navigation) opens tile actions without the mouse. The shot preview uses the active agent's line of sight and shows the AP cost and the same hit chance used by the seeded roll.
- **Initiative.** Agents and enemies act individually in initiative order. Visiting crews act during the shared round-end phase, apart from the [Pax and Amarant pairs](../decisions/0049-independent-field-teams.md), who take their own turns in initiative order.
- **Delay.** Once per round, a unit with someone still waiting can move to the back of the queue. It resumes with its remaining AP. Turn-start effects do not repeat.
- **Round end.** Casualties bleed or wake first. Then witnessing Windows turn, civilians take fright and move, visiting crews act and surfaces tick. Resolve hazards before scoring the seal. Check squad loss and the objective before starting another round. A round-six finish draws no duration scrutiny.
- **Reach.** Every action on a neighbour reaches diagonally past an open corner: melee, first aid, evacuation orders, controls and carrying.

### Environment

A burst main floods nearby cells. A broken conduit can electrify connected water, including a spill that joins a live pool. Gas lines ignite, fire burns units and charged water knocks them down. Each cell can have one ground surface and one cloud. Steam blocks sight through the cell and can prevent a sighting. Fire and noise can draw attention without creating a witness. See [surfaces](../decisions/0010-surfaces.md) and [destruction](#maps-and-destruction).

### Ranged combat

[Targeting and automatic cover](../decisions/0040-tactical-targeting.md). Hold Alt over the agent or a destination to inspect sight and possible shots against currently visible enemies. Aiming on hover leaves the agent's facing unchanged in the simulation. Cover is automatic from the moment an agent arrives. Between turns an agent beside a wall, prop or rubble visibly crouches without moving or spending AP. An enemy on the open side can still have a clear shot.

The prototype uses the ranged rules in [ADR 0023](../decisions/0023-ranged-combat-cover-and-watch.md) and the exposure test in ADR 0040.

- **One hit roll per unit shot.** The preview uses the same accuracy, range, height and cover calculation as the seeded roll. Chances stay between 5% and 95%. Personal Aim and the matching [mode proficiency](soldiers.md) add to the chance before the final clamp. With default bindings and before [knack adjustments](knacks.md#playable), press 1 for Quick (1.5 AP, 55% base with a carbine), 2 for Standard (2 AP, 75%) or 3 for Aimed (3 AP, 90%). All three use the same damage and miss rules.
- **The shooter must see the target itself:** its own sight line, front arc and radius. [Linked sights](research.md#what-you-can-research) are the one exception. Steam blocks shots as it blocks sight. Damage is fixed per weapon.
- **Directional cover.** Check the centre and four points around it. A part protecting one point gives half cover. A solid wall protecting at least two gives full cover. Glass, rubble and props give at most half. A wall beside a clear lane can leave a unit exposed.
- **Misses.** Cover absorbs a miss. In the open a seeded draw selects one of eight paths toward neighbouring cells. The first wall, prop, other unit or civilian on that path can take the hit. A civilian injury adds scrutiny and can send them fleeing. The preview marks visible risks, including friendly fire.
- **Map shots.** Hold Shift over a visible wall or prop to check the cost, ownership and effects of a hit. Shift-click to fire. Roll Standard accuracy once. On a hit, apply the same destruction rules as a covered miss. Ordinary adjacent attacks still work.
- **Guard (G).** The Watch command spends the standard shot cost and ends the turn. The first qualifying enemy step in sight and range triggers a reaction at −15 percentage points. [Sentinel](knacks.md#playable) allows a second reaction on a separate step. The whole front arc counts. An unused watch expires at the start of the agent's next turn without a refund.
- **Kneel (K).** An agent kneels for 1 AP and stays down between turns. Their own shots gain 10 percentage points, Guard included, and shots at them from two or more cells away lose 15 on top of cover. Melee always hits them. Standing costs half an AP, and an order to walk includes it. They must stand before shoving, pulling, carrying or setting someone down. A knockdown or a throw ends it. Only agents kneel ([ADR 0052](../decisions/0052-kneeling.md)).
- **Noise.** The loudest act each round sets the scrutiny charge. A shot costs 1 and a blast 2. Noise can frighten bystanders but creates no witness.
- **Shooting a Window before it turns** is agreed but not built. To onlookers the agency shot a civilian, so it counts as deliberate harm.
- **Most guns need no ammunition.** The cell carbine holds four shots and the Garrison rifle two. A [spare cell](equipment.md#what-you-can-play) reloads the carbine ([ADR 0058](../decisions/0058-more-gear-from-every-faction.md)).
- **Melee.** The base is 80%. Outside the target’s front arc a flank adds 20 points, capped at 100%. Both cost 2 AP. A hit deals 4 damage with a knife or hammer and 2 without. People on a patrol strike as often as their AP allows, for 2 damage a blow. Creatures strike once a turn. Enemy attacks require personal sight or a turned Window sharing sight.

**Armed patrols.** One person on each section's patrol carries a gun. At first it is a pistol: 2 AP, 3 damage, 70% up to 3 cells and 6 cells at most. They prefer a covered position within reach and shoot from there, crouched between turns. Get around the cover or break it. People without a gun come on from cover to cover, and may wait a turn rather than walk into a Guard they can see. Creatures charge. From day 6 it is [their employer's kit](enemies.md#what-you-meet-now). An enemy on Guard shows its field in red. Hover an armed enemy to see the weapon ([ADR 0003](../decisions/0003-ap-carryover-and-initiative.md), [ADR 0023](../decisions/0023-ranged-combat-cover-and-watch.md)).

**Investigation.** A patrol remembers the place it last saw someone for three rounds, counting the observation round. Nearby standard enemies exchange fresh sightings within six hearing tiles. A crash, shot or blast can draw an enemy out of position. On its next fresh activation it faces a remembered sound for free. It can walk toward the location and spend half an AP to look around. A report alone cannot authorize an attack. Silt can cross dry ground at double cost, but dry out after two turns away from water. Without fresh evidence the patrol heads back to its route. [ADR 0038](../decisions/0038-campaign-pressure.md) gives the hearing and search rules.

### Downed units and captives

A downed agent holds their tile until someone carries them. If nobody stands and nobody got out, the contract fails. See [rescue and recovery](soldiers.md#in-the-campaign) for bleeding, waking, Medic and the consequences at debrief.

Civilians use the same rescue timers, counted in civilian phases. See [Civilian harm](#civilian-harm). Enemies can be [knocked out and restrained](../decisions/0027-unconscious-bleeding-out-and-captives.md#capturing-enemies-2026-12-23). After the report, each captive is [kept, returned, ransomed or sold](campaign.md#captives) from headquarters. A civilian can be knocked out too, but is always released.

- **Lethal or non-lethal.** Every hit is one or the other, from the same HP pool. A non-lethal last hit knocks an enemy of any kind out. A lethal one kills it, and leaves a soldier or civilian bleeding out. **Subdue** in the tile menu is the baton: 2 AP, 3 damage, the ordinary melee chance. It takes the secondary slot, so an agent carries it [instead of a knife or a sidearm](equipment.md#what-you-can-play).
- **Unconscious** units wake after 3 of their turns with 1 HP: their HP was used up, and waking doesn't heal. **Bleeding-out** units die after 3 of their turns unless a squad unit next to them stabilises them (2 AP), which leaves them unconscious.
- **Down means blind.** A down unit sees nothing: no fog, no watch, no witnessing, and a down Window shares no sight. Any lethal hit on a down unit kills it.
- **Captives.** A squad unit next to an unconscious enemy can **Restrain** it (1 AP) so it stays down. A plain click on an unconscious enemy restrains it and never kills it. If the agency holds the field, everyone down comes home: soldiers saved, enemies as captives, which are evidence worth more than a body and political leverage over their faction.
- **Knocking out a civilian** stops them witnessing, but it is a takedown of a member of the public, so it counts as deliberate harm: a horror sighting traded for an assault complaint. **Subdue** in the tile menu costs 2 AP with a baton, hits 80% of the time and shows the price. They wake after 3 civilian phases, or stay down if **Restrained** (1 AP). Either way they are released when the mission ends.
- **Taking someone alive costs more.** With placeholder numbers a baton needs 3 hits and a restraint (7 AP) where a knife kills in 2 hits (4 AP).

## Maps and destruction

Maps use tile-based destruction on a 3D grid, as in the original X-COM and Apocalypse: floors, wall segments and props are modular parts with hit points that turn to rubble. Full voxel or physics destruction is out of scope.

### Map parts

- **Material:** wood burns, metal conducts, glass shatters, concrete holds; this drives the environmental interactions. One carbine round breaks glass and two break most furniture, while a concrete wall takes five. Beds and sofas count as wood ([ADR 0055](../decisions/0055-collapse-and-easy-breaking.md)).
- **Owner:** the faction it belongs to, so collateral damage is counted automatically.
- **Embedded city systems:** water mains, power conduits and gas lines inside walls and floors; breaking them floods, electrifies or ignites the area.
- **Tanks** (ADR 0026, built): gas and water tanks are props holding a stored system, with two owners like lines (the building's and the utility's). A gas tank explodes when destroyed: a blast of 2 steps on its level that walls stop and absorb, damaging parts and units, wounding civilians and setting fire to the whole area. Parts it breaks release their own systems, so tanks chain. Fire next to a gas tank cooks it off in two rounds. A water tank floods 3 steps, which can put out a fire. Tanks are half cover like any prop, so a miss aimed at a unit behind a gas tank can set it off. A tank's blast stays on its own level, but it can break a raised floor there. Breaching charges use the same blast rule with their own radius and damage, as grenades would.
- **Oil, leaking gas and foam** ([ADR 0010](../decisions/0010-surfaces.md#built-oil-foam-and-gas-leaks-2026-12-25) and [ADR 0026](../decisions/0026-gas-and-water-tanks.md#built-oil-barrels-and-gas-leaks-2026-12-25), built):
  - A step onto **oil** costs double. Fire anywhere on a slick lights all of it, it burns for 5 rounds, and water does not put it out. Its black smoke hides whatever is in it or behind it, as steam does. A shot oil barrel spills. One that fire breaks bursts and lands burning.
  - A **gas** line, tank or barrel that is damaged but whole leaks for 3 rounds, spreading up to 2 steps. A spark or fire sets the whole cloud off at once, for 3 damage to everyone in it. Shutting the valve stops the leak.
  - **Foam** puts out fire and burning oil, smothers oil and covers live water, so it is safe to cross. Pull a sprinkler's red handle for 1 AP, break it, or let fire beside it set it off. Each works once.
  - Caisson works hold machine oil. Markets, shops and halls hold cooking oil. Indoor sections have sprinklers on their first two floors.
  - Anyone can buy a foam canister. Oil tanks, water barrels, the licensed foam projector and incendiary rounds are still to come. Ice, acid and ichor are later candidates in ADR 0010.
- **Collapse** (ADR 0055, built): a raised floor stays up while it is joined, through other floors on its level, to a tile with a wall or stairs directly below. Break the last link or the last wall and it falls, with whoever and whatever is on it. They take the [usual falling damage](#interactive-terrain-pushing-and-falling), and so does whoever is underneath. Explosions, fire on wooden floors and falling debris also break holes in raised floors. The ground never falls and stairs cannot be destroyed.
- **Targetable parts.** Walls and props can be targeted directly, including those containing city systems. A breaching charge can also be set on a raised floor, beside the agent or under them.
- **Rubble stays:** destroyed parts leave rubble that acts as rough terrain or low cover, so destruction reshapes the battlefield (unlike Phoenix Point, where debris vanishes).

### Verticality

- Pathfinding and sight use the 3D grid. Current sections span [one to five floors](../decisions/0032-map-generation.md#playable-floors).
- The wider design favours two to four levels per map, shaped by city layer. Spires have terraces, walkways and long drops. Mid-levels are dense with two to three floors. The undercity has deep shafts for the act 2 descent.
- [Storey heights](art-direction.md#vertical-scale) vary by area. Every overhead deck that blocks a squad member cuts away automatically. Page Up and Page Down select a floor and show it and those below. Home resumes automatic cuts. Camera cuts leave sight, path costs and the grid unchanged.
- The camera and level-switching controls get early attention in the prototype; Phoenix Point's designer flagged verticality's interface as a hard problem.

### Building a section

- The grid is the authoritative data; pathfinding, line of sight and destruction read and write it, and the 3D visuals follow. This keeps the simulation deterministic and easy to test.
- Visuals are modular 3D pieces snapped to the grid, swapped for damaged and destroyed versions rather than physically fractured.
- A tactical map covers a small section of a property or street. Its address includes the district, neighbourhood, building or outdoor site, floors and section. [ADR 0032](../decisions/0032-map-generation.md) describes how compatible sections are assembled from rooms, spans and fixtures. The incident selects compatible objectives and personnel. Corridors and facades can continue beyond the playable grid.

**Playable sites.** Each incident selects one 24 × 24 section spanning [one to five local levels](../decisions/0032-map-generation.md#playable-floors). Every area has a front section and a service section. A building continues beyond the map, with a lift or platform by the squad and four routes out. The decoration beyond the brass boundary has no grid cells. A building can have several incident areas. The Senate chamber, its public concourse and its archives each have their own floor plan. Hub plaza has shared ownership. Ordinary properties use four building types with address-specific approaches. Apartments, shop arcades, the Market hall delivery lane, hospitals, factories, administrative offices, control halls and substations draw rooms from the campaign seed. Market hall retains Pump Street. Every plan uses the same rules for cover, sight, destruction, evacuation and embedded systems. The district determines utilities and civilian routines ([ADR 0033](../decisions/0033-city-sites-and-restoration.md)). The architecture determines where the squad enters, which aisles have patrols and the shape of the upper route. Where there is a first balcony, two lobby stairs and a far stair usually serve a private box, hanging path, gantry, shared landing or bridge. Higher galleries wrap around open wells, with two staggered stairs between successive decks. Pump Street’s original front section retains its office stair and inaccessible roof.

**Pump Street.** Placed with ADR 0026: one gas tank in the market beside the kitchen wall's gas line (at (3,15), so its blast reaches the line), owned by the district with Wellspring gas, and one Watershed water tank in the street between the market and the pump station (at (9,16)), close enough to the market to douse its east end.

**Interactive sections.** A shutter offers a short passage and changes sight when opened. Use it locally or operate the linked reception console. A lobby lift connects the first two floors where installed. Press X on stairs or a lift to change floors. Single-storey sections have neither. Vent machinery briefly fills the approach with steam. Each action costs 1 AP and is recorded for replay. Stairs remain usable without the lift. The worker in the Caisson tunnels has a sheltered duty booth and a fourth stair. Pump Street front keeps its original floor plan.

### Interactive terrain, pushing and falling

[Interactive terrain](../decisions/0036-interactive-terrain-forced-movement-and-falling.md) extends the section controls. Press F on a control underfoot or one of the eight adjacent tiles on the same floor. A sealed diagonal blocks reach. A refused action costs nothing.

- Walk through a door for an extra half AP or close it for 1 AP. A locked door needs its keypad or destruction. A drawn curtain interrupts sight while permitting passage.
- Move shelves between bays, fold or extend a bridge span, or open a service hatch. An occupied span stays put. Use a public address terminal to send nearby bystanders toward exits.
- Isolate a line before breaking it to prevent release. The first outage on each line adds one scrutiny. A breaker can discharge the water touched by its broken conduit. A hydrant floods one step. A drain removes connected spills and leaves permanent basins intact.
- Hold R and click a neighbour to shove for 2 AP. A movable unit resists with the normal melee roll. A heavy body or heavy armour cancels one tile of knockback, so a shove against either is unavailable and costs nothing. An agent with [Muscle grafts](research.md#muscle-grafts) can still move them one tile. The two sources never stack. Silt, 2×2 bodies and anyone who is down cannot be shoved at all. This also applies to blasts and Vatborn punches. Fall height is unaffected. Movable cover always moves if the destination is legal. A missed shove spends AP. A harmless push costs no scrutiny. Injuring the civilian being shoved counts as deliberate harm, worth 2 scrutiny and 20 base cover-up cost, doubled for press. Blasts with radius at least two push survivors farthest first. Forced movement leaves facing unchanged and can trigger Guard.
- A collision deals 2 damage to each side. A rail has 4 HP and gives no cover. Right-click a nearby rail to strike it, or Shift-click the edge to shoot it. A cargo mount can release from its control or from damage.
- Right-click adjacent air and choose Drop to descend for the cost of a step. Count one fewer storey for a deliberate drop and one fewer for landing in a built-in pool. Spills offer no cushioning. Zero effective storeys is safe. One costs 2 HP and leaves the survivor prone. Two cost 6 HP and three or more cost 12 HP. Both knock survivors down. Landings seek a free cell if the impact tile remains occupied.
- **Prone** costs 1 AP to stand. A unit stands automatically as soon as it can pay on its own turn. **Knockdown** costs the turn instead. Neither stacks with the other. A unit that falls on its own turn can lose its remaining actions immediately. An agent with [Breakfall](knacks.md#fieldwork) takes each one step lighter, and one with Bouncer leaves an enemy they shove prone. Voluntary prone actions remain a proposal.

See the [placement and mission audit](playtests/terrain-audit.md#where-actions-change-a-route) for how the site chooses controls, and the [inspection guide](interface/tactical-ux.md#tooltips) for preview colours.

### Further prop and terrain proposals

These ideas remain proposals. Each needs a clear preview and a test for changes to civilian routes or sight before adoption.

| Idea | Question to playtest |
| --- | --- |
| Service ladders and escalators | Can a slow climb or a powered one-way route justify a second path beside the stairs? |
| Maintenance passages and freight lifts | Can a service detour carry a team past a public aisle without bypassing an objective? |
| Sluices | Can the player predict which cells will flood, including charged water? |
| Emergency lighting and window blinds | Can players read changes to sight in a blackout without losing the grid? |
| Pneumatic tubes | Could a document travel between rooms while the squad protects both endpoints? |
| Folding partitions | Would changing a room boundary create interesting choices beyond a curtain or a shelf? |

## Section objectives

In a new [campaign](campaign.md) dispatch, meeting the [contract objective](../decisions/0034-section-operations.md) lets the squad stay to help others. Time, witnesses and hazards continue. To win, complete the objective and get at least one agent out or recover the field.

An active agent on an exit can leave permanently with one patient for 0 AP. The final departure closes the case. When no enemies stand, **Recover field and finish** brings every surviving agent home. On contested ground **Abandon operation** leaves living agents still inside missing. Neither order grants another civilian phase. A total wipe with nobody out loses even if the objective was met. See [soldier recovery](soldiers.md#in-the-campaign).

| Contract | Win condition | Detail to watch |
| --- | --- | --- |
| Combat | Clear the section. | The squad must survive. |
| Rescue | Get the designated staff member out alive. | Their death fails the rescue. |
| Evacuation | Get three bystanders out alive. | The mission fails if fewer than three can still count, including those already safe. |
| Investigation | Visit both evidence sites. | They occupy the lowest and highest levels or distinct points on one floor. |
| Containment | Hold the seal through two consecutive round ends. | Hazards resolve before scoring. |
| Infiltration | Reach the terminal and return to the west exit with the same agent. | Losing the courier fails the mission. Press avoid the exit. The terminal is on the top floor in service sections and the entry floor in public ones. |

The [Orchard Row study](opening-chapter.md) uses the ordinary evacuation objective. The [three political trials](campaign.md#standalone-playtests) add individual departures, optional faction requests and the choice to stay after meeting the main objective. Their own rules determine who must get out.

## Witnesses, collateral and civilians

Witnesses and collateral damage are what turn a mission into politics: every sighting threatens the cover-up, and every broken wall belongs to someone.

### Witnesses and fear

A civilian who sees any creature, a turned Window included, can become a witness. People never count as horrors. The simulation [classifies horrors](../../crates/sim/src/battle.rs) and checks sightings at deployment, press arrival and after accepted actions. A refusal advances only the replay tick. A hidden Window turns after witnessing a horror. A Window added by district spread can remain dormant on a quiet map.

- Evacuate civilians, block sight with steam or doors, or finish before more people see a horror. Evacuees move in the civilian phase.
- On new deployments, fleeing and evacuating civilians remember the chosen exit. They check the path against current hazards and occupants before each step. They wait their turn behind people leaving by the same exit, and select another only if something else makes the first unreachable ([ADR 0025](../decisions/0025-civilians-flee-violence-and-noise.md)).
- A frightened civilian with no way out hides behind the nearest wall, prop or rubble and ducks there until an exit opens.
- Civilians flee fire, floods and any horror they witness on their own, heading for the map's exit points; evacuated civilians use the same exits (ADR 0008, amended). Built (ADR 0025): they also flee violence they see and noise they hear (crashes, gunfire, explosions; melee is quiet), run for an exit away from the danger, and panic spreads one ring per round. Someone caught inside a fire or flood takes the shortest way out through it, but runs through fire only when already in fire or live water with no other way out (ADR 0028). Fear never makes a witness. Unturned Windows ignore violence and noise, which is their tell. Chaos can clear a street before the horror appears, at a cost in collateral and scrutiny, but a panicking crowd may run into view, and a blocked exit traps people where they can see.

### Scrutiny and the press

Mission scrutiny starts with district heat. Burst systems, fires, outages, noise, injuries and long missions add attention. So does a crowd running away: every 2 civilians who flee off the map add 1, while people the squad evacuates add nothing. Reaching the press threshold calls an on-foot crew. If the starting heat already meets the threshold, the crew can be present from deployment. The threshold is 6 normally, 4 at secrecy 70 or below and 0 at public knowledge. Press travel is faster in a hot district. A [jammer](equipment.md#what-you-can-play) keeps a crew within 4 tiles of its wearer from filming. See [press timing](../decisions/0012-scrutiny.md#review-2026-12-12) and [city secrecy](../decisions/0038-campaign-pressure.md#secrecy-in-daymark).

### Collateral

Each wall, prop and embedded system has an owner. One broken part can damage the host’s property and another faction’s utility. [Filing and payment](campaign.md#filing-and-payment) covers host tolerance, outside claims, the witness bill and disclosure. [District heat](campaign.md#what-carries-forward) persists after the mission. [Damage to the building itself](city-proposals.md) is a proposal for later campaigns.

### Civilian harm

Civilians, including visiting staff, press and unturned Windows, start with **3 HP**. Strays, blasts and impacts deal their actual damage. Injured bystanders who can walk flee or continue evacuating. At zero HP they hold their tile and bleed out over three civilian phases. They cannot move, witness, turn or take evacuation orders while down. Another damaging impact kills them. Fire deals 2 damage per phase and accelerates bleeding. Live water stops movement for the phase.

Click a visible bleeding civilian within melee reach or choose **Stabilise** in the keyboard tile menu for **2 AP**. This puts out burning. After three civilian phases they wake with 1 HP. A fire still on their tile can reignite them. The same rules save a burning agent: a burn costs one extra turn of bleeding, or restarts it, and first aid puts the fire out. A Window that saw a horror before collapsing can turn on waking.

**Moving casualties.** Open the tile menu on a downed civilian. **Pull back** moves the agent one step away and the patient into the space the agent left. Budget the step plus 1 AP. **Pick up** costs 1 AP and doubles movement costs, including lifts. Bleeding continues. Use the carrier’s menu to stabilise the passenger or hand them over on an exit for free. **Set down** on a clear adjacent tile costs 1 AP. A stable passenger waits to wake until they are back on the ground. [ADR 0027](../decisions/0027-unconscious-bleeding-out-and-captives.md#civilian-transport-2026-12-21) covers transfer, loss of the carrier and extraction.

**Timing check.** Run `cargo run -p sim --example rescue_audit` for the deployment snapshot. Each person is a separate hypothetical collapse. The audit freezes occupants and prices a route into first-aid reach, including stairs, a lift where useful and 2 AP for treatment. With three full turns at 4 AP, one agent has at most 12 AP. A late collapse or fire reduces that budget. In Orchard Row 8 of 9 starting positions fit within 12 AP, in East Ward 4 of 9 and in The Last Tram 1 of 9. The nurse costs 24 AP and Mira costs 14 AP from the entrance. These figures measure the need to position rescuers in advance. They do not measure how often someone actually collapses, how well players notice them or how often a rescue succeeds.

[ADR 0028](../decisions/0028-rules-consistency-fixes.md#implementation-status) records the phase order and compatibility rules.

| Worst harm per person | Scrutiny | Base suppression | Host standing |
| --- | --- | --- | --- |
| Injury | 1 | 10 | 0 |
| Deliberate injury from a shove or a baton | 2 | 20 | 0 |
| Death | 3 | 40 | −1 |
| Taken away by [the Tallymen](armed-groups.md#tallymen) | 0 | 0 | −1 |

Death replaces any earlier injury charge. Press double scrutiny and suppression. The final band multiplies the bill. Previous sightings still count, and harm survives evacuation or a Window turning. Amarant medics can intercept an injured fleeing resident and give an evacuation order.

### Longer-term proposals

Riots and sabotage could pit the squad against faction security. [Stranger threats](enemies.md) could distort familiar rooms and sight. Mental exposure could follow a soldier home. Faction witnesses could inform their employers, sightings could accelerate spread directly, and drones or media favours could change press coverage.

The following wider consequences of civilian harm remain proposals.

1. **It feeds the horror.** Fear and violent death speed up the "within" face.
2. **It is politically ruinous.** Large standing losses with the senate and the public, a police investigation into the agency, and charter suspension for repeat incidents.
3. **It costs the squad.** Orders to harm civilians bring heavy mental exposure; soldiers may refuse or break.
4. **Better tools exist.** Evacuation, cordons, smoke, and possibly memory-dampening tech from research (horror-derived, with side effects).

Accidental harm costs less than deliberate harm. Directly targeting a civilian counts as deliberate. Area damage counts as accidental, unless the preview listed civilians in the area and the player confirmed, which makes it deliberate (ADR 0028). Civilians in an area of effect are shown in the targeting preview, and actions that will hit them ask for confirmation. Hidden civilians, chain reactions and cook-offs stay accidental.

Shooting a civilian on purpose remains a proposal. Knocking a civilian out is built and counts as deliberate harm. Crowds that flee [add scrutiny](#scrutiny-and-the-press). The [confirmation itself](interface/tactical-ux.md#civilians-in-a-blast) is built.
