# Gangs and private forces

[Design guide](README.md) · [Factions](factions.md) · [Enemy gear](enemies.md#enemy-gear) · [Captives](campaign.md#captives)

**Partly playable.** Patrols have names, patches and clothes, and keep their client secret. Quiet Hours, the Tallymen, the Sumpers, the Ferrymen and the Old Garrison act in their own way, [the lender](#a-respectable-front-evenhand-household-credit) does business, and [the Ferrymen sell guns](#between-missions). Clement agreed on 2026-12-24 to these five groups, to seeing the group but not its client, and to keeping them smaller than the nine factions. The same day he agreed that the Tallymen have a legitimate front. Everything marked *proposed* is Claude's suggestion. Names and numbers are placeholders. The reasoning is in [ADR 0053](../decisions/0053-armed-groups.md).

The factions of Daymark do not send their own people to raid each other. They hire someone. These are the people they hire.

## The five groups

| Group | Who they are | What they do in a fight | Grudge (proposed) | Usual client (proposed) |
| --- | --- | --- | --- | --- |
| **Tallymen** (gang) | Debt collectors for ration loans | Drag a civilian towards an exit | Caisson Syndicate, whose hardship fund lends for nothing | Founders' Reserve |
| **Sumpers** (gang) | Water thieves from the old tunnels | Break pipes and flood the floor | Watershed Conservancy, whose water they steal | Wellspring Authority |
| **Ferrymen** (semi-criminal) | Smugglers who run the black market | Grab the goods and run | Panorama, which exposed one of their routes | Skyward |
| **Quiet Hours** (private security) | Discreet guards for the rich, undercutting Pax | Hold a position, and leave when losses cost more than the contract | Pax Mutual | House Amarant |
| **Old Garrison** (mercenaries) | Heirs of the founders' disbanded soldiers | Blow through walls, later in the campaign | The Senate, which disbanded them | Pax Mutual |

**House security is separate.** Wellspring's wardens and the Conservancy's bailiffs wear their own colours and guard their own buildings. They are [rosters under a faction](factions.md#minor-organizations), and Pax remains the city's private police.

## How you tell them apart

**Playable.** Clement asked on 2026-12-24 for each group to have its own icon and its own appearance. The designs are Claude's, for Clement to react to. A faction has a round seal with a brass ring. A hired group has a [stitched cloth patch](art-direction.md#symbols-and-crests), because nobody ever granted it a seal.

| Group | Patch | Clothes | From above |
| --- | --- | --- | --- |
| **Tallymen** | Five strokes of a tally, cream on oxblood | Oxblood coat, with a ledger strapped to the back | Black bowler with a cream band |
| **Sumpers** | A dripping tap on yellow | Yellow oilskins, rubber waders and a coil of red hose | Yellow sou'wester |
| **Ferrymen** | A laden ferry on teal | Teal jacket, orange straps and a wooden crate | Wide straw hat |
| **Quiet Hours** | A crescent moon and a keyhole on indigo | Indigo uniform with silver shoulders and no pack | Smooth helmet with a silver ridge |
| **Old Garrison** | A gatehouse on olive | Olive coat, cream webbing and a blanket roll | Steel helmet with a red crest |

- **The outline differs as well as the colour.** The hat is the part the usual camera sees best, and [colour alone never identifies anyone](art-direction.md#symbols-and-crests).
- **Everyone in a patrol matches.** Only height and breadth vary from one member to the next, because masks hide their faces. They wear the patch on the back and on the breast. The armband still turns gold or orange for a unit's state, and damage still marks the coat.
- **The patch follows the name.** It appears beside the hover text, on a captive's page, on the ransom and on a statement. The turn order shows it only while an agent can see that enemy, so it never gives away that a hidden one is a creature.
- **They have a page in the [Daybook](interface/catalogue.md#articles)** from the first time you meet them, with what they do and how to stop it. What [they have noticed](#what-each-group-has-noticed) is added once one of their captives talks.
- **The client stays hidden.** Nothing on the clothes points to who paid. The gear still can.
- **A turned gunman loses the uniform.** They use the [Window](enemies.md) figure, which has no group.

## In the field

Every group has its own behaviour. Each group changes what the player has to protect. A group without its own behaviour is only a new name on the same gunman.

- **Tallymen: stop the one who is leaving (built).** One of them takes hold of a civilian and walks to an exit at the slow pace of anyone [carrying a casualty](tactical.md#civilian-harm). Bring the collector down and the civilian is free. A civilian taken off the map is reported missing, not dead. Only this gang does it. Bureau agents never take civilians. [How it works](#tallymen).
- **Sumpers: watch the floor (built).** One of them breaks a water main, and the ordinary [flooding rules](tactical.md) do the rest. Silt welcome the water, and a cut cable makes it deadly to everyone, the Sumpers included. [How it works](#sumpers).
- **Ferrymen: they are not here for you (built).** They want one marked crate. They shoot only when someone is in the way, and leave once they have it. The player can let them go or take the crate first. Following it home is not built. [How it works](#ferrymen).
- **Quiet Hours: make it expensive (built).** They hold their ground, never chase, and keep a shot for Guard. When half of them are down they walk out, and the way is open. A stun baton counts as well as a bullet. [How it works](#quiet-hours).
- **Old Garrison: do not trust the wall (built).** One of them places a [breaching charge](equipment.md#what-you-can-play). It goes off at the start of their next turn, so the squad has a moment to move. They first appear on day 14, and bring one charge. [How it works](#old-garrison).

**Still one gun on a patrol.** A second gunman in a trial raised late defeats from 6% to 34% ([results](playtests/campaign-results.md#better-equipped-patrols-on-2026-12-24)). A new behaviour is a difficulty increase too, so measure each one alone before adding the next.

### Tallymen

**Playable.** Clement agreed on 2026-12-24 that they drag a civilian towards an exit. Everything else here is Claude's pick.

- **One collector, one person.** The first member of the patrol without a gun does the collecting. If they go down, another without a gun takes over. Once somebody has been taken off the map, the rest just fight.
- **They know who they came for.** The collector heads for the nearest suitable person, in sight or not, up to 24 AP of walking away. An agent standing next to them comes first.
- **Who they take.** Members of the public. They leave alone the press, the site's staff, the person you came to rescue, visiting crews and anyone armed. They also never take an unturned [Window](enemies.md), for [a reason none of them can explain](#what-each-group-has-noticed). Being passed over is a quiet clue.
- **Taking hold costs 1 AP** and works from any tile beside the person. After that the collector moves at half speed and cannot attack. They take the easiest exit, giving the squad a wide berth.
- **Drop them and the person runs.** Killing the collector, knocking them out or knocking them off their feet is enough. The person breaks free and flees.
- **Your shots are safe, your blasts are not.** A shot at the collector never hits the person they hold, just as it never hits a casualty being carried. An explosion hits both.
- **Missing, not dead.** Once they leave, the report says "Missing 1" and the host's standing falls by 1, the same as for a death. There is no injury to cover up. Anyone still held when the mission ends is missing too. Finding them again is not built.
- **You get a warning.** The mission panel says "1 being taken away" even when nobody can see it, because people shout. It does not say where. The log, the callouts and the hover text need someone watching.
- **A raid is different.** On [an office raid](headquarters-raid.md) they came for something else, so nobody is taken.

**They are easier to beat and harder to beat cleanly.** With Tallymen on every patrol, the scripted squad lost 237 of 2,334 decided missions (10.2%), against 397 of 2,331 (17.0%) for the usual behaviour, because one of the patrol is busy. They took hold of someone in 1,211 of those missions (52%) and got away with it in 1,025 (44%). The script never tries to stop them, so a player should lose fewer people ([results](playtests/campaign-results.md#tallymen-on-2026-12-25)).

### Sumpers

**Playable.** Clement agreed on 2026-12-24 that they break pipes and flood the floor. The details are Claude's picks.

- **One of them goes for the pipes** while the rest fight. It is the first member of the patrol without a gun, and another takes over if they go down. An agent standing next to them comes first.
- **They know where the mains are.** They walk to the nearest water main or tank, up to 24 AP away, and then to the next one. About nine sections in ten have a main.
- **It takes several blows.** They use the ordinary attack on a wall, 2 AP a time, so you have a turn or so to step in. Stop them, or use the utility control to shut the line off. A line that is off holds nothing worth stealing, and they leave it alone.
- **Then the floor floods** by the ordinary rules, 2 steps around the break. Civilians will not walk into water, so it can close a way out. A cut cable beside it knocks down everyone standing in it.
- **You do not pay for it.** Whatever a gunman breaks on purpose is listed in the report as "Broken by the other side, not charged to us". It costs no standing and no compensation. If your own agent breaks the main, it is on your bill as before.
- **People still notice.** A burst main adds 2 scrutiny whoever did it. The mission panel says "Damage by the other side · not our bill", even when nobody saw it.
- **A gunman's stray shots still count against you,** as they always have, and so does what a creature smashes. Changing that would be a separate decision.
- **A raid is different.** On [an office raid](headquarters-raid.md) they leave the pipes alone.

**They are about as hard as an ordinary patrol.** With Sumpers on every patrol, the scripted squad lost 354 of 2,301 decided missions (15.4%), against 397 of 2,331 (17.0%) for the usual behaviour. That gap could be chance. They burst a main in 1,374 of those missions (60%), against a script that never tries to stop them ([results](playtests/campaign-results.md#sumpers-on-2026-12-25)).

### Ferrymen

**Playable.** Clement agreed on 2026-12-24 that they grab the goods and run. Everything else here is Claude's pick.

- **One crate, a fair race.** It stands about as far from the squad as from the Ferryman who carries it, at least 8 AP from both. You are told which floor it is on. A site without a fair place has no crate, and then they fight like an ordinary patrol.
- **One of them fetches it.** Somebody without a gun goes first, so the gunman can cover them. The rest hang back.
- **They leave you alone.** A Ferryman ignores any agent more than 3 tiles away. Come closer and you are in the way, so they fight. The hover text says so.
- **You can start it.** Attack, shove or flash one of them, or pick up the crate, and they are ordinary enemies for the rest of the mission. If you take the crate, they come after whoever holds it.
- **Lifting it costs 1 AP** and needs both hands, for you as for them. Whoever has it moves at the ordinary pace and cannot use a weapon. Putting it down costs 1 AP. Anyone who goes down with it drops it there.
- **Once it has gone, so have they.** When the crate leaves the map, with either side, the remaining Ferrymen walk out too.
- **It is worth 15 funds,** the maker's price of one scarce gun. The Bureau gets that if an agent leaves with the crate, or if the squad holds the field with it still there.
- **Letting them go costs nothing.** No standing, no scrutiny and no lost objective.
- **A raid is different.** On [an office raid](headquarters-raid.md) there is no crate.

**They are by far the easiest group.** With Ferrymen on every patrol, the scripted squad lost 21 of 2,377 decided missions (0.9%), against 312 of 2,337 (13.4%) for the usual behaviour. The script never goes for the crate, and still ends up with it in 588 of those missions (25%), because it holds the field. A player who wants the 15 funds has to pick a fight, so should meet more trouble than the script does ([results](playtests/campaign-results.md#ferrymen-on-2026-12-25)).

### Old Garrison

**Playable.** Clement agreed on 2026-12-24 to one breaching charge that goes off at the start of its owner's next turn, from day 14. Everything else here is Claude's pick. To try it, run `cargo run -- --section patrol`.

- **One of them has the charge.** It is the first member of the patrol without a gun. The hover text says so. A patrol where everyone has a gun, or everyone else has [turned](enemies.md), has no charge.
- **It goes on whatever you are hiding behind.** They look for a wall or prop right beside an agent that the charge would break, up to 24 AP of walking away. An agent standing next to them comes first.
- **They tell each other where you are.** If any of them can see an agent, the one with the charge knows, however far apart they are.
- **You are always warned.** You hear it being fixed, even out of sight. The map marks the place and the tiles it reaches, and the mission panel says "Enemy charge · get clear".
- **Then you have one turn.** It is the [same charge you can buy](equipment.md#what-you-can-play): 20 damage to what it is on, and 4 to anyone right beside it. Move one tile further off and you are safe, but the wall is gone and the rest of them can see in. It goes off even if you kill whoever set it.
- **They keep out of their own blast** and wait for the bang before going through.
- **They spare bystanders.** They never set one where it would catch a civilian standing there at the time.
- **You do not pay for it,** just as with the [Sumpers](#sumpers). The noise still adds the ordinary 2 scrutiny of an explosion.
- **Get to them first and the charge is yours.** Whoever has it drops it when they die, and it comes home with the rest of the [captured gear](equipment.md#what-you-can-play).
- **A raid is different.** On [an office raid](headquarters-raid.md) they bring no charge.

**They are the hardest group on average, but not by much.** With the Old Garrison on every patrol, the scripted squad lost 356 of 2,315 decided missions (15.4%), against 312 of 2,337 (13.4%) without the charge. That is about two standard errors, so it is probably real and could still be chance. The script never moves away from a charge, so a player who does should lose less to it ([results](playtests/campaign-results.md#old-garrison-on-2026-12-25)).

### Quiet Hours

**Playable.** The rules are the ones agreed on 2026-12-24. The distances and who guards what are Claude's picks.

- **Everyone has a place.** The guards stay around the spot where they started. The one with the gun walks to whatever the squad came for and stands two steps from it. In a combat or evacuation case there is no such thing to guard, so that one stays put too.
- **They never follow you.** A guard goes for someone only within 5 tiles of their place (`REACH`), and moves at most 3 tiles from it to shoot or hide (`ROOM`). If they can see someone further away, they get out of sight or behind the best cover in the room. After a noise they turn to face it.
- **The last shot is for Guard.** A guard with a gun always keeps it for whoever moves next.
- **They leave together.** Once at least half of the people who came are dead, out cold or gone, the rest walk to the easiest exit, giving the squad a wide berth. Leaving is not a death, and nobody is counted as harmed. You can let them go or stop them. If every way out is shut, they fight on.
- **You can see it.** Hovering over a guard says "Holds their ground", and later "Walking out". The battle log and a callout say when one has walked out.
- **A raid is different.** When they [raid the office](headquarters-raid.md) they came to take something, so nobody stands guard and the raid's own rules decide when they leave.
- **Turned members and creatures ignore all this.** Only people have a contract.

**They are easier than an ordinary patrol.** With Quiet Hours on every patrol, the scripted squad lost 184 of 2,357 decided missions (7.8%), against 397 of 2,331 (17.0%) for the usual behaviour. How many guard the objective matters most. In an earlier run, the squad lost 1.4% with none there, 12.8% with one and 24.8% with two ([results](playtests/campaign-results.md#quiet-hours-on-2026-12-24)).

## Who sent them

**Playable.** You see the group. You do not see who paid. Hover an enemy to see which group they belong to. A [captive](campaign.md#captives) can tell you the rest in a day.

| What you have | What it tells you |
| --- | --- |
| Hovering over them | Which group it is, from day 1 |
| Their usual client (proposed) | A guess. Any faction except the Senate can hire any group |
| Their gear, from day 6 | A better guess. The client still pays for [the kit](enemies.md#what-you-meet-now), so sealed suits point to Wellspring, Watershed or Amarant. The maker's name on an item is only who made it |
| A captive's statement | Proof, which can be shown or sold |

The client is chosen as it is now: the faction on the worst terms with the raided address. The group is then drawn from those available. The usual client's group is three times as likely as each of the others, and a group never raids its own usual client. The Old Garrison can be hired from day 14. The grudges have no effect yet.

Caisson alone issues plate, so plate gives Caisson away. That can stay as an easy first deduction, or another faction can share the kit.

**Captives (built, confirmed 2026-12-24).** Returning a gunman earns standing with the employer, which would name them. So the rules he confirmed earlier change a little for hired hands:

- **Return** opens once a statement has named the client. Everyone from that raid can then go home for standing.
- **Ransom** is paid by the group itself. It brings the same funds and no standing.
- **Sell** still costs standing with the client. The page gives the price without the name. Seeing whose standing fell is one way to find out, at a price.

Captives already in the cells of an older save, and missions already under way, keep the old rules and a named employer. So do the Morning Shift and the standalone trials, whose patrols have no group.

## A respectable front: Evenhand Household Credit

**Agreed 2026-12-24:** on paper the Tallymen are a licensed lender with an office and polite staff, and the collectors are the same company after hours. The Bureau can deal with the lender openly until evidence ties it to the gang, then expose it or use it as leverage.

**Playable.** The name, the loan, the evidence and the prices below are Claude's picks, for Clement to react to.

> **Evenhand Household Credit**
>
> *A little ahead, whenever you need it.*
>
> Ration credit in ten minutes. No visit from Pax. No questions about last month.

Most of Evenhand is exactly what it looks like. Clerks who have never met a Tallyman lend water and power credit to families the bank turns away. Overdue accounts are passed to "field reconciliation", and nobody at the counter asks what that is. The Founders' Reserve funds the lender and calls it community outreach.

**You can use it before you know.** When the Bureau has less than 60 funds, the ledger at headquarters offers a loan:

- **60 funds now, 75 back in 10 days.** One loan at a time. The page shows both numbers, the day and the price of missing it before you accept.
- **It is collected on the day** if the Bureau has the money. You can pay it off sooner.
- **If you are short that day,** 15 is added and you get 5 more days. Panorama asks about your credit, so the Senate's standing falls by 2. "Field reconciliation" also calls: whoever next hires gunmen against you gets the Tallymen. The page uses Evenhand's own words for that until you have the proof.
- **Missing it again costs the same again.**

**The link takes evidence.** Three things point at it, and any two are enough:

| Evidence | How you get it |
| --- | --- |
| A Tallyman's statement, which names a branch as well as a client | [Question](campaign.md#captives) a captured Tallyman |
| A ledger with the same account numbers as Evenhand's | Win an Investigation against the Tallymen, or [raid](campaign.md#raids) the Founders' Reserve for papers |
| A family whose loan fell due the week someone was taken | Let the Tallymen get away with somebody |

Using up the statement does not lose the evidence. The third is the one nobody wants to earn.

Then it is a choice with no clean answer. It is final, and you can leave it for later:

| Choice | What you gain | What it costs |
| --- | --- | --- |
| **Publish it** | Panorama and Caisson standing +4. The Tallymen turn up half as often as any other group | Reserve standing −6. Your loan is called in at once. Evenhand closes, so nobody lends to you again, or to the families it served |
| **Take it to the Reserve** | 30 funds and +4 standing. The collections desk closes, so missing a day no longer brings anyone. Evenhand still lends | The Tallymen lose their usual client and work for anyone, even against the Reserve |
| **Keep it** | Your loan is forgiven, and the Tallymen take no work against you for 14 days | Evenhand stops lending. The next exposé finds out that you knew: Panorama and Caisson standing −4, and Evenhand closes |

The families who lose their lender are only in the text. Nothing in the city counts them yet.

**A loan helps a Bureau in trouble, and is rarely paid back on time.** A script that takes every offer lost 231 of 2,344 decided missions (9.9%), against 283 of 2,344 (12.1%) without loans. It took 106 loans in 96 campaigns and missed a day 271 times, because most of those campaigns were already in debt ([results](playtests/campaign-results.md#evenhand-loans-on-2026-12-25)).

**It also hides something worse (proposed).** People who owe money sometimes disappear, so a missing person in a poor ward has an ordinary explanation. Some of them were taken by the Tallymen and can be brought home. Others became [Windows](enemies.md), and the unpaid loan is why nobody looked.

The other four groups do not need a front yet. One that is worked out in full should be more fun than five that are only signs on a door.

## Between missions

Light on purpose. The numbers and details are Claude's picks.

- **No standing meter.** Nine factions already make 36 pairs, and a tenth full faction would make 45. A group has its grudge, its usual client and at most one deal with the Bureau.
- **The Ferrymen sell to you (built).** They stock the [scarce guns and plate](equipment.md#makers-and-sellers): the marksman rifle, the shotgun, the suppressed pistol and Caisson plate. Each costs 25 funds, against 15 from the maker. They never refuse, ask nothing about standing and give no friend's price. Nobody hears about it.
    - The maker is always cheaper, so an item's card only mentions them once its maker refuses you. The same key buys from whoever is selling.
    - **One restricted item a week (built).** Clement asked on 2026-12-25 to restrict some technology, and to let the Ferrymen have it after two or three weeks in scarce numbers. From day 15 they have one restricted item each week at 50 funds. Once you buy it there is nothing more until the next week, and one you leave is gone when the week ends.
    - **What it can be.** One of sixteen, all made by factions that can refuse to sell them: the sealed suit, the cell carbine, the breaching charge, the jammer, the field stim, the medical pack, the nine items that [each faction keeps for its friends](gear-range.md) and the [thermal visor](helmets.md). They come in a fixed order that starts at a different place in each campaign, so nobody sees them all in one.
    - **How you find out.** The equipment screen says what they have this week and what it costs, unless its maker still sells it to you for less.
    - **Some things they can never get:** technology developed from creatures and the Bureau's own inventions, because nobody else makes them.
    - **Not built:** selling to them. Anything the Bureau sold could come back in enemy hands ([ADR 0022](../decisions/0022-enemy-gear-and-procurement.md)).
- **Damage follows the culprit (built for sabotage).** The Bureau does not pay for a main that the [Sumpers](#sumpers) break.
- **A cover story.** The city already blames gangs for what it would rather not discuss. "It was the Sumpers" can explain a flooded floor that had something else in it.

## What each group has noticed

**In the [Daybook](interface/catalogue.md#when-new-pages-arrive)**, as a quote once a captive from that group talks. Drafts, one line each. They follow [the rule for unreliable accounts](narrative/story.md#accounts-that-disagree): people report what they saw and explain it badly.

- **Tallymen:** some debtors come to the door smiling and pay in full. The collectors have stopped calling on them.
- **Sumpers:** they no longer tap the deepest pipes. The old hands say the water pulls back.
- **Ferrymen:** one sealed crate has been delivered four times. No one remembers collecting it.
- **Quiet Hours:** the contract for one spire apartment asks the guards to face the wall.
- **Old Garrison:** their oath names a door to be held. None of them knows where it is.

## Order of building

1. **Names and secrecy (built).** Show the group and hide the client, with the captive changes. This changes no difficulty.
2. **Quiet Hours, Tallymen and Sumpers (built).** They play most differently from one another. Measure each alone.
3. **Evenhand (built).**
4. **Ferrymen and their market (built).**
5. **Old Garrison (built).**
6. **Restricted goods from the Ferrymen (built).**

## Open

- Whether the Old Garrison should be harder. A second charge or a shorter fuse are the obvious ways.
- Whether Ferrymen who can be ignored are a welcome rest or a wasted mission. If they are too easy, put the crate nearer the objective, or have them react from further away.
- Final names. A web search found no obvious clash for Tallymen or Evenhand. The other four are unchecked.
- Whether an Evenhand loan is a tempting choice or only a trap. For a script in debt it is tempting, and missing the day may be too cheap.
- Whether the paintings agreed on 2026-12-25 change the clothes. The [line-up](../../art/concepts/armed-groups/README.md#line-up-v1) is painted. Its [greyscale and overhead checks](../../art/concepts/armed-groups/README.md#greyscale-and-overhead-checks) made the Tallymen's hat band and the silver on Quiet Hours larger.
- Whether raids become cases the player can join or ignore, as [Factions](factions.md#minor-organizations) suggests.
