# Factions

[Design guide](README.md) · [Landmarks](#headquarters) · [Visiting crews](#outside-teams-in-the-prototype) · [Relationships](#the-faction-web)

## Factions

The [campaign](campaign.md) uses faction property, standing, invitations and [outside teams](#outside-teams-in-the-prototype). The web below extends into story and proposed relationships. The Founders’ Reserve already has a landmark and participates in cases. Its wider role as a finance house is provisional.

Factions have agendas toward each other, not just attitudes toward the player. Alliances, rivalries and debts play out whether or not the player gets involved, so every favor ripples through the web.

Names follow the era they come from: founding-era and undercity groups have heavy, engineering names; garden-city monopolies have patrician or greenwashed ones; the police corporation has service branding. Most hide an irony that pays off once the truth is out. Names are agreed for now, not final.

| Faction | Name | Controls | Response to the horror |
| --- | --- | --- | --- |
| Senate (legitimate, bankrupt) | The Senate of Daymark | Government, agency funding | Torn over whether to tell the city |
| Privatized police corporation | Pax Mutual (tiers such as "Pax Silver") | Policing, sold by tier | Contain it quietly |
| Power utility | Wellspring Authority; the tap site is Station Zero | Energy and gas, including the city's founding energy source | Knew more than it admits |
| Water monopoly | Watershed Conservancy, run by the Calder family | Water, rationed to keep control | Protects its supply at any cost |
| Undercity labor syndicate | Caisson Syndicate; members call themselves Load-Bearers | Labor and maintenance | First to see the signs below |
| Biotech house | House Amarant | Food and biotech | Wants to harvest it |
| Media house | Panorama | Public opinion | Can break the story |
| Dome cult | Skyward; members are the Open-Eyed, police call them the Lidless | Belief; recruits across layers | Worships it |
| Finance house (proposed) | Founders' Reserve | The senate's debt, back to the construction loans | Keep drawing |

If transit is promoted to a faction, it is the Span Consortium.

The responses are starting points to shape act structure.

### Headquarters

Players should be able to pick out who runs a part of Daymark from the shape of the building, even with the city labels hidden. The garden city shares pale stone, weathered copper, shaded arcades and planted terraces. Give each faction a different roofline and a different way of meeting the street.

| Faction | Landmark | What to look for from the city camera |
| --- | --- | --- |
| Senate of Daymark | Circular assembly hall in the Hub | A wide, low drum. People can walk the full ring of monumental columns around the chamber. |
| Wellspring Authority | The tallest spire in the Hub | A narrow shaft opens into a luminous gold crown. It catches the eye even as the city's made daylight fades. |
| Founders' Reserve | Neoclassical bank in the Hub | Two heavy square wings flank a deep, recessed portico. The Senate owes money to a building bigger than its own. |
| Watershed Conservancy | Water palace in the reservoir ward | Long aqueducts feed a staircase of broad cascades. The family that rations water puts it on lavish public display. |
| House Amarant | Botanical conservatory above the terrace farms | A huge ribbed glasshouse rises out of the crop beds. Gardens hang over its stepped edges. |
| Pax Mutual | Angular civic fortress | Low, sloping shoulders close around a single deep entrance. The public steps narrow as they climb. |
| Panorama | Slender broadcast tower | Illuminated display bands project beyond the shaft, leaving gaps of sky between floors in profile. |
| Caisson Syndicate | Assembly halls in the undercity | Repeated great spans under the founding city's load-bearing arches. A whole shift can gather on the floor below. |
| Skyward | Cathedral against the Canopy wall at the Rim | A fan of rising ribs follows the wall up to the opaque panels. Worshippers face the ceiling that everyone else takes for granted. |

The Hub should read as a group. Leave enough space on either side of the spire to see the Senate's curve and the bank's straight edges from the same viewpoint. The agency keeps its modest [undercity headquarters](README.md#the-player). The Reserve remains a proposed faction.

See [ADR 0031](../decisions/0031-faction-landmarks.md) and the [concept studies](../../art/concepts/README.md#faction-headquarters).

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

### Outside teams in the prototype

At day end, the nine major factions consider cases still waiting for the Bureau. The host handles its own property when the deadline expires. Before then a different faction can send two people. The team with the strongest interest wins the assignment. Work in its home district, its relationship with the host and press attention affect the choice. A crew needs the following day to return.

The Senate and Reserve favour investigations. Wellspring and Watershed favour containment. Amarant favours rescues, Pax favours combat, Panorama follows infiltrations, and Skyward and Caisson favour evacuations. A visiting worker can witness an event and report to their faction. Amarant and Caisson begin an evacuation. Panorama brings a reporter. Auditors, reporters and recruiters strain the host relationship. Other teams improve it. Mail reports the change. The dossier shows the current team. Senate inspectors follow the lead agent and can help when the squad starts an evacuation. Pax watches an exit until that order, except on paid evacuations where the team starts helping the listed occupant immediately. [Premises coverage](policing.md) also affects the dispatch bid. Auditors seek damage, correspondents seek witnesses and utility crews inspect supply or open a shutter. Skyward, Amarant and Caisson guide a civilian. Visitors who flee stop work. The tactical panel shows their progress. See [ADR 0034](../decisions/0034-section-operations.md).

### Independent field teams

**Playable trial** · [ADR 0049](../decisions/0049-independent-field-teams.md)

Run `cargo run -- --section pax` to see two teams at the Glasshouse. Pax takes the outside assignment. House Amarant already has security on site. Try `--section amarant` to see the same site during an investigation without Pax.

| Team | First obligation | Extra help when relations permit |
| --- | --- | --- |
| Pax Mutual | The listed occupant on a paid evacuation | Another bystander if the client is leaving, or help after a Bureau evacuation order on other calls |
| Amarant security | Shelter staff at the Glasshouse or Laboratory, then guide an employee when the Bureau starts evacuation | An unlisted bystander nearby if no eligible employee remains |

Both pairs act automatically in initiative. They spend their own AP and guide one person each. They leave C20 for the Bureau. Inspect a visible officer to see their duty. An escort order gets a person moving. Only an exit confirms safety.

A nearby threat, serious injury or the loss of a partner can make a pair abandon the job and return to its posts. Survivors can report what they saw. Each team member lost costs one standing with the employer. At −6 standing or below, future teams decline extra help. The debrief shows these costs separately from the host's assessment and the Pax contract.

### How relationships work

Relations are tracked between every pair of factions, not only with the agency, so the city's politics move on their own. This section is a first draft to react to.

- **Pair values and types.** Each pair has a value from hostile to allied, plus a type where it matters: allied, rival, or dependent (one needs the other's system, or owes it money).
- **Ripples.** Helping a faction raises its allies' view of the agency a little and lowers its rivals' view. No favor is neutral.
- **Faction actions.** On city ticks, factions act on each other: lobbying, strikes, sabotage, exposés, buyouts, recruitment. These shift relations and disrupt city systems.
- **Leverage.** A faction that controls a system others depend on has leverage over them. When a system is disrupted, power shifts to whoever can restore it.
- **Knowledge.** Each faction knows a certain amount of the truth, raised by its own witnesses and by research the agency shares. What it knows changes how it behaves (see its response in the roster).
- **Corruption.** The horror can secretly compromise a faction. Its relations drift in ways that don't fit its agenda, and investigation can reveal why.

**Gaps in the roster.** The Reserve’s proposed control of Senate debt would turn bankruptcy into a political problem. Transit still lacks a major faction. Proposed 2026-12-17: transit stays a minor organization (the Span Consortium), not a major faction, because every major faction adds a relationship with each of the others (9 majors make 36 pairs; 11 would make 55). Gas has no faction of its own: the Wellspring Authority runs gas with power, as ADR 0026's tanks already assume.

**What friends give the Bureau.** [Friends and allies](alliances.md) sets out the discounts, technology, favours and a price for each of the nine.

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
| Greaves Ordnance (arms manufacturer) | Founders' Reserve, which underwrote the founding garrison's arms | [Sells guns and vests](equipment.md#makers-and-sellers) to everyone; buys what the agency manufactures; supplies the black market | Wants horror-derived tech to sell |
| Clinic | Biotech house | Has wounded agents back a day sooner (playable, leased). Later treats mental exposure | Sees strange patients early |
| University | Senate | Research partner that speeds up projects | Shared findings can leak |
| [Five gangs and private forces](armed-groups.md): Tallymen, Sumpers, Ferrymen, Quiet Hours, Old Garrison | A usual client each; any faction but the Senate can hire them | Human enemies on missions (built). The Ferrymen also sell scarce guns and one restricted item a week | Each has noticed something it explains badly |
| Evenhand Household Credit (name proposed) | Founders' Reserve | Lends to the Bureau; [secretly the Tallymen's front](armed-groups.md#a-respectable-front-evenhand-household-credit) | Its missing debtors hide other disappearances |

**Proxy violence.** Provisional. Factions fight each other, but deniably: open corporate war would break the optimistic-city pillar.

- **House security forces:** each major faction fields its own security (for example Wellspring grid wardens and Conservancy water bailiffs). These are unit rosters under existing factions, not new organizations.
- **Gangs as hired proxies:** factions hire [gangs and private forces](armed-groups.md) for deniable raids on rivals. Raids are an incident type the player can stop, join or ignore, and they put the faction web on the map, especially in act 1, which should look like crime and political violence.
- **A cover story:** the city already hushes up proxy violence, so "it was a gang raid" is a ready public story for a horror incident; the agency borrows the city's habit.
- **Three-way battles** need AI that handles two hostile sides; beyond the prototype.

More can be added later from the shortlist: district councils, a leisure corporation, a beyond-the-dome movement, a rival secret agency and a transit consortium (which could instead become a major faction).
