# 0022: Enemy gear and how the agency procures gear

- Status: faction issue accepted and built 2026-12-24, makers and buying agreed and built 2026-12-24, signature items agreed 2026-12-26 and not built, the rest proposed
- Date: 2026-12-13

## Context

ADR 0018 set the non-human roster: creatures escalate by kind, not stats. Clement pointed out (2026-12-13) that in X-COM enemy equipment changes too, and asked whether the agency can also procure gear legitimately. [Story](../design/narrative/story.md#research-and-technology) already says factions own human tech that the agency can license, trade for or steal, and that selling horror-derived tech spreads the horror.

## Decision (proposed)

Agreed in principle by Clement on 2026-12-13. The details are in `docs/design/enemies.md`, "Enemy gear".

- **People escalate by gear, creatures by kind.** Gear changes for human and half-human enemies only. One exception (ADR 0021, amended 2026-12-17): a turned Window keeps what the person was carrying and uses it badly. The horror never issues gear; Windows carry whatever the district's people carry.
- **Three sources of enemy gear:** faction issue (grows with that faction's power), the black market (what the agency sells comes back in enemy hands), and horror-derived kit in acts 2 and 3.
- **Every gear step adds a verb.** No damage-only tiers, in keeping with "Fun to the end".
- **The agency procures gear by license or purchase, by trade, or by theft or capture,** each with its own cost: funding and standing with supply that can be cut, findings that leak the truth, or no resupply and evidence against the agency.

## Options considered

- **X-COM-style damage tiers** (pistol, rifle, heavy) for enemies: familiar, but it is stat escalation, which "Fun to the end" rules out.
- **No enemy gear change:** simplest, but it loses the loot that feeds research and the link between the economy and the fight.

## Consequences

- Units need loadouts before any of this can be built; today every unit has the same melee attack. Each gear verb (smoke, breaching, electrifying, jamming) is a rule change with its own ADR when built.
- The city layer needs a record of what the agency has sold, so the black market can pass it on.

## Amendment (2026-12-24): faction issue, first version

Clement asked for "faction gear that improves over time" on 2026-12-24. The record above does not say who equips whom, or when, so Claude proposed the choices below and Clement agreed to them the same day. The numbers are placeholders.

- **The employer pays.** The faction on the worst terms with the raided place hired its patrol (never the Senate), the rule [ADR 0027](0027-unconscious-bleeding-out-and-captives.md) already uses for captives. The employer is fixed at launch, so a retry meets the same patrol.
- **The campaign day sets the grade.** Days 1 to 5 keep the one street pistol. From `HOUSE_DAY` (6) the gunman has the employer's kit. From `FULL_DAY` (14) the whole patrol wears the employer's protection. The city announces each change. The record above says gear grows with a faction's power, but the campaign has no such number, so the day stands in for it.
- **Four kits, one verb each.** Pax and Panorama drill their people: they keep the last shot for Guard and hold a lane when they only hear the squad. Skyward and the Reserve hand out marksman rifles. Wellspring, Watershed and Amarant hand out sealed suits, which ignore live water. Caisson hands out plate, which resists shoves and slows the wearer. Every item is one the agency already has ([ADR 0024](0024-equipment-and-loadouts.md)).
- **Still one gun on a patrol.** A second gunman from day 14 was built and measured. The scripted squad then lost 34% of its missions from day 14, against 6% with one street pistol and 20% as built, so it was taken out ([results](../design/playtests/campaign-results.md#better-equipped-patrols-on-2026-12-24)).
- **Scripted cases keep their own enemies:** the opening, the grafts, the Early Ward, the Third Shift, Two Taps and the standalone trials. So do dispatches saved by an earlier version.
- **Vests are a number without a verb.** They come with the last grade for the employers whose verb is a gun or a drill. This bends the rule above that better numbers never come alone.

Not built when this was written ([ledger](../design/implemented.md#squad-and-headquarters) for today): the black market, horror-derived kit, smoke, breaching charges and jammers, picking up or bringing home enemy gear, and gear that follows a faction's power.

## Amendment (2026-12-24): makers and buying

Clement asked on 2026-12-24 that weapons have a brand name: "who manufactured the weapon (and who you buy it from)". He was shown the makers and buying rules below, with a product name for each item, and answered "okay sounds good" the same day. He then asked whether the product names were too much, so this record uses the maker and the plain item name ("Greaves carbine"). The numbers are placeholders.

- **One make for each item, and the maker is the seller.** Greaves Ordnance makes the carbine, marksman rifle, pistol and vest. Pax Mutual makes the suppressed pistol and stun baton. Caisson makes the knife, plate and breaching charge. What research invents, and the steam canister, are the Bureau's own.
- **Ownership moved.** The design gave the suppressed pistol, knife and plate to Greaves. Spreading them means a loadout depends on three sellers, and Caisson patrols already wear plate.
- **Patrol sealed suits are the Conservancy's own make.** Patrols have them from day 6, before the Bureau can have invented its suit.
- **Only scarce items are sold:** the marksman rifle, suppressed pistol and plate, at `PRICE` (15) funds each, delivered at once between missions. The breaching charge keeps its price of 30 ([ADR 0024](0024-equipment-and-loadouts.md)) and now comes from Caisson, so Caisson can refuse it. Basic issue stays free, so the squad is never unarmed.
- **A maker refuses at hostile standing** (`HOSTILE`, −6), the level at which a host already treats the Bureau as uninvited. Greaves is a minor organization, so it follows the Founders' Reserve.
- **The matching pattern research ends the need to buy.**

Considered: product names such as "Greaves Watchman", which give the player a second name to learn for every item; makers alone without buying, which leaves the choice of maker without consequence, and rival makes of the same gun, which needs far more balancing and turns the choice into comparing numbers.

The equipment screen and enemy inspection name the maker, and the screen shows a refusal before the player tries to buy.

Clement chose on 2026-12-24 that a captured sealed suit is shown as the Conservancy's until the Bureau has researched its own, and as the Bureau's from then on. Considered: "Captured sealed suit", which hides the maker, and separate counts, which need provenance in the stores.

Not built when this was written ([ledger](../design/implemented.md#squad-and-headquarters) for today): licences, trading findings for gear, a price for using captured gear, and any reaction from a maker whose pattern the Bureau copies.

**House Amarant is a seller since 2026-12-24.** It sells the field stim, and Pax Mutual sells the cell carbine, at 30 funds each. Both refuse at the same standing as the other makers. Muscle grafts cost standing with Amarant ([ADR 0016](0016-research-structure.md#implementation-note-2026-12-24-stoker-and-vatborn-technology)), so a Bureau that uses them may lose its source of stims unless it can make its own.

## Amendment (2026-12-26): signature items

Clement asked for one signature item for each faction's patrols and agreed to [the draft](../design/patrol-gear.md) on 2026-12-26. Not built yet. The numbers are placeholders.

- **From `FULL_DAY` (14) a patrol brings one item from its employer,** on top of the kit above. The page lists the nine items.
- **Still one gun on a patrol.** The cell carbine and shotgun replace the gunman's gun. Anything else goes to somebody without a gun, after the gang's own errand.
- **One patrol in four carries another employer's item,** so gear stays a clue to the client and never proof. An owner's own guards always carry their own.
- **Each step is measured in the scripted campaigns.** An item that raises late defeats by more than 3 points is weakened or dropped.
