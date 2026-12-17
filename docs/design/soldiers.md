# Soldiers

Provisional (ADR 0029, proposed; the model awaits Clement's pick). How the agency's soldiers differ, how they grow, and what is lost when they fall. Every number here is a tunable placeholder.

## Principles

- **You get better at what you do,** as in X-COM: Apocalypse. No menus and no class picker: a soldier's role comes from how the player used them.
- **Numbers stay small; growth becomes verbs.** A capped veteran is about one gear step better than a recruit. Past that, soldiers grow by earning knacks, new things they can do, in keeping with [Fun to the end](story.md#fun-to-the-end).
- **Soldiers are people; staff are pools.** Scientists and engineers stay salaried pools (ADR 0017). Soldiers are the individuals whose stories the player follows.
- **The veteran is the most capable and the most fragile.** Contact with the horror teaches fastest and wears soldiers down (mental exposure, its own ADR later).

## Stats

Three, each shown on the soldier's card:

| Stat | Does | Grows from | Cap |
| --- | --- | --- | --- |
| Aim | Adds to every shot's hit chance, shown as its own line in the preview | Shots that hit a standing enemy (+1 per 2 hits, at most +3 a mission) | +15 |
| Reflex | Adds to initiative | Watch shots that hit an enemy (+1 per 2, at most +1 a mission) | +3 |
| Toughness | Adds to max HP | Missions survived (+1 per 2) | +3 |

- Hits on civilians, the squad, down units or the map teach nothing.
- AP never grows: every soldier keeps the same pool, so turns stay short and comparable.
- Gains appear at the debrief, never mid-mission.
- Recruits start at 0 in every stat. No hidden rolls.

A capped veteran hits 90% where a recruit hits 75% with the same carbine in the open, and takes one more pistol hit before going down (13 HP against 10). Working in ADR 0029.

## Knacks

A knack is a verb earned by repeating a deed. It arrives automatically when the soldier's career count reaches its threshold, and the card shows the progress. A soldier holds at most 3, so no one becomes everything.

| Knack | Earned by | Lets the soldier |
| --- | --- | --- |
| Medic | Stabilising 3 bleeding-out units | Stabilise someone back onto their feet with 1 HP |
| Usher | Evacuating 6 civilians | Evacuate every civilian within 2 cells at once |
| Breacher | Setting off 3 breaching charges | Set a shaped charge that harms only the part it sits on |
| Quiet hands | Restraining 3 captives | Knock out an unaware enemy from behind in one blow |
| Spotter | 4 watch hits | Let a squadmate shoot a target only the spotter can see |

The list is a placeholder to show the shape: each knack is a verb, and several of them are political (fewer witnesses, less collateral, more captives).

## Recruits, wounds and death

- **Recruits** come from a small rotating list at headquarters and cost funding. Each has a background that gives a head start toward one knack: an ex-Pax Mutual officer, a Caisson diver, an Amarant orderly, a garden-district marshal (placeholders).
- **No training room.** Soldiers grow only in the field.
- **Wounds cost days, not growth.** A soldier saved from bleeding out (ADR 0027) sits out some days and keeps every stat and knack.
- **Death is permanent,** with everything the soldier had earned.

## Open

- Unlearning a knack to make room for another (perhaps at the Amarant clinic).
- Whether backgrounds carry politics, such as an ex-Pax officer who still reports to Pax Mutual.
- Ranks or titles for flavour only.
- Mental exposure's rules (separate ADR).
