# Megacity Tactics — design doc

_Design doc, last updated 2026-12-11. This file is the source of truth; edit it here._

## Vision and pillars

A squad-based tactical game set in one domed megacity, in the spirit of X-COM: Apocalypse. The player runs a small agency fighting a cosmic-horror threat while depending on rival factions that run the city, so every mission is also a political act.

- **A city worth saving.** The megacity is bright, working and hopeful. The horror matters because there is something to lose.
- **Missions are politics.** Where you fight, what you break, who sees it and who gets the credit all move faction relations.
- **Knowledge has a cost.** Research is how the truth comes out, and learning it is dangerous.
- **One horror, three faces.** The threat appears within people, below the city and beyond the dome, revealed in that order.
- **Tactical at heart.** The squad layer is the main game; the city and research layers feed it.

Inspirations: X-COM: Apocalypse (single city, faction relations, manufacturing for sale), Phoenix Point (faction-owned tech, adaptive enemies, Lovecraftian horror), and the X-COM tradition of research as story.

## Tone

The tone is an optimistic city under strain, and the clash between that optimism and cosmic horror is the game's theme. Cosmic horror works best when ordinary life looks intact, so the horror shows as cracks in something that seems fine.

- **Look:** layered by era, in four strata. The deeper the player goes, the older and stranger the architecture, so the art direction carries part of the three-act reveal.
    1. **Garden city** (AF 120 to 200): spires and mid-levels; solarpunk, green and lit by the Canopy's made daylight.
    2. **Founding city** (AF 0 to 120): the upper undercity; brutalist megastructures, buried when the garden city rose over them.
    3. **The Veil facility** (pre-collapse): the programme site the founders built on; clean, clinical and older than the founding.
    4. **The deep** (before the collapse): what the earlier civilization left around Station Zero, at a scale that is not human.
- **Why optimism:** it gives the player something to protect, and it sets the game apart from the many dystopian megacities.
- **The turn:** the hopeful city slowly becomes a lie the player helps maintain (see the cover-up under The player).

## The city

The whole game takes place in one domed megacity, **Calyx** (a flower's protective green cup), and its infrastructure is what makes politics physical. Each essential system is run by a faction, so helping or hurting a faction changes how the city works.

**Vertical layers**

- **Spires:** wealth, government, corporate headquarters; garden-city towers.
- **Mid-levels:** where most citizens live and work; dense, green and orderly, the city at its most hopeful.
- **Undercity:** labor, maintenance, old infrastructure, and the city's foundations; older brutalist megastructures, with the Veil facility and the deep below them (see Tone).

**Shape and districts**

Provisional. The city is built in concentric rings around a central Hub, and divided into about 7 districts. Each district is a vertical column through the layers with one dominant owner faction, so the city layer has places for incidents to land and collateral is easy to read. Names and the exact count are open; 7 is a guess sized to the simulation-scope risk.

- **The Hub:** the central spires, over Station Zero; the Senate, the Wellspring Authority and the Founders' Reserve.
- **The mid-level wards:** residential and working districts in the rings between, each with its own owner faction (for example House Amarant's terraced farms and the Watershed Conservancy's reservoirs).
- **The Rim:** where the city meets the Canopy wall; ship gates, cheap housing and Skyward's strongest following.
- **Below:** the undercity runs under every district, the Caisson Syndicate's ground.

The rings put the three acts on the map: act 1 happens everywhere, act 2 goes down from the centre, act 3 goes out through the Rim. The Veil is thinnest at the Rim, and the tap sits under the Hub.

**Essential systems:** power, water, transit, policing, media, food and biotech, finance, labor.

**Knock-on effects (example):** damage the transit faction's network and commuters are stranded, unrest rises in the mid-levels, and the police faction gains leverage over the senate.

**Pressure:** the horror is the main clock. Smaller pressures, such as resource shortages, a contested election or a strained dome, can run alongside it.

**The Canopy:** citizens call the dome the Canopy. Only the founding-era records call it the Veil (see The founding secret). Provisional: the Canopy is mostly opaque, and the city's daylight is made, lit from the Wellspring on a day-night cycle. Citizens know this and are proud of it ("we make our own day"); what they don't know is why the Canopy can't simply be clear. So power is in every scene, the gardens and farms grow under borrowed light, and the real sky is seen only through the ship gates.

**Air traffic:** flying vehicles weave between the spires, and ships constantly arrive through the Rim's ship gates from other enclaves to trade for the city's power. Liners also lift from the gates for the off-world colonies. The city is busy and connected, not sealed.

**Daily life:** provisional. Each visible detail of ordinary life ties to a mechanic.

- **Water meters and Conservancy fountains** on every street: water is rationed, and the Watershed Conservancy decides how much.
- **Pax tier plaques** on doors: whether Pax Mutual answers a call depends on the tier paid.
- **Panorama feeds** on every surface: news spreads fast, which is why witnesses matter.
- **Allotment gardening as a civic duty:** civilians are out in open, shared spaces.
- **Lifts** are the only way between layers, so they are chokepoints; this is the case for promoting the Span Consortium to a major faction.

## World and history

The city is the hub of a small network of domed enclaves linked by air routes across the hollowed wastes, and the richest of them because it exports power. Its citizens are taught a history of heroic survival; the truth is a cover-up that hides both horror and hope.

Dates use the city's calendar, AF (After Founding). All numbers are placeholders.

| Era | Official history | True history |
| --- | --- | --- |
| Before the founding | The Collapse: war and climate made the world uninhabitable | An earlier civilization drew on the sleeper; it stirred, and its attention hollowed out the world |
| AF 0, the founding | Visionary founders built the dome to shelter survivors from poisoned air | The dome was built as the Veil, a screen to hide survivors' minds from the entity; whether the founders fully understood is disputed |
| Around AF 30, the Wellspring | A deep-energy breakthrough powers the city | The founders tapped the sleeper again, meant to be temporary; the power utility's charter hides a sealed sunset clause |
| Around AF 60 to 120, the network | Contact with other survivor enclaves; air routes open; the city becomes the hub exporting power | True as told, but the whole network now depends on the tap without knowing it; some routes are avoided "for weather" where attention lingers |
| Around AF 120 to 200, the golden age | Prosperity; the garden city rises over the old city | The founding city is buried as the undercity, along with its records; the tap draws harder as the city grows |
| AF 200, the present | The bicentennial Founding Day approaches, and civic optimism is at its peak | The sleeper stirs: incidents begin, a ship route goes silent, and the agency is called in |

- **Starting at the bicentennial** puts the city's optimism at its highest just as the cracks appear.
- **The undercity is the old founding city**, so act 2's descent is also a descent into the true history.
- **Act 3 extends to the wastes and the routes:** lost ships, an enclave that stops answering, and what lies between the domes.

### The enclaves

Six enclaves survive, counting Calyx. That is enough to lose two on screen (the route that goes silent at the start, and the enclave that stops answering in act 3) while three living partners still carry trade and politics. Fewer would make each loss too large too early; more would stop them feeling mysterious. Names are still open.

| Enclave | Role | Story use |
| --- | --- | --- |
| Calyx | The hub; exports power | The game's setting |
| The shipwrights | Build and fly the ships that carry the network | Living trade partner |
| The farms | Food; tied to House Amarant | Living trade partner |
| The saltworks | Water technology; tied to the Watershed Conservancy | Living trade partner |
| The mine | Metals | Stops answering in act 3 |
| The silent route | (open) | Its route goes silent at the start; its bicentennial delegation never arrives |

An optional seventh enclave appears on founding-era maps in the sealed archive, with no route to it.

**Sister sites.** The other enclaves' domes are older than contact, so they are Veils too. The founders of Calyx were one site of a pre-collapse Veil program; the network era's "contact" was really rediscovery. The sealed archive holds the sister sites' protocols, and an enclave goes silent when its Veil fails.

### Founding Day

Founding Day is the city's great civic holiday. Its traditions are fossilized Veil protocols that everyone takes for celebration.

- **The Hush:** at the founding hour the whole city closes its eyes for a minute "to remember". It began as a protocol from the hour the Veil first closed. Skyward members keep their eyes open.
- **The Lighting:** at dusk, instead of fading to night, the Canopy is held at full day from the Wellspring until dawn. It is the year's peak draw on the tap, so incidents spike on Founding Day.
- **The Pageant:** founding families reenact the founding, and who plays which founder is a political prize.
- **Foundation Night:** the Caisson Syndicate's older, quieter version in the undercity, honoring the builders. Its songs are oddly specific ("don't look up past the lamps"): an act 2 clue.
- **The bicentennial:** the largest Founding Day ever, underwritten by the Founders' Reserve and broadcast by Panorama to every enclave as delegations fly in. The delegation that never arrives is the silent route.

Proposed: the bicentennial is the act 1 climax, a set piece with the most witnesses in the campaign. A fixed date pulls against free triage but gives act 1 a deadline, which may help its pacing risk. Needs playtesting.

### Off-world colonies

A few off-world colonies exist, kept offscreen: they appear through ships, trade, news and politics, never as playable locations (at most one late mission at a launch port).

- **Liners:** passenger liners lift from the Rim's ship gates as a constant, visible flavour of the escape dream.
- **The orbital transfer station:** liners dock there before the long journey. It is not an enclave and has no Veil; it stays offscreen, and as the nearest off-world point its reports are the first to change in act 3.
- **Origin:** founded by the old world before the collapse; they survived because they were far from the sleeper's attention. The city regained contact during the network era and may power their supply ships.
- **The escape dream:** citizens long to emigrate, and leaving becomes a political promise the beyond-the-dome movement champions.
- **Class tension:** passage off-world is expensive, so the senate and finance elites quietly hold tickets, a secret the media house could expose.
- **Act 3 question:** does distance protect anyone? Whether the colonies are truly safe stays ambiguous until late; the leaning is that their reports start to change, revealing that the sleeper's reach is bigger than the planet.

## Factions

Factions have agendas toward each other, not just attitudes toward the player. Alliances, rivalries and debts play out whether or not the player gets involved, so every favor ripples through the web.

Names follow the era they come from: founding-era and undercity groups have heavy, engineering names; garden-city monopolies have patrician or greenwashed ones; the police corporation has service branding. Most hide an irony that pays off once the truth is out. Names are agreed for now, not final.

| Faction | Name | Controls | Response to the horror |
| --- | --- | --- | --- |
| Senate (legitimate, bankrupt) | The Senate of Calyx | Government, agency funding | Torn over whether to tell the city |
| Privatized police corporation | Pax Mutual (tiers such as "Pax Silver") | Policing, sold by tier | Contain it quietly |
| Power utility | Wellspring Authority; the tap site is Station Zero | Energy, including the city's founding energy source | Knew more than it admits |
| Water monopoly | Watershed Conservancy, run by the Calder family | Water, rationed to keep control | Protects its supply at any cost |
| Undercity labor syndicate | Caisson Syndicate; members call themselves Load-Bearers | Labor and maintenance | First to see the signs below |
| Biotech house | House Amarant | Food and biotech | Wants to harvest it |
| Media house | Panorama | Public opinion | Can break the story |
| Dome cult | Skyward; members are the Open-Eyed, police call them the Lidless | Belief; recruits across layers | Worships it |
| Finance house (proposed) | Founders' Reserve | The senate's debt, back to the construction loans | Keep drawing |

If transit is promoted to a faction, it is the Span Consortium.

The responses are starting points to shape act structure.

### Key characters

Each major faction has two named characters: a head, who appears at the big story beats, and a liaison, who offers missions and is the agency's day-to-day contact. Heads are drafted below, each with a secret tied to the truth; liaisons are still to write.

| Faction | Head | Hook |
| --- | --- | --- |
| Senate | Speaker Ines Halloran | Her career rides on the bicentennial; torn over telling the city |
| Pax Mutual | CEO Dorian Kessane | Sincerely believes paid protection is more honest than taxes; wants to absorb the agency |
| Wellspring Authority | Director Mara Vale | The best-informed person outside the archive; knows the sunset clause has already passed |
| Watershed Conservancy | Augustin Calder | Founding-family heir who plays his ancestor in the Pageant |
| Caisson Syndicate | Sabine Oduya | Former shift chief whose crews heard the deep sounds first |
| House Amarant | Lio Ferrant | Charming visionary who wants to harvest the sleeper |
| Panorama | Priya Castellane | The voice of every Founding Day broadcast; could break the story, but her audience runs on optimism |
| Skyward | The Lamplighter | A former Wellspring engineer who saw the tap and found religion |
| Founders' Reserve | Honora Pell | Holds the senate's debt and underwrites the bicentennial |
| The agency | The Caretaker | Last living member of the dormant office; came with the headquarters, holds the archive keys and won't open it yet |

### How relationships work

Relations are tracked between every pair of factions, not only with the agency, so the city's politics move on their own. This section is a first draft to react to.

- **Pair values and types.** Each pair has a value from hostile to allied, plus a type where it matters: allied, rival, or dependent (one needs the other's system, or owes it money).
- **Ripples.** Helping a faction raises its allies' view of the agency a little and lowers its rivals' view. No favor is neutral.
- **Faction actions.** On city ticks, factions act on each other: lobbying, strikes, sabotage, exposés, buyouts, recruitment. These shift relations and disrupt city systems.
- **Leverage.** A faction that controls a system others depend on has leverage over them. When a system is disrupted, power shifts to whoever can restore it.
- **Knowledge.** Each faction knows a certain amount of the truth, raised by its own witnesses and by research the agency shares. What it knows changes how it behaves (see its response in the roster).
- **Corruption.** The horror can secretly compromise a faction. Its relations drift in ways that don't fit its agenda, and investigation can reveal why.

**Gaps in the roster.** Finance and transit are essential systems with no faction. A finance house that holds the senate's debt would make the senate's bankruptcy political, so it is proposed below. Transit could get its own consortium or be run by the senate; that is still open.

### Agendas and leverage

| Faction | Agenda | Depends on | Leverage |
| --- | --- | --- | --- |
| Senate | Stay solvent and keep its authority | Finance house (debt) | Funds the agency; legal legitimacy |
| Police corporation | Replace public authority with paid protection | Senate contracts | Force; controls cordons and investigations |
| Power utility | Protect the founding energy source and its secret | Labor (maintenance) | Every faction needs power |
| Water monopoly | Keep control through rationing | Power, labor | Every faction needs water |
| Labor syndicate | Better conditions for the undercity | Water rations | A strike stops power, water and maintenance |
| Biotech house | Profit, later from harvesting the horror | Water, finance house | Food supply; research partner |
| Media house | Audience and influence | Power | Shapes public opinion and secrecy |
| Dome cult | Spread the faith | Labor (recruits) | Followers in every layer |
| Finance house (proposed) | Turn the senate's debt into control | Senate stability | Holds the senate's debt |

### The faction web

```mermaid
flowchart LR
    Media["Panorama"]
    Senate["Senate"]
    Finance["Founders' Reserve (proposed)"]
    Police["Pax Mutual"]
    Water["Watershed Conservancy"]
    Power["Wellspring Authority"]
    Cult["Skyward"]
    Labor["Caisson Syndicate"]
    Biotech["House Amarant"]
    Media ---|allied| Senate
    Police ---|allied| Water
    Cult ---|allied| Labor
    Finance ---|allied| Biotech
    Media ---|rival| Police
    Senate ---|rival| Police
    Police ---|rival| Labor
    Water ---|rival| Power
    Finance ---|rival| Labor
    Cult ---|rival| Biotech
    Senate -.->|owes money to| Finance
```

Every faction has at least one rival; the police corporation has three.

The police corporation sits at the center of the city's conflicts, opposed by the senate it wants to replace, the media it wants to silence and the labor it breaks strikes against. Every faction depends on power and water, and both depend on labor's maintenance (see the table above).

### Minor organizations

Factions come in two tiers. The 8 to 10 major factions above have full agendas and places in the web. Minor organizations are lighter: each has one agenda, a patron major faction whose relationships it mostly follows, and a practical role for the player. They make the city feel crowded without growing the web.

| Organization | Patron | Role for the player | Horror angle |
| --- | --- | --- | --- |
| Arms manufacturer | Police corporation or finance house | Sells gear; buys what the agency manufactures | Wants horror-derived tech to sell |
| Clinic | Biotech house | Treats soldiers' mental exposure | Sees strange patients early |
| University | Senate | Research partner that speeds up projects | Shared findings can leak |
| Undercity gangs | Rivals of the police; hired by any faction for proxy work | Human enemies on missions; sometimes informants | Hear about the signs below first |

**Proxy violence.** Provisional. Factions fight each other, but deniably: open corporate war would break the optimistic-city pillar.

- **House security forces:** each major faction fields its own security (for example Wellspring grid wardens and Conservancy water bailiffs). These are unit rosters under existing factions, not new organizations.
- **Gangs as hired proxies:** factions hire undercity gangs for deniable raids on rivals. Raids are an incident type the player can stop, join or ignore, and they put the faction web on the map, especially in act 1, which should look like crime and political violence.
- **A cover story:** the city already hushes up proxy violence, so "it was a gang raid" is a ready public story for a horror incident; the agency borrows the city's habit.
- **Three-way battles** need AI that handles two hostile sides; beyond the prototype.

More can be added later from the shortlist: a private security firm (promote it if spire missions need professional raiders), district councils, a leisure corporation, a beyond-the-dome movement, a rival secret agency and a transit consortium (which could instead become a major faction).

## The player

The player runs a small agency that is funded by the senate but needs cooperation from factions that distrust each other. It cannot stay neutral: every action favors someone.

- **Origin.** The senate believes it is founding a new agency, the Bureau of Civic Assurance ("Assurance"), but it quietly reactivates a dormant founding-era office whose charter names it the Office of Civic Continuity. The agency inherits that office's charter, an undercity headquarters and a sealed archive it cannot open at first. In act 2 it learns that its predecessors ran the original cover-up and maintained the Veil.

- **Missions are the politics.** Each operation has stakes: whose district it is in, whose property is damaged, who takes credit, and which faction quietly asked for it to go a certain way.
- **The cover-up dilemma.** The agency decides what the city learns. Suppressing the truth keeps the city stable while the horror spreads; disclosing it causes panic and empowers whichever faction exploits it.
- **Funding.** Senate money plus whatever the agency earns by manufacturing and selling gear (see Research and technology).
- **Raids.** Factions that turn hostile or become compromised can be raided, at a political cost.

## Core loop

The city layer runs in pausable real time, as in X-COM: Apocalypse, and missions are turn-based. Under the hood the simulation advances in fixed ticks (for example, one per in-game hour), so it stays as simple to build and test as discrete turns.

```mermaid
flowchart TD
    C["<b>City clock runs</b><br/>Factions act, systems shift, the horror spreads"]
    I["<b>An incident or request arrives</b><br/>The game auto-pauses so you can decide"]
    T["<b>Triage and prep</b><br/>Pick what to answer and what to leave; pick the squad"]
    M["<b>Tactical mission</b><br/>Turn-based; the city clock stops"]
    F["<b>Fallout and cover-up</b><br/>Witnesses, collateral, standing; suppress or disclose"]
    W["<b>Agency work</b><br/>Research, manufacturing, recruiting and recovery progress as time runs"]
    C --> I --> T --> M --> F --> C
    C -.- W
```

Triage is the heart of the loop: there are more incidents than squads, and anything ignored plays out without the player, handled by a faction its own way or left to grow.

- **Time controls:** pause, several speeds, and auto-pause on new incidents, finished research and faction offers.
- **Core resources:** funding (senate money plus sales), standing with each faction, secrecy (how much the city knows), and spread (how far the horror has reached, per district). Kept to four so the game doesn't become a spreadsheet.

## Tactical layer

Squad missions are the core of the game, and they take place in civilian spaces where every choice carries both a political cost and a secrecy cost.

- **Witnesses.** Civilians who see something raise panic and weaken the cover-up.
- **Collateral damage.** Damaged property hurts relations with the faction that owns it.
- **Human opposition.** Faction forces can be the enemy too: riots, rogue security units, sabotage.
- **Rules that break.** Rooms that don't stay mapped, line of sight that can't be trusted, enemies only some soldiers can see, things that don't die the normal way.
- **Mental exposure.** Soldiers carry psychological damage between missions, which keeps the roster fragile and gives each soldier a story.

**Actions**

- **Action points with carryover**, in the style of Divinity: Original Sin 1. Each soldier has an AP pool (around 4 per turn as a starting point); unspent AP carries over up to a maximum, so a soldier can save up for a big turn.
- Movement costs AP by distance; shooting, throwing and interacting with objects have varied costs.
- **Turn order by initiative**, as in Divinity: each unit acts individually, interleaved with enemies and faction units.
- **Delay turn:** any unit can move itself later in the round, so the squad can still set up coordinated plays.
- **Civilians and the environment** act together in one quick phase each round, so long queues don't drag.

**Environment**

- Surfaces and elements interact, as in Divinity: water conducts electricity, fire spreads, smoke and steam block sight.
- The city's essential systems are battlefield hazards: burst a water main, cut a power line, and the street is electrified, while two factions' property is damaged.
- Environmental chaos is political chaos: spreading fire raises collateral damage and draws attention. It does not create witnesses; only horror events do.
- The prototype starts with water, electricity and fire, plus steam as a byproduct, because every added element multiplies the combinations to test (ADR 0010, proposed). Each cell has one ground surface and one cloud. Burst water mains flood, cut power conduits electrify connected water, and gas lines ignite. Fire burns units, electrified water knocks them down, and steam acts like smoke: it blocks sight lines through it, so it can keep civilians from becoming witnesses.

## Maps and destruction

Maps use tile-based destruction on a 3D grid, as in the original X-COM and Apocalypse: floors, wall segments and props are modular parts with hit points that turn to rubble. Full voxel or physics destruction is out of scope.

**What each map part carries**

- **Material:** wood burns, metal conducts, glass shatters, concrete holds; this drives the environmental interactions.
- **Owner:** the faction it belongs to, so collateral damage is counted automatically.
- **Embedded city systems:** water mains, power conduits and gas lines inside walls and floors; breaking them floods, electrifies or ignites the area.
- **Support:** a floor with nothing holding it up collapses, taking anyone on it down a level. Collapse follows rules, not physics.
- **Targetable:** any map part can be targeted directly, not only units, so the squad can shoot a water main or blow a hole in a wall.
- **Rubble stays:** destroyed parts leave rubble that acts as rough terrain or low cover, so destruction reshapes the battlefield (unlike Phoenix Point, where debris vanishes).

**Verticality**

- The grid is 3D from day one, so pathfinding, line of sight and collapse work on any number of levels.
- Most maps have 2 to 4 levels, flavored by city layer: spires have terraces, walkways and long drops; mid-levels are dense with 2 to 3 floors; the undercity has shafts and deep levels for act 2's descent.
- The camera and level-switching controls get early attention in the prototype; Phoenix Point's designer flagged verticality's interface as a hard problem.

**Build approach (Bevy)**

- The grid is the authoritative data; pathfinding, line of sight and destruction read and write it, and the 3D visuals follow. This keeps the simulation deterministic and easy to test.
- Visuals are modular 3D pieces snapped to the grid, swapped for damaged and destroyed versions rather than physically fractured.
- Maps are assembled procedurally from hand-made rooms and blocks, with a different kit per city layer and era stratum.

**Prototype scope:** one map, 2 levels, destructible walls and props, owner tags, and one embedded system (a water main). Collapse comes after.

## Witnesses, collateral and civilians

Witnesses and collateral damage are what turn a mission into politics: every sighting threatens the cover-up, and every broken wall belongs to someone.

**Witnesses**

- A civilian becomes a witness on line of sight to a horror event: an enemy, a rule-breaking effect, or the squad using horror-derived tech. Ordinary gunfire doesn't count.
- Ordinary civilians reduce citywide secrecy. Faction personnel report to their faction, which learns part of the truth.
- Witnesses also spread the horror: knowledge is the infection, so a district full of witnesses is where the "within" face grows. Balance needs playtesting, since this makes each sighting doubly costly.
- During a mission: evacuate civilians (costs AP; they move in the civilian phase), block sightlines with smoke, doors or cordons, or finish fast.
- After a mission: each witness is a cover-up cost, paid in media or police favors, or let through.

**Collateral**

- Every map part has an owner and a value. The results screen tallies damage per faction and the resulting change in standing.
- A faction that requested the mission tolerates more damage than one whose district the agency entered uninvited.
- Damage to embedded systems persists after the mission (a burst water main leaves a district dry for days, raising unrest). The prototype only counts it.

**Civilian harm**

Civilians can be harmed, because the environmental chaos needs it, but killing them is always a losing move:

1. **It backfires on secrecy.** A death is a bigger story than a sighting: the body is evidence, bystanders witness a killing, and the media gets a story.
2. **It feeds the horror.** Fear and violent death speed up the "within" face.
3. **It is politically ruinous.** Large standing losses with the senate and the public, a police investigation into the agency, and charter suspension for repeat incidents.
4. **It costs the squad.** Orders to harm civilians bring heavy mental exposure; soldiers may refuse or break.
5. **Better tools exist.** Evacuation, cordons, smoke, and possibly memory-dampening tech from research (horror-derived, with side effects).

Accidental harm costs less than deliberate harm. Directly targeting a civilian counts as deliberate; area damage counts as accidental. Civilians in an area of effect are shown in the targeting preview, and actions that will hit them ask for confirmation.

## The threat

The horror has one source with three faces, revealed in turn so that each discovery reframes the last. Three unrelated threats would muddy the mystery; one source makes every reveal land harder.

- **Within.** It spreads through people and ideas: odd behavior, cult growth, beliefs that move like an infection.
- **Below.** Its foothold is in the city's foundations, tied to the energy source that made the dome possible. The city's prosperity is the bait.
- **Outside.** What lies below is a point of contact with something vast beyond the dome. The scale shifts from the city to the cosmos.

Proposed, not yet decided: the enemies adapt to how the player fights, as in Phoenix Point, so the threat feels like one intelligence that is learning. The entity behind all three faces is described below.

### The sleeper

The city runs on a tap into something vast and asleep beyond the dome, and the three faces are one mechanism.

- **Below: the tap.** The founding energy source is not a reactor; it draws power from the entity. That power is why the city can afford to be optimistic.
- **Outside: the sleeper.** The entity is vast, ancient and indifferent rather than evil. The city is an insect drinking from something that is starting to stir.
- **Within: its eyes.** The tap runs both ways: the entity perceives through minds that understand it. Witnesses, researchers and cultists all become its eyes, which is why knowledge spreads it and why it learns as it wakes.

Research reveals how the entity works, never fully what it is or what it wants. The gap is deliberate: a full explanation would shrink it.

### The founding secret

The dome is not a shelter but the Veil, a screen that hides minds from the entity: the city was founded on a cover-up, mirroring the player's own dilemma.

- An earlier civilization drew on the sleeper too. It stirred, and its attention hollowed out the world, which is why only scattered domed enclaves survive in the hollowed wastes.
- The founders built the dome to hide the survivors' minds from the entity, then tapped it again because they needed power. The power utility's deepest secret is that the tap was meant to be temporary.
- A secret founding-era office maintained the Veil and its cover story, then went dormant during the golden age. The player's agency is that office, revived without knowing it (see The player).
- The founders' guilt stays unresolved. Factions believe different versions of whether they knew they were repeating the disaster, and the game never settles it.

Reveals are staggered so the late game is not an explanation dump: act 1 hints that the official history has gaps, act 2 reveals the tap and the agency's own past, act 3 reveals what happened outside.

### Endings

The ending turns on the tap the city depends on. These four families are a draft.

| Ending | What happens | Likely backers |
| --- | --- | --- |
| Sever the tap | The entity loses its hold; the golden age ends and the city survives dimmer and poorer | Labor syndicate, media house |
| Blind it | Memory-dampening tech wipes knowledge citywide; the city stays bright, built on a permanent lie | Police corporation, senate |
| Keep drawing | Prosperity continues at a managed cost that someone pays | Finance house, biotech house, power utility |
| Wake it | The cult gets its wish; the bad ending | Dome cult |

## Research and technology

Research is how the agency learns what the horror is: the lab reveals the sleeper, and every step toward the truth carries a risk. Investigation in the field is a separate activity that feeds it (see How research tells the story).

- **Forbidden knowledge.** Researching the horror gives power but raises risk: scientists' mental state, containment breaches, and drawing the horror's attention.
- **Technology is political.** Factions own human tech, which the agency can license, trade for or steal. Sharing a discovery strengthens that faction's system and tells it part of the truth.
- **A contaminating economy.** As in Apocalypse, the agency can manufacture and sell gear. Selling horror-derived tech funds the agency but spreads the horror through the city.

| Track | What it covers | Risk |
| --- | --- | --- |
| Conventional | Human tech, much of it faction-owned | Political: who you trade with or steal from |
| The unknown | Studying the horror itself | Mental exposure, breaches, attention |
| Hybrid | Human and horror tech combined | Strongest and most dangerous; factions split on whether it should exist |

### Technology level

Provisional. The city's technology is **near-future plus, energy-rich and matter-poor**. This leaves research room to climb, and it explains why a city with flyers and liners still fights with conservative gear.

- **Power is nearly free.** The Wellspring makes lighting, flyers, lifts, made daylight and fabrication cheap and everywhere, so the city looks rich.
- **Matter is scarce.** Six isolated enclaves share one mine, so metals, rare elements and high-end components are dear. Weapons and armor stay conservative: ballistics, breaching charges, stun batons and nets.
- **Energy weapons run on Wellspring cells.** The Wellspring Authority charges, meters and licenses every cell, so energy weapons are rare. Pax Mutual fields premium energy kit through a Wellspring supply contract.
- **Two supply chains, two dependencies.** Energy weapons tie the agency to the Wellspring Authority, which can throttle recharges when standing drops. Ballistics tie it to the mine, the arms manufacturer and the Caisson Syndicate. Loadout is a political choice.
- **The Dimming:** cells cannot be recharged that night, so a Station Zero expedition must ration its energy.
- **The agency cannot make its own power** until hybrid research, so breaking the dependency is a mid-game goal.
- **Every charge draws on the tap.** Act 2 reveals that energy weapons feed the sleeper a little. Keep this mostly as story, or at most a small attention cost; a heavy penalty would punish using the best gear. Needs playtesting.
- **Spaceflight is inherited, not cutting-edge:** the liners are old-world designs the shipwrights keep flying, which is why tickets are scarce.
- **Losing the mine** in act 3 cuts manufacturing, and hybrid research is the only real leap past the city's ceiling.

### How research tells the story

Provisional: agreed in principle, details to refine.

- **Research reveals the sleeper; missions reveal the people.** The lab uncovers how the entity works. Missions, events and faction politics uncover who knew, who lied and who profits.
- **Investigation feeds research through evidence.** Investigation is field work: missions, witnesses and faction politics answer who knew, lied or profits. What the squad recovers (a cultist's notebook, a Caisson recording, a body) unlocks research projects, as captures did in X-COM, so the field has its own reward and the lab has its inputs. Provisional; no investigation mechanic exists yet.
- **The archive is a research project.** Unsealing the agency's archive means breaking a founding-era cipher on the conventional track, so the agency's own history comes out through the lab, when the player chooses.
- **Every reveal has a price.** The unknown track raises exposure and draws attention, so learning faster feeds the sleeper.
- **Sharing is how factions learn.** Each finding handed to a faction tells it part of the truth, which moves it toward one ending family rather than through scripted turns.
- **Hybrid tech unlocks endings.** Blinding the city needs memory-dampening tech, and severing the tap probably needs hybrid research too, so the research path shapes which endings are open.

## Campaign structure

The campaign runs in three acts, one for each face of the horror. Each act changes the mission types and brings a different set of factions to the front.

```mermaid
flowchart TD
    A1["<b>Act 1 · Within</b><br/>It looks like crime and political violence<br/>Missions: investigations in civilian spaces, where witnesses matter most<br/>Factions in focus: dome cult, media house, police corporation<br/>Research: the first signs that the strangeness has a single source"]
    A2["<b>Act 2 · Below</b><br/>The trail leads into the city's foundations<br/>Missions: expeditions into the undercity and its infrastructure<br/>Factions in focus: power utility, water monopoly, labor syndicate<br/>Research: the founding energy source is tied to the horror"]
    A3["<b>Act 3 · Outside</b><br/>The contact point opens onto something vast<br/>Missions: operations beyond the edges of the dome<br/>Factions in focus: the senate and whoever controls the dome<br/>Research: what happened outside, and whether to tell the city"]
    A1 --> A2 --> A3
```

The length of act 1 is the main pacing risk (see Open questions and risks).

### Story arc

Provisional: the beats below fill in the acts above and are agreed in principle, not final.

| Act | Research reveals | Missions and events reveal |
| --- | --- | --- |
| 1 · Within | The strangeness has one source; witnesses and cultists share a pattern, and knowledge spreads it | Skyward's growth, the silent route, and the bicentennial incident |
| 2 · Below | The Wellspring is tied to the horror; the tap runs both ways and understanding minds become its eyes | The Caisson crews' deep sounds and Foundation Night songs, Mara Vale and the passed sunset clause, Station Zero, and the opened archive |
| 3 · Outside | The earlier civilization drew on the sleeper too, and what happened outside | The mine going dark, and the colonies' reports starting to change |

- **Act 1, a city at its brightest.** The new Bureau of Civic Assurance is eager; the Caretaker hints at a past they won't explain. Each mission teaches that hiding things keeps the peace. The climax is the bicentennial (see Founding Day): an incident during the Hush or the Lighting creates the most witnesses of the campaign, and the silent enclave's delegation never lands.
- **Act 2, the agency's own past.** The archive reveals the Office of Civic Continuity, the Veil and the sister sites. The turn: the player learns that they are the cover-up. Factions learn different amounts of the truth and begin sorting toward the endings.
- **Act 3, what a failed Veil looks like.** A mission to the silent mine shows Calyx its own future, and changing colony reports show that distance protects no one.
- **Endings.** Which ending families are open depends on faction standings, how much the city knows, and research: severing the tap needs the Caisson Syndicate and Panorama on side; blinding the city needs Pax Mutual and the Senate.

### Calendar anchors

Provisional proposal. A few fixed events on the city clock pace the campaign whatever the player does; research and incidents fill the time between. Each anchor happens on schedule, and the player's preparation decides how it goes, in the same spirit as triage: what you ignore plays out without you. Day numbers are placeholders counted from the campaign start.

| When | Anchor | What it tests | Story role |
| --- | --- | --- | --- |
| Day 30 | **Bicentennial Founding Day** | Secrecy: the most witnesses of the campaign | Act 1 climax; the silent enclave's delegation never lands |
| Day 60 | **Caisson Syndicate contract expiry** | Standing with labor and the Watershed Conservancy's rations | A strike stops maintenance and pushes the story below; a likely way into act 2 |
| Day 90, then quarterly | **Senate budget vote** | Standing with the Senate, and secrecy | Sets the agency's funding; repeated failures are a route to losing |
| Yearly | **The Dimming** | Readiness for a deep expedition | The night the Wellspring is throttled for maintenance and the Canopy goes dark, the city's only true night; the only window to reach Station Zero |

- **A short act 1.** Putting the bicentennial about 30 days in caps act 1's length, which answers its pacing risk.
- **Tension with research gating.** If research gates the acts, a player can reach an anchor before its act. The anchor still happens and plays differently: for example, a Dimming before the Wellspring link is researched is a maintenance night where strange things happen, not an expedition window.

### Fun to the end

Provisional. The campaign must stay fun to the last mission. The warning case is Phoenix Point, whose late game felt like a chore despite better gear: enemies scaled with the player, missions were many and similar, late missions were longer rather than deeper, and logistics added busywork.

- **Escalate by kind, not stats.** Each act brings new enemies and new mission types; old threats stay beatable, so the player feels their growth. Enemies do not adapt to the player's tactics.
- **Fewer, distinct missions.** Small incidents can be handed to Pax Mutual or resolved without a battle, at a political cost, so the player fights only what is worth fighting. Calendar anchors are the set pieces.
- **Budget mission length, not headcount.** Late missions may field more enemies if better gear makes them quick to kill; a horde of weak foes can feel powerful. What must stay short is total mission time, so enemy turns resolve fast (grouped or quick moves) even when many enemies act.
- **Late difficulty from constraints.** Witnesses, collateral, civilians and fragile infrastructure make missions harder without making turns slower.
- **New tech gives new verbs.** Hybrid tech changes how the player plays (for example clouding witnesses' memories or seeing through walls), not just bigger numbers.
- **Logistics stay abstract.** Energy cells and metal are a per-mission budget; no ammo counting between missions.
- **A short campaign** that ends before the pattern wears out. 20 to 30 hours is a guess, not validated.

## Open questions and risks

**Open questions**

- [ ] Working title. Candidates: Borrowed Daylight (no direct match found), Sightline (several existing games use it). City and faction names are agreed for now (see The city and Factions).
- [ ] Names for the other enclaves, and the faction liaisons.
- [ ] Whether general AI exists. Option: the founders banned thinking machines, since understanding minds become the sleeper's eyes; tidy, but adds a rule and may feel derivative.
- [ ] District names and count (about 7 proposed), and which faction owns each.
- [ ] Whether research or events gate the acts. Leaning toward research (act 2 opens when the Wellspring link is researched), which fits the knowledge-has-a-cost pillar but risks players stalling.
- [ ] Who controls the dome in act 3.
- [ ] Campaign length in in-game days, which sets where the calendar anchors fall.
- [ ] Whether to add a real-time tactical mode later (Apocalypse offered both); missions are turn-based for now.
- [ ] What losing looks like: the agency defunded, the cover-up collapsing, or the city falling.
- [ ] Endings: refine the four ending families and which factions back each.
- [ ] How mental exposure works mechanically.
- [ ] AP numbers: pool size, recovery per turn and the carryover cap.

**Risks**

- **Act 1 pacing.** If early missions run long, they may feel like ordinary police work before the horror arrives. Needs playtesting.
- **Simulation scope.** A city where factions act on each other and systems have knock-on effects is expensive to build and balance. Decide early how deep the simulation goes.
- **Two games in one.** A deep political layer can pull attention from the tactical core. Every political system should feed into missions.
