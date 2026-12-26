# The Catalogue

**On screen it is called the Daybook** (Clement, 2026-12-23). The code, the asset folder and these pages still say Catalogue.

[Design guide](../README.md) · [ADR 0050](../../decisions/0050-catalogue.md) · [Tactical UX](tactical-ux.md) · [Research](../research.md)

An in-game encyclopedia, in the spirit of X-COM's UFOpaedia. The same data generates the [rules reference](../reference.md) for development. Both have a **built** first version. Learning a line by watching it happen, hints that follow the card, and **Look up** in a mission are still **proposed**.

At headquarters it is the founding office's card catalogue, a cabinet of typed cards the Bureau adds to as it learns. It is separate from the [sealed archive](../research.md#the-archive-4), which stays locked behind its cipher stages, and from [evidence files](../evidence.md), which follow one case.

## One set of cards, two views

| | Catalogue (in the game) | Rules reference (for development) |
| --- | --- | --- |
| Shows | Cards the Bureau has earned | Every card, including spoilers |
| Numbers | Read from the simulation | Read from the simulation |
| Words | A short description in the Bureau's voice | A link to the decision record |
| Lives | Headquarters, and **Look up** in a mission | [`reference.md`](../reference.md), generated and committed |

Open the Catalogue from **B** (headquarters) with the **Catalogue** button. It has nine drawers: creatures, the field manual, weapons, armour and packs, the belt, the Bureau, factions, hired hands and the city. The creature and hired hands drawers stay out of sight until there is a page in them. **Left** and **Right** page through everything the player can read and **Esc** returns to the ledger.

The reference says what a rule's numbers are now. The [decision records](../../decisions/README.md) keep the reasons, and the [rules ledger](../implemented.md) keeps what is built and tested.

A card in the game might read:

> **SILT** · First seen day 6 · 2 defeated
>
> It came at us through the flood water. On the dry steps it slowed to a crawl and kept turning back.
>
> 4 HP · Double AP on dry ground
>
> _Seen in the field:_ dies in live water

## Articles

Clement, 2026-12-23: there should be articles for the factions, the city and everything else as well. **Built**, 28 of them.

| Drawer | Articles | Live line |
| --- | --- | --- |
| Field manual | Action points · Shooting and cover · Bystanders (beside the hazard cards) | None |
| The Bureau | Assurance · Agents and wounds · Contracts · Filing a report · Standing · Heat, secrecy and spread | Funds and secrecy today |
| Factions | All nine, each with its crest | Standing with the Bureau, and whether they ask it in |
| The city | Daymark · The Canopy · The founding · Founding Day · the four wards · The undercity · The enclaves | District heat in each ward |

- **Hired hands (built).** Clement asked on 2026-12-25 whether the [gangs and private forces](../armed-groups.md) would be here. Each of the five has a page from the first time a team sees them, with their patch and how to deal with them. The Ferrymen's also arrives with the first purchase from them. A page never says who hired them or who usually does, because [only a captive can](../armed-groups.md#who-sent-them).
- **Evenhand sits with the city,** not with the gangs, and says nothing about the Tallymen. Its page arrives when it first offers a loan. A quote about the coats on its hooks waits until the Bureau has proof.
- **Every other article is there from day one,** so it may only say what Daymark already knows or tells itself. The [founding secret](../narrative/story.md#the-founding-secret) and what the faction heads are hiding stay out. A test rejects the words that would give them away. Articles that open during the campaign are [proposed](#when-new-pages-arrive).
- **Prose has no digits,** like the cards. Numbers sit in the lines below it, built from the constants the rules use.
- **Accounts disagree.** Many pages end with two short quotes from named people who do not agree, following [Accounts that disagree](../narrative/story.md#accounts-that-disagree). The page never says which to believe. They are only about people, places and what a creature is. None is about a rule, a number or how to fight something. The quotes are drafts for Clement to review.

## Equipment

**Built 2026-12-25.** Every item has a page, 41 in all, in three drawers: 13 weapons, 15 pieces of armour, helmets and packs, and 13 things for the belt.

- **The picture is the item's own,** the same one as on the [equipment screen](../equipment.md#the-equipment-screen), the research page and the floor of a battle. The carbine is the exception: it has its own painting. Squares for nine more items [are painted](../../../art/equipment/README.md#daybook-pages) but not used, because the rest have none.
- **The page says what the equipment screen says:** the same numbers, less the lines where it is no different from ordinary issue, the maker with its crest, and how many are in stores today. Only the sentence at the top is written for the page. The sentences are drafts for Clement to review.
- **An item that waits for research has no page** and is not hinted at. When it arrives it is marked as new, here and on its equipment card, and looking at either one clears both marks. If the Bureau loses its only captured suit before it can make one, the page goes with the card.
- **Items sold only to friends have a page from day one,** as they do a card, and it says so.
- **Empty slots have no page.**

## Pictures

Clement, 2026-12-23: the cards should be paired with art. **Built.** Each page has its own square picture, except that [items](#equipment) without a painting use their equipment picture. Thirteen items have a painting. A test fails if one is missing, shared or unused.

- Creatures, factions, places and people are cut from the [picked concept paintings](../../../art/concepts/README.md) by `scripts/crop_catalogue.py`. The Stoker uses the state before its heat organ is exposed.
- The five hired groups are cut from their [painted line-up](../../../art/concepts/armed-groups/README.md). Evenhand shows its [painted branch](../../../art/concepts/armed-groups/README.md#evenhand-branch-v1). The coats on the hooks are there from the start for anyone who looks.
- [Daybook paintings](../../../art/catalogue/README.md#picked-paintings) cover the seven hazards, the carbine, the Borer, the Husk and seven civic and field subjects. Twelve more items use the [equipment paintings](../../../art/equipment/README.md#daybook-pages). A test tracks any future screenshot stand-ins.
- The Bureau's page has the VIGIL mark, since this is an internal file.

## When a card appears

| Subject | Appears | Reason |
| --- | --- | --- |
| Issued weapons | Day one | The Bureau bought them |
| Water, live water, fire, steam | Day one | Everyone in Daymark knows what they do |
| A creature | When an agent first sees it | The team reports it, even if the mission fails |
| The rest of a creature's card | Line by line, as below | The Bureau learns by watching, by experience and in the laboratory |

### How a creature's card fills in

Clement, 2026-12-22: parts of a card should appear only after certain research, or after a number have been eliminated.

The Sighted, Experienced and Studied stages are built. The Observed stage is proposed, so for now field behaviour comes only from defeats. The [reference](../reference.md) lists what adds each line.

| Stage | Earned by | Adds | Silt | Stoker |
| --- | --- | --- | --- | --- |
| Sighted | An agent sees one | Name, picture, HP, how it was moving | Slow on dry ground | Large body, breaks walls |
| Observed | An agent sees the behaviour happen | That one behaviour or weakness | Dies in live water | Heals on dry ground, vents steam |
| Experienced | 3 defeated across the campaign, or 1 for the Vatborn and Bulwark (placeholders) | Any behaviour or weakness not yet observed | Dies after 2 turns out of water | Flooding cools it |
| Studied | Its [research project](../research.md) completes | The finding, which nothing else reveals | The Silt sample finding | Where the heat organ is |

- **A finished card says how to fight it, never what it is.** Clement, 2026-12-23: by the end, the enemies should still not be fully comprehensible, and something supernatural should stay unresolved. A full card can list every weakness. It does not explain where the creature comes from, what it wants or why the weakness works.
- **Watching is the main route, and the count is the safety net** (proposed)**.** A player who electrifies the water on day one learns the weakness on day one. A player who only shoots still gets there. A capture counts as a defeat, so taking creatures alive never slows the card.
- **The count never unlocks research findings.** Otherwise killing enough would replace the laboratory. The heat organ keeps its field route too: two agents seeing a Stoker still expose it for that mission, and the study makes the knowledge permanent.
- **Hints follow the card, forecasts stay honest** (proposed)**.** Advice such as "break the blue tank, then the orange conduit" waits until the line is earned. The result of the action being aimed, such as 0 damage against a Bulwark's plates, and warnings such as the Haymaker tile always show. Standalone studies keep all their hints.
- **The team can only report what it saw.** A creature that dies without any agent having seen its kind on that mission is not counted. Once the team has seen one, every one that dies on the mission counts, whoever or whatever killed it.
- **An unknown line is not listed.** The card shows the number defeated, but not what the next one brings.
- **No empty slots.** Missing cards are not shown or counted. "5 of 12" would tell the player what is coming.
- **Windows need care.** Their card appears once an agent sees one turn. It says that anyone could be a Window and never marks, counts or hints at an unturned one. Only turned Windows count as defeated. The Veil and the sleeper have no card until the story reveals them.
- **Restarting an attempt** discards its sightings, observations and defeats, like its other events. Standalone studies add nothing to a campaign.

## When new pages arrive

The day-one articles stay short and the campaign adds to them. New entries come from four places.

| Source | What arrives | State |
| --- | --- | --- |
| Something new in the field | A creature card at its first sighting, five so far. Weapon and fixture cards wait for those things to be built | Built for creatures |
| A campaign event | Four articles: exposés, inquiries, the laboratory and the returned | Built |
| A hired group | A page when a team first sees them, and what they have noticed themselves once one of their captives talks | Built |
| A page the campaign already has | One more signed quote after an event, which sits badly with the first two. Thirteen pages have one | Built |
| The story | Articles at the calendar anchors and the three act revelations | Waits for the [acts](../narrative/campaign-structure.md) |

| First time this happens | New article | Page that gains a quote |
| --- | --- | --- |
| A case goes unanswered | | Assurance |
| The Bureau publishes a report | | Daymark, Silt |
| A witness statement goes to a faction | | Window |
| Panorama runs an exposé | Exposés | Panorama |
| Pax opens an inquiry | Inquiries | Pax Mutual |
| Any office room is restored | | The undercity |
| The laboratory opens | The laboratory | |
| The returnees' report arrives | The returned | Skyward |
| The exposure baseline is filed | | The returned |
| The heat organ is studied | | Stoker |
| Someone claims the Vatborn's body | | Vatborn |
| The Vatborn tissue is studied | | House Amarant |
| Secrecy falls to 40 | | The Senate |
| A team sees a hired group, or the Bureau buys from the Ferrymen | That group's page | |
| A captive from a hired group talks | | That group's page |
| Evenhand first offers a loan | Evenhand | |
| Two leads tie Evenhand to the Tallymen | | Evenhand |

- **A quote never announces itself early.** It waits for both its event and its page.
- **A changed page counts as news.** New and changed pages carry a dot until they are opened. The headquarters button counts them and the mail names up to three. What the player has read is kept in the save. A campaign from before this change shows its earned pages as new once.
- **Aim for something new or changed about every second mission** (a placeholder). In 32 scripted campaigns of 25 days, 2026-12-23, something arrived on about 7 days: 4 or 5 of them in the first 8 days and fewer than 1 in the last 9. The scripts never order a study and skip the opening, so a player sees a little more. The later weeks are thin until the story acts and more creatures exist.
- **For development, a page ships with its feature.** A new creature, surface or cloud already fails to compile without a card or a stated exemption, and any page fails its test without a picture. Weapons join when loadouts give them an identity.

## First version

Ten cards: the carbine, five creatures (Silt, Window, Stoker, Bulwark, Vatborn) and four surfaces (water, live water, fire, steam). The Vatborn escape and Bulwark breach give the campaign its encounters with the two Amarant creatures.

1. **Reference first (built).** The [ten cards](../reference.md) come from `catalogue.rs` in the simulation. A test fails when the page is out of date.
2. **Cards at headquarters (built).** Sightings, defeats and finished studies fill in the cards. Restoring a save replays its missions, so earlier campaigns get their cards too.
3. **Pictures and articles (built).** Every page has a picture, and the factions, the city and the Bureau have their own drawers.
4. **Pages that arrive (built).** Campaign events add articles and quotes, and new pages are marked.
5. **Learning by watching (next).** Record observed behaviours, make hints follow the card, and add **Look up** to the tile menu.

Knacks, city systems and fixtures are the next candidates. [When new pages arrive](#when-new-pages-arrive) covers the rest of the campaign.

## What the code has today

Checked on `main` at `dbc490e`, 2026-12-22, before either part was built.

| Data | State | Work needed |
| --- | --- | --- |
| Surfaces | Durations are named constants in `grid/surfaces.rs`. Effects on units are constants in `battle.rs`. | Little |
| Weapons | One `Weapon` record, the carbine, with no name of its own. The other weapons exist only in the [equipment design](../equipment.md). | Little now. Give weapons an identity when loadouts arrive. |
| Creatures | One `UnitKind` list, but HP sits in five files, movement and weaknesses are in the rules code, and names are typed out in several interface files. | Most of the first step |
| Player text | Written into the interface code. Three knack descriptions repeat numbers by hand. | Replaced card by card |
| Discovery | The campaign remembers the Vatborn tissue and heat organ studies, but no sightings, observations or defeats by kind. | New (sightings and defeats since built) |

## Open questions

- Is 3 the right number to defeat? The Stoker appears once per mission, so it may need fewer than Silt. The campaign fields one Vatborn and one Bulwark, so those cards need only 1.
- The district dossier says "Window risk" at spread 10 and "Flooding · Silt" at 20, possibly before the player has met either. Should it use a vaguer phrase until the card exists?
