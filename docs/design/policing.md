# Pax Mutual and tiered policing

**[Continuity Charter · Cases](continuity-charter.md#cases)** — The campaign experiment adds jurisdiction, paid escorts and record privacy.

[Design guide](README.md) · [Outside teams](factions.md#outside-teams-in-the-prototype)

> **Pax Mutual · Regional Dispatch**
>
> Seventeen people evacuated. All protected persons accounted for. Case closed.
>
> **Caisson shift supervisor**
>
> We sent twenty-three people down there.

**Playable trial · [ADR 0042](../decisions/0042-tiered-policing.md).** The Bureau can win a rescue while Pax leaves a contract open. Pax can fulfil its contract while the Bureau still has people to find.

## The glasshouse evacuation

Run `cargo run -- --section pax`. The squad arrives on the Seedling Walk with two Pax officers already on duty. Get three bystanders to safety. The standalone mission records a replay and leaves the campaign save alone.

Look for the shield over the listed occupant. Hover over an officer to see whom the team intends to help. Move an agent alongside another civilian and click to order an evacuation. Or get to the listed occupant first and see where Pax goes next. Let the officers take their automatic turns. [Amarant security](factions.md#independent-field-teams) shelters employees upstairs and starts guiding one when the Bureau begins evacuating people. Someone walking to an exit is still inside.

At debrief compare **Civilians evacuated** with the Pax result. An occupant who reaches safety counts once in the total, whoever helped. The question for the playtest is whether seeing that shield changes where the player sends the first agent. Repeat without telling the player whom Pax favours and ask them to explain the officers' route.

## How it fits the campaign

The paper playtest took seven decisions to reach the station. Keep dispatch to the ordinary incident card and squad selection. No compulsory negotiation or interview. Show competing obligations through movement and assistance on the map. Staff should follow routine leads together. Reserve a decision for a cost, a lost opportunity or a disclosure. Use the existing debrief for the public account.

| Service | Example premises | Pax bid bonus | Entrance seal |
| --- | --- | ---: | --- |
| Civic Minimum | Civic plaza, maintenance tunnels | 0 | Mint rim |
| Bronze | Residential towers, factories | 2 | One copper bar |
| Silver | Glasshouse, shops, market | 5 | Two silver bars |
| Gold | Hospitals, vaults, laboratories | 9 | Three gold bars |

Coverage follows the area. A building can have several services. The property file shows the active area's tier. The entrance carries the owner's crest and the protection seal side by side. Paid areas list one public occupant per mission for this trial. Others fall under Civic Minimum. A stronger bid can bring Pax to a case that waits a day. Availability and the host still matter.

On a paid evacuation Pax starts looking for the listed person immediately. On other assignments its officers watch an exit until the Bureau starts an evacuation. The team can help one person. If the listed occupant is already leaving, a cooperating team looks for another eligible bystander. At −6 standing or below, Pax limits its help to paid evacuations of listed occupants. The [other visiting crews](factions.md#outside-teams-in-the-prototype) keep their own priorities. Surviving officers can file witness accounts. Each officer lost costs one standing with Pax. Contract fulfilment itself leaves the Bureau settlement unchanged.

## A familiar sight in Daymark

An officer walks a school party across the tram tracks. At the other end of the arcade, a couple are adding their newborn to the household policy. Beside each intercom sits a navy enamel shield with the [tier ribbon](art-direction.md) and the name of the service in plain lettering.

> **Peace of mind, wherever life takes you.**
>
> Upgrade to Silver before Founding Day and receive complimentary dependent coverage.

Give people good reasons to trust Pax. [Dorian Kessane](factions.md#key-characters) believes a written promise of help is more honest than a tax bill. On a busy day the Bureau may depend on his officers to keep another neighbourhood safe. Every successful handover strengthens his case for absorbing the Bureau.

## Longer-term proposals

Beyond the premises trial, a person could carry a household policy, and an employer can cover a named shift. A cleaner with Bronze at home can work in a Gold clinic. Whether the clinic covers contractors matters more to that cleaner than the colour of the sign. A visitor's personal protection can follow them down to the service levels.

Platinum, personal subscriptions, employer lists, guaranteed attendance and control of records are deferred. These possible service terms go beyond the playable trial.

| Service | Who answers | What Pax undertakes | Who sees the file |
| --- | --- | --- | --- |
| Civic Minimum | An overstretched public duty desk | Coordinate a public evacuation | Public incident register |
| Bronze | A shared district patrol when available | Help people out and register the incident | Public incident register |
| Silver | A guaranteed response from the local team | Evacuate occupants and assign an investigator | Restricted circulation |
| Gold | On-site officers with priority support | Recover covered personnel and assets, investigate for the client | Client controls release |
| Platinum | A dedicated detail | Follow the named subscriber and their agreed protection plan | Sealed case file |

Show the relevant terms in the property dossier. On the map, tell the player whom the attending officer intends to escort next and why. Leave the general rule for overlapping claims open until we have tried a case where they conflict.

## Paper mission — All accounted for

This scenario explores overlapping contracts. Keep it as a writing reference. The playable glasshouse isolates the escort decision.

A maintenance crew calls from an old pumping station beneath a residential arcade. The clinic upstairs has Gold, the shops have Silver and the staff flats have Bronze. The pump room relies on the Civic Minimum. Pax has already cleared the upper floors.

The two messages above arrive together. Compare the names automatically. In this trial all 17 evacuees are on Caisson's 23-person shift list. **23 − 17 = 6 people unaccounted for.** Their condition is unknown. Without matching names, the two totals alone would tell the Bureau very little.

At the service lift, a Pax officer has just found one of the six, a Caisson technician on loan to the clinic. The building contract is closed, but the technician's personal policy still applies. A union steward knows where the rest of the shift took shelter. The officer can take the technician out. The steward needs someone to go downstairs with her.

- **Let Pax finish the escort.** The whole squad can follow the steward now. Pax holds the technician's first account of what happened below.
- **Send an agent with the technician.** The Bureau can hear the account directly before the lift leaves. The team going downstairs is a person short.

If [Sera](personnel.md) is present, let her ask who signed for the night shift. She left Pax over a call like this. Keep the same contract and roster available without her.

At debrief, show Pax's contract result alongside the Bureau's count of everyone confirmed safe, injured, dead or still missing. Count each person once in the Bureau's tally. A covered evacuee appears in both reports. Closing the Pax file can leave the Bureau rescue unfinished.

**Playtest question.** Can the player explain how both messages could be true, predict the officer's next move and give a reason to choose either route?

## When the Bureau is elsewhere

Keep a possible response distinct from a confirmed [outside assignment](../decisions/0034-section-operations.md). A guarantee raises a practical question when the only team is already committed. Does Pax divert that team, call in another or owe the client an explanation?

For later trials, let Pax resolve some unattended calls and take the credit. A crew that witnessed an anomaly may keep the only account. Repeated successes could win Pax more contracts and jurisdiction. Repeated failures could bring Kessane before the Senate. Test these consequences against the existing [cost of a missed call](../decisions/0038-campaign-pressure.md) before changing how cases expire.

Other groups have reasons to stay after Pax leaves. Caisson stewards know the shifts. Amarant staff owe patients confidentiality. Wellspring wardens need to keep the lights on. Local residents may organise their own search. Show those obligations through the help each group offers and the records it will share.

## A possible trail through the campaign

Spread these clues across separate investigations. Hold back the founding city until Act 2. Early on, the public register suggests that people disappear mostly from Bronze buildings. Later, the Bureau obtains private Gold files describing the same disappearances. The apparent pattern could reflect which reports reach the register. A sealed file cannot silence an independent witness or recall a copy already sent to [Panorama](political-missions.md).

Deep in the founding city, the squad finds a polished Pax shield on a door in a block supposedly abandoned before the company existed. Beneath it is a service slip.

> **Office of Civic Continuity**\
> Protection entitlement — Perpetual\
> Account standing — Current\
> Last service attendance — Yesterday

Leave who paid the account and who answered the call unresolved. This is a possible clue for the [Bureau's old charter](README.md#the-player), pending the timing of that reveal.
