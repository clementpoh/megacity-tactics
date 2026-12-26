# Enemies

**[Continuity Charter · Trace an anomaly](continuity-charter.md#trace-an-anomaly)** — The charter adds six trace effects and new evidence. The proposed creature bodies and full behaviours below are separate design targets.

[Design guide](README.md) · [Playable encounters](#playable-encounters) · [Roster](#shape-of-the-roster) · [First appearances](#first-appearances) · [Field studies](#stoker-field-study)

Provisional, agreed in principle 2026-12-12 (ADR 0018, proposed). Names and numbers are placeholders. The human enemies are in [Gangs and private forces](armed-groups.md) and [factions.md](factions.md) (faction security, Skyward's Lidless); this file covers what the agency fights that is not a human faction.

## Playable encounters

| Where | What to expect |
| --- | --- |
| Campaign sections | [Silt](../decisions/0020-silt-water-only-movement.md) dart through water and crawl briefly on land. [Windows](../decisions/0021-windows-turning-and-shared-sight.md) can turn and share sight. [Spread](campaign.md#what-carries-forward) can change the encounter. |
| Campaign Combat and Investigation | Eligible cases include a [2×2 Stoker](#stoker-field-study). A win can supply tissue for [research](research.md#heat-organ-study). |
| Campaign Combat at House Amarant | The [Isolation Wing escape](../decisions/0047-vatborn.md#isolation-wing-escape) offers one Vatborn body on victory. The [Bulwark breach](../decisions/0046-bulwark.md#packing-bay-breach) follows in the Glasshouse from day 10. |
| Campaign cases from day 5 | One ordinary case in four, never one with a Borer or a Husk, has a [Murmuration](#within) on the patrol. Walls do not keep it out. |
| Campaign cases from day 8 | One ordinary case in four has a [Borer](#below) on the patrol. Listen for the digging. |
| Campaign cases from day 12 | One ordinary case in four, never one with a Borer, has a [Husk](#outside) on the patrol. Killing it is only half the job. |
| Standalone field studies | Compare [one-cell and large Stokers](#stoker-field-study) or try the [Bulwark](../decisions/0046-bulwark.md), the [Vatborn](../decisions/0047-vatborn.md), the [Borer](../decisions/0059-borer.md), the [Husk](../decisions/0060-husk.md) and the [Murmuration](../decisions/0061-murmuration.md). |

## Shape of the roster

The families below describe the intended roster. Story placement, evidence drops, spawning and equipment can extend beyond the [implemented rules](implemented.md#creatures).

There is no alien army and no invasion plan. The Bureau's working account is that every non-human enemy is a side effect of the tap, though Husks and the Shepherd come from wastes with no tap (see [What nobody can explain](#what-nobody-can-explain)). There are three families, one for each face of the horror (see [The threat](narrative/story.md#the-threat)):

| Family | What it is | Strange ones | Creatures | Large |
| --- | --- | --- | --- | --- |
| Within | People it looks through, and the city's own animals | Windows, Afterimages | Murmurations, Vatborn | Bulwark |
| Below | Things grown along the tap | Seep | Silt, Borers | Stoker; Keelworm (set piece) |
| Outside | Its attention, and what lives in the hollowed wastes | Folds, the Regard | Husks | Shepherd (set piece) |

### First appearances

**A family says where a creature comes from, not when the squad meets it** (Clement, 2026-12-23). Each act still turns the story toward one face, but a creature from any family can appear before the story explains it.

| Creature | First appears | Status |
| --- | --- | --- |
| Silt | The first mission, in the flooded gallery of [The Morning Shift](opening-chapter.md) | Built |
| Window | Hidden in some sections from day one, elsewhere from 10 [spread](campaign.md#what-carries-forward). Already turned on a patrol from day 6 at 10 spread | Built |
| Vatborn | From day 4, at House Amarant | Built |
| Bulwark | From day 10, after the Vatborn case | Built |
| Stoker | From 10 spread in a district, in Combat and Investigation | Built |
| Borer | From day 8, in one ordinary case out of four | Built |
| Husk | From day 12, in one ordinary case out of four | Built |
| Murmuration | From day 5, in one ordinary case out of four | Built |
| Afterimages | Act 1 | Draft |
| Seep | Act 2 | Draft |
| Keelworm | Act 2 set piece | Draft |
| Folds, the Regard | Act 3 | Draft |
| Shepherd | Act 3 set piece | Draft |

The draft rows keep the earlier act order until each creature gets its own answer.

### Shared rules

- **Creatures are the bulk of most fights.** The strange ones are mixed in and carry the rule-breaking (see [Tactical layer](tactical.md#tactical-layer)).
- **Escalate by kind, not stats** ([Fun to the end](narrative/campaign-structure.md#fun-to-the-end)). Creatures met early stay beatable in later acts. Enemies do not adapt to the player's tactics.
- **Every kind has a weakness that is a verb**, mostly from the surface system: fire, flood, electrify, steam, evacuate, flank.
- **Hordes die fast.** Swarming kinds (Murmurations, Silt) have low HP and resolve their turns as a group, so enemy turns stay short.
- **The sleeper is never fought.** Showing it fully would shrink it.
- **Every kind drops evidence** that feeds research (see [How research tells the story](narrative/story.md#how-research-tells-the-story)). Proposed: every kind also leads to its own [technology](research.md#technology-by-creature).
- **Every kind can be captured alive,** using the same [unconscious rules](research.md#live-specimens) as people (Clement, 2026-12-22). Seep, Folds and the Regard have no body to knock out.

## What nobody can explain

Clement, 2026-12-23: by the end the enemies should still not be fully comprehensible. How to fight a creature is always learnable. What it is never is (proposed, [ADR 0051](../decisions/0051-unexplained-horror.md)).

Each study ends with one observation that the Bureau's account cannot hold. It is never a tactical hint, never followed up by another project, and stays on file unanswered. Drafts for the creatures already playable:

| Creature | The line at the end of its file |
| --- | --- |
| Window | The eye has no nerve. Nothing connects it to the brain. |
| Silt | Every specimen weighs the same, to the gram, whatever its size. |
| Stoker | Two Stokers from opposite sides of the city carry the same scar. |
| Vatborn | It answers to a name. Nobody at Amarant gave it one. |
| Bulwark | The plates have growth rings. There are more rings than the Glasshouse has years. |
| Borer | Every tunnel we followed back begins at a wall, with solid ground behind it. |
| Husk | The stomach is packed with grass. Nothing has grown out there since before the city. |
| Murmuration | The birds are ringed. The rings are numbered in the order they will die. |

## Within

**Windows.** People the sleeper sees through. They look like civilians until they turn.

All three [single-eye forms](../../art/concepts/window-single-eye-lineup-v1-local.png) share one set of rules. The Witness scans with an eye that fills the entire head. The Aperture retains a human jaw and hair, opens diagonally in two beats and occasionally twitches. The Hollow holds still while a small eye moves inside a deep cavity. The earlier many-eyed form is reserved for a possible later mutation.

- While a Window has line of sight to a squad unit, every enemy knows where that unit is: the sleeper's eyes, made literal. Steam or a closed door blinds the whole group.
- Shooting one before it turns looks, to onlookers, like the agency killing a civilian (deliberate harm).
- Witnesses: only after it turns. Evidence: the body, for an autopsy.
- It keeps what it carried. A guard who turns still has the pistol and the vest, and uses them badly: poor aim, no cover, no watch. It never picks anything up. The squad can see who is armed, never who is a Window, so armed people near a horror are a risk to manage (ADR 0021, amended 2026-12-17).
- Some have already turned before the squad deploys. These are the enemy's foot soldiers: openly hostile from round 1. For now they are members of the patrol and keep its [kit](#what-you-meet-now). They get more dangerous as the city arms itself, never tougher, so they stay easy to kill. None in the first missions, more as the sleeper wakes.

**Afterimages.** Figures that form where witnesses saw a horror event.
- Only soldiers with some mental exposure can see or target them (the "enemies only some soldiers can see" rule).
- Fragile, but they return while the witness who sustains them is on the map. Evacuating that witness ends them for good, so a failing cover-up becomes pressure in the fight.
- Evidence: corrupted Panorama footage.

**Murmurations.** Flocks of the garden city's ornamental birds, turned.
The [rules](../decisions/0061-murmuration.md) are built and await review.

- A flock is five birds on one tile. They fly over walls and closed doors, and up or down to other floors.
- Every hit takes one bird, however hard it lands. Several light shots are better than one heavy one, and a shotgun or a blast takes more than one.
- Fewer birds do less damage, from 3 with a full flock down to 1.
- They never land near a fire. Set their tile alight and the whole flock scatters at once.
- Try it with `cargo run -- --section murmuration`.
- Its body opens the [Flock dissection study](research.md#what-you-can-research). After it, an Aimed shot that hits scatters the whole flock. It leads to the [Flight harness](research.md#flight-harness).
- Not built: the cover story of an animal attack.

**Vatborn.** Mid-sized brutes House Amarant grows from harvested horror tissue, escaped or released.
- The [standalone study](../decisions/0047-vatborn.md) uses Vatborn C, a one-cell brute with 8 HP. Its heavy forearm drags on the ground. Destroying it costs House Amarant 25 collateral. The campaign uses the same creature in the Isolation Wing.
- Heavy Punch throws one tile. If the Vatborn ends its turn beside an opponent it can see, it raises its fist and marks a tile for a two-tile Haymaker next turn. Vacate that tile to dodge. The Vatborn itself resists one tile of displacement. Open ground leaves them prone. A wall can cost them a turn, and a second person can be knocked prone too. A fall uses the [landing rules](tactical.md#interactive-terrain-pushing-and-falling).
- From day 4, watch Terrace ward for **Vatborn escape**. Clear the wing and finish the operation. Return the body for 15 funds and +3 Amarant standing, or retain it for [Vatborn tissue](research.md#vatborn-tissue) at −13 standing. These adjustments stack with ordinary mission results.
- Amarant lab records are a proposed alternative source of evidence.

**Bulwark (large).** An Amarant war-graft, 2×2, with a fan of gold plates. The plates stop frontal hits in melee and at range, including Guard and strays. Get behind the fan to bypass it. Shots use the usual accuracy and cover rules. Electrified water touching any one cell kills it, and its destruction costs House Amarant 50 in property. The breach uses ordinary filing. House Amarant claims the body, but the plate fragments left behind open the [Plate graft study](research.md#what-you-can-research) (U12). Amarant's lab records are a proposed second source. Try the [standalone field study](../decisions/0046-bulwark.md) with `cargo run -- --section bulwark`.

The breach follows the Vatborn case regardless of how it ended. Clear the packing bay. A completed [U3 study](research.md#vatborn-tissue) reveals the vulnerabilities before deployment. Otherwise the squad learns them on sight. The Bulwark is the only large creature in the encounter.

## Below

**Silt.** Small amphibious swarmers, and the first creature the squad meets: one waits in the flooded gallery of [The Morning Shift](opening-chapter.md). They come up through the city's water, so a flooded room can hold one from the start. To the Bureau they are something in the flood water until the story goes below. They move at normal cost in water and pay double to crawl onto dry cells. On land they arch twice per step and lose their shine. The first turn they end on land leaves them drying. They seek water on their next turn. A second consecutive dry turn kills them. Reaching water immediately resets the count. A single ordinary hit or contact with live water kills them. They start on the map in the prototype. Rising from newly flooded cells remains a proposal.

**Seep.** A growth inside walls, a map part rather than a unit.
- Each environment phase it spreads one tile along connected water mains and conduits.
- Fire kills it; flooding spreads it; breaking a seeped system releases something worse.
- Hidden until a wall is opened, so it can only be witnessed once exposed. Evidence: a contained sample.

**Borers.** Heavy tunnellers that come through walls and floors. The [rules](../decisions/0059-borer.md) are built and await review.

- A Borer walks round or digs through, whichever is quicker. Concrete takes it a full turn, and everyone hears each bite, so the squad knows where it is coming.
- Its hide takes 2 off every hit while it stands. Live water or a fall puts it down, and then every hit lands in full. Fire does nothing to it.
- It cannot tell what is inside a wall. Let it bite through a conduit beside a puddle.
- It drops through a raised floor to reach someone below, and spends its next moments on its back.
- Try it with `cargo run -- --section borer`. It has no eyes and no face, only a ring of grinding plates between two shovels.
- Its body opens the [Gut stone study](research.md#what-you-can-research), a clue toward the Veil facility. After it, a Borer is marked through walls. It leads to the [Cutting rig](research.md#cutting-rig).

**Stoker (large, longer-term design).** The [playable version](#stoker-field-study) regenerates on dry ground. In the wider design fire would heal it. Steam would hide it from the squad and witnesses alike. Flooding the fire takes its healing away. Evidence: a heat organ, a lead toward the agency's own power.

**Keelworm (act 2 set piece).** One tile wide, three levels tall, living in undercity shafts and moving through floors. Each segment is a target; cutting the middle segment splits it. Evidence: a severed segment.

### Wet-trail variant (proposal)

A later Silt variant could leave temporary wet tiles behind it as it crawls. Other Silt could follow at water speed and recover moisture, carrying a swarm across a gap that would strand a lone crawler. Give the trail a visible fading edge so a player can tell when the route will close. Ordinary Silt leave no trail.

Before prototyping, decide how long the trail lasts, whether it conducts electricity, and how it interacts with drains and permanent pools. Test whether cutting off the leader gives the squad time to escape. Keep this separate from the proposed spawning rule.

## Outside

**Folds.** Zones where rooms do not stay mapped: doorways lead elsewhere and remembered cells are wrong. Destroying the anchor ends the Fold. Evidence: survey data that does not match the map.

**The Regard.** A moving cone of the sleeper's attention. It cannot be killed, only blocked by walls, steam and, later, darkness. Anything in the cone takes exposure and becomes a witness. A positional puzzle for the Station Zero set pieces. Evidence: the squad's own soldiers, debriefed at a cost to their sanity.

**Husks.** Animals from the hollowed wastes that come through the ship gates and the mine. The [rules](../decisions/0060-husk.md) are built and await review.

- At 0 HP a Husk becomes a shell that keeps walking. Bullets, blades and blasts do nothing to a shell. Fire or live water breaks it at once.
- A shell pays double for each step and still hits as hard. It takes the shortest way to someone and never steers round fire or live water, so it can be led.
- The mission does not wait for a shell. Walking away from one is a fair answer.
- One that burns to death leaves no shell, and one that is knocked out can be taken alive.
- Try it with `cargo run -- --section husk`.
- Its body opens the [Husk tissue study](research.md#what-you-can-research). After it, a shell's next steps are marked. It leads to [Last stand](research.md#last-stand).
- Not built: the Replacement Veil source, its other technology.

The evidence is tissue that matches what the founders saw outside, a clue for the "what happened outside" revelation. It shows that the founders told the truth about what they saw, not what caused it.

**Shepherd (act 3 set piece).** A 3x3 thing from the wastes that carries a Fold. It cannot be harmed while the Fold is up; the squad first breaks the anchors growing on its body. Fits the mine or the [Station Zero](narrative/story.md#station-zero) defence. Evidence: its body, or a broken anchor.

## Stoker field study

Run `cargo run -- --section stoker`. The standalone prototype uses a **single cell** to test anatomy with two agents. A second agent seeing the creature at the same time reveals its heat organ for the rest of that attempt. A direct Aimed hit after discovery disables it. The glow changes from orange to gold on discovery, then fades to blue on shutdown.

The study Stoker starts with 20 HP. A working organ restores 4 HP at the end of each dry round, up to 20. On odd rounds it also vents one round of steam into neighbouring floor cells. Flooding the creature's tile suppresses both effects while it stands in water. Victory still requires defeating the creature. [ADR 0040](../decisions/0040-tactical-targeting.md) describes the limits of this experiment. Run `cargo run -- --section stoker-large` to compare the [2×2 Stoker](../decisions/0041-multi-tile-creatures.md). The narrow opening lets the agents see the creature. It has to widen the gap to reach them.

Except during the Vatborn escape and Bulwark breach, campaign Combat and Investigation cases at spread 10 or higher replace one patrol member with a 2×2 Stoker on the same deck. Earlier deployments keep the smaller body. A win recovers evidence for the [heat organ study](research.md#heat-organ-study). The mission objective stays the same. A campaign agent with [Anatomist](knacks.md) can also disable an exposed organ with a direct Standard hit. The standalone study remains independent of the campaign.

## Large enemies

- **Tough by mechanic, not HP:** multi-tile bodies that cannot pass one-wide doors and break walls instead, separate weak points, and at most one per ordinary mission.
- **2x2 at most for regular enemies;** larger bodies only for the unique set pieces.
- One Stoker has one turn and 20 HP across all four cells. It moves one cardinal step at a time and cannot be shoved. Any visible cell reveals the body. Water under one corner cools the organ. Steam vents around the perimeter. See [ADR 0041](../decisions/0041-multi-tile-creatures.md).

## Enemy gear

Agreed in principle 2026-12-13 ([ADR 0022](../decisions/0022-enemy-gear-and-procurement.md)). Creatures escalate by kind; people escalate by gear. Human and half-human enemies (faction security, gangs, Skyward, Vatborn grafts) carry gear that changes over the campaign, as in X-COM, but tied to the city's politics.

### What you meet now

Patrols get better equipped as the campaign goes on. The field intelligence letter says so on the day it happens.

| Days | The patrol | The district |
| --- | --- | --- |
| 1 to 5 | One person has a street pistol | Nobody else is armed |
| 6 to 13 | That person has their employer's kit | One resident carries a pistol. At 10 [spread](campaign.md#what-carries-forward) one of the patrol has already turned |
| From 14 | Everyone also wears the employer's protection | Two residents carry pistols. At 20 spread two of the patrol have already turned |

The employer is the faction on the worst terms with the place you are called to, the same one that pays for a [captive](campaign.md). Hover an enemy to see [which gang or private force](armed-groups.md) they belong to and what they carry. Their gear is a clue to who hired them, and only a captive can prove it.

| Employer | Kit | What it changes | What to do about it |
| --- | --- | --- | --- |
| Pax, Panorama | Pistol, then vests | **Drilled.** Keeps its last shot for Guard. When it only hears you, it holds its lane instead of coming to look | Its Guard field is drawn in red when you can see the gunman. Go round it, or draw the shot with someone behind cover |
| Skyward, the Reserve | Marksman rifle, then vests | **Reach.** Aims as well at 8 cells as up close | Break the line of sight and close in. The rifle fires once a turn |
| Wellspring, Watershed, Amarant | Pistol and sealed suit | **Live water does nothing to it,** and it walks straight through | Don't count on an electrified puddle to hold it back |
| Caisson | Pistol and plate | **Hard to shove and hard to wear down,** but slow | Keep your distance and keep moving |

The utility and Amarant patrols wear the Watershed Conservancy's own sealed suit, not the one the Bureau invents. See [Makers and sellers](equipment.md#makers-and-sellers).

The scripted cases, the opening and the standalone studies keep their own enemies. Nobody on a patrol kneels.

An employer that got [research from the Bureau](research.md#sharing-a-finding) also puts it on the gunman: a marksman rifle, a stronger suit or the habit of holding a lane, from the first day.

Play one late patrol on its own with `cargo run -- --section patrol`.

**From day 14 a patrol can also bring one item from its employer.** One patrol in four carries somebody else's, so it is a clue too. The patrol comes without a hammer or tonic if nobody is free to carry it.

| Employer | Item | What to do about it |
| --- | --- | --- |
| The Reserve | A shotgun in place of the rifle. Within 2 tiles it does 6 damage and pushes you back | Keep your distance and stay away from ledges |
| Caisson | A breaching hammer. Goes through walls and cover when that is shorter | Listen for the blows and guard the wall |
| Amarant | A tonic. 2 more AP, once, to reach you this turn, for 2 HP | Expect them from 2 tiles further away |

Items for the other employers are [agreed and not built](patrol-gear.md).

### Where enemy gear comes from

The first of these is built.

- **Faction issue.** Pax security, Wellspring grid wardens and Caisson crews carry what their faction can afford and license, so their gear grows with the faction's power. Energy weapons still run on Wellspring cells (see [Technology level](narrative/story.md#technology-level)).
- **The black market.** Gangs and the Lidless buy from Greaves Ordnance. Whatever the agency manufactures and sells reaches enemy hands later, so the contaminating economy (see [Research and technology](narrative/story.md#research-and-technology)) comes back in the fight.
- **Horror-derived kit.** In acts 2 and 3, Skyward and House Amarant field hybrid gear: grafts and relics. Each piece is evidence for the research web.

**Every step adds a verb.** A ladder that only adds damage is stat escalation, which [Fun to the end](narrative/campaign-structure.md#fun-to-the-end) rules out. Each new piece of enemy gear brings something to play around, for example smoke that blocks the squad's sight lines, breaching charges that open walls (and cause collateral), cell weapons that electrify water, or a jammer that hides enemies from the squad's view. Better numbers may come with a new verb, never alone. The patrols' ordinary vest is the exception so far ([ADR 0022](../decisions/0022-enemy-gear-and-procurement.md)).

**Turned Windows** (built) carry only what the person carried before turning, so they get more dangerous where faction issue and the black market have armed the district, not on a track of their own (ADR 0021, amended 2026-12-17).

**How the agency gets gear.** The same three routes as all faction tech:

| Route | Cost | Catch |
| --- | --- | --- |
| License or buy | Funding, and enough standing for the faction to sell | The faction knows what the agency carries and can cut supply (the Wellspring can throttle cell recharges) |
| Trade | Research findings instead of money | Tells the faction part of the truth and moves it toward an ending family |
| Steal or capture | Free, taken in the field | No resupply or upgrades; carrying it where its owner sees is evidence, and costs standing with that faction |

Captured gear also feeds the conventional research track (ADR 0016).

## Rules this roster would change

Each needs its own ADR before it is built:

- **Windows share live sight** with all enemies under ADR 0021. Standard enemies can communicate a recent position locally under [ADR 0038](../decisions/0038-campaign-pressure.md). They still need current sight to attack.
- **Afterimages need per-soldier visibility,** where ADR 0013 has one squad-wide visible set.
- **Folds make remembered cells lie,** against ADR 0013's terrain memory.
- **Flying** is built for Murmurations under [ADR 0061](../decisions/0061-murmuration.md). The agency's [flight harness](research.md#flight-harness) leaps instead and does not pass walls.
- **Multi-tile bodies** are playable for the Stoker and Bulwark under ADRs 0041 and 0046.
- **Amphibious movement** is built under [ADR 0020](../decisions/0020-silt-water-only-movement.md). Silt prefer water, can crawl between pools and die in live water. Spawning is still proposed.
- **Civilians turning into enemies** (Windows): built in ADR 0021 (proposed). A hidden Window turns at the end of the round after it first witnesses a horror.
- **Unit loadouts** are built for agents ([equipment.md](equipment.md)). Enemies carry one gun and one piece of armour, set by their employer.
- **Gear verbs** (ADR 0022): each gear item that changes play (smoke, breaching, electrifying, jamming) is a rule change with its own ADR when built, not a number in a table.
- **Black-market pass-on** (ADR 0022): the city layer must record what the agency has sold, so the black market can return it to enemy hands. Nothing records a sale yet.

## Prototype order

Silt and Windows were the first two creatures built. Each introduced a rule the original prototype lacked.

- **Silt** introduced movement that depends on water, including a limited time on land.
- **Windows** need two: turning from civilian into enemy, which nothing in the sim did, and sharing sight, an exception to ADR 0013.

The prototype mission places one Silt in standing water north of the utility spine and a hidden Window on the street to the south. The wall keeps civilians from seeing the Silt at the start. Breaking the main can expose it to the street, and cutting the conduit can electrify its water. The Silt and the turned Window have their own silhouettes (ADR 0020 and ADR 0021, both proposed).

## Open

- Final names, counts and numbers. Target about 12 regular kinds plus 2 or 3 set pieces (Clement agreed 2026-12-13); trim the rule-breakers first if needed.
- What each faction fields in acts 2 and 3, and how fast the black market passes on what the agency sells.
- Whether Afterimages need mental exposure to be designed first, or use a placeholder flag.
- Where a returned Vatborn body goes politically if the player also owes Amarant research.
