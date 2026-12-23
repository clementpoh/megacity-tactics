# World

[Design guide](README.md) · [City politics](factions.md) · [Founding Day](#founding-day) · [Story](narrative/story.md)

## The city

From the air, the dome of **Daymark** is a landmark for ships crossing the wastes. Inside, the city makes its own daylight. Its infrastructure makes politics physical. Each essential system is run by a faction, so helping or hurting a faction changes how the city works.

**Vertical layers**

- **Spires:** wealth, government and corporate [faction headquarters](factions.md#headquarters) in garden-city towers.
- **Mid-levels:** where most citizens live and work; dense, green and orderly, the city at its most hopeful.
- **Undercity:** labor, maintenance, old infrastructure, and the city's foundations; older monumental concrete megastructures in a stripped classical style, with the Veil facility and the deep below them (see [Tone](README.md#tone)).

**Shape and districts**

Provisional. The city is built in concentric rings around a central Hub, and divided into about 7 districts. Each district is a vertical column through the layers with one dominant owner faction, so the city layer has places for incidents to land and collateral is easy to read. Names and the exact count are open; 7 is a guess sized to the simulation-scope risk.

- **The Hub:** the central spires, over Station Zero; the Senate, the Wellspring Authority and the Founders' Reserve.
- **The mid-level wards:** residential and working districts in the rings between, each with its own owner faction (for example House Amarant's terraced farms and the Watershed Conservancy's reservoirs).
- **The Rim:** where the city meets the Canopy wall; ship gates, cheap housing and Skyward's strongest following.
- **Below:** the undercity runs under every district, the Caisson Syndicate's ground.

In the playable city, four districts handle incidents. The Hub contains the Senate, Wellspring, the Reserve and the shared plaza. Reservoir handles the Conservancy and Pax, Terrace handles Amarant and Panorama, and Market handles Market hall, Skyward and Caisson. These are dispatch jurisdictions. Skyward still stands on the Rim and Caisson occupies the halls below it. A building can belong to a different faction from its district. Numbered properties occupy ten rings. See [ADR 0033](../decisions/0033-city-sites-and-restoration.md).

A dispatch address narrows the city down to a playable section. In Reservoir ward, North Intake contains the Conservancy, whose treatment works include the east filtration gallery on floors 47–49. Charter Steps is the neighbourhood around Pax. The same hierarchy applies outdoors, where an address might refer to the approach to an aqueduct or one stop on the Hub plaza. Floor numbers describe the city. The grid counts up from zero at the lowest playable floor, including underground. For example, the excavation rises from B42 to B38 in [five local levels](../decisions/0032-map-generation.md#playable-floors).

The rings put the three acts on the map: act 1 happens everywhere, act 2 goes down from the centre, act 3 goes out through the Rim. The Veil is thinnest at the Rim, and the tap sits under the Hub.

**Essential systems:** power, water, transit, policing, media, food and biotech, finance, labor.

**Knock-on effects (example):** damage the transit faction's network and commuters are stranded, unrest rises in the mid-levels, and the police faction gains leverage over the senate.

**Pressure:** the horror is the main clock. Smaller pressures, such as resource shortages, a contested election or a strained dome, can run alongside it.

**The Canopy:** citizens call the dome the Canopy. Only the founding-era records call it the Veil (see [The founding secret](narrative/story.md#the-founding-secret)). Provisional: the Canopy is mostly opaque, and the city's daylight is made, lit from the Wellspring on a day-night cycle. Citizens know this and are proud of it ("we make our own day"); what they don't know is why the Canopy can't simply be clear. So power is in every scene, the gardens and farms grow under borrowed light, and the real sky is seen only through the ship gates. Who controls the Veil is covered in [Who controls the dome](narrative/story.md#who-controls-the-dome).

**Air traffic:** flying vehicles weave between the spires, and ships constantly arrive through the Rim's ship gates from other enclaves to trade for the city's power. Liners also lift from the gates for the off-world colonies. The city is busy and connected, not sealed.

**Daily life:** provisional. Each visible detail of ordinary life ties to a mechanic.

- **Water meters and Conservancy fountains** on every street: water is rationed, and the Watershed Conservancy decides how much.
- **[Pax tier plaques](policing.md)** on doors show the service that influences dispatch and evacuation priority.
- **Panorama feeds** on every surface: news spreads fast, which is why witnesses matter.
- **Allotment gardening as a civic duty:** civilians are out in open, shared spaces.
- **Lifts** are the only way between layers, so they are chokepoints; this is the case for promoting the Span Consortium to a major faction.

## World and history

The city is the hub of a small network of domed enclaves linked by air routes across the hollowed wastes, and the richest of them because it exports power. Its citizens are taught a history of heroic survival; the truth is a cover-up that hides both horror and hope.

Dates use the city's calendar, AF (After Founding). All numbers are placeholders.

| Era | Official history | True history |
| --- | --- | --- |
| Before the founding | The Collapse: war and climate made the world uninhabitable | An earlier civilization built a tap, and the world outside was hollowed out. The founders blamed the sleeper's attention; [nobody can confirm it](narrative/story.md#what-stays-unexplained) |
| AF 0, the founding | Visionary founders built the dome to shelter survivors from poisoned air | The dome was built as the Veil, a screen to hide survivors' minds from the entity; whether the founders fully understood is disputed |
| Around AF 30, the Wellspring | A deep-energy breakthrough powers the city | The Veil's own plant was failing, so the founders tapped the sleeper to keep the Veil up, meant to be temporary; the daylight is the surplus, and the power utility's charter hides a sealed sunset clause |
| Around AF 60 to 120, the network | Contact with other survivor enclaves; air routes open; the city becomes the hub exporting power | True as told, but the whole network now depends on the tap without knowing it; some routes are avoided "for weather" where attention lingers |
| Around AF 120 to 200, the golden age | Prosperity; the garden city rises over the old city | The founding city is buried as the undercity, along with its records; the tap draws harder as the city grows |
| AF 200, the present | The bicentennial Founding Day approaches, and civic optimism is at its peak | The sleeper stirs: incidents begin, a ship route goes silent, and the agency is called in |

- **Starting at the bicentennial** puts the city's optimism at its highest just as the cracks appear.
- **The undercity is the old founding city**, so act 2's descent is also a descent into the true history.
- **Act 3 extends to the wastes and the routes:** lost ships, an enclave that stops answering, and what lies between the domes.

### The enclaves

Six enclaves survive, counting Daymark. That is enough to lose two on screen (the route that goes silent at the start, and the enclave that stops answering in act 3) while three living partners still carry trade and politics. Fewer would make each loss too large too early; more would stop them feeling mysterious. The other five names are still open.

| Enclave | Role | Story use |
| --- | --- | --- |
| Daymark | The hub; exports power | The game's setting |
| The shipwrights | Build and fly the ships that carry the network | Living trade partner |
| The farms | Food; tied to House Amarant | Living trade partner |
| The saltworks | Water technology; tied to the Watershed Conservancy | Living trade partner |
| The mine | Metals | Stops answering in act 3 |
| The silent route | (open) | Its route goes silent at the start; its bicentennial delegation never arrives |

An optional seventh enclave appears on founding-era maps in the sealed archive, with no route to it.

**Sister sites.** The other enclaves' domes are older than contact, so they are Veils too. The founders of Daymark were one site of a pre-collapse Veil program; the network era's "contact" was really rediscovery. The sealed archive holds the sister sites' protocols, and an enclave goes silent when its Veil fails.

### Founding Day

Founding Day is the city's great civic holiday. Its traditions are fossilized Veil protocols that everyone takes for celebration.

- **The Hush:** at the founding hour the whole city closes its eyes for a minute "to remember". It began as a protocol from the hour the Veil first closed. Skyward members keep their eyes open.
- **The Lighting:** at dusk, instead of fading to night, the Canopy is held at full day from the Wellspring until dawn. It is the year's peak draw on the tap that also holds the Veil, so incidents spike on Founding Day.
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
- **Act 3 question:** does distance protect anyone? Whether the colonies are truly safe stays ambiguous until late; the leaning is that their reports start to change, suggesting a reach bigger than the planet.
