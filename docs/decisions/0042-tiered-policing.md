# 0042. Tiered policing in Daymark

- Date: 2026-12-21
- Status: Accepted for the four-tier trial.

## Why

The shield beside a door should tell the player something useful before they enter. Pax can do excellent work for its clients while people outside the contract still need the Bureau. Relying on Pax frees a squad to answer another call and gives Kessane a stronger claim to public authority.

## Decision

- Make protection visible at the premises and in the city dossier. Start with the premises and defer overlapping personal and employer policies. Property ownership alone cannot establish who is covered.
- Let coverage influence dispatch, the priorities of attending Pax officers and the outcome of calls left to others. Show the player the obligation behind an officer's choice.
- Distinguish fulfilment of a Pax contract from the fate of everyone at the scene. Keep the Bureau's rescue objective independent. A private report can limit what the public learns while other witnesses retain their own accounts.

## First playable trial

Use the existing dispatch, tactical orders and debrief. The [glasshouse evacuation](../design/policing.md#the-glasshouse-evacuation) tests whether the player changes route without a new briefing decision. Keep routine enquiries automatic. Reveal the larger mystery across missions.

- Extend [outside assignments](0034-section-operations.md) with one additive Pax bonus by area. Civic Minimum adds 0, Bronze 2, Silver 5 and Gold 9. Keep host exclusions, availability, heat, ties and the one-team limit. A bonus never guarantees a response.
- For a paid area, list one public bystander in starting crowd order using the mission seed modulo the eligible count. No eligible people means no listed occupant. Ignore private nature and exclude visiting teams, press and faction staff. Keep the ID even if that person disappears. This is a trial roster size.
- On a paid evacuation with a listed occupant, Pax starts assisting on arrival. Otherwise keep the exit watch until the squad initiates evacuation. Give the listed occupant precedence among eligible people on the same level. Preserve the existing fallback, one escort and withdrawal when frightened. The preview uses the same plan and respects fog.
- A listed occupant must reach an exit to fulfil the premises contract. Count an independent escape too. The result is descriptive and does not alter the Bureau objective, [settlement](0035-mission-consequences.md) or [campaign pressure](0038-campaign-pressure.md). Unanswered cases still expire with the host.
- Version 18 campaign journals preserve the number of pre-contract days, including an active old dispatch. The Morning Shift precedes day one and stays outside the count. Earlier assignments and escorts replay under their original rules. Version 20 section recordings include protection in the state hash. An older mission resumed today keeps its earlier behaviour.

## Independent teams

[ADR 0049](0049-independent-field-teams.md) moves officers into initiative and defines when they stand down or decline extra assistance. Coverage and the test for fulfilment remain unchanged.

## Deferred

Keep Platinum, private files, overlapping claims, negotiated jurisdiction and replacement of the host on expiry for later trials. The [paper mission](../design/policing.md#paper-mission--all-accounted-for) and campaign clues are illustrative.
