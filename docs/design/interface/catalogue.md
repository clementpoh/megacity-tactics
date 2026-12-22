# The Catalogue

[Design guide](../README.md) · [ADR 0050](../../decisions/0050-catalogue.md) · [Tactical UX](tactical-ux.md) · [Research](../research.md)

**Proposal, not built.** An in-game encyclopedia, in the spirit of X-COM's UFOpaedia. The same data generates a rules reference for development.

At headquarters it is the founding office's card catalogue, a cabinet of typed cards the Bureau adds to as it learns. It is separate from the [sealed archive](../research.md#the-archive-4), which stays locked behind its cipher stages, and from [evidence files](../evidence.md), which follow one case.

## One set of cards, two views

| | Catalogue (in the game) | Rules reference (for development) |
| --- | --- | --- |
| Shows | Cards the Bureau has earned | Every card, including spoilers |
| Numbers | Read from the simulation | Read from the simulation |
| Words | A short description in the Bureau's voice | A link to the decision record |
| Lives | Headquarters, and **Look up** in a mission | `docs/design/reference.md`, generated and committed |

The reference says what a rule's numbers are now. The [decision records](../../decisions/README.md) keep the reasons, and the [rules ledger](../implemented.md) keeps what is built and tested.

A card in the game might read:

> **SILT** · Sighted, day 6
>
> It came at us through the flood water. On the dry steps it slowed to a crawl and kept turning back.
>
> 4 HP · Double AP on dry ground · Dies after 2 turns out of water · Dies in live water

## When a card appears

| Subject | Appears | Reason |
| --- | --- | --- |
| Issued weapons | Day one | The Bureau bought them |
| Water, live water, fire, steam | Day one | Everyone in Daymark knows what they do |
| A creature | When an agent first sees it | The team reports it, even if the mission fails |
| A laboratory finding | When its study completes | It adds a line to that creature's card, as the heat organ would for the Stoker. Any later finding adds another. |

- **The Catalogue agrees with the battle screen.** It never hides something a tactical panel already shows. A creature's card therefore includes its weakness from the first sighting, unless a study exists to reveal it.
- **No empty slots.** Missing cards are not shown or counted. "5 of 12" would tell the player what is coming.
- **Windows need care.** Their card appears once an agent sees one turn. It says that anyone could be a Window and never marks, counts or hints at an unturned one. The Veil and the sleeper have no card until the story reveals them.
- **Restarting an attempt** discards its sightings, like its other events. Standalone studies add nothing to a campaign.

## First version

Ten cards: the carbine, five creatures (Silt, Window, Stoker, Bulwark, Vatborn) and four surfaces (water, live water, fire, steam). Bulwark and Vatborn only appear in standalone studies today, so for now they show in the reference and not in a campaign.

1. **Reference first.** Gather the facts in the simulation and generate the development page. This is useful without any interface.
2. **Catalogue second.** Record sightings, then add the headquarters page and **Look up** in the tile menu.

Knacks, city systems and fixtures are the next candidates. Faction and history cards can wait until the story text settles.

## What the code has today

Checked on `main` at `dbc490e`, 2026-12-22.

| Data | State | Work needed |
| --- | --- | --- |
| Surfaces | Durations are named constants in `grid/surfaces.rs`. Effects on units are constants in `battle.rs`. | Little |
| Weapons | One `Weapon` record, the carbine, with no name of its own. The other weapons exist only in the [equipment design](../equipment.md). | Little now. Give weapons an identity when loadouts arrive. |
| Creatures | One `UnitKind` list, but HP sits in five files, movement and weaknesses are in the rules code, and names are typed out in several interface files. | Most of the first step |
| Player text | Written into the interface code. Three knack descriptions repeat numbers by hand. | Replaced card by card |
| Discovery | The campaign remembers the heat organ study and no sightings. | New, small |

## Open questions

- Should a weakness be earned instead, by seeing it work or studying the creature? That gives the lab more to reveal, but the tactical panels would have to hide it too. The [planned studies](../research.md) mostly teach something new instead, so this proposal shows the weakness on sight.
- The district dossier says "Window risk" at spread 10 and "Flooding · Silt" at 20, possibly before the player has met either. Should it use a vaguer phrase until the card exists?
