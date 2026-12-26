# 0050. One set of cards for the in-game Catalogue and the rules reference

- Date: 2026-12-22
- Status: accepted for the shared facts, the generated reference and the headquarters cards (sighted, experienced and studied stages), the articles, the pictures and the pages that arrive with campaign events, built 2026-12-23. Observed behaviours and hints that follow the card are proposed.

## Context

Clement suggested an in-game encyclopedia that doubles as development documentation. Players and developers need the same current numbers. They need different words: a player asks what steam does, a developer asks why it does that. Some entries, such as Windows, are spoilers in play.

The numbers live in the simulation, but descriptions and creature names are typed into the interface, and design pages repeat values by hand. The [design page](../design/interface/catalogue.md#what-the-code-has-today) lists what was found.

## Options

1. **The encyclopedia replaces the design docs.** One place to read, but reasons, rejected options and unbuilt designs have no home in a player's encyclopedia.
2. **Write both by hand.** Simple to start. Both drift whenever a number changes.
3. **Share the facts and keep the words apart.** Needs a small data layer first.

## Decision

Option 3.

- **Facts live in `sim`.** Each card lists typed facts, such as HP or rounds, read from the same constants the rules use. The game words them, as [ADR 0006](0006-simulation-boundaries.md) requires for events.
- **New kinds cannot be forgotten.** Creatures, surfaces and clouds map to cards through a `match` with no catch-all arm, so adding a kind fails to compile until someone gives it a card or states that it has none.
- **Descriptions contain no digits.** They live in the game crate, also matched exhaustively. A test rejects digits, so every number comes from a fact.
- **The reference is generated.** A `sim` example writes `docs/design/reference.md`, with a link from each card to its decision record. A `sim` test fails when the committed page is out of date, so hosted CI catches it. Each fact names its [rules ledger](../design/implemented.md) row, and a test requires that row to be Built.
- **Creature cards fill in by stages.** Seeing a creature, seeing what it does, defeating a number of them and studying it each add lines, under [these rules](../design/interface/catalogue.md#how-a-creatures-card-fills-in). The count never reveals a research finding. Tactical hints use the same earned lines, while forecasts and warnings always show.
- **Progress is derived.** The battle collects the kinds and behaviours the squad has seen and the creatures defeated, and the campaign keeps them at debrief. They stay outside the state hash. Restoring a save replays its missions, which rebuilds the progress, so the journal format does not change.
- **Cards never explain the horrors.** A full card says how to fight a creature, never what it is. Clement, 2026-12-23: something supernatural stays unresolved.
- **Articles are public knowledge.** Pages about the factions, the city, the Bureau and the rules are open from day one, apart from the four that wait for an event. They hold only what Daymark or the Bureau already knows. They live in the game crate because no rule depends on them, and a test rejects the story's secrets. Clement asked for them on 2026-12-23.
- **Hired groups have pages that arrive.** The five [gangs and private forces](0053-armed-groups.md) and their lender are not public on day one. A group's page opens when a team first sees its people, and what the group has noticed is added when a captive talks. A page never names a client. Clement asked about them on 2026-12-25; when they arrive and what they say are Claude's picks.
- **Players know it as the Daybook.** Clement picked the name on 2026-12-23. It echoes Daymark and suits pages dated by the day they arrived. Code and design pages keep the word Catalogue.
- **The campaign adds pages.** Agreed by Clement, 2026-12-23. The first time a kind of event happens, it can add an article or a third quote that disagrees with the first two. The campaign derives those dates from replayed commands, like the sightings. Which pages the player has read is not a command, so the save keeps it beside the history.
- **People may be wrong on a page, the page may not.** Quotes carry a name and can contradict each other ([ADR 0051](0051-unexplained-horror.md)). Everything unsigned is true under the current rules.
- **Every page has its own picture,** cut from the picked concept art where there is any and from the game where there is none. Since 2026-12-25 every item of equipment has a page too, and it shows the item's equipment picture until the item has a painting of its own, as the carbine does.
- **The player sees only earned cards,** under the [rules for when a card appears](../design/interface/catalogue.md#when-a-card-appears).

## Consequences

- Each earned behaviour needs a signal for the moment the squad sees it, and the existing tactical hints have to check the card first.
- Changing a tunable number also means regenerating the reference.
- Design pages can link to the reference instead of repeating built values. Existing pages change only when someone edits them for another reason.
- Rules that are behaviour rather than numbers, such as live water killing Silt, become named facts. The compiler cannot prove those match the rules, so each needs an existing rule test behind it.
- Weapons get no compile-time check until they have an identity, which [loadouts](0024-equipment-and-loadouts.md) will need anyway.
