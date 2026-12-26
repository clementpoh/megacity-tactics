# 0021: Windows: civilians who turn, and shared sight (provisional)

- Status: proposed
- Date: 2026-12-13

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR.

## Context

ADR 0018 and `docs/design/enemies.md` describe Windows: people the sleeper sees through, who look like civilians until they turn, and whose sight every enemy shares. Two rules are missing from the sim: nothing turns a civilian into a unit, and ADR 0013 says enemies share no information. Clement asked on 2026-12-13 for the code the roster needs.

For when a Window turns, the options were: when it first witnesses a horror, when a squad unit comes within a few tiles, or on a round the map sets. Clement chose the first on 2026-12-13.

## Decision

Prototype rules, in `crates/sim/src/windows.rs`, `civilians.rs` and `battle.rs`:

- **Hidden in the crowd.** A civilian has a nature, `Human` or `Window`. A Window witnesses, flees and evacuates like anyone else, and the view must not show its nature. (ADR 0025, agreed 2026-12-16, adds one exception: an unturned Window does not flee violence, noise or panic.)
- **Turning.** At the end of a round, before civilians move, every Window still on the map that has witnessed a horror leaves the crowd and becomes an enemy unit of kind `Window` on its cell (`WINDOW_HP` 8, `WINDOW_INITIATIVE` 5, unit id `WINDOW_UNIT_BASE` + its civilian id). It joins the next round. It no longer counts as a witness. A Window that left the map never turns.
- **Shared sight (an exception to ADR 0013).** While a living Window sees a squad unit, every enemy counts that unit as seen when choosing whom to approach. Steam and walls that block the Window's view break the link. A turned Window sees all round (no facing, ADR 0019), so the link does not depend on which way it faces.
- **Replay hash.** A Window's nature is written only for Windows, so existing hashes and golden snapshots do not change.

## Reasons

- Turning on witnessing reuses the existing sight rule and gives the player counterplay with tools they already have: block the view with steam or doors, or evacuate before it sees anything.
- Turning before the civilian phase means a fleeing Window cannot slip out on the same round it turns, so the rule reads simply: seen this round, enemy next round.

## Consequences

- The prototype mission hides a Window among the public civilians south of the utility spine. It uses the public civilian model until it turns and then takes the Window silhouette.
- Not built: shooting a Window before it turns (a baton can knock one out, but nobody can shoot a civilian yet, ADR 0008), which the design wants to read as harming a civilian to onlookers.

## Presentation amendment (2026-12-21) — a single eye

The Witness, Aperture and Hollow are cosmetic forms of the same Window. Choose once per identity using the initial mission RNG position and unit ID in a separate draw. A replay or a scene reload must recover the same form. The choice never advances the simulation RNG, changes sight or modifies journal data. Unturned civilians retain their public appearance. Windows present at deployment start with the eye open.

The [lineup](../../art/concepts/window-single-eye-lineup-v1-local.png) shows the same commuter in each form. The previous many-eyed design stays available for a later mutation, outside the current selection.

## Amendment (2026-12-17): a Window keeps what it carried (proposed)

Clement asked whether Windows can carry gear, and agreed on 2026-12-17 that a turned Window keeps whatever it was holding as a person, such as a guard's pistol, and uses it badly or strangely. This is an exception to ADR 0022, under which only people escalate by gear. It needs loadouts (ADR 0024) and changes nothing in the sim until they are built.

- **Civilians can carry gear.** A civilian may have a loadout in the same slots as a unit (ADR 0024). The map sets it: an off-duty guard has a pistol and a vest, a gang member a knife, most people nothing. A civilian never uses it; it flees and witnesses as before.
- **Turning keeps the loadout.** The Window unit takes the civilian's loadout as it is. Its own attack (its kind's, ADR 0018) stays, so it chooses each turn between that and what it carries.
- **Badly: it cannot aim.** The sleeper drives a body it does not understand. A Window's shots take `WINDOW_AIM_PENALTY` (30) off the weapon's accuracy, before the 5 to 95 clamp (ADR 0023). With the pistol (accuracy 70, optimal range 3): 70 − 30 = 40 at 3 cells in the open, where a guard has 70; at 5 cells against half cover, 70 − 30 − 2 × 5 − 20 = 10, where a guard has 40. Worn armour works as usual, because armour needs no skill.
- **Strangely: it does not care about the body.** A turned Window never takes cover, never goes on watch (watch is a trained habit) and never reloads (main game, ADR 0024: an empty gun stays in hand and it falls back on its own attack). It throws or places what is on its belt without regard for itself, other Windows or civilians in the area, so an armed Window may blow itself up. It still needs its own sight to shoot (ADR 0023): shared sight steers enemies, it does not aim for them.
- **It never picks anything up.** It keeps the habits of the hand, not new choices, so it does not take gear from the dead or the floor, and an unturned civilian never does either. This also keeps a Window from growing more dangerous during the fight.
- **Its gear is ordinary gear when it falls.** A dead Window, or a civilian (Window or not) killed before turning, drops what it carried on its cell, as any dead unit does (ADR 0024). The item keeps its owner: a guard's pistol is Pax gear, so it comes home as captured faction gear (provenance "captured", ADR 0024), and carrying it in view of Pax costs standing. A down or captive Window (ADR 0027) keeps its gear on the body and cannot use it; it comes home with the body if the agency holds the field. The gear is not horror evidence; the body is.
- **Gear is visible, nature is not.** Whatever a civilian carries shows on its model and in the hover panel whenever the squad can see it, whether or not it is a Window. So the player can spot that someone is armed, never that someone is a Window. Being armed is not a tell; the only tell stays ADR 0025's (an unturned Window ignores violence and noise). Armed civilians become a known risk to manage: keep them from seeing a horror, or evacuate them first.
- **Gunfire is gunfire.** A Window's shot raises gunfire scrutiny and makes civilians flee like any shot (ADR 0023, 0025). Its strays harm civilians as an enemy's do, not as the agency's.

Reasons: it is what a reader expects (a person who turns is still holding what they held) and it ties Windows to the district. Where faction issue and the black market (ADR 0022) put guns in people's hands, Windows are more dangerous, with no new escalation track for the horror. The aim penalty and the strange habits keep a turned guard less effective than a real one, but reckless with explosives, which is where the danger and the collateral come from.

Options considered for "badly":

1. **An aim penalty plus strange habits** (recommended): one number in the existing hit formula and a few things it never does, all readable from the preview.
2. **Random targets** (it shoots at whatever it sees, friend or foe): strange, but unpredictable in a way the preview cannot show, and it needs another roll.
3. **Full skill** (it uses the gear like the person did): simplest, but a turned guard would be a guard, and nothing would feel wrong.

**Settled 2026-12-17 (Clement):**

- **Taking gear from a down or captive body** is allowed: a pick-up (1 AP, ADR 0024) from the same or an adjacent cell, for Windows and human enemies alike. Disarming a down enemy is the natural first thing to do.
- **No asking civilians to hand over weapons.** There is no such command. To take a gun from a civilian, the squad has to knock it out first, which counts as deliberate harm (ADR 0027), and the gun belongs to its faction (captured gear).

**Armed civilians help or work against the squad** (Clement, 2026-12-17; he agreed the mechanics below the same day, thresholds are placeholders). An armed civilian belongs to a faction: a guard to Pax, a gang member to its gang's patron. How it acts depends on that faction, fixed at the start of the mission and shown in the hover panel:

- **Friendly** when the faction requested the mission (ADR 0008) or the agency's standing with it is at least `ARMED_HELP_STANDING` (placeholder). In the civilian phase it shoots at enemies it can see instead of fleeing violence (it still flees fire, floods and horrors it witnesses). The player does not control it.
- **Neutral** otherwise: it behaves like any civilian and flees.
- **Hostile** when the agency's standing with its faction is at or below `ARMED_HOSTILE_STANDING` (placeholder). It treats the squad as the threat: the first time it sees the squad fire or break something, it leaves the crowd and becomes an enemy unit of its faction, like a turning Window but for a human reason. Killing it after that is fighting, not civilian harm, but it is still one of that faction's people lost.
- **Its shots are gunfire** (scrutiny, fleeing, strays), whoever it shoots at. Its strays count against its own faction, not the agency.
- **A Window can hide in any of these.** A friendly guard who witnesses a horror can still turn, with the gun, at the end of the round. Being friendly is not a tell.

Reasons: it reuses standing, the number the player already watches, so how a district's armed people behave is a readable result of past politics, and it uses only two behaviours that already exist (civilian, enemy unit) plus one new one (shooting enemies from the civilian phase).

Consequences, when loadouts are built: `Civilian` gains an optional `Loadout`, written into the replay hash only when present so existing hashes do not move; turning copies it to the Window unit; the enemy AI gains the Window's habits; tests for a Window shooting with the penalty, never going on watch, never picking up, dropping its gear with the right owner on death, and a civilian's gear showing without its nature. The prototype's Window stays unarmed until a map places an armed civilian.

## Amendment (2026-12-17): Windows already turned at deployment (proposed)

Clement (2026-12-17): Windows can already have turned before the squad deploys, and serve as the enemy side's foot soldiers. Carried gear makes basic enemies more dangerous later in the game while they stay just as easy to beat.

- **A mission may start with turned Windows.** The incident sets how many, alongside any hidden ones in the crowd. They are enemy units of kind `Window` from round 1, with the Window silhouette, `WINDOW_HP` and every rule above: shared sight, the aim penalty and the strange habits.
- **They carry what the district's people carry.** A pre-turned Window's loadout is drawn from who was taken: in a Pax-patrolled district, guards with pistols and vests; in a gang block, knives and black-market guns; in a quiet residential district, nothing. So foot soldiers grow more dangerous as faction issue and the black market arm the city (ADR 0022), with no stat growth. Their HP and their habits never change, so they stay as easy to kill as on day one, and stay weaker than the people they used to be.
- **They are horrors in plain sight.** A civilian who sees a turned Window witnesses a horror, as with any Window that turns during the mission. Killing one is fighting an enemy, not harming a civilian.
- **Their gear falls like any Window's**: it keeps its owner, so a deployed Window with a Pax pistol drops captured Pax gear.
- **How many grows with the sleeper.** Placeholder: none in the first missions, then more as the act goes on, so the first Windows the player meets are hidden ones in a crowd. The count is campaign data, not a rule.

Reasons: Windows become the cheap, numerous enemy every tactics game needs, without inventing a grunt faction, and the city's own politics decides how well armed they are. Keeping their stats fixed fits "Fun to the end" and Clement's note that enemies feeling weaker over time is earned (ADR 0029).

Consequences: the mission's starting parameters gain turned Windows with loadouts, as for any enemy unit, so nothing new is needed in `Battle` beyond loadouts. The city layer needs a district's typical loadouts (data) to draw from.

**Missing people (Clement, 2026-12-17: the game opens with "looking for missing people").** Every pre-turned Window was someone, and the city notices.

- **The opening.** Act 1's first incidents are missing-person reports ([Story arc](../design/narrative/campaign-structure.md#story-arc)). Early missions are searches that find hidden Windows in crowds; later, the missing turn up among the pre-turned foot soldiers.
- **Proposed: a missing count per district.** It rises as the sleeper spreads, and it is what opens Window incidents there. It does not add heat: heat is what the agency does in public (ADR 0012), and the player should not be punished for disappearances it could not stop.
- **Proposed: what to do with a body.** A dead Window was someone's relative. Returning the body to the family earns standing in that district and closes the case; keeping it for autopsy gives research evidence but leaves the case open. This is the same kind of trade as returning a Vatborn body to Amarant (enemies.md).
- **A living Window is never returned** (Clement, 2026-12-17). A captive Window (ADR 0027) stays with the agency: it is the best evidence act 1 gives (interrogation as well as autopsy), and the sleeper could still see through it. Its family's case stays open. Whether research can ever cure one, and so allow a return, is left open.
- **Captives can be sold or traded to factions** (Clement, 2026-12-17), like any captured horror: see ADR 0027, "Amendment (2026-12-17): selling captives".

## What is built (2026-12-24)

Clement asked for "Windows that carry guns or have already turned" on 2026-12-24. Claude proposed these choices to fill gaps in the two amendments above, and Clement agreed to them the same day.

- **Residents with pistols.** From day 6 one resident of an ordinary section carries a pistol, and two from day 14 ([ADR 0022](0022-enemy-gear-and-procurement.md)). The seed picks them from the public bystanders without looking at their nature. The holster shows on the model and in the hover panel. They never fire it.
- **Turning keeps the gun.** `WINDOW_AIM_PENALTY` is 30. A turned Window fires from wherever it stands if the shot is worth taking (20% or better), otherwise it walks on. It never moves for cover and never goes on Guard.
- **Already turned.** These are members of the patrol, not extra enemies. One has turned from day 6 at 10 spread, and two from day 14 at 20 spread. The seed picks who, so it is sometimes the one with the gun. They keep the patrol's kit.

Not built: armed civilians who help or oppose the squad by standing, gear taken from a body, belt items, armour on residents, the count of missing people, and loadouts drawn from the district's own residents.

## Open

- The missing count's numbers. Standing for a returned body goes to the district's owner (my simplification, 2026-12-17).
- Whether a cure for Windows exists as research.
- Whether shared sight should also let enemies attack at range or only steer their approach.

## Proposed amendment (2026-12-17)

ADR 0028 (proposed) amends this record: section 9 (knocked-out and restrained Windows). Built 2026-12-21.
